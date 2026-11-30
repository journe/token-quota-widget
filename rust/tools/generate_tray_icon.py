from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "tauri" / "src-tauri" / "icons" / "tray.png"
SIZE = 44
SCALE = 4
INK = (0, 0, 0, 255)


def build_tray() -> Image.Image:
    canvas = SIZE * SCALE
    image = Image.new("RGBA", (canvas, canvas), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    margin = 6 * SCALE
    width = 4 * SCALE
    draw.ellipse(
        (margin, margin, canvas - margin, canvas - margin),
        outline=INK,
        width=width,
    )

    center = canvas / 2
    needle_end = (center + 9 * SCALE, center - 9 * SCALE)
    draw.line((center, center, *needle_end), fill=INK, width=3 * SCALE)
    tip = 2 * SCALE
    draw.ellipse(
        (
            needle_end[0] - tip,
            needle_end[1] - tip,
            needle_end[0] + tip,
            needle_end[1] + tip,
        ),
        fill=INK,
    )
    dot = 4 * SCALE
    draw.ellipse(
        (center - dot, center - dot, center + dot, center + dot),
        fill=INK,
    )
    return image.resize((SIZE, SIZE), Image.LANCZOS)


def main() -> None:
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    tray = build_tray()
    tray.save(OUTPUT)
    OUTPUT.with_suffix(".rgba").write_bytes(tray.tobytes())
    print("written", OUTPUT, OUTPUT.stat().st_size)


if __name__ == "__main__":
    main()