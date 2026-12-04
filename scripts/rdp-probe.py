#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Connects a worker to HOST PORT and stops at the certificate question, which
is always declined. Sends neither a user name nor a password."""
import os
import select
import socket
import struct
import subprocess
import sys

host, port = sys.argv[1], int(sys.argv[2])
wrapper = sys.argv[3:]
binary = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../target/debug/lotse")


def short(text):
    data = text.encode()
    return struct.pack("<I", len(data)) + data


ours, theirs = socket.socketpair(socket.AF_UNIX, socket.SOCK_SEQPACKET)
child = subprocess.Popen(wrapper + [binary, "--rdp-worker"], stdin=theirs)
theirs.close()
ours.send(b"\x0d" + short(host) + struct.pack("<H", port) + short("") + short("")
          + struct.pack("<IIIII", 1280, 800, 100, 0, 0))
result = 1
while select.select([ours], [], [], 30)[0]:
    data = ours.recv(65536)
    if not data:
        break
    if data[0] == 3:
        print("status:", ["connecting", "connected", "disconnected"][data[1]])
    elif data[0] == 4:
        print("error:", data[5:].decode())
    elif data[0] == 8:
        offset, fields = 1, []
        for i in range(4):
            length = struct.unpack_from("<I", data, offset)[0]
            fields.append(data[offset + 4:offset + 4 + length].decode())
            offset += 4 + length + (2 if i == 0 else 0)
        print("certificate:", *fields, sep="\n  ")
        ours.send(b"\x0e\x00")
        result = 0
    elif data[0] == 9:
        print("UNEXPECTED: asked for credentials")
        result = 1
        break
    else:
        print("message", data[0])
ours.close()
try:
    child.wait(10)
except subprocess.TimeoutExpired:
    child.kill()
    result = 1
sys.exit(result)
