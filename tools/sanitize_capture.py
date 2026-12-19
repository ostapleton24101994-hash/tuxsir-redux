#!/usr/bin/env python3
"""Make a usbmon capture safe to publish.

Usage: sanitize_capture.py RAW.pcapng OUT.pcapng --bus 3 --device 5[,6,...] [--serial XXXX]

1. Keeps only packets to and from the controller (drops other devices on the
   same bus, e.g. audio interfaces or keyboards). Give several device numbers
   if the pad re-enumerated during the capture (replug, mode switch).
2. Replaces the controller serial number (ASCII and UTF-16) with zeros of the
   same length.
3. Strips the capture's header comments (OS version, capture program,
   interface hardware/OS details).
4. Writes the result xz-compressed if OUT ends in .xz.

Needs tshark. Reads and writes via stdin/stdout so it also works where
AppArmor stops tshark opening files directly.
"""
import argparse
import lzma
import struct
import subprocess
import sys

SHB = 0x0A0D0D0A
IDB = 0x00000001
# Interface options worth keeping: if_name (2), if_tsresol (9), if_tsoffset (14).
# Everything else (if_os, if_hardware, descriptions, filters) is dropped.
KEEP_IDB_OPTIONS = {2, 9, 14}


def clean_idb(block: bytes) -> bytes:
    """Return an Interface Description Block with only harmless options."""
    fixed = block[8:16]  # linktype, reserved, snaplen
    body = bytearray()
    j, end = 16, len(block) - 4
    while j + 4 <= end:
        code, olen = struct.unpack_from("<HH", block, j)
        if code == 0:
            break
        padded = (olen + 3) & ~3
        if code in KEEP_IDB_OPTIONS:
            body += block[j:j + 4 + padded]
        j += 4 + padded
    if body:
        body += b"\x00\x00\x00\x00"  # opt_endofopt
    blen = 8 + len(fixed) + len(body) + 4
    return struct.pack("<II", IDB, blen) + fixed + bytes(body) + struct.pack("<I", blen)


def strip_shb_options(data: bytes) -> bytes:
    """Rewrite every Section Header Block with no options."""
    out = bytearray()
    i = 0
    while i < len(data):
        btype, blen = struct.unpack_from("<II", data, i)
        if blen < 12 or i + blen > len(data):
            sys.exit("pcapng parse error (big-endian or damaged file?)")
        if btype == SHB:
            magic, major, minor, seclen = struct.unpack_from("<IHHq", data, i + 8)
            out += struct.pack("<IIIHHqI", SHB, 28, magic, major, minor, -1, 28)
        elif btype == IDB:
            out += clean_idb(data[i:i + blen])
        else:
            out += data[i:i + blen]
        i += blen
    return bytes(out)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("raw")
    ap.add_argument("out")
    ap.add_argument("--bus", type=int, required=True)
    ap.add_argument("--device", required=True, help="device number(s), comma-separated")
    ap.add_argument("--serial", default="")
    a = ap.parse_args()

    with open(a.raw, "rb") as f:
        filtered = subprocess.run(
            ["tshark", "-r", "-", "-F", "pcapng", "-w", "-",
             "-Y", f"usb.bus_id=={a.bus} && usb.device_address in {{{','.join(str(int(d)) for d in a.device.split(','))}}}"],
            stdin=f, capture_output=True, check=True).stdout

    data = strip_shb_options(filtered)
    if a.serial:
        for enc in ("ascii", "utf-16-le"):
            data = data.replace(a.serial.encode(enc), ("0" * len(a.serial)).encode(enc))
        for enc in ("ascii", "utf-16-le"):
            if a.serial.encode(enc) in data:
                sys.exit("serial still present, not writing")

    if b"Linux" in data[:4096]:
        sys.exit("OS string still present in headers, not writing")
    if a.out.endswith(".xz"):
        data = lzma.compress(data, preset=9)
    with open(a.out, "wb") as f:
        f.write(data)


if __name__ == "__main__":
    main()
