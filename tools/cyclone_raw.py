#!/usr/bin/env python3
"""Minimal, explicit test tool for the Cyclone 2 config channel (Phase 5).

Every command prints the exact packets it would send. Nothing is sent unless
--send is given. Only works with the wired XInput pad (3537:1053).

  cyclone_raw.py find
  cyclone_raw.py read  RECORD OFFSET LENGTH            e.g. read 0x20 0x7D 4
  cyclone_raw.py write RECORD OFFSET HEXBYTES [--send]  e.g. write 0x20 0x80 32 --send
  cyclone_raw.py dump  RECORD SIZE OUTFILE [--send]     read a whole record to a file
  cyclone_raw.py restore RECORD BACKUP CURRENT [--send] write BACKUP back, only where CURRENT (a fresh dump) differs

read/dump also need --send, because a read is still a packet sent to the pad.
"""
import glob
import os
import select
import sys
import time

VID, PID = 0x3537, 0x1053
REPORT_LEN = 64           # report ID + 63 bytes
CHUNK = 0x3A              # largest data block the app uses per message
VENDOR_PAGE = bytes.fromhex("06f0ff")  # usage page 0xFFF0 in the report descriptor


def find_node():
    for d in sorted(glob.glob("/sys/class/hidraw/hidraw*")):
        try:
            uevent = open(f"{d}/device/uevent").read()
            desc = open(f"{d}/device/report_descriptor", "rb").read()
        except OSError:
            continue
        if f"HID_ID=0003:{VID:08X}:{PID:08X}" in uevent and VENDOR_PAGE in desc:
            return "/dev/" + os.path.basename(d)
    return None


def packet(*parts):
    p = bytes(parts[0]) if len(parts) == 1 else bytes(parts)
    if len(p) > REPORT_LEN:
        raise ValueError("packet too long")
    return p + bytes(REPORT_LEN - len(p))


def show(p):
    used = len(p.rstrip(b"\x00")) or 1
    return p[:max(used, 6)].hex(" ")


class Pad:
    def __init__(self, send):
        self.send = send
        self.fd = None
        if send:
            node = find_node()
            if not node:
                sys.exit("Controller not found on this PC (is it still passed to the VM? wired + XInput?)")
            self.fd = os.open(node, os.O_RDWR)
            print(f"# using {node}")

    def xfer(self, p, want):
        """Send packet p, wait for a 0x10 answer whose 2nd byte is `want`."""
        print("  PC->pad", show(p))
        if not self.send:
            return None
        os.write(self.fd, p)
        deadline = time.time() + 1.0
        while time.time() < deadline:
            r, _, _ = select.select([self.fd], [], [], 0.1)
            if not r:
                continue
            ans = os.read(self.fd, 128)
            if ans[0] == 0x10 and ans[1] == want:
                print("  pad->PC", show(ans))
                return ans
        sys.exit("No answer from the pad within 1 s. Stopping.")

    def read(self, rec, off, n):
        out = bytearray()
        while n > 0:
            k = min(n, CHUNK)
            ans = self.xfer(packet([0x0F, 0x04, rec, off >> 8, off & 0xFF, k]), 0x05)
            if ans is not None:
                out += ans[6:6 + k]
            off += k
            n -= k
        return bytes(out)

    def write(self, rec, off, data):
        while data:
            k = data[:CHUNK]
            ans = self.xfer(packet([0x0F, 0x03, rec, off >> 8, off & 0xFF, len(k)] + list(k)), 0x06)
            if ans is not None and ans[2] != 0x00:
                sys.exit(f"Pad answered with error {ans[2]:02x}. Stopping.")
            off += len(k)
            data = data[len(k):]


def num(s):
    return int(s, 0)


def main():
    a = [x for x in sys.argv[1:] if x != "--send"]
    send = "--send" in sys.argv
    if not a:
        sys.exit(__doc__)
    cmd = a[0]
    if cmd == "find":
        print(find_node() or "not found")
        return
    if not send:
        print("# DRY RUN: nothing is sent. Add --send to send these packets.")
    pad = Pad(send)
    if cmd == "read":
        data = pad.read(num(a[1]), num(a[2]), num(a[3]))
        if send:
            print("data:", data.hex(" "))
    elif cmd == "write":
        pad.write(num(a[1]), num(a[2]), bytes.fromhex(a[3]))
    elif cmd == "dump":
        data = pad.read(num(a[1]), 0, num(a[2]))
        if send:
            open(a[3], "wb").write(data)
            print(f"saved {len(data)} bytes to {a[3]}")
    elif cmd == "restore":
        # restore RECORD BACKUP CURRENT: write only the byte ranges where
        # CURRENT (a fresh dump) differs from BACKUP. Same packets in dry run and --send.
        rec = num(a[1])
        want, have = open(a[2], "rb").read(), open(a[3], "rb").read()
        if len(want) != len(have):
            sys.exit("backup and current dump differ in length")
        runs, i = [], 0
        while i < len(want):
            if have[i] == want[i]:
                i += 1
                continue
            j = i
            while j < len(want) and want[j:j + 4] != have[j:j + 4]:
                j += 1
            runs.append((i, want[i:j]))
            i = j
        print(f"# {len(runs)} changed range(s), {sum(len(c) for _, c in runs)} bytes")
        for off, chunk in runs:
            pad.write(rec, off, chunk)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
