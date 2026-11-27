"""Convert an ImageDisk (.IMD) floppy image to a flat image, like td0.py does for TeleDisk.

  python tools/imd.py DISK.IMD OUT.img     convert (refuses to overwrite OUT.img)
  python tools/imd.py DISK.IMD             report the tracks only

The flat image is in cylinder/head order, each track's sectors sorted by sector number (the
same layout as td0.raw_image). A sector stored as "unavailable" is zeros and is reported, as
are sectors read with a data error and the deleted-data marks (the CPT boot sector, track 1
sector 0, has one).

IMD format (ImageDisk 1.18): an ASCII header ending in 1AH, then per track: mode, cylinder,
head (bit 7: a cylinder map follows; bit 6: a head map follows), sector count, size code
(128 << n bytes), the sector-number map, the optional maps, then one record per sector:
0 unavailable; 1 data; 2 compressed (one fill byte); 3/4 the same with a deleted-data mark;
5/6 with a data error; 7/8 deleted with a data error.
"""
import os
import sys

MODES = {0: "500 kbps FM", 1: "300 kbps FM", 2: "250 kbps FM",
         3: "500 kbps MFM", 4: "300 kbps MFM", 5: "250 kbps MFM"}


class IMDError(Exception):
    pass


def parse(data):
    end = data.find(b"\x1a")
    if not data.startswith(b"IMD ") or end < 0:
        raise IMDError("not an ImageDisk file (no 'IMD ' header)")
    comment = data[:end].decode("latin-1")
    pos = end + 1
    tracks = []
    while pos < len(data):
        if pos + 5 > len(data):
            raise IMDError(f"truncated track header at {pos:X}")
        mode, cyl, head, nsec, size_code = data[pos:pos + 5]
        pos += 5
        if size_code > 6:
            raise IMDError(f"cylinder {cyl}: bad size code {size_code}")
        size = 128 << size_code
        smap = list(data[pos:pos + nsec])
        pos += nsec
        if head & 0x80:
            pos += nsec  # cylinder map (not needed for a flat image)
        if head & 0x40:
            pos += nsec  # head map
        sectors = {}
        notes = []
        for s in smap:
            kind = data[pos]
            pos += 1
            if kind == 0:
                body = None
            elif kind in (1, 3, 5, 7):
                body = data[pos:pos + size]
                pos += size
            elif kind in (2, 4, 6, 8):
                body = bytes([data[pos]]) * size
                pos += 1
            else:
                raise IMDError(f"cylinder {cyl} sector {s}: bad record type {kind}")
            if body is not None and len(body) != size:
                raise IMDError(f"cylinder {cyl} sector {s}: truncated data")
            if kind == 0:
                notes.append(f"s{s} unavailable")
            if kind in (3, 4, 7, 8):
                notes.append(f"s{s} deleted-data mark")
            if kind >= 5:
                notes.append(f"s{s} DATA ERROR")
            if s in sectors:
                raise IMDError(f"cylinder {cyl}: sector {s} appears twice")
            sectors[s] = body
        tracks.append({"mode": mode, "cyl": cyl, "head": head & 0x3F, "size": size,
                       "sectors": sectors, "notes": notes})
    return comment, tracks


def raw_image(tracks):
    out = bytearray()
    for t in sorted(tracks, key=lambda t: (t["cyl"], t["head"])):
        for s in sorted(t["sectors"]):
            body = t["sectors"][s]
            out += body if body is not None else bytes(t["size"])
    return bytes(out)


def main(src, dst=None):
    comment, tracks = parse(open(src, "rb").read())
    print(comment.strip())
    shapes = {}
    for t in tracks:
        key = (MODES.get(t["mode"], t["mode"]), len(t["sectors"]), t["size"],
               min(t["sectors"], default=None), max(t["sectors"], default=None))
        shapes[key] = shapes.get(key, 0) + 1
        if t["notes"]:
            print(f"  cylinder {t['cyl']} head {t['head']}: " + ", ".join(t["notes"]))
    for (mode, n, size, lo, hi), count in shapes.items():
        print(f"  {count} tracks: {mode}, {n} x {size} bytes, sectors {lo}-{hi}")
    img = raw_image(tracks)
    print(f"  flat image: {len(img)} bytes")
    if dst:
        if os.path.exists(dst):
            raise SystemExit(f"{dst} exists; not overwriting")
        with open(dst, "wb") as f:
            f.write(img)
        print(f"  wrote {dst}")


if __name__ == "__main__":
    try:
        main(*sys.argv[1:3])
    except IMDError as e:
        raise SystemExit(f"{sys.argv[1]}: {e}")
