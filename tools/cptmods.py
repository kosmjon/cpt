"""List an operation's modules on a CPT program disk, and optionally check them against memory.

usage: python tools/cptmods.py <disk image> <operation> [<memory dump>]

The operation table is at track 1 sector 15 (8 bytes per operation; bytes 3-4 are the load
map's logical sector, byte 0 the module count). With a memory dump from
`cpt-run --cpt-boot ... 0x0D98 40000 <dump>` (bank 0, then blocks 0-2, 32K each), each module
is loaded the way the stage-3 loader (61ACH) does it and compared with memory.

A module, from its first logical sector on (see program-disk.md, "How modules are stored"):
  header (20 bytes): +4 segment, +5 format, +6 image length, +11 data-area size,
    +14 function count, +15 sectors in all, +16 relocation sectors, +17 bank it needs
    (FF = any), +18 FF = its data area goes in its own bank, +19 jump-table entries
  then 3 bytes per jump-table entry (index, offset), then the image: the function table's
  entries and the code. Its last sectors are relocation records: (type, offset), type 6+ ends
  a sector; type 0/1 = code base, 2/3 = data area, 4/5 = 0040H; odd = add to a word, even =
  add the base's low byte to a byte.
"""
import sys

sys.path.insert(0, __file__.rsplit('tools', 1)[0] + 'tools')
from cptfs import physical, sector  # noqa: E402


def main(argv):
    img = open(argv[1], 'rb').read()
    op = int(argv[2])
    mem = open(argv[3], 'rb').read() if len(argv) > 3 else None
    L = lambda n: sector(img, physical(n))
    t = sector(img, 1 * 16 + 15)[op * 8:op * 8 + 8]
    if not t[0]:
        print('operation %d is not defined' % op)
        return 1
    count, lmap = t[0], t[3] << 8 | t[4]
    raw = b''.join(L(lmap + i) for i in range(4))
    print('operation %d: %d modules, load map at logical %d' % (op, count, lmap))
    print('seg fmt bank table  code end  data      need  funcs secs reloc  jump-table entries')
    bad = 0
    for i in range(count):
        e = raw[16 + 12 * i:28 + 12 * i]
        sec, bank, table, seg, fmt = e[2] << 8 | e[3], e[4], e[5] | e[6] << 8, e[10], e[11]
        dbank, data = e[7], e[8] | e[9] << 8
        h = L(sec)
        ln, dsz, nf, tot, rel, nv = h[6] | h[7] << 8, h[11] | h[12] << 8, h[14], h[15], h[16], h[19]
        code = table + 1 + 2 * nf
        n = 2 * nf + ln
        need = 'any' if h[17] == 0xFF else str(h[17])
        print('%02X  %d   %d    %04X  %04X  %d:%04X+%-4d %-4s %4d %4d %4d  %d' % (
            seg, fmt, bank, table, table + n, dbank, data, dsz, need, nf, tot, rel, nv), end='')
        if mem is None:
            print()
            continue
        blob = h[20 + 3 * nv:] + b''.join(L(sec + k) for k in range(1, tot))
        image = bytearray(blob[:n])
        for f in range(nf):
            w = image[2 * f] | image[2 * f + 1] << 8
            w = 0 if (w >> 8) == 0xFF else (w + code) & 0xFFFF
            image[2 * f:2 * f + 2] = bytes((w & 0xFF, w >> 8))
        bases = [code, data, 0x0040]
        for k in range(tot - rel, tot):
            r, p = L(sec + k), 0
            while p + 3 <= 256 and r[p] < 6:
                typ, a = r[p], 2 * nf + (r[p + 1] | r[p + 2] << 8)
                b = bases[typ >> 1]
                if typ & 1:
                    w = (image[a] | image[a + 1] << 8) + b
                    image[a:a + 2] = bytes((w & 0xFF, (w >> 8) & 0xFF))
                else:
                    image[a] = (image[a] + (b & 0xFF)) & 0xFF
                p += 3
        start = table + 1
        off = start if start < 0x8000 else 0x8000 * bank + (start - 0x8000)
        diff = sum(1 for x, y in zip(image, mem[off:off + n]) if x != y)
        bad += diff != 0
        print('   %s' % ('matches memory' if diff == 0 else '%d bytes differ' % diff))
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
