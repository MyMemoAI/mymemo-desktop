"""Render the app's icons from MyMemo's app icon.

    python3 scripts/make_icons.py && pnpm tauri icon src-tauri/icons/app-icon.png -o src-tauri/icons

The source is icons/mymemo-1024.png, the iOS app's icon: the coloured "M" on a black square. It becomes a rounded
square inside the margin macOS leaves around app icons (app-icon.png, which `tauri icon` turns into the .icns, the
.ico and the other sizes), the menu-bar template icon (tray.png, the "M" alone, whose alpha is all that counts) and
the start page's icon (shell/icon.png). Needs Pillow, only here.
"""

from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
ICONS = ROOT / "src-tauri" / "icons"
SOURCE = ROOT / "icons" / "mymemo-1024.png"
RADIUS = 0.225  # corner radius as a share of the side
SUPERSAMPLE = 4  # draw the corners larger, then scale them down, for smooth edges
MAC_SQUARE = 824 / 1024  # the share of a macOS app icon the rounded square fills


def rounded(size: int) -> Image.Image:
    big = size * SUPERSAMPLE
    mask = Image.new("L", (big, big), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, big - 1, big - 1), radius=round(big * RADIUS), fill=255)
    icon = Image.open(SOURCE).convert("RGB").resize((size, size), Image.Resampling.LANCZOS).convert("RGBA")
    icon.putalpha(mask.resize((size, size), Image.Resampling.LANCZOS))
    return icon


def app_icon(size: int = 1024) -> Image.Image:
    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    inner = round(size * MAC_SQUARE)
    canvas.alpha_composite(rounded(inner), ((size - inner) // 2, (size - inner) // 2))
    return canvas


def tray_icon(size: int = 44) -> Image.Image:
    """The "M" cut out of the black background, 22 pt at 2x with the usual margin."""
    mark = Image.open(SOURCE).convert("RGB")
    red, green, blue = mark.split()
    # The mark is bright and the background is black: brightness, stretched, is its alpha.
    light = Image.merge("RGB", (red, green, blue)).convert("HSV").getchannel("V").point(lambda v: min(255, max(0, (v - 24) * 4)))
    box = light.getbbox()
    glyph = light.crop(box)
    width = round(size * 0.80)
    height = round(width * glyph.height / glyph.width)
    glyph = glyph.resize((width, height), Image.Resampling.LANCZOS)
    alpha = Image.new("L", (size, size), 0)
    alpha.paste(glyph, ((size - width) // 2, (size - height) // 2))
    icon = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    icon.putalpha(alpha)
    return icon


if __name__ == "__main__":
    for path, icon in (
        (ICONS / "app-icon.png", app_icon()),
        (ICONS / "tray.png", tray_icon()),
        (ROOT / "shell" / "icon.png", rounded(256)),
    ):
        path.parent.mkdir(parents=True, exist_ok=True)
        icon.save(path)
        print(f"wrote {path.relative_to(ROOT)}")
