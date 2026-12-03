"""Draw the two score icons at game resolution from the same rounded star outline."""

import math
from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 128
SCALE = 8
OUT = Path(__file__).resolve().parents[1] / "assets" / "ui"


def star_outline():
    corners = []
    for i in range(10):
        angle = -math.pi / 2 + i * math.pi / 5
        radius = 58 if i % 2 == 0 else 28
        corners.append((64 + radius * math.cos(angle), 68 + radius * math.sin(angle)))

    def inset(origin, other, distance):
        length = math.dist(origin, other)
        return tuple(v + (w - v) * distance / length for v, w in zip(origin, other))

    points = []
    for i, corner in enumerate(corners):
        rounding = 5 if i % 2 == 0 else 3.2
        a = inset(corner, corners[i - 1], rounding)
        b = inset(corner, corners[(i + 1) % 10], rounding)
        for j in range(13):
            t = j / 12
            points.append(
                tuple(
                    round(SCALE * ((1 - t) ** 2 * u + 2 * (1 - t) * t * v + t * t * w))
                    for u, v, w in zip(a, corner, b)
                )
            )
    return points


def main():
    OUT.mkdir(exist_ok=True)
    outline = star_outline()
    for filename, fill, ink in [("star_on", "#C26140", "#21382E"), ("star_off", None, "#C9CCB3")]:
        icon = Image.new("RGBA", (SIZE * SCALE, SIZE * SCALE))
        draw = ImageDraw.Draw(icon)
        if fill:
            draw.polygon(outline, fill=fill)
        # The hollow version also has to survive at 15 pixels on a garden card.
        stroke = 6 if fill else 9
        draw.line(outline + [outline[0]], fill=ink, width=stroke * SCALE, joint="curve")
        icon.resize((SIZE, SIZE), Image.Resampling.LANCZOS).save(OUT / (filename + ".png"))


if __name__ == "__main__":
    main()
