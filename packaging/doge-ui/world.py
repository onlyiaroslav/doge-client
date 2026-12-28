#!/usr/bin/env python3
"""The doge's world behind the menus: world.cpp's six faces, toned and saved as the title's panorama
of the pack "Doge UI". Needs a C++ compiler, NumPy, Pillow and imagequant; about 15 minutes.

    python3 packaging/doge-ui/world.py
"""
import subprocess
import tempfile
from pathlib import Path

import imagequant
import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
OUT = (HERE.parents[1] / "crates/sunrise-client-render/assets/doge-ui"
       / "assets/minecraft/textures/gui/title/background")
SIZE = 1536  # `WORLD` in crates/sunrise-client-render/src/packs/doge_ui.rs
SAMPLES = 36
# The panorama's number of each face, in the order of a GPU's cube (`FACE_ORDER`, gfx/panorama.rs).
FACES = [1, 3, 5, 4, 0, 2]


def tone(light):
    """Light to sRGB, bright parts rolled off (Narkowicz's fit of the ACES curve)."""
    x = light * 0.92 * 0.62
    mapped = np.clip(x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14), 0, 1)
    srgb = np.where(mapped < 0.0031308, mapped * 12.92, 1.055 * mapped ** (1 / 2.4) - 0.055)
    grey = srgb.mean(-1, keepdims=True)
    return np.clip(grey + (srgb - grey) * 1.12, 0, 1)


def main():
    with tempfile.TemporaryDirectory() as folder:
        tracer, light = Path(folder, "world"), Path(folder, "cube.bin")
        subprocess.run(["g++", "-O3", "-march=native", "-ffast-math", "-o", tracer,
                        HERE / "world.cpp", "-lpthread"], check=True)
        subprocess.run([tracer, str(SIZE), str(SAMPLES), light], check=True)
        cube = np.fromfile(light, dtype=np.float32).reshape(6, SIZE, SIZE, 3)
    OUT.mkdir(parents=True, exist_ok=True)
    for face, number in zip(cube, FACES):
        # The game turns each image over as it loads it.
        image = Image.fromarray((tone(face)[::-1] * 255 + 0.5).astype(np.uint8))
        small = imagequant.quantize_pil_image(image.convert("RGBA"), dithering_level=1.0)
        small.save(OUT / f"panorama_{number}.png", optimize=True)


if __name__ == "__main__":
    main()
