#!/usr/bin/env python3
"""Map the Enterprise's extended keys to names, prompting on the device's own LCD.

Protocol section 2.5 leaves this open: the keys beyond the 31-bit map of report
0x03 arrive only as scalar codes in report 0x1C (36, 37, 77, 78, 103, 104, 175,
176 observed), and no constant offset relates them to the V3DK indices. Settling
it needs one key pressed at a time in a known order — which is exactly what this
does, using the panel to name the key so there is no ambiguity about which one
was meant.

    ./sme-keymap.py                       # walk the default key list
    ./sme-keymap.py Tab Space Enter       # only these
    ./sme-keymap.py --all                 # every key, in-map ones included

Writes the result as a table and as JSON.
"""

import argparse
import glob
import json
import os
import select
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
W, H = 640, 150

# The keys section 2.5 lists as living outside the 31-bit map.
DEFAULT_KEYS = ["Tab", "Space", "Enter", "Delete", "Key 11", "Key 12",
                "View 1", "View 2", "View 3"]

# Buttons that already have confirmed names, useful as a control group.
IN_MAP_KEYS = ["Menu", "Fit", "Esc", "Alt", "Shift", "Ctrl", "Key 1", "Key 2"]

V3DK = {1: "MENU", 2: "FIT", 3: "TOP", 4: "LEFT", 5: "RIGHT", 6: "FRONT", 7: "BOTTOM",
        8: "BACK", 9: "ROLL_CW", 10: "ROLL_CCW", 11: "ISO1", 12: "ISO2", 13: "1", 14: "2",
        15: "3", 16: "4", 17: "5", 18: "6", 19: "7", 20: "8", 21: "9", 22: "10", 23: "ESC",
        24: "ALT", 25: "SHIFT", 26: "CTRL", 27: "ROTATE", 28: "PAN/ZOOM", 29: "DOM_AXIS",
        30: "PLUS", 31: "MINUS"}


def find_hidraw():
    for node in sorted(glob.glob("/sys/class/hidraw/hidraw*")):
        try:
            with open(os.path.join(node, "device/uevent")) as f:
                if "HID_ID=0003:0000256F:0000C633" in f.read():
                    return "/dev/" + os.path.basename(node)
        except OSError:
            continue
    return None


class Panel:
    """Prompts on the LCD via a persistent `sme-panel --stream` child."""

    def __init__(self):
        self.proc = None
        self.font = None
        try:
            from PIL import ImageFont  # noqa: F401
            self.proc = subprocess.Popen(
                [os.path.join(HERE, "sme-panel"), "--stream", "--kbps", "40"],
                stdin=subprocess.PIPE, stderr=subprocess.DEVNULL)
        except Exception as e:
            print(f"(no panel: {e} — prompting on the terminal only)", file=sys.stderr)

    def show(self, title, subtitle="", accent=(0, 200, 255)):
        if not self.proc or self.proc.poll() is not None:
            return
        from PIL import Image, ImageDraw, ImageFont
        if self.font is None:
            import subprocess as sp
            path = sp.run(["fc-match", "-f", "%{file}", "sans:bold"],
                          capture_output=True, text=True).stdout.strip()
            self.font = (ImageFont.truetype(path, 66), ImageFont.truetype(path, 28))
        big, small = self.font
        img = Image.new("RGB", (W, H), (0, 0, 0))
        d = ImageDraw.Draw(img)
        box = d.textbbox((0, 0), title, font=big)
        d.text(((W - (box[2] - box[0])) // 2 - box[0], 14), title, font=big, fill=accent)
        if subtitle:
            box = d.textbbox((0, 0), subtitle, font=small)
            d.text(((W - (box[2] - box[0])) // 2 - box[0], 104), subtitle, font=small,
                   fill=(200, 200, 200))
        try:
            self.proc.stdin.write(img.tobytes())
            self.proc.stdin.flush()
        except (BrokenPipeError, ValueError):
            self.proc = None

    def close(self):
        if self.proc and self.proc.poll() is None:
            try:
                self.proc.stdin.close()      # EOF: sme-panel finishes its frame and exits
                self.proc.wait(timeout=5)
            except Exception:
                self.proc.terminate()


def drain(fd):
    """Discard anything already queued so a previous press can't answer for the next key."""
    while select.select([fd], [], [], 0)[0]:
        try:
            os.read(fd, 64)
        except OSError:
            return


def capture_key(fd, panel, name, timeout):
    """Prompt for one key and return (code, in_map, buttons_mask) or None if skipped."""
    deadline = time.time() + timeout
    drain(fd)
    last_shown = None
    last_03 = 0

    while True:
        remain = deadline - time.time()
        if remain <= 0:
            return None
        sec = int(remain) + 1
        if sec != last_shown:
            panel.show(name, f"press it   ·   skipping in {sec}s")
            last_shown = sec

        if not select.select([fd], [], [], 0.2)[0]:
            continue
        try:
            buf = os.read(fd, 64)
        except OSError:
            return None
        if len(buf) < 2:
            continue

        if buf[0] == 0x03:
            last_03 = int.from_bytes(buf[1:5], "little")
        elif buf[0] == 0x1C and buf[1] != 0:
            code = buf[1]
            # Wait for release so the next prompt starts clean.
            end = time.time() + 3
            while time.time() < end:
                if select.select([fd], [], [], 0.1)[0]:
                    b = os.read(fd, 64)
                    if len(b) >= 2 and b[0] == 0x1C and b[1] == 0:
                        break
            return code, last_03 != 0, last_03


def main():
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("keys", nargs="*", help="key names to prompt for")
    ap.add_argument("--all", action="store_true", help="include the already-named in-map keys")
    ap.add_argument("--timeout", type=float, default=15.0, help="seconds before skipping a key")
    ap.add_argument("--json", default="extended-keys.json", help="where to write the result")
    args = ap.parse_args()

    keys = args.keys or (DEFAULT_KEYS + IN_MAP_KEYS if args.all else DEFAULT_KEYS)

    path = find_hidraw()
    if not path:
        sys.exit("SpaceMouse Enterprise HID node not found")
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NONBLOCK)
    except OSError as e:
        sys.exit(f"open {path}: {e}")

    panel = Panel()
    results = {}
    print(f"reading {path} — the key to press is shown on the LCD\n")
    try:
        panel.show("KEY MAP", "one key at a time, watch this panel")
        time.sleep(1.5)
        for name in keys:
            got = capture_key(fd, panel, name, args.timeout)
            if got is None:
                print(f"  {name:<10} skipped")
                results[name] = None
                continue
            code, in_map, mask = got
            kind = f"in-map (0x03 = 0x{mask:08x}, V3DK {V3DK.get(code, '?')})" if in_map \
                else "EXTENDED — 0x1C only"
            print(f"  {name:<10} code {code:<4} {kind}")
            results[name] = {"code": code, "extended": not in_map, "buttons_mask": mask}
            panel.show(name, f"= {code}", accent=(0, 230, 120))
            time.sleep(0.6)
        panel.show("DONE", "mapping written")
        time.sleep(1.0)
    except KeyboardInterrupt:
        print("\ninterrupted")
    finally:
        panel.close()
        os.close(fd)

    with open(args.json, "w") as f:
        json.dump(results, f, indent=2)
    print(f"\nwrote {args.json}")

    found = {n: r for n, r in results.items() if r and r["extended"]}
    if found:
        print("\nextended keys (report 0x1C only):")
        for n, r in sorted(found.items(), key=lambda kv: kv[1]["code"]):
            print(f"  {r['code']:>4}  {n}")


if __name__ == "__main__":
    main()
