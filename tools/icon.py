"""Draws the app icon: assets/deskkeeper.ico (needs Pillow)."""
import io
import os
import struct

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))


def draw(n):
    k = 8  # drawn large, then reduced
    s = n * k
    img = Image.new("RGBA", (s, s))
    d = ImageDraw.Draw(img)
    u = s / 32
    box = lambda x0, y0, x1, y1: [x0 * u, y0 * u, x1 * u, y1 * u]
    d.rounded_rectangle(box(1, 1, 31, 31), 8 * u, fill="#C25E1A")
    white, hole = "#FFFFFF", "#C25E1A"
    # head of a robot: antenna, ears, face, eyes, mouth
    d.ellipse(box(14.3, 4.6, 17.7, 8), fill=white)
    d.rectangle(box(15.3, 7, 16.7, 11), fill=white)
    d.rounded_rectangle(box(4.4, 14.5, 7, 20.5), 1.3 * u, fill=white)
    d.rounded_rectangle(box(25, 14.5, 27.6, 20.5), 1.3 * u, fill=white)
    d.rounded_rectangle(box(7.8, 10.4, 24.2, 25.4), 3.6 * u, fill=white)
    d.ellipse(box(10.8, 13.8, 14.6, 17.6), fill=hole)
    d.ellipse(box(17.4, 13.8, 21.2, 17.6), fill=hole)
    d.rounded_rectangle(box(12, 20.4, 20, 22.2), 0.9 * u, fill=hole)
    return img.resize((n, n), Image.LANCZOS)


sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
pictures = []
for n in sizes:
    b = io.BytesIO()
    draw(n).save(b, "PNG", optimize=True)
    pictures.append(b.getvalue())
out = struct.pack("<HHH", 0, 1, len(sizes))
at = 6 + 16 * len(sizes)
for n, p in zip(sizes, pictures):
    out += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(p), at)
    at += len(p)
os.makedirs(os.path.join(HERE, "..", "assets"), exist_ok=True)
with open(os.path.join(HERE, "..", "assets", "deskkeeper.ico"), "wb") as f:
    f.write(out + b"".join(pictures))
