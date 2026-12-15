import math
import os
import struct
import zlib

def make_png(size: int) -> bytes:
    pixels = bytearray()
    for y in range(size):
        pixels.append(0)
        for x in range(size):
            nx = (x + 0.5) / size * 2.0 - 1.0
            ny = (y + 0.5) / size * 2.0 - 1.0
            qx = abs(nx) - (0.88 - 0.34)
            qy = abs(ny) - (0.88 - 0.34)
            d = math.hypot(max(qx, 0.0), max(qy, 0.0)) + min(max(qx, qy), 0.0) - 0.34
            bg_a = max(0.0, min(1.0, 0.5 - d * size * 0.5))
            if bg_a <= 0.001:
                pixels.extend((0, 0, 0, 0))
                continue
            t = ((nx + ny) * 0.5 + 1.0) * 0.5
            r = 72 + (164 - 72) * t
            g = 46 + (82 - 46) * t
            b = 200 + (255 - 200) * t

            def seg(ax, ay, bx, by):
                vx, vy = bx - ax, by - ay
                wx, wy = nx - ax, ny - ay
                l2 = vx * vx + vy * vy
                st = max(0.0, min(1.0, (wx * vx + wy * vy) / l2))
                return math.hypot(nx - (ax + st * vx), ny - (ay + st * vy))

            md = min(seg(-0.44, -0.34, 0.0, 0.42), seg(0.46, -0.38, 0.0, 0.42), seg(0.08, 0.02, 0.50, -0.22)) - 0.115
            ma = max(0.0, min(1.0, 0.5 - md * size * 0.5))
            if ma > 0.0:
                mt = max(0.0, min(1.0, (nx + 0.45) / 0.95))
                mr = 255 + (94 - 255) * mt
                mg = 255 + (234 - 255) * mt
                mb = 255 + (212 - 255) * mt
                r = r * (1 - ma) + mr * ma
                g = g * (1 - ma) + mg * ma
                b = b * (1 - ma) + mb * ma
            pixels.extend((int(round(r)), int(round(g)), int(round(b)), int(round(bg_a * 255))))

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(pixels), 9)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")

def write_ico(path: str):
    pngs = [(s, make_png(s)) for s in (256, 64, 32, 16)]
    out = bytearray(struct.pack("<HHH", 0, 1, len(pngs)))
    offset = 6 + 16 * len(pngs)
    for s, data in pngs:
        dim = 0 if s == 256 else s
        out.extend(struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(data), offset))
        offset += len(data)
    for _, data in pngs:
        out.extend(data)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(out)

if __name__ == "__main__":
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    ico_path = os.path.join(root, "assets", "veloce.ico")
    png_path = os.path.join(root, "assets", "veloce-logo.png")
    write_ico(ico_path)
    with open(png_path, "wb") as f:
        f.write(make_png(256))
    print(f"Generated {ico_path} and {png_path}")
