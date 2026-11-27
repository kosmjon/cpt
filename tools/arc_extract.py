"""Extract (or just test) a SEA ARC archive: methods 1-4 and 8-9.

  python tools/arc_extract.py FILE.ARC            test every member's CRC, write nothing
  python tools/arc_extract.py FILE.ARC OUTDIR     extract into OUTDIR (must not exist)

Method 8 ("crunched", ARC 5+) is Unix-compress LZW, up to 12 bits, behind ARC's run-length
packing; its data starts with a byte giving the maximum code size. Method 9 ("squashed",
PKARC/PKPAK) is the same LZW up to 13 bits with no packing and no size byte.
"""
import os
import struct
import sys


def crc16(data):
    crc = 0
    for b in data:
        crc ^= b
        for _ in range(8):
            crc = (crc >> 1) ^ 0xA001 if crc & 1 else crc >> 1
    return crc


def unrle(data):
    """ARC run-length packing: 90H n repeats the previous byte n-1 more times; 90H 00 is 90H."""
    out = bytearray()
    i, last = 0, None
    while i < len(data):
        b = data[i]
        i += 1
        if b != 0x90:
            out.append(b)
            last = b
            continue
        n = data[i] if i < len(data) else 0
        i += 1
        if n == 0:
            out.append(0x90)
            last = 0x90
        elif last is not None:
            out.extend(bytes([last]) * (n - 1))
    return bytes(out)


def unlzw(data, max_bits):
    """Unix compress 4.0 LZW with block mode (code 256 clears). Codes are read in blocks of
    n_bits bytes; a code-size change or a clear discards the rest of the block, as compress
    does."""
    CLEAR, FIRST = 256, 257
    out = bytearray()
    n_bits = 9
    maxcode = (1 << n_bits) - 1
    maxmax = 1 << max_bits
    prefix = [0] * maxmax
    suffix = list(range(256)) + [0] * (maxmax - 256)
    free_ent = FIRST
    pos = 0  # byte position of the current block
    bitoff = 0  # bit offset within the block
    blen = 0  # block length in bits
    clear_flag = False

    def entry(code):
        s = bytearray()
        while code >= 256:
            s.append(suffix[code])
            code = prefix[code]
        s.append(code)
        s.reverse()
        return s

    oldcode = None
    finchar = 0
    while True:
        # getcode()
        if clear_flag or bitoff >= blen or free_ent > maxcode:
            if free_ent > maxcode:
                n_bits += 1
                maxcode = maxmax if n_bits == max_bits else (1 << n_bits) - 1
            if clear_flag:
                n_bits = 9
                maxcode = (1 << n_bits) - 1
                clear_flag = False
            block = data[pos:pos + n_bits]
            pos += len(block)
            if not block:
                break
            blen = len(block) * 8 - (n_bits - 1)
            bitoff = 0
            word = int.from_bytes(block, "little")
        if bitoff >= blen:
            break
        code = (word >> bitoff) & ((1 << n_bits) - 1)
        bitoff += n_bits

        if oldcode is None:
            oldcode = finchar = code
            out.append(code)
            continue
        if code == CLEAR:
            prefix = [0] * maxmax
            free_ent = FIRST - 1
            clear_flag = True
            # The next code is a literal that starts afresh.
            continue
        if code > free_ent:
            raise ValueError(f"bad code {code} (next free {free_ent})")
        if code == free_ent:
            s = entry(oldcode)
            s.append(finchar)
        else:
            s = entry(code)
        finchar = s[0]
        out.extend(s)
        if free_ent < maxmax:
            prefix[free_ent] = oldcode
            suffix[free_ent] = finchar
            free_ent += 1
        oldcode = code
    return bytes(out)


def decode(method, data):
    if method in (1, 2):
        return data
    if method == 3:
        return unrle(data)
    if method == 8:
        return unrle(unlzw(data[1:], data[0]))
    if method == 9:
        return unlzw(data, 13)
    raise ValueError(f"method {method} not supported")


def members(data):
    pos = 0
    while pos < len(data) and data[pos] == 0x1A and data[pos + 1] != 0:
        method = data[pos + 1]
        name = data[pos + 2:pos + 15].split(b"\0")[0].decode("latin-1")
        size, date, time, crc = struct.unpack_from("<IHHH", data, pos + 15)
        hdr = 25 if method == 1 else 29
        orig = size if method == 1 else struct.unpack_from("<I", data, pos + 25)[0]
        yield name, method, data[pos + hdr:pos + hdr + size], orig, crc, date, time
        pos += hdr + size


def main(path, outdir=None):
    data = open(path, "rb").read()
    if outdir:
        os.makedirs(outdir)  # fails if it exists: never overwrite
    ok = bad = 0
    for name, method, comp, orig, crc, date, time in members(data):
        try:
            body = decode(method, comp)
            err = None
            if len(body) != orig:
                err = f"length {len(body)}, expected {orig}"
            elif crc16(body) != crc:
                err = f"CRC {crc16(body):04X}, expected {crc:04X}"
        except Exception as e:  # report and carry on
            body, err = b"", str(e)
        if err:
            bad += 1
            print(f"FAIL {name} (method {method}): {err}")
            continue
        ok += 1
        if outdir:
            target = os.path.join(outdir, name)
            with open(target, "wb") as f:
                f.write(body)
            # DOS date/time -> file mtime
            import time as _t
            ts = _t.mktime((1980 + (date >> 9), (date >> 5) & 15, date & 31,
                            time >> 11, (time >> 5) & 63, (time & 31) * 2, 0, 0, -1))
            os.utime(target, (ts, ts))
    print(f"{ok} OK, {bad} failed")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:3]))
