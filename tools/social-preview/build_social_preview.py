#!/usr/bin/env python3
"""Build the 1280 × 640 Termagotchi repository social preview.

The poster is composed from Termagotchi's real pixel-art sprites, its game
palette, and the same pixel/mono typefaces used by the README media. All text
and key artwork sits inside the GitHub repository social card safe area:
40pt (80 px at 2×) inset from every edge.

Usage:
    python3 tools/social-preview/build_social_preview.py
    python3 tools/social-preview/build_social_preview.py --out /tmp/preview.png
"""

from __future__ import annotations

import argparse
import math
import random
from dataclasses import dataclass
from pathlib import Path

from PIL import Image, ImageDraw

from termrec.fonts import (
    MONO_FONT,
    PIXEL_FONT,
    load_var,
    tracked_width,
)

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SPRITES = ROOT / "assets" / "sprites"
DEFAULT_OUT = ROOT / "assets" / "social-preview.png"
DEFAULT_PREVIEW = ROOT / "target" / "social-preview"

W, H = 1280, 640
S = 2  # 2× supersampling: smooth type, crisp sprites and pixel scenery
SAFE = 80  # GitHub repo social card safe-area inset at 1280 × 640
LOW = 4  # Scenery is authored on a 320 × 160 grid and scaled by 4
LW, LH = W // LOW, H // LOW

RGB = tuple[int, int, int]

# Palette — aligned with termrec.palette and the game's meadow shell.
INK: RGB = (42, 27, 69)
PLUM: RGB = (43, 28, 68)
CREAM: RGB = (255, 246, 228)
PAPER: RGB = (255, 250, 238)
PINK: RGB = (255, 111, 158)
CORAL: RGB = (255, 138, 120)
GOLD: RGB = (255, 216, 107)
BUTTER: RGB = (255, 240, 190)
MINT: RGB = (143, 227, 209)
GREEN: RGB = (116, 201, 155)
LAVENDER: RGB = (184, 167, 255)
BLUE: RGB = (122, 162, 232)

# Shared pet palette entries, copied from src/ui/sprites.rs.
PET_SHARED = {
    "o": (0x5B, 0x46, 0x66),
    "c": (0xFF, 0x8F, 0xA8),
    "e": (0x3E, 0x33, 0x50),
    "w": (0xFF, 0xFF, 0xFF),
    "m": (0xC8, 0x5C, 0x7A),
}


@dataclass(frozen=True)
class Pet:
    name: str
    sprite: str
    palette: tuple[int, int, int, int, int, int]
    scale: int
    x: int
    y: int
    shadow_y: int
    shadow_rx: int


# Palettes are (body, light, shade, belly, accent, accent_hi) from src/ui/sprites.rs.
PETS = [
    Pet(
        name="Ember",
        sprite="ember_adult_dewdrop",
        palette=(0xFFC28A, 0xFFE8C8, 0xE69A5B, 0xFFF6E0, 0xFF8A6B, 0xFFE078),
        scale=6,
        x=706,
        y=148,
        shadow_y=262,
        shadow_rx=46,
    ),
    Pet(
        name="Sprout",
        sprite="sprout_baby",
        palette=(0xD8F0A8, 0xECFBD0, 0xB4D880, 0xF8FDF0, 0x8FD86B, 0xC8F0A8),
        scale=7,
        x=1042,
        y=164,
        shadow_y=291,
        shadow_rx=46,
    ),
    Pet(
        name="Tide",
        sprite="tide_adult_pebble",
        palette=(0xA8C8FF, 0xD2E2FF, 0x7AA2E8, 0xFFF6E8, 0x6BC8F0, 0xA8E8FF),
        scale=6,
        x=1022,
        y=292,
        shadow_y=407,
        shadow_rx=48,
    ),
    Pet(
        name="Classic",
        sprite="adult_dewdrop",
        palette=(0xA7E8C0, 0xD2F8DF, 0x74C99B, 0xFFF6E0, 0xFF9EC4, 0xFFE078),
        scale=6,
        x=706,
        y=316,
        shadow_y=437,
        shadow_rx=45,
    ),
    # The centre hero hops above the meadow, casting its shadow further below.
    Pet(
        name="Floaty",
        sprite="floaty_adult_spark",
        palette=(0xD8C8FF, 0xF0E8FF, 0xB49CEE, 0xFFF8FA, 0xFFE08A, 0xFFF0C8),
        scale=9,
        x=832,
        y=196,
        shadow_y=392,
        shadow_rx=54,
    ),
]

EGG_PALETTE = {
    "o": PET_SHARED["o"],
    "l": (0xFF, 0xF3, 0xDD),
    "b": (0xFF, 0xD3, 0xB0),
    "d": (0xEA, 0xA7, 0x86),
    "a": (0xFF, 0x9E, 0xC4),
    "h": (0xFF, 0xF9, 0xEC),
}
HEART_PALETTE = {"X": (0xFF, 0x6F, 0x9E)}
STAR_PALETTE = {"y": GOLD, "w": (0xFF, 0xF4, 0xC2), "h": (0xFF, 0xC8, 0x57)}


def lerp(a: RGB, b: RGB, t: float) -> RGB:
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))  # type: ignore[return-value]


def gradient(stops: list[tuple[float, RGB]], t: float) -> RGB:
    """Sample a piecewise-linear colour ramp at t in [0, 1]."""
    for (t0, c0), (t1, c1) in zip(stops, stops[1:]):
        if t <= t1:
            return lerp(c0, c1, (t - t0) / (t1 - t0))
    return stops[-1][1]


def hex_rgb(value: int) -> RGB:
    return ((value >> 16) & 0xFF, (value >> 8) & 0xFF, value & 0xFF)


def pet_palette(colors: tuple[int, ...]) -> dict[str, RGB]:
    body, light, shade, belly, accent, accent_hi = colors
    return {
        **PET_SHARED,
        "b": hex_rgb(body),
        "l": hex_rgb(light),
        "d": hex_rgb(shade),
        "p": hex_rgb(belly),
        "a": hex_rgb(accent),
        "h": hex_rgb(accent_hi),
    }


def sprite_image(name: str, palette: dict[str, RGB], scale: int) -> Image.Image:
    """Rasterise a text sprite at an integer pixel scale."""
    rows = (SPRITES / f"{name}.txt").read_text().splitlines()
    cell = scale
    image = Image.new("RGBA", (len(rows[0]) * cell, len(rows) * cell), (0, 0, 0, 0))
    pixels = image.load()
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            color = palette.get(ch)
            if color is None:
                continue
            for yy in range(y * cell, (y + 1) * cell):
                for xx in range(x * cell, (x + 1) * cell):
                    pixels[xx, yy] = (*color, 255)
    return image


# ---------------------------------------------------------------------------
# Pixel scenery (authored at 320 × 160, rendered as 4 px blocks)


def draw_cloud(draw: ImageDraw.ImageDraw, x: int, y: int, w: int, h: int) -> None:
    fill = (255, 238, 232)
    shade = (243, 184, 214)
    draw.ellipse((x + 2, y + h // 2, x + w - 2, y + h), fill=shade)
    draw.ellipse((x + w * 0.08, y + h * 0.34, x + w * 0.48, y + h * 0.92), fill=fill)
    draw.ellipse((x + w * 0.26, y + 1, x + w * 0.68, y + h * 0.86), fill=fill)
    draw.ellipse((x + w * 0.52, y + h * 0.3, x + w * 0.92, y + h * 0.94), fill=fill)
    draw.rectangle((x + 5, y + h * 0.58, x + w - 5, y + h * 0.9), fill=fill)


def draw_sun(overlay: Image.Image) -> None:
    draw = ImageDraw.Draw(overlay, "RGBA")
    cx, cy = 263, 41
    for radius, color in [
        (33, (255, 232, 180, 42)),
        (28, (255, 222, 166, 80)),
        (24, (255, 231, 163, 255)),
        (19, (255, 244, 202, 255)),
    ]:
        draw.ellipse((cx - radius, cy - radius, cx + radius, cy + radius), fill=color)


def draw_hills(image: Image.Image) -> None:
    sky_end = 96
    pixels = image.load()
    for x in range(LW):
        far_top = 85 + 3.0 * math.sin(x / 39 + 1.1) + 1.4 * math.sin(x / 17 + 0.3)
        mid_top = 91 + 2.4 * math.sin(x / 28 + 2.3) + 0.9 * math.sin(x / 11 + 0.8)
        near_top = 95 + 1.8 * math.sin(x / 33 + 0.4) + 0.8 * math.sin(x / 9 + 2.0)
        for y in range(sky_end, LH):
            if y < mid_top:
                color = (103, 123, 203) if y >= far_top else pixels[x, y]
            elif y < near_top:
                color = (84, 158, 196)
            else:
                t = max(0.0, min(1.0, (y - 96) / (LH - 96)))
                color = gradient(
                    [(0.0, (134, 226, 178)), (0.55, (96, 206, 160)), (1.0, (61, 173, 139))],
                    t,
                )
                if y == round(near_top):
                    color = (76, 184, 169)
            pixels[x, y] = (*color, 255)


def draw_sky(image: Image.Image) -> None:
    stops = [
        (0.0, (75, 84, 210)),
        (0.22, (91, 98, 228)),
        (0.46, (143, 125, 233)),
        (0.66, (204, 136, 221)),
        (0.82, (244, 155, 194)),
        (0.94, (255, 188, 158)),
        (1.0, (255, 217, 172)),
    ]
    pixels = image.load()
    horizon = 96
    for y in range(horizon):
        color = gradient(stops, y / (horizon - 1))
        for x in range(LW):
            pixels[x, y] = (*color, 255)

    overlay = Image.new("RGBA", (LW, LH), (0, 0, 0, 0))
    draw_sun(overlay)
    image.alpha_composite(overlay)
    draw_hills(image)

    draw = ImageDraw.Draw(image)
    for x, y, w, h in [
        (25, 21, 45, 12),
        (146, 39, 39, 10),
        (198, 29, 33, 9),
        (9, 52, 26, 7),
    ]:
        draw_cloud(draw, x, y, w, h)


def draw_meadow_details(image: Image.Image) -> None:
    """Scatter pixel flowers, tufts, and sky sparkles around the layout."""
    draw = ImageDraw.Draw(image)
    rng = random.Random(20261220)
    flower_colors = [PINK, GOLD, CREAM, (255, 196, 152), (184, 167, 255), (255, 255, 255)]

    for _ in range(58):
        x = rng.randrange(4, LW - 4)
        y = rng.randrange(108, LH - 8)
        kind = rng.random()
        if kind < 0.42:
            # Tuft of grass
            color = rng.choice([(57, 166, 134), (166, 239, 195), (76, 190, 150)])
            draw.rectangle((x, y, x + 1, y), fill=color)
            if rng.random() < 0.6:
                draw.rectangle((x + 2, y - 1, x + 2, y), fill=color)
        else:
            # Wildflower: petals around a butter center
            petal = rng.choice(flower_colors)
            draw.rectangle((x, y + 1, x, y + 2), fill=(55, 159, 127))
            draw.rectangle((x - 1, y, x + 1, y), fill=petal)
            draw.rectangle((x, y - 1, x, y + 1), fill=petal)
            draw.point((x, y), fill=GOLD)

    for _ in range(18):
        x = rng.randrange(5, LW - 5)
        y = rng.randrange(8, 78)
        color = rng.choice([BUTTER, (255, 255, 255), (255, 196, 224), (196, 246, 236)])
        draw.point((x, y), fill=color)
        if rng.random() < 0.45:
            draw.point((x - 1, y), fill=color)
            draw.point((x + 1, y), fill=color)
            draw.point((x, y - 1), fill=color)
            draw.point((x, y + 1), fill=color)


def draw_shell_trim(image: Image.Image) -> None:
    """A slim patterned handheld-shell frame along the top and bottom edges."""
    draw = ImageDraw.Draw(image)
    gems = [PINK, GOLD, MINT, LAVENDER]
    for top in (True, False):
        y0 = 0 if top else LH - 6
        draw.rectangle((0, y0, LW - 1, y0 + 5), fill=INK)
        for x in range(0, LW, 8):
            draw.rectangle((x + 2, y0 + 2, x + 3, y0 + 2), fill=gems[(x // 8) % len(gems)])
            draw.rectangle((x + 6, y0 + 2, x + 6, y0 + 2), fill=PAPER)
        draw.rectangle((0, y0 + 4, LW - 1, y0 + 4), fill=(255, 119, 155))
        draw.rectangle((0, y0 + 5, LW - 1, y0 + 5), fill=INK)


def render_background() -> Image.Image:
    low = Image.new("RGBA", (LW, LH), INK + (255,))
    draw_sky(low)
    draw_meadow_details(low)
    draw_shell_trim(low)
    return low.resize((W, H), Image.Resampling.NEAREST)


# ---------------------------------------------------------------------------
# Vector / type overlays (drawn at 2× for smooth lettering)


def scaled_box(x: int, y: int, w: int, h: int) -> tuple[int, int, int, int]:
    return (x * S, y * S, (x + w) * S, (y + h) * S)


def draw_pill(
    draw: ImageDraw.ImageDraw,
    x: int,
    y: int,
    w: int,
    h: int,
    *,
    fill: RGB,
    outline: RGB = INK,
    shadow: RGB | None = PINK,
    radius: int = 14,
    width: int = 3,
) -> None:
    if shadow is not None:
        draw.rounded_rectangle(
            scaled_box(x + 4, y + 5, w, h),
            radius=radius * S,
            fill=shadow,
        )
    draw.rounded_rectangle(
        scaled_box(x, y, w, h),
        radius=radius * S,
        fill=fill,
        outline=outline,
        width=round(width * S),
    )


def draw_eyebrow(draw: ImageDraw.ImageDraw) -> None:
    font = load_var(PIXEL_FONT, 18 * S, 650)
    text = "OPEN SOURCE  ·  RUST  ·  MIT"
    tracking = 1.4 * S
    text_w = tracked_width(font, text, tracking) / S
    x, y, h = 88, 100, 36
    w = round(text_w + 34)
    draw_pill(draw, x, y, w, h, fill=GOLD, shadow=PINK, radius=11, width=2.5)
    cx = (x + 17) * S
    cy = (y + h / 2) * S
    for ch in text:
        draw.text((cx, cy), ch, font=font, fill=INK, anchor="lm")
        cx += font.getlength(ch) + tracking


def draw_title(draw: ImageDraw.ImageDraw) -> None:
    font = load_var(PIXEL_FONT, 94 * S, 700)
    cx, cy = 390 * S, 204 * S
    stroke = 7 * S
    # Offset coral shadow with the same plum keyline gives the wordmark depth.
    draw.text(
        (cx + 6 * S, cy + 7 * S),
        "Termagotchi",
        font=font,
        fill=(255, 107, 143),
        anchor="mm",
        stroke_width=stroke,
        stroke_fill=INK,
    )
    draw.text(
        (cx, cy),
        "Termagotchi",
        font=font,
        fill=CREAM,
        anchor="mm",
        stroke_width=stroke,
        stroke_fill=INK,
    )
    draw_sparkle(draw, 676 * S, 135 * S, 13 * S, GOLD)
    draw_sparkle(draw, 700 * S, 160 * S, 6 * S, BUTTER)
    draw_sparkle(draw, 101 * S, 262 * S, 7 * S, PINK)


def draw_sparkle(draw: ImageDraw.ImageDraw, cx: float, cy: float, radius: float, color: RGB) -> None:
    k = radius * 0.33
    points = [
        (cx, cy - radius),
        (cx + k, cy - k),
        (cx + radius, cy),
        (cx + k, cy + k),
        (cx, cy + radius),
        (cx - k, cy + k),
        (cx - radius, cy),
        (cx - k, cy - k),
    ]
    draw.polygon(points, fill=color)


def draw_tagline(draw: ImageDraw.ImageDraw) -> None:
    font = load_var(MONO_FONT, 26 * S, 700)
    for text, cy in [("A cozy pixel companion", 298), ("for your terminal.", 336)]:
        draw.text((92 * S, cy * S), text, font=font, fill=PLUM, anchor="lm")


def draw_command(draw: ImageDraw.ImageDraw) -> None:
    x, y, h = 88, 396, 60
    font = load_var(MONO_FONT, 21 * S, 700)
    prompt = "$ "
    command = "cargo install termagotchi"
    cursor_w = 11
    padding = 24
    w = padding * 2 + round((font.getlength(prompt) + font.getlength(command)) / S) + 6 + cursor_w
    draw_pill(draw, x, y, w, h, fill=INK, outline=CREAM, shadow=PINK, radius=16, width=2.5)

    cy = (y + h / 2) * S
    cx = (x + padding) * S
    draw.text((cx, cy), prompt, font=font, fill=MINT, anchor="lm")
    cx += font.getlength(prompt)
    draw.text((cx, cy), command, font=font, fill=CREAM, anchor="lm")
    cx += font.getlength(command) + 6 * S
    bar_top = (y + h / 2 - 11) * S
    draw.rectangle((cx, bar_top, cx + cursor_w * S, bar_top + 22 * S), fill=CORAL)


def draw_microcopy(draw: ImageDraw.ImageDraw) -> None:
    font = load_var(PIXEL_FONT, 21 * S, 650)
    tracking = 2.2 * S
    words = ["HATCH", "RAISE", "PLAY", "COLLECT"]
    dots = [PINK, GOLD, MINT]
    x = 92 * S
    cy = 508 * S
    for index, word in enumerate(words):
        for ch in word:
            draw.text((x, cy), ch, font=font, fill=PLUM, anchor="lm")
            x += font.getlength(ch) + tracking
        if index < len(dots):
            draw_sparkle(draw, x + 7 * S, cy, 5.5 * S, dots[index])
            x += 24 * S


def draw_thought_bubble(draw: ImageDraw.ImageDraw) -> None:
    x, y, w, h = 932, 94, 254, 58
    # Trailing thought puffs toward the hopping hero.
    for px, py, r in [(955, 164, 8), (975, 181, 6), (988, 193, 4)]:
        draw.ellipse(scaled_box(px - r + 3, py - r + 4, r * 2, r * 2), fill=PINK)
        draw.ellipse(scaled_box(px - r, py - r, r * 2, r * 2), fill=PAPER, outline=INK, width=2 * S)
    draw_pill(draw, x, y, w, h, fill=PAPER, shadow=PINK, radius=19, width=3)
    draw_sparkle(draw, (x + 31) * S, (y + h / 2) * S, 11 * S, GOLD)
    font = load_var(MONO_FONT, 19 * S, 700)
    draw.text(((x + 52) * S, (y + h / 2) * S), "Catch the Stars!", font=font, fill=INK, anchor="lm")


def soft_layer(canvas: Image.Image) -> tuple[Image.Image, ImageDraw.ImageDraw]:
    """Transparent RGBA layer whose translucent shapes blend onto the poster."""
    layer = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    return layer, ImageDraw.Draw(layer)


def draw_pet_shadows(canvas: Image.Image) -> None:
    layer, draw = soft_layer(canvas)
    # Ground shadows first, then every pet.
    for pet in PETS:
        cx = (pet.x + pet_width(pet) / 2) * S
        cy = pet.shadow_y * S
        rx = pet.shadow_rx * S
        ry = 9 * S
        draw.ellipse((cx - rx, cy - ry, cx + rx, cy + ry), fill=(30, 104, 92, 54))
    canvas.alpha_composite(layer)


def pet_width(pet: Pet) -> int:
    rows = (SPRITES / f"{pet.sprite}.txt").read_text().splitlines()
    return len(rows[0]) * pet.scale


def draw_pets(canvas: Image.Image) -> None:
    for pet in PETS:
        image = sprite_image(pet.sprite, pet_palette(pet.palette), pet.scale * S)
        canvas.alpha_composite(image, (pet.x * S, pet.y * S))

    # A freshly laid egg in the meadow.
    egg = sprite_image("egg", EGG_PALETTE, 4 * S)
    ex, ey = 1094, 456
    layer, shadow = soft_layer(canvas)
    ecx, ecy = (ex + egg.width / S / 2) * S, (ey + egg.height / S - 2) * S
    shadow.ellipse((ecx - 32 * S, ecy - 8 * S, ecx + 32 * S, ecy + 8 * S), fill=(30, 104, 92, 64))
    canvas.alpha_composite(layer)
    canvas.alpha_composite(egg, (ex * S, ey * S))

    # A heart and star trail under the hopping hero, plus bounce ticks.
    heart = sprite_image("heart", HEART_PALETTE, 4 * S)
    canvas.alpha_composite(heart, (816 * S, 386 * S))
    star = sprite_image("star", STAR_PALETTE, 4 * S)
    canvas.alpha_composite(star, (996 * S, 392 * S))
    layer, ticks = soft_layer(canvas)
    for x0, x1 in [(846, 862), (972, 988)]:
        ticks.rounded_rectangle(scaled_box(x0, 380, x1 - x0, 4), radius=2 * S, fill=(214, 250, 232, 210))
    canvas.alpha_composite(layer)

    draw = ImageDraw.Draw(canvas, "RGBA")
    draw_sparkle(draw, 1180 * S, 450 * S, 11 * S, BUTTER)
    draw_sparkle(draw, 690 * S, 292 * S, 9 * S, BUTTER)
    draw_sparkle(draw, 1074 * S, 444 * S, 7 * S, GOLD)


def render_poster() -> Image.Image:
    canvas = render_background().resize((W * S, H * S), Image.Resampling.NEAREST).convert("RGBA")
    draw = ImageDraw.Draw(canvas, "RGBA")

    draw = ImageDraw.Draw(canvas, "RGBA")
    draw_eyebrow(draw)
    draw_title(draw)
    draw_sparkle(draw, 117 * S, 446 * S, 8 * S, GOLD)
    draw_sparkle(draw, 480 * S, 378 * S, 7 * S, MINT)
    draw_tagline(draw)
    draw_command(draw)
    draw_microcopy(draw)

    draw_pet_shadows(canvas)
    draw_pets(canvas)
    draw_thought_bubble(ImageDraw.Draw(canvas))

    return canvas.resize((W, H), Image.Resampling.LANCZOS).convert("RGB")


# ---------------------------------------------------------------------------
# QA sheets


def safe_area_overlay(image: Image.Image) -> Image.Image:
    """Show the GitHub 40pt safe-area border from the repo card template."""
    check = image.convert("RGBA")
    draw = ImageDraw.Draw(check, "RGBA")
    draw.rectangle((SAFE, SAFE, W - SAFE - 1, H - SAFE - 1), outline=(190, 30, 45, 255), width=2)
    for x in range(0, W, 40):
        draw.line((x, 0, x, 10), fill=(190, 30, 45, 255))
        draw.line((x, H - 10, x, H), fill=(190, 30, 45, 255))
    return check.convert("RGB")


def center_crop(image: Image.Image, ratio: float) -> Image.Image:
    """Crop around the centre to the aspect ratio platforms use (~1.91:1)."""
    if W / H > ratio:
        new_w = round(H * ratio)
        left = (W - new_w) // 2
        return image.crop((left, 0, left + new_w, H))
    new_h = round(W / ratio)
    top = (H - new_h) // 2
    return image.crop((0, top, W, top + new_h))


def write_qa(preview: Path, poster: Image.Image) -> None:
    preview.mkdir(parents=True, exist_ok=True)
    poster.save(preview / "preview.png", optimize=True)
    poster.resize((400, 200), Image.Resampling.LANCZOS).save(preview / "thumbnail-400.png")
    center_crop(poster, 1.91).save(preview / "crop-1.91.png")
    safe_area_overlay(poster).save(preview / "template-check.png")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT, help="output PNG path")
    parser.add_argument("--preview", type=Path, default=DEFAULT_PREVIEW, help="QA output folder")
    parser.add_argument("--no-qa", action="store_true", help="skip QA previews")
    args = parser.parse_args()

    poster = render_poster()
    args.out.parent.mkdir(parents=True, exist_ok=True)
    poster.save(args.out, optimize=True)
    if not args.no_qa:
        write_qa(args.preview, poster)
    print(f"wrote {args.out} ({W} × {H})")


if __name__ == "__main__":
    main()
