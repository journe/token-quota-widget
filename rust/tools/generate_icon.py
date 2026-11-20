from PIL import Image, ImageDraw
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
SCALE = 4
SIZE = 256


def rounded_rect(draw, box, radius, fill):
    draw.rounded_rectangle(box, radius=radius, fill=fill)


def arc(draw, box, start, end, fill, width):
    draw.arc(box, start=start, end=end, fill=fill, width=width)
    radius = width // 2
    for angle in (start, end):
        import math

        cx = (box[0] + box[2]) / 2 + (box[2] - box[0]) / 2 * math.cos(math.radians(angle))
        cy = (box[1] + box[3]) / 2 + (box[3] - box[1]) / 2 * math.sin(math.radians(angle))
        draw.ellipse(
            (cx - radius, cy - radius, cx + radius, cy + radius),
            fill=fill,
        )


def build_master():
    canvas = SIZE * SCALE
    image = Image.new("RGBA", (canvas, canvas), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    margin = 6 * SCALE
    rounded_rect(
        draw,
        (margin, margin, canvas - margin, canvas - margin),
        56 * SCALE,
        (15, 19, 24, 255),
    )
    border = 3 * SCALE
    draw.rounded_rectangle(
        (margin, margin, canvas - margin, canvas - margin),
        radius=56 * SCALE,
        outline=(50, 62, 76, 255),
        width=border,
    )

    ring = 84 * SCALE
    track = (44, 54, 66, 255)
    green = (92, 219, 149, 255)
    width = 24 * SCALE
    center = canvas / 2
    box = (center - ring, center - ring, center + ring, center + ring)
    draw.ellipse(box, outline=track, width=width)
    arc(draw, box, -220, 40, green, width)

    dot = 15 * SCALE
    draw.ellipse(
        (center - dot, center - dot, center + dot, center + dot),
        fill=(238, 242, 246, 255),
    )
    needle = 3 * SCALE
    draw.rounded_rectangle(
        (center - needle, center - 62 * SCALE, center + needle, center + 6 * SCALE),
        radius=needle,
        fill=(238, 242, 246, 255),
    )
    return image.resize((SIZE, SIZE), Image.LANCZOS)


def main():
    ASSETS.mkdir(parents=True, exist_ok=True)
    master = build_master()
    master.save(ASSETS / "icon-256.png")
    sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    frames = [master.resize(size, Image.LANCZOS) for size in sizes]
    frames[-1].save(
        ASSETS / "app.ico",
        format="ICO",
        sizes=sizes,
        append_images=frames[:-1],
    )
    print("written", ASSETS / "app.ico", (ASSETS / "app.ico").stat().st_size)
    print("written", ASSETS / "icon-256.png")


if __name__ == "__main__":
    main()