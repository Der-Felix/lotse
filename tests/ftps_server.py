#!/usr/bin/python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""A small FTPS server for the tests of Lotse: explicit TLS (AUTH TLS), one
user, passive mode, MLSD, MLST, RETR, STOR, MKD and MFMT, inside one folder.
pyftpdlib would need python3-openssl for TLS, which is not installed; this
uses the ssl module of Python only. Never for real use: 127.0.0.1 only.

Usage: ftps_server.py PORT FOLDER CERT KEY USER PASSWORD
"""

import calendar
import os
import socket
import ssl
import sys
import threading
import time

PORT, ROOT, CERT, KEY, USER, PASSWORD = sys.argv[1:7]
ROOT = os.path.realpath(ROOT)
CONTEXT = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
CONTEXT.load_cert_chain(CERT, KEY)


def facts(path, name):
    info = os.stat(path)
    kind = "dir" if os.path.isdir(path) else "file"
    when = time.strftime("%Y%m%d%H%M%S", time.gmtime(info.st_mtime))
    return f"type={kind};size={info.st_size};modify={when}; {name}"


class Session:
    def __init__(self, sock):
        self.sock = sock
        self.file = sock.makefile("rb")
        self.cwd = "/"
        self.user = None
        self.logged_in = False
        self.protect = False
        self.passive = None

    def reply(self, text):
        self.sock.sendall((text + "\r\n").encode())

    def real(self, path):
        full = os.path.normpath(os.path.join(self.cwd, path))
        return os.path.join(ROOT, full.lstrip("/")), full

    def data(self):
        conn, _ = self.passive.accept()
        self.passive.close()
        self.passive = None
        if self.protect:
            conn = CONTEXT.wrap_socket(conn, server_side=True)
        return conn

    def run(self):
        self.reply("220 test server")
        while True:
            line = self.file.readline()
            if not line:
                return
            line = line.decode("utf-8", "surrogateescape").rstrip("\r\n")
            verb, _, arg = line.partition(" ")
            verb = verb.upper()
            if verb == "AUTH" and arg.upper() == "TLS":
                self.reply("234 go ahead")
                self.sock = CONTEXT.wrap_socket(self.sock, server_side=True)
                self.file = self.sock.makefile("rb")
                continue
            if verb == "USER":
                self.user = arg
                self.reply("331 password")
                continue
            if verb == "PASS":
                if self.user == USER and arg == PASSWORD and isinstance(self.sock, ssl.SSLSocket):
                    self.logged_in = True
                    self.reply("230 in")
                else:
                    self.reply("530 no")
                continue
            if verb == "QUIT":
                self.reply("221 bye")
                return
            if not self.logged_in:
                self.reply("530 log in first")
                continue
            self.command(verb, arg)

    def command(self, verb, arg):
        if verb == "PBSZ":
            self.reply("200 ok")
        elif verb == "PROT":
            self.protect = arg.upper() == "P"
            self.reply("200 ok")
        elif verb in ("TYPE", "NOOP"):
            self.reply("200 ok")
        elif verb == "FEAT":
            self.reply("211-features\r\n MLST type*;size*;modify*;\r\n MFMT\r\n EPSV\r\n211 end")
        elif verb == "PWD":
            self.reply('257 "%s" is current' % self.cwd.replace('"', '""'))
        elif verb == "CWD":
            real, full = self.real(arg)
            if os.path.isdir(real):
                self.cwd = full
                self.reply("250 ok")
            else:
                self.reply("550 no such folder")
        elif verb == "EPSV":
            self.passive = socket.socket()
            self.passive.bind(("127.0.0.1", 0))
            self.passive.listen(1)
            self.reply("229 Entering Extended Passive Mode (|||%d|)" % self.passive.getsockname()[1])
        elif verb == "MLST":
            real, full = self.real(arg)
            if os.path.exists(real):
                self.reply("250-facts\r\n " + facts(real, full) + "\r\n250 end")
            else:
                self.reply("550 not found")
        elif verb == "MLSD":
            real, _ = self.real(arg or ".")
            if not os.path.isdir(real) or self.passive is None:
                self.reply("550 no")
                return
            self.reply("150 listing")
            conn = self.data()
            for name in sorted(os.listdir(real)):
                conn.sendall((facts(os.path.join(real, name), name) + "\r\n").encode())
            self.close(conn)
            self.reply("226 done")
        elif verb == "RETR":
            real, _ = self.real(arg)
            if not os.path.isfile(real) or self.passive is None:
                self.reply("550 no")
                return
            self.reply("150 sending")
            conn = self.data()
            with open(real, "rb") as source:
                conn.sendall(source.read())
            self.close(conn)
            self.reply("226 done")
        elif verb == "STOR":
            real, _ = self.real(arg)
            if self.passive is None:
                self.reply("425 no data connection")
                return
            self.reply("150 receiving")
            conn = self.data()
            with open(real, "wb") as target:
                while True:
                    chunk = conn.recv(65536)
                    if not chunk:
                        break
                    target.write(chunk)
            self.close(conn)
            self.reply("226 done")
        elif verb == "MKD":
            real, full = self.real(arg)
            try:
                os.mkdir(real)
                self.reply('257 "%s" created' % full)
            except OSError:
                self.reply("550 no")
        elif verb == "MFMT":
            when, _, path = arg.partition(" ")
            real, _ = self.real(path)
            stamp = calendar.timegm(time.strptime(when, "%Y%m%d%H%M%S"))
            os.utime(real, (stamp, stamp))
            self.reply("213 Modify=%s; %s" % (when, path))
        else:
            self.reply("502 not here")

    @staticmethod
    def close(conn):
        if isinstance(conn, ssl.SSLSocket):
            try:
                conn = conn.unwrap()
            except (OSError, ssl.SSLError):
                pass
        conn.close()


def serve(sock):
    # A client that refuses the certificate ends its connection; that is
    # what the tests want, not a failure of the server.
    try:
        Session(sock).run()
    except (OSError, ssl.SSLError):
        pass
    finally:
        sock.close()


def main():
    server = socket.socket()
    server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    server.bind(("127.0.0.1", int(PORT)))
    server.listen(8)
    print("listening", flush=True)
    while True:
        sock, _ = server.accept()
        threading.Thread(target=serve, args=(sock,), daemon=True).start()


main()
