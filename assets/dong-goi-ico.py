"""Đóng các ảnh BGRA do `cargo run --release --example icon -- <thư_mục>` vẽ ra thành icon.ico."""
import io, struct, sys
from PIL import Image
src, dst = sys.argv[1:3]
items = []
for n in (16, 20, 24, 32, 40, 48, 64, 256):
    raw = open(f"{src}/{n}.bgra", "rb").read()
    if n == 256:
        b = io.BytesIO()
        Image.frombytes("RGBA", (n, n), raw, "raw", "BGRA").save(b, "PNG", optimize=True)
        data = b.getvalue()
    else:
        rows = [raw[y * n * 4:(y + 1) * n * 4] for y in reversed(range(n))]
        stride = (n + 31) // 32 * 4
        mask = b""
        for r in rows:
            bits = bytearray(stride)
            for x in range(n):
                if r[x * 4 + 3] < 8:
                    bits[x // 8] |= 128 >> (x % 8)
            mask += bytes(bits)
        data = struct.pack("<IiiHHIIiiII", 40, n, n * 2, 1, 32, 0, 0, 0, 0, 0, 0) + b"".join(rows) + mask
    items.append((n, data))
off = 6 + 16 * len(items)
out = struct.pack("<HHH", 0, 1, len(items))
for n, d in items:
    out += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(d), off)
    off += len(d)
open(dst, "wb").write(out + b"".join(d for _, d in items))
