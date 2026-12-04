#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Checks how a worker ends: EOF, death of the parent, invalid input, SIGSEGV.

Usage: scripts/rdp-worker-test.py [BINARY]
"""
import os
import resource
import signal
import socket
import struct
import subprocess
import sys
import time

BIN = os.path.realpath(sys.argv[1] if len(sys.argv) > 1 else "target/debug/lotse")
START = struct.pack("<BII", 1, 640, 480)


def start():
    ours, theirs = socket.socketpair(socket.AF_UNIX, socket.SOCK_SEQPACKET)
    # Core dumps allowed here, so that the worker itself has to prevent them.
    hard = resource.getrlimit(resource.RLIMIT_CORE)[1]
    resource.setrlimit(resource.RLIMIT_CORE, (hard, hard))
    ours.settimeout(10)
    child = subprocess.Popen([BIN, "--rdp-worker"], stdin=theirs)
    theirs.close()
    ours.send(START)
    assert ours.recv(1000)[0] == 3, "expected a status message"
    return ours, child


def gone(pid):
    try:
        with open(f"/proc/{pid}/stat") as f:
            return f.read().rsplit(")", 1)[1].split()[0] == "Z"
    except FileNotFoundError:
        return True


def wait(condition, what):
    end = time.monotonic() + 5
    while not condition():
        assert time.monotonic() < end, "timed out: " + what
        time.sleep(0.02)
    print("PASS:", what)


# 1. End of the stream while the parent lives on.
sock, child = start()
sock.close()
wait(lambda: child.poll() == 0, "EOF ends the worker cleanly")

# 2. Death of the parent while the socket stays open in this process.
keep, theirs = socket.socketpair(socket.AF_UNIX, socket.SOCK_SEQPACKET)
read, write = os.pipe()
parent = os.fork()
if parent == 0:
    worker = subprocess.Popen([BIN, "--rdp-worker"], stdin=theirs)
    os.write(write, str(worker.pid).encode())
    time.sleep(60)
    os._exit(0)
theirs.close()
keep.send(START)
assert keep.recv(1000)[0] == 3
pid = int(os.read(read, 20))
os.kill(parent, signal.SIGKILL)
os.waitpid(parent, 0)
wait(lambda: gone(pid), "PR_SET_PDEATHSIG ends the worker")
keep.close()

# 3. Invalid messages.
for data in (b"\xff", b"\x01\x00", struct.pack("<BII", 4, 0, 0)):
    sock, child = start()
    sock.send(data)
    wait(lambda: child.poll() is not None, f"invalid message {data!r} ends the worker")
    sock.close()

# 4. One SIGSEGV from outside is enough, and leaves no core dump.
sock, child = start()
child.send_signal(signal.SIGSEGV)
_, status = os.waitpid(child.pid, 0)
assert os.WIFSIGNALED(status) and os.WTERMSIG(status) == signal.SIGSEGV
assert not os.WCOREDUMP(status)
print("PASS: SIGSEGV ends the worker without a core dump")
sock.close()

# 5. Not started by Lotse.
code = subprocess.run([BIN, "--rdp-worker"], stdin=subprocess.DEVNULL,
                      stderr=subprocess.DEVNULL).returncode
assert code == 2
print("PASS: refuses to run without a channel")
