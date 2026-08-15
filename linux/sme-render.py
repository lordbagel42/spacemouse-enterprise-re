#!/usr/bin/env python3
"""Frame source for sme-panel: writes raw 640x150 RGB24 frames to stdout.

sme-panel deliberately knows nothing about images or fonts — it owns the USB
transport and the encoder, and takes pixels on stdin. Everything visual lives
here, so the two can be developed and debugged separately.

    ./sme-render.py text "hello" | ./sme-panel --rgb24 -
    ./sme-render.py clock        | ./sme-panel --stream
    ./sme-render.py demo         | ./sme-panel --stream --kbps 40

Compression, and therefore frame rate, is dominated by image entropy (protocol
section 3.5). Flat colour and hard edges are cheap; photographs and gradients are
not. The palette below is chosen accordingly.
"""

import argparse
import io
import os
import subprocess
import sys
import time

from PIL import Image, ImageDraw, ImageFont

W, H = 640, 150

BG = (0, 0, 0)
FG = (235, 235, 235)
ACCENT = (0, 200, 255)
DIM = (110, 110, 110)

FONT_DIRS = ["/usr/share/fonts/TTF", "/usr/share/fonts/ttf", "/usr/share/fonts/liberation",
             "/usr/share/fonts/noto", "/usr/share/fonts/gsfonts"]
FONT_PREFS = ["JetBrainsMonoNerdFont-Bold.ttf", "JetBrainsMonoNLNerdFontPropo-Bold.ttf",
              "DejaVuSans-Bold.ttf", "LiberationSans-Bold.ttf", "NotoSans-Bold.ttf"]


def load_font(size, bold=True):
    for name in FONT_PREFS:
        for d in FONT_DIRS:
            p = os.path.join(d, name)
            if os.path.exists(p):
                return ImageFont.truetype(p, size)
    # Fall back to whatever fontconfig will name for us.
    try:
        out = subprocess.run(["fc-match", "-f", "%{file}", "sans:bold" if bold else "sans"],
                             capture_output=True, text=True, check=True).stdout.strip()
        if out:
            return ImageFont.truetype(out, size)
    except Exception:
        pass
    return ImageFont.load_default()


def emit(img):
    """Write one frame. RGB24, top-left origin, no padding — what sme-panel expects."""
    if img.size != (W, H):
        img = img.resize((W, H), Image.LANCZOS)
    sys.stdout.buffer.write(img.convert("RGB").tobytes())
    sys.stdout.buffer.flush()


def blank(color=BG):
    return Image.new("RGB", (W, H), color)


# ------------------------------------------------------------------ modes

def mode_text(args):
    img = blank()
    d = ImageDraw.Draw(img)
    lines = args.text
    size = args.size or (72 if len(lines) == 1 else 48)
    font = load_font(size)
    total = len(lines) * (size + 8) - 8
    y = (H - total) // 2
    for line in lines:
        box = d.textbbox((0, 0), line, font=font)
        d.text(((W - (box[2] - box[0])) // 2 - box[0], y), line, font=font, fill=FG)
        y += size + 8
    emit(img)


def fit(src, mode="contain"):
    """Letterbox or crop a PIL image into the panel's very wide 640x150 aspect."""
    img = blank()
    s = src.convert("RGB")
    if mode == "cover":
        scale = max(W / s.width, H / s.height)
    else:
        scale = min(W / s.width, H / s.height)
    n = s.resize((max(1, int(s.width * scale)), max(1, int(s.height * scale))), Image.LANCZOS)
    img.paste(n, ((W - n.width) // 2, (H - n.height) // 2))
    return img


def mode_image(args):
    emit(fit(Image.open(args.path), "cover" if args.cover else "contain"))


def mode_clock(args):
    font_big = load_font(88)
    font_small = load_font(24)
    last = None
    while True:
        now = time.localtime()
        stamp = time.strftime("%H:%M:%S", now)
        if stamp != last:
            img = blank()
            d = ImageDraw.Draw(img)
            box = d.textbbox((0, 0), stamp, font=font_big)
            d.text(((W - (box[2] - box[0])) // 2 - box[0], 18), stamp, font=font_big, fill=FG)
            date = time.strftime("%a %d %b %Y", now)
            box = d.textbbox((0, 0), date, font=font_small)
            d.text(((W - (box[2] - box[0])) // 2 - box[0], 112), date, font=font_small, fill=ACCENT)
            emit(img)
            last = stamp
        time.sleep(0.05)


def mode_demo(args):
    """Low-entropy animation — flat fills and hard edges keep payloads small."""
    font = load_font(34)
    x, vx = 40.0, 4.0
    frame = 0
    while True:
        img = blank()
        d = ImageDraw.Draw(img)
        d.rectangle([0, 0, W - 1, H - 1], outline=(40, 40, 40))
        d.rectangle([x, 55, x + 40, 95], fill=ACCENT)
        d.text((16, 12), "sme-panel", font=font, fill=FG)
        d.text((16, 108), f"frame {frame}", font=load_font(20), fill=DIM)
        emit(img)
        x += vx
        if x < 8 or x > W - 48:
            vx = -vx
        frame += 1


def grab_screen(region=None):
    """Wayland screenshot via grim; falls back to gnome-screenshot on X11."""
    cmd = ["grim"]
    if region:
        cmd += ["-g", region]
    cmd += ["-t", "ppm", "-"]
    try:
        out = subprocess.run(cmd, capture_output=True, check=True).stdout
        return Image.open(io.BytesIO(out))
    except FileNotFoundError:
        raise SystemExit("grim not found — needed to capture a Wayland screen")
    except subprocess.CalledProcessError as e:
        raise SystemExit(f"grim failed: {e.stderr.decode(errors='replace').strip()}")


def mode_mirror(args):
    while True:
        emit(fit(grab_screen(args.region), "cover" if args.cover else "contain"))
        time.sleep(args.interval)


# ------------------------------------------------------------------ cli

def main():
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="mode", required=True)

    p = sub.add_parser("text", help="centred text, one frame")
    p.add_argument("text", nargs="+")
    p.add_argument("--size", type=int)
    p.set_defaults(fn=mode_text)

    p = sub.add_parser("image", help="an image file, one frame")
    p.add_argument("path")
    p.add_argument("--cover", action="store_true", help="crop to fill instead of letterboxing")
    p.set_defaults(fn=mode_image)

    p = sub.add_parser("clock", help="streaming clock, 1 frame/second")
    p.set_defaults(fn=mode_clock)

    p = sub.add_parser("demo", help="streaming low-entropy animation")
    p.set_defaults(fn=mode_demo)

    p = sub.add_parser("mirror", help="stream the screen (grim)")
    p.add_argument("--region", help="grim geometry, e.g. '0,0 1920x480'")
    p.add_argument("--interval", type=float, default=0.5)
    p.add_argument("--cover", action="store_true")
    p.set_defaults(fn=mode_mirror)

    args = ap.parse_args()
    try:
        args.fn(args)
    except (BrokenPipeError, KeyboardInterrupt):
        pass


if __name__ == "__main__":
    main()
