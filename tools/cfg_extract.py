#!/usr/bin/env python3
"""
Extract the 3DxWare button model from the driver's own XML configuration.

Three things come out of this, written to harvest/:

  keymap-<device>.md      every physical key a device can report, including the
                          ones the properties panel never shows
  bindings-<app>.tsv      what each key does in one application
  bindings-all.tsv        the same for every application at once
  actions.tsv             the master action list actions can be bound to

Run it against a copy of the config tree (harvest/3dxware-config) so the results
do not move when the driver is updated:

    python3 tools/cfg_extract.py harvest/3dxware-config/program-files/Cfg

3DxWare resolves a label through several layers; see resolve() for the order.
"""

import csv
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

# The properties panel groups the Enterprise's keys like this. The driver does
# not record the grouping anywhere, so it is written out by hand -- it is the
# only part of this script that is not read from the config tree.
ENTERPRISE_GROUPS = [
    ("Function keys", [f"V3DK_{n}" for n in range(1, 13)]),
    ("Views", ["V3DK_FIT", "V3DK_TOP", "V3DK_BOTTOM", "V3DK_LEFT", "V3DK_RIGHT",
               "V3DK_FRONT", "V3DK_BACK", "V3DK_ISO1", "V3DK_ISO2",
               "V3DK_ROLL_CW", "V3DK_ROLL_CCW", "V3DK_ROTATE"]),
    ("Saved views", ["V3DK_VIEWS", "V3DK_VIEW_1", "V3DK_VIEW_2", "V3DK_VIEW_3",
                     "V3DK_SAVE_VIEWS", "V3DK_SAVE_VIEW_1", "V3DK_SAVE_VIEW_2",
                     "V3DK_SAVE_VIEW_3"]),
    ("Keyboard modifiers", ["V3DK_ESC", "V3DK_ENTER", "V3DK_DELETE", "V3DK_TAB",
                            "V3DK_SPACE", "V3DK_SHIFT", "V3DK_CTRL", "V3DK_ALT"]),
    ("Motion filters", ["V3DK_PANZOOM", "V3DK_DOMINANT", "V3DK_PLUS", "V3DK_MINUS"]),
    ("Menus", ["V3DK_MENU"] + [f"V3DK_MENU_{n}" for n in range(1, 9)]),
    ("Display", ["V3DK_LCDBUTTONMAP", "V3DK_VIRTUALLCD"]),
]


def text(node, tag, default=""):
    child = node.find(tag)
    return child.text.strip() if child is not None and child.text else default


def load_strings(cfg_dir, locale="en-US"):
    """STR_* -> human text, from the localisation table."""
    path = cfg_dir / f"{locale}.xml"
    if not path.exists():
        return {}
    root = ET.parse(path).getroot()
    out = {}
    for entry in root.iter("StringEntry"):
        key, value = text(entry, "Key"), text(entry, "Value")
        if key:
            out[key] = value
    return out


def load_actions(cfg_dir):
    """Every action a key can be bound to, from Base.xml's master lists."""
    root = ET.parse(cfg_dir / "Base.xml").getroot()
    out = {}
    for kind in ("ButtonAction", "AxisAction"):
        for node in root.iter(kind):
            aid = text(node, "ID")
            if aid:
                out[aid] = {
                    "kind": kind,
                    "type": node.get("Type", ""),
                    "name": text(node, "Name"),
                }
    return out


def load_devices(cfg_dir):
    """
    Physical key tables, one per device.

    A key is identified three ways and it matters which you use:
      ReportID+Number  what the hardware actually sends
      ButtonID         how the driver counts keys internally (HIDButton_N)
      V3DKID           the name a binding refers to
    Long-press keys share a ReportID with their short-press twin and are told
    apart by LongPressMask, which is why V3DK_TOP and V3DK_BOTTOM are one key.
    """
    root = ET.parse(cfg_dir / "Base.xml").getroot()
    devices = {}
    for dev in root.iter("Device"):
        name = text(dev, "Name")
        if not name:
            continue
        keys = []
        for btn in dev.iter("Button"):
            ev = btn.find("Event")
            keys.append({
                "report_id": text(ev, "ReportID") if ev is not None else "",
                "number": text(ev, "Number") if ev is not None else "",
                "mask": text(ev, "Mask") if ev is not None else "",
                "long_press_mask": text(ev, "LongPressMask") if ev is not None else "",
                "button_id": text(btn, "ButtonID"),
                "v3dk": text(btn, "V3DKID"),
                "parent": text(btn, "ParentID"),
                "label": text(btn, "Label"),
                "led": text(btn, "LEDNumber"),
            })
        devices[name] = {
            "id": text(dev, "ID"),
            "vid": text(dev, "VendorID"),
            "pid": text(dev, "ProductID"),
            "cls": text(dev, "Class"),
            "inherits": text(dev, "InheritsFromID"),
            "support": text(dev, "SupportStatus"),
            "keys": keys,
        }
    return devices


def load_bindings(path):
    """
    V3DK -> action, for one application config.

    Banks matter: a config can define several and swap between them with
    App_NextConfig, so a key can mean different things in the same program.
    """
    try:
        root = ET.parse(path).getroot()
    except ET.ParseError as exc:
        return None, f"unparseable: {exc}"

    props = root.find("CfgProperties")
    info = {
        "file": path.name,
        "id": text(props, "ID") if props is not None else "",
        "name": text(props, "Name") if props is not None else "",
        "inherits": text(props, "InheritsFromID") if props is not None else "",
        "exe": "",
        "banks": [],
    }
    sig = root.find(".//AppInfo/Signature")
    if sig is not None:
        info["exe"] = text(sig, "ExecutableName")

    for dev in root.iter("Device"):
        dev_name = text(dev, "Name") or text(dev, "ID")
        for bank in dev.iter("ButtonBank"):
            rows = []
            for btn in bank.findall("Button"):
                inp, outp = btn.find("Input"), btn.find("Output")
                if inp is None:
                    continue
                rows.append({
                    "v3dk": text(inp, "ActionID"),
                    "action": text(outp, "ActionID") if outp is not None else "",
                    "label": text(btn, "Label") or (text(outp, "Name") if outp is not None else ""),
                })
            if rows:
                info["banks"].append({
                    "device": dev_name,
                    "bank": text(bank, "ID"),
                    "bank_name": text(bank, "Name"),
                    "default": bank.get("Default") == "true",
                    "rows": rows,
                })
    return info, None


def resolve(token, strings, actions):
    """
    Turn a config token into the text a person would read.

    The driver tries, in order: the localisation table, the action's own Name
    (which is itself usually a STR_ key), then gives up and shows the token.
    An unresolved STR_ key here means the string table is older than the
    action list -- it is not a bug in this script.
    """
    if not token:
        return ""
    if token in strings:
        return strings[token]
    if token in actions:
        name = actions[token]["name"]
        if name in strings:
            return strings[name]
        if name:
            return name
    return token


def write_keymap(out_dir, dev_name, dev, strings, groups=None):
    slug = re.sub(r"[^a-z0-9]+", "-", dev_name.lower()).strip("-")
    path = out_dir / f"keymap-{slug}.md"

    by_v3dk = {}
    for k in dev["keys"]:
        by_v3dk.setdefault(k["v3dk"], []).append(k)

    lines = [
        f"# {dev_name} — complete key map",
        "",
        f"`{dev['vid']}:{dev['pid']}` · {dev['cls']} · {dev['support']}",
        f"Inherits `{dev['inherits']}`" if dev["inherits"] else "",
        "",
        f"{len(dev['keys'])} key entries covering {len(by_v3dk)} distinct keys, read from",
        "`Base.xml`. This is every key the device can report, not just the twelve the",
        "properties panel lets you rebind.",
        "",
        "`Report`/`Bit` is what the hardware sends. `Long` marks a key that exists only",
        "as a long press of the key above it and shares its bit.",
        "",
        "| Report | Bit | Long | ButtonID | V3DK | Label | LED |",
        "|---|---|---|---|---|---|---|",
    ]
    for k in dev["keys"]:
        lines.append("| {} | {} | {} | `{}` | `{}` | {} | {} |".format(
            k["report_id"] or "—", k["number"] or k["mask"] or "—",
            "yes" if k["long_press_mask"] else "",
            k["button_id"], k["v3dk"],
            resolve(k["label"], strings, {}) or "—",
            k["led"] or ""))

    if groups:
        lines += ["", "## By function", ""]
        seen = set()
        for title, members in groups:
            present = [v for v in members if v in by_v3dk]
            if not present:
                continue
            seen.update(present)
            lines += [f"**{title}** — " + ", ".join(f"`{v}`" for v in present), ""]
        rest = sorted(set(by_v3dk) - seen)
        if rest:
            lines += ["**Ungrouped** — " + ", ".join(f"`{v}`" for v in rest), ""]

    path.write_text("\n".join(x for x in lines if x is not None) + "\n", encoding="utf-8")
    return path


def main():
    cfg_dir = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    out_dir = Path(sys.argv[2]) if len(sys.argv) > 2 else cfg_dir.parents[2]
    out_dir.mkdir(parents=True, exist_ok=True)

    strings = load_strings(cfg_dir)
    actions = load_actions(cfg_dir)
    devices = load_devices(cfg_dir)
    print(f"strings {len(strings)}  actions {len(actions)}  devices {len(devices)}")

    with (out_dir / "actions.tsv").open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh, delimiter="\t")
        w.writerow(["action_id", "kind", "type", "name_key", "english"])
        for aid, a in sorted(actions.items()):
            w.writerow([aid, a["kind"], a["type"], a["name"],
                        strings.get(a["name"], "")])

    # Key maps for anything with real keys on it.
    for name, dev in sorted(devices.items()):
        if not dev["keys"]:
            continue
        groups = ENTERPRISE_GROUPS if "Enterprise" in name else None
        p = write_keymap(out_dir, name, dev, strings, groups)
        print(f"  {p.name}  ({len(dev['keys'])} keys)")

    # Every application binding table, one row per key per bank.
    skip = {"Base.xml", "Global.xml", "en-US.xml", "de-DE.xml", "fr-FR.xml",
            "ja-JP.xml", "zh-CN.xml", "DefNews.xml", "IgnoredApps.xml"}
    rows, bad = [], []
    files = sorted(p for p in cfg_dir.iterdir()
                   if p.suffix.lower() == ".xml" and p.name not in skip)
    for path in files:
        info, err = load_bindings(path)
        if err:
            bad.append((path.name, err))
            continue
        for bank in info["banks"]:
            for r in bank["rows"]:
                rows.append([
                    path.stem, info["name"], info["exe"], info["inherits"],
                    bank["device"], bank["bank"], "default" if bank["default"] else "",
                    r["v3dk"], r["action"],
                    resolve(r["action"], strings, actions),
                ])

    with (out_dir / "bindings-all.tsv").open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh, delimiter="\t")
        w.writerow(["config", "name", "exe", "inherits", "device", "bank",
                    "is_default", "v3dk", "action_id", "english"])
        w.writerows(rows)

    print(f"bindings-all.tsv  {len(rows)} rows from {len(files)} configs")
    for name, err in bad:
        print(f"  skipped {name}: {err}", file=sys.stderr)


if __name__ == "__main__":
    main()
