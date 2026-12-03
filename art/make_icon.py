"""Turns a square PNG into art/icon.ico, the icon embedded in the Windows exe.

    python art/make_icon.py art/icon.png

The placeholder icon was made from assets/portraits/sheep.png. The real icon is ordered in zeichnen.md.
"""

import sys
from pathlib import Path

from PIL import Image

SIZES = [16, 24, 32, 48, 64, 128, 256]

source = Path(sys.argv[1] if len(sys.argv) > 1 else "art/icon.png")
target = Path(__file__).with_name("icon.ico")

image = Image.open(source).convert("RGBA")
if image.width != image.height:
    sys.exit(f"{source} is {image.width}x{image.height}, the icon needs a square image.")
if image.width < 256:
    print(f"Warning: {source} is only {image.width}px wide, the large sizes will look soft.")
# Pillow leaves out every size larger than the image it saves, so scale it to the largest size first.
image = image.resize((256, 256), Image.LANCZOS)
image.save(target, sizes=[(s, s) for s in SIZES])
print(f"Wrote {target} with sizes {SIZES}")
