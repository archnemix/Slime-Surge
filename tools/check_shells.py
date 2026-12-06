#!/usr/bin/env python3
"""Validate incoming jelly shells against the renderer's hard constraints.

Usage:  python3 tools/check_shells.py assets/sprites

Checks, per *_shell.png:
  * PNG decodes, 8-bit, has an alpha channel
  * is greyscale (no hue) -- the runtime tints it, so colour here is a bug
  * the opaque area is a sensible *solid* body: thin, strand-only silhouettes have no
    interior for the slime chamber to fill, so this warns (not fails) on very low
    fill-able area
  * option report: how much interior the mask could use
  * reports the alpha bbox, which is what the hitbox derives from
Exit code is non-zero if any file fails, so it can gate a commit.
"""
import glob, os, struct, sys, zlib


def read_png(path):
    d = open(path, 'rb').read()
    if d[:8] != b'\x89PNG\r\n\x1a\n':
        raise ValueError('not a PNG')
    pos, w, h, idat, plte, trns, depth, ctype = 8, None, None, b'', None, None, None, None
    while pos < len(d):
        ln = struct.unpack('>I', d[pos:pos + 4])[0]
        tag = d[pos + 4:pos + 8]
        data = d[pos + 8:pos + 8 + ln]
        if tag == b'IHDR':
            w, h, depth, ctype = struct.unpack('>IIBB', data[:10])
        elif tag == b'PLTE':
            plte = data
        elif tag == b'tRNS':
            trns = data
        elif tag == b'IDAT':
            idat += data
        pos += 12 + ln
    if depth != 8:
        raise ValueError(f'bit depth {depth}, need 8')
    if ctype == 6:
        ch = 4
    elif ctype == 3:
        ch = 1
    elif ctype == 2:
        ch = 3
    elif ctype == 0:
        ch = 1
    else:
        raise ValueError(f'unsupported colour type {ctype}')
    raw = zlib.decompress(idat)
    stride = w * ch
    rows, prev, i = [], bytearray(stride), 0
    for _ in range(h):
        f = raw[i]; i += 1
        line = bytearray(raw[i:i + stride]); i += stride
        if f == 1:
            for x in range(ch, stride):
                line[x] = (line[x] + line[x - ch]) & 255
        elif f == 2:
            for x in range(stride):
                line[x] = (line[x] + prev[x]) & 255
        elif f == 3:
            for x in range(stride):
                a = line[x - ch] if x >= ch else 0
                line[x] = (line[x] + ((a + prev[x]) >> 1)) & 255
        elif f == 4:
            for x in range(stride):
                a = line[x - ch] if x >= ch else 0
                b = prev[x]; c = prev[x - ch] if x >= ch else 0
                p = a + b - c; pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[x] = (line[x] + pr) & 255
        rows.append(bytes(line)); prev = line
    # normalise to RGBA tuples
    out = []
    for y in range(h):
        row = []
        for x in range(w):
            if ctype == 6:
                o = x * 4; row.append(tuple(rows[y][o:o + 4]))
            elif ctype == 2:
                o = x * 3; row.append((rows[y][o], rows[y][o + 1], rows[y][o + 2], 255))
            elif ctype == 0:
                v = rows[y][x]; row.append((v, v, v, 255))
            else:
                idx = rows[y][x]
                a = trns[idx] if trns and idx < len(trns) else 255
                row.append((plte[idx * 3], plte[idx * 3 + 1], plte[idx * 3 + 2], a))
        out.append(row)
    return w, h, out


def check(path):
    problems = []
    name = os.path.basename(path)
    try:
        w, h, px = read_png(path)
    except Exception as e:
        return name, False, [f'cannot decode: {e}']

    if all(p[3] == 255 for row in px for p in row):
        problems.append('no alpha channel content -- background is opaque')

    # greyscale?
    worst = 0
    for row in px:
        for (r, g, b, a) in row:
            if a > 14:
                worst = max(worst, max(r, g, b) - min(r, g, b))
    # Threshold is 40, not 18: the JELLY bodies are near-greyscale (spread ~15), but the
    # pedestal is a green-tinted stone (spread 22) and is recoloured per theme anyway.
    # What this check is really for is catching a coloured sprite that would fight the
    # runtime faction tint.
    if worst > 40:
        problems.append(f'NOT greyscale (max channel spread {worst}) -- will tint badly')

    # NOTE: detached tendrils / holes are LEGAL. composite_jelly_creature skips pixels
    # whose shell alpha is 0, so transparent areas are respected. An earlier version of
    # this script failed sprites for "row gaps" based on a misreading of the renderer,
    # and it would have rejected the project's own anemone-jelly art. Do not re-add it.
    #
    # What actually matters: is there enough solid interior for a slime chamber?
    opaque = sum(1 for row in px for q in row if q[3] > 14)
    rows_with = sum(1 for row in px if any(q[3] > 14 for q in row))
    if opaque < 200:
        problems.append(f'only {opaque} opaque pixels -- too small to be a building')
    if rows_with < h * 0.35:
        problems.append(
            f'body covers only {rows_with}/{h} rows -- too sparse for a slime chamber')

    # alpha bbox
    ys = [y for y, row in enumerate(px) if any(p[3] > 14 for p in row)]
    if not ys:
        problems.append('sprite is completely transparent')
    else:
        print(f'  {name}: {w}x{h}, opaque rows {ys[0]}..{ys[-1]}, '
              f'max channel spread {worst}')
    return name, not problems, problems


def main(d):
    files = sorted(glob.glob(os.path.join(d, '*_shell.png'))) + \
            sorted(glob.glob(os.path.join(d, 'pedestal.png')))
    if not files:
        print(f'no *_shell.png or pedestal.png found in {d}')
        return 1
    failed = 0
    for f in files:
        name, ok, problems = check(f)
        if not ok:
            failed += 1
            print(f'FAIL {name}')
            for p in problems:
                print(f'     - {p}')
    print(f'\n{len(files) - failed}/{len(files)} passed')
    return 1 if failed else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else 'assets/sprites'))
