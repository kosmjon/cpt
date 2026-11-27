"""Walk the member headers of a SEA ARC archive and report anything unusual.

Usage: python tools/arc_walk.py FILE.ARC
"""
import struct
import sys

METHODS = {
    1: "stored (old)", 2: "stored", 3: "packed (RLE)", 4: "squeezed",
    5: "crunched (old)", 6: "crunched+RLE (old)", 7: "crunched (fast)",
    8: "crunched (LZW 12-bit)", 9: "squashed (LZW 13-bit)",
    10: "crushed (PAK)", 11: "distilled (PAK)",
    20: "archive comment", 21: "file comment", 22: "PAK info",
    30: "directory (ARC 7)", 31: "end of directory",
}


def main(path):
    data = open(path, "rb").read()
    pos = 0
    n = 0
    methods = {}
    while pos < len(data):
        if data[pos] != 0x1A:
            print(f"!! {pos:08X}: expected 1A marker, found {data[pos]:02X}; "
                  f"{len(data) - pos} bytes left")
            nxt = data.find(b"\x1a", pos)
            print(f"   next 1A at {nxt:08X}" if nxt >= 0 else "   no further 1A")
            print("   bytes:", data[pos:pos + 32].hex(" "))
            return
        method = data[pos + 1]
        if method == 0:
            print(f"end marker at {pos:08X}; {len(data) - pos - 2} bytes after it")
            break
        name = data[pos + 2:pos + 15].split(b"\0")[0].decode("latin-1")
        size, date, time, crc = struct.unpack_from("<IHHH", data, pos + 15)
        hdr = 25 if method == 1 else 29
        orig = size if method == 1 else struct.unpack_from("<I", data, pos + 25)[0]
        n += 1
        methods[method] = methods.get(method, 0) + 1
        y, mo, d = 1980 + (date >> 9), (date >> 5) & 15, date & 31
        flag = "" if method in METHODS else "  <-- UNKNOWN METHOD"
        if pos + hdr + size > len(data):
            flag += "  <-- RUNS PAST END OF FILE"
        print(f"{pos:08X} m{method:2} {name:13} {size:8} -> {orig:8}  "
              f"{y}-{mo:02}-{d:02} crc {crc:04X}{flag}")
        pos += hdr + size
    else:
        print(f"!! no end marker; walk ended at {pos:08X} of {len(data):08X}")
    print(f"{n} members; methods: " +
          ", ".join(f"{m} {METHODS.get(m, '?')} x{c}" for m, c in sorted(methods.items())))


if __name__ == "__main__":
    main(sys.argv[1])
