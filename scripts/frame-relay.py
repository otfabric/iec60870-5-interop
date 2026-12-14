#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""A TCP relay that records the frames it passes on, for the codec check
(docs/CODEC_CHECK.md, scripts/codec.sh).

Usage: frame-relay.py --listen PORT --target HOST:PORT --standard iec104|iec101
                      [--link-address-size N] --out FILE --ready FILE

Every connection to PORT is relayed to HOST:PORT, unchanged and in both
directions. Each direction's byte stream is cut into frames, by length only:
IEC 104 APDUs (start 0x68, length), or for IEC 101 the FT 1.2 frames of IEC
60870-5-1 (variable length 0x68 L L 0x68 ... CS 0x16, fixed length 0x10 C A
CS 0x16 with the given link address size, single characters 0xE5 and 0xA2).
Each frame is a line of FILE:

    <connection number> <s2c|c2s> <lower-case hex>

s2c is from the server (the target) to the client. Octets that are not a
frame start are written as one line with "junk" for a direction, so nothing
is lost. The relay touches nothing inside a frame. It runs until killed.
"""

import argparse
import socket
import sys
import threading


def cutter(standard, link_size):
    """Returns a function that takes a buffer and returns (frames, rest,
    junk): the complete frames at its start, what is left, and octets that
    cannot start a frame."""

    def cut(buf):
        frames, junk = [], bytearray()
        i = 0
        while i < len(buf):
            b = buf[i]
            if standard == "iec104":
                if b != 0x68:
                    junk.append(b)
                    i += 1
                    continue
                if i + 2 > len(buf):
                    break
                n = 2 + buf[i + 1]
            elif b in (0xE5, 0xA2):
                n = 1
            elif b == 0x10:
                n = 4 + link_size
            elif b == 0x68:
                if i + 2 > len(buf):
                    break
                n = 6 + buf[i + 1]
            else:
                junk.append(b)
                i += 1
                continue
            if i + n > len(buf):
                break
            frames.append(bytes(buf[i:i + n]))
            i += n
        return frames, bytes(buf[i:]), bytes(junk)

    return cut


class Recorder:
    def __init__(self, path):
        self.f = open(path, "a", buffering=1, encoding="ascii")
        self.lock = threading.Lock()

    def write(self, conn, direction, data, kind=""):
        with self.lock:
            self.f.write(f"{conn} {direction}{kind} {data.hex()}\n")


def pump(src, dst, conn, direction, cut, rec):
    buf = b""
    try:
        while True:
            data = src.recv(65536)
            if not data:
                break
            # Recorded before it is passed on: a client that exits on what
            # it received leaves the record complete.
            frames, buf, junk = cut(buf + data)
            for f in frames:
                rec.write(conn, direction, f)
            if junk:
                rec.write(conn, direction, junk, " junk")
            dst.sendall(data)
    except OSError:
        pass
    finally:
        if buf:
            rec.write(conn, direction, buf, " junk")
        for s in (src, dst):
            try:
                s.shutdown(socket.SHUT_RDWR)
            except OSError:
                pass


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--listen", type=int, required=True)
    p.add_argument("--target", required=True)
    p.add_argument("--standard", choices=["iec104", "iec101"], required=True)
    p.add_argument("--link-address-size", type=int, default=1, choices=[0, 1, 2])
    p.add_argument("--out", required=True)
    p.add_argument("--ready", required=True, help="file created once the relay listens")
    a = p.parse_args()
    host, port = a.target.rsplit(":", 1)
    cut = cutter(a.standard, a.link_address_size)
    rec = Recorder(a.out)
    ls = socket.create_server(("", a.listen), reuse_port=False)
    open(a.ready, "w").close()
    conn = 0
    while True:
        client, _ = ls.accept()
        conn += 1
        try:
            server = socket.create_connection((host, int(port)), timeout=10)
            server.settimeout(None)
        except OSError as e:
            print(f"frame-relay: connection {conn}: {e}", file=sys.stderr)
            client.close()
            continue
        for src, dst, d in ((client, server, "c2s"), (server, client, "s2c")):
            threading.Thread(target=pump, args=(src, dst, conn, d, cut, rec), daemon=True).start()


if __name__ == "__main__":
    main()
