#!/usr/bin/env python3
"""Doge Client's interface pack, drawn here from scratch: Minecraft's menus as night-blue plates
with gold for what is lit, our own wordmark and doge for the title screen. The game carries it as
the built-in resource pack "Doge UI" (crates/sunrise-client-render/src/packs/doge_ui.rs), so the
player's own packs lie over it and it can be turned off like any other.

    python3 packaging/doge-ui/make.py      # writes crates/sunrise-client-render/assets/doge-ui
                                           # (needs Pillow)
"""
import json
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "crates/sunrise-client-render/assets/doge-ui"
GUI = OUT / "assets/minecraft/textures/gui"
SPRITES = GUI / "sprites"
# Texture pixels to a GUI unit, and how much finer the shapes are drawn before they are shrunk.
K = 4
FINE = 4

NIGHT = (16, 17, 26)
PLATE = (30, 32, 46)
PLATE_LOW = (22, 23, 34)
EDGE = (70, 73, 98)
GOLD = (242, 182, 58)
GOLD_LOW = (201, 137, 28)
WARM = (74, 54, 22)
WARM_LOW = (52, 38, 18)
CREAM = (255, 241, 214)


def plate(w, h, top, low, edge, radius=3, line=1.0, corners=(True,) * 4):
    """A rounded plate shaded from `top` to `low` with an edge, `w` by `h` GUI units."""
    s = K * FINE
    size = (int(w * s), int(h * s))
    shape = Image.new("L", size, 0)
    ImageDraw.Draw(shape).rounded_rectangle(
        (0, 0, size[0] - 1, size[1] - 1), radius * s, fill=255, corners=corners)
    inner = Image.new("L", size, 0)
    b = int(line * s)
    if b:
        bottom = size[1] - 1 - (b if corners[2] else 0)
        ImageDraw.Draw(inner).rounded_rectangle(
            (b, b, size[0] - 1 - b, bottom), max(radius * s - b, 0), fill=255, corners=corners)
    else:
        inner = shape
    shade = Image.new("RGBA", (1, size[1]))
    for y in range(size[1]):
        t = y / max(size[1] - 1, 1)
        shade.putpixel((0, y), tuple(round(a + (c - a) * t) for a, c in zip(top, low)))
    out = Image.new("RGBA", size, edge[:3] + (0,))
    out.paste(Image.new("RGBA", size, edge), (0, 0), shape)
    out.paste(shade.resize(size), (0, 0), inner)
    return out.resize((int(w * K), int(h * K)), Image.LANCZOS)


def save(image, path, scaling=None):
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path, optimize=True)
    if scaling:
        meta = {"gui": {"scaling": scaling}}
        Path(f"{path}.mcmeta").write_text(json.dumps(meta) + "\n")


def nine(w, h, border):
    return {"type": "nine_slice", "width": w, "height": h, "border": border,
            "stretch_inner": True}


def widget(name, image, w, h, border):
    save(image, SPRITES / f"widget/{name}.png", nine(w, h, border))


def alpha(colour, a):
    return (*colour, a)


LOOKS = {
    "": (alpha(PLATE, 236), alpha(PLATE_LOW, 236), alpha(EDGE, 255)),
    "_highlighted": (alpha(WARM, 245), alpha(WARM_LOW, 245), alpha(GOLD, 255)),
    "_disabled": (alpha(NIGHT, 170), alpha(NIGHT, 170), alpha((46, 48, 64), 220)),
}


# A scroll bar is as wide as its two round ends: a pixel stays between them, or the game refuses
# the sprite.
SIDES = {"left": 2, "top": 3, "right": 2, "bottom": 3}


def widgets():
    for state, look in LOOKS.items():
        for kind in ("button", "realms_button"):
            widget(f"{kind}{state}", plate(200, 20, *look), 200, 20, 4)
    track = (alpha(NIGHT, 225), alpha(NIGHT, 225))
    widget("slider", plate(200, 20, *track, alpha(EDGE, 255)), 200, 20, 4)
    widget("slider_highlighted", plate(200, 20, *track, alpha(GOLD, 255)), 200, 20, 4)
    handle = plate(8, 20, alpha(GOLD, 255), alpha(GOLD_LOW, 255), alpha((120, 78, 14), 255), 2.5)
    lit = plate(8, 20, alpha(CREAM, 255), alpha(GOLD, 255), alpha((120, 78, 14), 255), 2.5)
    widget("slider_handle", handle, 8, 20, 3)
    widget("slider_handle_highlighted", lit, 8, 20, 3)
    fill = plate(200, 20, alpha(GOLD, 92), alpha(GOLD_LOW, 92), alpha(GOLD, 0), 3, 0)
    save(fill, SPRITES / "doge/slider_fill.png", nine(200, 20, 4))
    field = (alpha((8, 8, 14), 235), alpha((8, 8, 14), 235))
    widget("text_field", plate(200, 20, *field, alpha(EDGE, 255)), 200, 20, 4)
    widget("text_field_highlighted", plate(200, 20, *field, alpha(GOLD, 255)), 200, 20, 4)
    widget("scroller", plate(6, 32, alpha(GOLD, 255), alpha(GOLD_LOW, 255), alpha(GOLD, 255), 3, 0),
           6, 32, SIDES)
    ground = alpha(NIGHT, 200)
    widget("scroller_background", plate(6, 32, ground, ground, ground, 3, 0), 6, 32, SIDES)
    # A tab stands on the line under it: open at its foot.
    top = (True, True, False, False)
    border = {"left": 4, "top": 4, "right": 4, "bottom": 0}
    tabs = {
        "tab": (alpha(NIGHT, 215), alpha(NIGHT, 215), alpha(EDGE, 150)),
        "tab_highlighted": (alpha(WARM_LOW, 235), alpha(WARM_LOW, 235), alpha(GOLD, 200)),
        "tab_selected": (alpha(WARM, 245), alpha(PLATE_LOW, 245), alpha(GOLD, 255)),
        "tab_selected_highlighted": (alpha(WARM, 255), alpha(WARM_LOW, 255), alpha(CREAM, 255)),
    }
    for name, look in tabs.items():
        widget(name, plate(130, 24, *look, corners=top), 130, 24, border)
    for ticked in (False, True):
        for lit in (False, True):
            edge = GOLD if lit or ticked else EDGE
            box = plate(20, 20, alpha(PLATE, 240), alpha(PLATE_LOW, 240), alpha(edge, 255))
            if ticked:
                big = box.resize((80 * FINE, 80 * FINE))
                at = [(x * K * FINE, y * K * FINE) for x, y in ((5, 10.4), (8.6, 14), (15, 6.4))]
                ImageDraw.Draw(big).line(at, fill=alpha(GOLD, 255), width=int(2.4 * K * FINE),
                                         joint="curve")
                box = big.resize((80, 80), Image.LANCZOS)
            name = "checkbox" + "_selected" * ticked + "_highlighted" * lit
            save(box, SPRITES / f"widget/{name}.png")
    save(plate(100, 100, alpha(NIGHT, 244), alpha(NIGHT, 244), alpha(NIGHT, 0), 4, 0),
         SPRITES / "tooltip/background.png", nine(100, 100, 9))
    frame = plate(100, 100, alpha(NIGHT, 0), alpha(NIGHT, 0), alpha(GOLD, 210), 4)
    save(frame, SPRITES / "tooltip/frame.png", nine(100, 100, 10))


def backgrounds():
    flat = {
        "menu_background": (12, 13, 21, 176),
        "menu_list_background": (6, 7, 13, 120),
        "inworld_menu_background": (12, 13, 21, 190),
        "inworld_menu_list_background": (6, 7, 13, 120),
        "tab_header_background": (8, 9, 15, 200),
    }
    for name, colour in flat.items():
        save(Image.new("RGBA", (16, 16), colour), GUI / f"{name}.png")
    for where in ("", "inworld_"):
        for side in ("header", "footer"):
            line = Image.new("RGBA", (32 * K, 2 * K), (0, 0, 0, 0))
            y = K if side == "header" else 0
            ImageDraw.Draw(line).rectangle((0, y, 32 * K, y + K - 1), fill=alpha(GOLD, 150))
            save(line, GUI / f"{where}{side}_separator.png")


# Our own doge: the icon's, sitting (crates/sunrise-client-gameplay/src/game/starling/setup/fetch.rs).
SITTING = """
..oo........oo..
.oDDo......oDDo.
.oDPDo....oDPDo.
.oDDDDooooDDDDo.
.oDDDDDDDDDDDDo.
oDDLLDDDDDDLLDDo
oDDWKLDDDDLWKDDo
oDDKKLLLLLLKKDDo
oDLLLLKKKKLLLLDo
oLLLLLLKKLLLLLLo
.oLLLKLKKLKLLLo.
.oLLLLKLLKLLLLo.
..oCCCCCCCCCCo..
..oDDLLGGLLDDo..
.oDDLLLGGLLLDDo.
.oDDLLLLLLLLDDo.
.oDLLoLLLLoLLDo.
.oooooooooooooo.
""".split()
INKS = {"o": 0x3A2410, "D": 0xE0933C, "L": 0xFFF1D6, "P": 0xB9652B, "K": 0x1B1208,
        "W": 0xFFFFFF, "C": 0xC8342C, "G": 0xF2B63A}
# Block letters of our own, five by seven.
LETTERS = {
    "D": ("1111.", "1...1", "1...1", "1...1", "1...1", "1...1", "1111."),
    "O": (".111.", "1...1", "1...1", "1...1", "1...1", "1...1", ".111."),
    "G": (".1111", "1....", "1....", "1.111", "1...1", "1...1", ".1111"),
    "E": ("11111", "1....", "1....", "1111.", "1....", "1....", "11111"),
    "C": (".1111", "1....", "1....", "1....", "1....", "1....", ".1111"),
    "L": ("1....", "1....", "1....", "1....", "1....", "1....", "11111"),
    "I": ("111", ".1.", ".1.", ".1.", ".1.", ".1.", "111"),
    "N": ("1...1", "11..1", "1.1.1", "1.1.1", "1..11", "1...1", "1...1"),
    "T": ("11111", "..1..", "..1..", "..1..", "..1..", "..1..", "..1.."),
}

# What the options' categories are told apart by, eleven by eleven.
ICONS = {
    "skin": (
        "...#####...",
        "...#.#.#...",
        "...#####...",
        "....###....",
        "..#######..",
        ".#.#####.#.",
        ".#.#####.#.",
        "...##.##...",
        "...##.##...",
        "...##.##...",
        "..###.###..",
    ),
    "sound": (
        ".....#.....",
        "....##...#.",
        "...###.#..#",
        "######..#.#",
        "######..#.#",
        "######..#.#",
        "######..#.#",
        "...###.#..#",
        "....##...#.",
        ".....#.....",
        "...........",
    ),
    "video": (
        "###########",
        "#.........#",
        "#..#......#",
        "#..##.....#",
        "#..###....#",
        "#..##.....#",
        "#..#......#",
        "#.........#",
        "###########",
        "....###....",
        "..#######..",
    ),
    "controls": (
        "...........",
        "..##...##..",
        ".#########.",
        "###.###.###",
        "##...######",
        "###.####.##",
        "###########",
        "###.....###",
        "##.......##",
        "...........",
        "...........",
    ),
    "language": (
        "...#####...",
        "..#..#..#..",
        ".#..#.#..#.",
        "#...#.#...#",
        "###########",
        "#...#.#...#",
        "###########",
        "#...#.#...#",
        ".#..#.#..#.",
        "..#..#..#..",
        "...#####...",
    ),
    "chat": (
        ".#########.",
        "#.........#",
        "#.#######.#",
        "#.........#",
        "#.#####...#",
        "#.........#",
        ".#########.",
        "..###......",
        "..##.......",
        "..#........",
        "...........",
    ),
    "packs": (
        "....###....",
        "..##...##..",
        "##.......##",
        "#.##...##.#",
        "#...###...#",
        "#....#....#",
        "#....#....#",
        "##...#...##",
        "..##.#.##..",
        "....###....",
        "...........",
    ),
    "accessibility": (
        "....###....",
        "....###....",
        "...........",
        "###########",
        "...#####...",
        "....###....",
        "....###....",
        "...##.##...",
        "...##.##...",
        "..##...##..",
        "..##...##..",
    ),
    "mods": (
        "....###....",
        "....#.#....",
        ".####.####.",
        ".#.......#.",
        "##.......#.",
        "#........##",
        "##.......#.",
        ".#.......#.",
        ".#########.",
        "...........",
        "...........",
    ),
    "more": (
        "...........",
        ".....#.....",
        "..#..#..#..",
        "...#####...",
        "..##...##..",
        "####...####",
        "..##...##..",
        "...#####...",
        "..#..#..#..",
        ".....#.....",
        "...........",
    ),
    "about": (
        "...#####...",
        "..#.....#..",
        ".#...#...#.",
        "#.........#",
        "#...##....#",
        "#....#....#",
        "#....#....#",
        ".#..###..#.",
        "..#.....#..",
        "...#####...",
        "...........",
    ),
}

# What the touch controls do, eleven by eleven.
TOUCH = {
    "run_man": (
        "......##...",
        "......##...",
        "..####.....",
        ".#..###..#.",
        "...######..",
        "...##......",
        "..####.....",
        "..#..##....",
        "###...##...",
        "#......#...",
        ".......##..",
    ),
    "up": (
        ".....#.....",
        "....###....",
        "...#####...",
        "..#######..",
        ".#########.",
        "....###....",
        "....###....",
        "....###....",
        "...........",
        "....###....",
        "...........",
    ),
    "drop": (
        ".....#.....",
        ".....#.....",
        ".....#.....",
        "..##.#.##..",
        "...#####...",
        "....###....",
        "#....#....#",
        "#.........#",
        "#.........#",
        "###########",
        "...........",
    ),
    "jump": (
        ".....#.....",
        "....###....",
        "...#####...",
        "..###.###..",
        ".###...###.",
        "###..#..###",
        "#...###...#",
        "...#####...",
        "..###.###..",
        ".###...###.",
        ".#.......#.",
    ),
    "sneak": (
        "....###....",
        "....###....",
        "...........",
        "...####....",
        "..######...",
        "..##.####..",
        "......####.",
        "..#######..",
        "..######...",
        "..##..##...",
        ".###..###..",
    ),
    "sprint": (
        "......###..",
        "......###..",
        "..####.....",
        ".#..####...",
        "....###.##.",
        "...###.....",
        "..#####....",
        "###..##....",
        "......##...",
        ".......##..",
        "...........",
    ),
    "attack": (
        ".........##",
        "........###",
        ".......###.",
        "......###..",
        ".....###...",
        "#...###....",
        "##.###.....",
        ".####......",
        "..###......",
        ".##.##.....",
        "##...##....",
    ),
    "use": (
        "....###....",
        "..##...##..",
        "##.......##",
        "#.##...##.#",
        "#...###...#",
        "#....#....#",
        "#....#....#",
        "##...#...##",
        "..##.#.##..",
        "....###....",
        "...........",
    ),
    "shield": (
        "###########",
        "#....#....#",
        "#....#....#",
        "#....#....#",
        "###########",
        "#....#....#",
        ".#...#...#.",
        ".#...#...#.",
        "..#..#..#..",
        "...#.#.#...",
        ".....#.....",
    ),
    "swap": (
        "..#........",
        ".##........",
        "#########..",
        ".##........",
        "..#........",
        "...........",
        "........#..",
        "........##.",
        "..#########",
        "........##.",
        "........#..",
    ),
    "inventory": (
        "...........",
        "....###....",
        "...#...#...",
        ".#########.",
        "##.......##",
        "#..#####..#",
        "#.........#",
        "#..#####..#",
        "#..#...#..#",
        "#..#####..#",
        "###########",
    ),
    "pause": (
        "...........",
        "..###.###..",
        "..###.###..",
        "..###.###..",
        "..###.###..",
        "..###.###..",
        "..###.###..",
        "..###.###..",
        "..###.###..",
        "..###.###..",
        "...........",
    ),
    "debug": (
        "...........",
        "...........",
        "###.###....",
        "#.....#....",
        "##...##....",
        "#.....#....",
        "#...###....",
        "...........",
        "......####.",
        "......####.",
        "...........",
    ),
    "camera": (
        "...........",
        "...###.....",
        ".#########.",
        "##.......##",
        "#...###...#",
        "#..#...#..#",
        "#..#...#..#",
        "#...###...#",
        "##.......##",
        ".#########.",
        "...........",
    ),
    "rise": (
        ".....#.....",
        "....###....",
        "...#####...",
        "..##.#.##..",
        ".....#.....",
        ".....#.....",
        ".....#.....",
        "...........",
        ".#########.",
        ".#########.",
        "...........",
    ),
    "sink": (
        "...........",
        ".#########.",
        ".#########.",
        "...........",
        ".....#.....",
        ".....#.....",
        ".....#.....",
        "..##.#.##..",
        "...#####...",
        "....###....",
        ".....#.....",
    ),
    "leave": (
        "######.....",
        "#....#.....",
        "#....#..#..",
        "#....#..##.",
        "#..######.#",
        "#..#######.",
        "#..######.#",
        "#....#..##.",
        "#....#..#..",
        "#....#.....",
        "######.....",
    ),
    "lock": (
        "...........",
        "....####...",
        "...#....#..",
        "...#.......",
        "...#.......",
        ".#########.",
        ".#########.",
        ".####.####.",
        ".####.####.",
        ".#########.",
        ".#########.",
    ),
    "lock_on": (
        "...........",
        "....###....",
        "...#...#...",
        "...#...#...",
        "...#...#...",
        ".#########.",
        ".#########.",
        ".####.####.",
        ".####.####.",
        ".#########.",
        ".#########.",
    ),
}


def rgb(value):
    return (value >> 16, value >> 8 & 255, value & 255, 255)


def pixels(rows, inks, cell):
    out = Image.new("RGBA", (len(rows[0]) * cell, len(rows) * cell), (0, 0, 0, 0))
    draw = ImageDraw.Draw(out)
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c in inks:
                box = (x * cell, y * cell, (x + 1) * cell - 1, (y + 1) * cell - 1)
                draw.rectangle(box, fill=rgb(inks[c]))
    return out


def word(text, cell, top, low, depth):
    """`text` in block letters shaded from `top` to `low`, standing on a dark side `depth` deep."""
    rows = [".".join(LETTERS[c][y] for c in text) for y in range(7)]
    w, h = len(rows[0]) * cell, 7 * cell
    face = Image.new("L", (w, h), 0)
    draw = ImageDraw.Draw(face)
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c == "1":
                box = (x * cell, y * cell, (x + 1) * cell - 1, (y + 1) * cell - 1)
                draw.rectangle(box, fill=255)
    out = Image.new("RGBA", (w, h + depth), (0, 0, 0, 0))
    for d in range(depth, 0, -1):
        out.paste((58, 36, 16, 255), (0, d), face)
    ink = Image.new("RGBA", (1, h))
    for y in range(h):
        t = int(y / cell) / 6
        ink.putpixel((0, y), tuple(round(a + (b - a) * t) for a, b in zip(top, low)) + (255,))
    out.paste(ink.resize((w, h)), (0, 0), face)
    return out


def title():
    # The doge's face, then the two words one over the other.
    logo = Image.new("RGBA", (156 * K, 44 * K), (0, 0, 0, 0))
    face = pixels(SITTING[:14], INKS, 3 * K)
    logo.alpha_composite(face, (0, K))
    logo.alpha_composite(word("DOGE", 4 * K, CREAM, GOLD, 2 * K), (56 * K, 2 * K))
    logo.alpha_composite(word("CLIENT", 6, GOLD, GOLD, 3), (56 * K, 32 * K + 2))
    save(logo, SPRITES / "doge/logo.png")
    save(pixels(SITTING, INKS, K), SPRITES / "doge/sitting.png")
    # A speech bubble: the splash is what the doge says.
    bubble = plate(40, 20, alpha(CREAM, 255), alpha(CREAM, 255), rgb(INKS["o"]), 3)
    save(bubble, SPRITES / "doge/bubble.png", nine(40, 20, 5))
    tail = pixels(("oLLLo", "oLLo.", "oLo..", "oo..."), INKS, K)
    save(tail, SPRITES / "doge/bubble_tail.png")
    for name, rows in ICONS.items():
        save(pixels(rows, {"#": 0xF2B63A}, K), SPRITES / f"doge/icon/{name}.png")
    shade = Image.new("RGBA", (64, 1))
    for x in range(64):
        t = x / 63
        shade.putpixel((x, 0), alpha(NIGHT, round(232 * (1 - t * t))))
    save(shade, SPRITES / "doge/title_shade.png")


def ring(size, fill, edge, line, glow=None):
    """A disc `size` texture pixels wide with an edge `line` thick and a glow outside it."""
    s = 4
    out = Image.new("RGBA", (size * s, size * s), edge[:3] + (0,))
    draw = ImageDraw.Draw(out)
    pad = int(size * s * 0.06) if glow else s
    if glow:
        for i in range(6):
            o = int(pad * i / 6)
            draw.ellipse((o, o, size * s - 1 - o, size * s - 1 - o),
                         fill=alpha(glow, int(14 + 12 * i)))
    draw.ellipse((pad, pad, size * s - 1 - pad, size * s - 1 - pad), fill=edge)
    pad += int(line * s)
    draw.ellipse((pad, pad, size * s - 1 - pad, size * s - 1 - pad), fill=fill)
    return out


def shrink(image):
    return image.resize((image.width // 4, image.height // 4), Image.LANCZOS)


def touch():
    size = 128
    folder = SPRITES / "doge/touch"
    glass = alpha(NIGHT, 168)
    save(shrink(ring(size, glass, alpha(CREAM, 96), 3)), folder / "plate.png")
    save(shrink(ring(size, alpha(WARM, 205), alpha(GOLD, 255), 5, GOLD)), folder / "plate_on.png")
    save(shrink(ring(size, alpha(GOLD, 245), alpha(CREAM, 255), 4, GOLD)),
         folder / "plate_pressed.png")
    for name, rows in TOUCH.items():
        ink = 0xFFFFFF if name not in ("lock_on", "sprint") else 0xF2B63A
        save(pixels(rows, {"#": ink}, 6), folder / f"{name}.png")
    # The stick's ring, an arrow each way.
    size = 256
    base = ring(size, alpha(NIGHT, 120), alpha(CREAM, 80), 4)
    draw = ImageDraw.Draw(base)
    m = size * 2
    for dx, dy in ((0, -1), (0, 1), (-1, 0), (1, 0)):
        far, near, wide = size * 4 * 0.41, size * 4 * 0.36, size * 4 * 0.055
        tip = (m + dx * far, m + dy * far)
        ends = [(m + dx * near + dy * side * wide, m + dy * near + dx * side * wide)
                for side in (-1, 1)]
        draw.line((ends[0], tip, ends[1]), fill=alpha(CREAM, 170), width=22, joint="curve")
    save(shrink(base), folder / "base.png")
    # The arc over the top that lights once the player runs.
    arc = Image.new("RGBA", (size * 4, size * 4), alpha(GOLD, 0))
    draw = ImageDraw.Draw(arc)
    for i in range(5):
        o = 4 + i * 6
        draw.arc((o, o, size * 4 - o, size * 4 - o), 215, 325,
                 fill=alpha(GOLD, 70 + 45 * i), width=30 - 5 * i)
    save(shrink(arc), folder / "run.png")
    # The thumb's place: a paw on it.
    for name, look in {
        "knob": (alpha(WARM, 225), alpha(GOLD, 235), None, alpha(GOLD, 255)),
        "knob_held": (alpha(GOLD, 250), alpha(CREAM, 255), GOLD, alpha((74, 46, 14), 255)),
    }.items():
        fill, edge, glow, paw = look
        knob = ring(160, fill, edge, 5, glow)
        draw = ImageDraw.Draw(knob)
        u = 160 * 4 / 100
        for x, y, rx, ry in ((50, 62, 15, 12), (31, 46, 6.5, 8.5), (43, 34, 6.5, 9),
                             (57, 34, 6.5, 9), (69, 46, 6.5, 8.5)):
            draw.ellipse(((x - rx) * u, (y - ry) * u, (x + rx) * u, (y + ry) * u), fill=paw)
        save(shrink(knob), folder / f"{name}.png")


def main():
    # All but the title's panorama, which world.py makes.
    for old in OUT.rglob("*"):
        if old.is_file() and not old.name.startswith("panorama_"):
            old.unlink()
    widgets()
    backgrounds()
    title()
    touch()
    save(pixels(SITTING, INKS, 6), OUT / "pack.png")
    pack = {"description": {"translate": "starling.pack.doge_ui.description"},
            "min_format": [97, 0], "max_format": [97, 1]}
    (OUT / "pack.mcmeta").write_text(json.dumps({"pack": pack}, indent=2) + "\n")


main()
