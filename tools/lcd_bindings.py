#!/usr/bin/env python3
"""
Work out what the SpaceMouse Enterprise LCD shows, for every application
3DxWare ships a profile for.

This reimplements the driver's own lookup rather than reading the rendered
result, so it can answer the question offline and on Linux. The rules it
follows are the ones that are easy to get wrong:

  * Configs are searched user-first (%APPDATA%), then ISV (%PROGRAMDATA%),
    then the shipped defaults. A user file and a shipped file commonly share
    an ID and form an overlay pair, with the user file declaring
    InheritsFromID equal to its own ID. That self-reference means "stop", not
    "recurse" -- so every file with the same ID is merged before the chain is
    followed any further.

  * A bank is a mode, not a fallback. Only a bank literally named `Default`
    may be merged underneath another one; falling back to whichever bank
    happens to be listed first leaks a mode's bindings everywhere.

  * The LCD labels a key with the *bound action's* name, not the key's own
    label. That is why keys whose Label token is missing from the string
    table still show sensible text on the panel.

Usage:
    python3 tools/lcd_bindings.py harvest/3dxware-config harvest/derived
"""

import csv
import json
import sys
import xml.etree.ElementTree as ET
from collections import OrderedDict
from pathlib import Path

DEVICE_NAME = "SpaceMouse Enterprise"

# Layers in the order 3DxWare searches them, matching Global.xml's CfgChain.
LAYERS = [
    ("user", "roaming/Cfg"),
    ("isv", "programdata/Cfg"),
    ("default", "program-files/Cfg"),
]


def text(node, tag, default=""):
    if node is None:
        return default
    child = node.find(tag)
    return child.text.strip() if child is not None and child.text else default


def load_strings(cfg_dir, locale="en-US"):
    path = cfg_dir / f"{locale}.xml"
    if not path.exists():
        return {}
    root = ET.parse(path).getroot()
    return {text(e, "Key"): text(e, "Value")
            for e in root.iter("StringEntry") if text(e, "Key")}


def enterprise_keys(base_xml):
    """The V3DKs this device can actually produce, in hardware order."""
    root = ET.parse(base_xml).getroot()
    for dev in root.iter("Device"):
        if text(dev, "Name") != DEVICE_NAME:
            continue
        keys = OrderedDict()
        for btn in dev.iter("Button"):
            v3dk = text(btn, "V3DKID")
            if v3dk and v3dk not in keys:
                ev = btn.find("Event")
                keys[v3dk] = {
                    "report": text(ev, "ReportID"),
                    "bit": text(ev, "Number"),
                    "long": bool(text(ev, "LongPressMask")),
                    "button_id": text(btn, "ButtonID"),
                    "label": text(btn, "Label"),
                }
        return keys
    raise SystemExit(f"{DEVICE_NAME} not found in {base_xml}")


def collect_actions(root, out=None):
    """
    Action id -> name and icon, from any config file.

    Applications define their own actions alongside the shipped ones -- an
    Onshape `AppCommand_*` carries its display name and a base64 PNG right
    there in the profile -- so the action table has to be built from the
    whole chain, not from Base.xml alone. Icons arrive two ways: embedded as
    `<Image><Data>`, or as a `[driver_images:X.png]` file reference.
    """
    out = {} if out is None else out
    for kind in ("ButtonAction", "AxisAction"):
        for node in root.iter(kind):
            aid = text(node, "ID")
            if not aid or aid in out:
                continue
            # A bare <ButtonAction><ID>x</ID></ButtonAction> inside a
            # <Category> is the properties panel saying "offer this action in
            # the dropdown", not a definition of it. Treating those as
            # definitions lets an empty entry shadow the real one and the
            # label collapses back to the raw token.
            if not text(node, "Name") and node.find("Image") is None:
                continue
            img = node.find("Image")
            icon = ""
            if img is not None:
                if img.find("Data") is not None:
                    icon = "embedded"
                elif text(img, "Source"):
                    icon = text(img, "Source")
            out[aid] = {
                "name": text(node, "Name"),
                "type": node.get("Type", ""),
                "app_cmd": text(node, "AppCmdID"),
                "icon": icon,
            }
    return out


def index_configs(root_dir):
    """
    Every config file, grouped by the ID it declares.

    Several files can share one ID -- that is the overlay mechanism, not a
    conflict -- so this maps ID to a list, ordered by layer precedence.
    """
    index = {}
    for layer, rel in LAYERS:
        d = root_dir / rel
        if not d.is_dir():
            continue
        for path in sorted(d.iterdir()):
            if path.suffix.lower() != ".xml":
                continue
            try:
                root = ET.parse(path).getroot()
            except ET.ParseError:
                continue
            props = root.find("CfgProperties")
            cid = text(props, "ID")
            if not cid:
                continue
            index.setdefault(cid, []).append({
                "layer": layer,
                "path": path,
                "root": root,
                "name": text(props, "Name"),
                "inherits": text(props, "InheritsFromID"),
                "exe": text(root.find(".//AppInfo/Signature"), "ExecutableName"),
                "hidden": text(props.find("Access"), "Hidden") == "true" if props is not None else False,
            })
    return index


def banks_of(root, device_id="ID_Standard_3D_Mouse"):
    """bank id -> {v3dk: action}, for one file's 3D-mouse device block."""
    out = {}
    for dev in root.iter("Device"):
        if text(dev, "ID") != device_id:
            continue
        for bank in dev.iter("ButtonBank"):
            bid = text(bank, "ID") or "Default"
            rows = out.setdefault(bid, {})
            for btn in bank.findall("Button"):
                inp, outp = btn.find("Input"), btn.find("Output")
                v3dk = text(inp, "ActionID")
                if v3dk and v3dk not in rows:
                    rows[v3dk] = text(outp, "ActionID")
    return out


def resolve_chain(cfg_id, index, seen=None):
    """
    Files contributing to a config, nearest first.

    All files sharing an ID are taken before the chain is followed, and a
    self-referential InheritsFromID terminates it.
    """
    seen = seen or set()
    if not cfg_id or cfg_id in seen:
        return []
    seen.add(cfg_id)
    entries = index.get(cfg_id, [])
    chain = list(entries)
    for e in entries:
        parent = e["inherits"]
        if parent and parent != cfg_id:
            chain += resolve_chain(parent, index, seen)
    return chain


def effective(cfg_id, index):
    """
    bank -> {v3dk: (action, source file)} after the whole chain is merged.

    A nearer file wins. The `Default` bank is merged underneath every other
    bank, because a mode only overrides the keys it actually redefines.
    """
    chain = resolve_chain(cfg_id, index)
    layered = [(e, banks_of(e["root"])) for e in chain]

    names = []
    for _, banks in layered:
        for b in banks:
            if b not in names:
                names.append(b)

    result = {}
    for bank in names:
        merged = {}
        # Nearest file first, so only fill what is still unset.
        for entry, banks in layered:
            for v3dk, action in banks.get(bank, {}).items():
                merged.setdefault(v3dk, (action, entry["path"].name))
        if bank != "Default":
            for entry, banks in layered:
                for v3dk, action in banks.get("Default", {}).items():
                    merged.setdefault(v3dk, (action, entry["path"].name + " [Default]"))
        result[bank] = merged
    return result, chain


def label_for(action, strings, actions):
    """
    What the panel prints under the glyph.

    An action's Name is usually a STR_ token to look up, but application-
    defined actions carry their display text literally, so an unresolved
    token is returned as-is rather than discarded.
    """
    if not action:
        return ""
    name = actions.get(action, {}).get("name", "")
    if name and name in strings:
        return strings[name]
    if action in strings:
        return strings[action]
    return name or action


def icon_for(action, actions):
    return actions.get(action, {}).get("icon", "")


def main():
    root_dir = Path(sys.argv[1] if len(sys.argv) > 1 else "harvest/3dxware-config")
    out_dir = Path(sys.argv[2] if len(sys.argv) > 2 else "harvest/derived")
    out_dir.mkdir(parents=True, exist_ok=True)

    default_cfg = root_dir / "program-files/Cfg"
    base_xml = default_cfg / "Base.xml"
    strings = load_strings(default_cfg)
    keys = enterprise_keys(base_xml)
    index = index_configs(root_dir)
    base_actions = collect_actions(ET.parse(base_xml).getroot())

    print(f"{len(keys)} keys · {len(index)} config IDs · {len(strings)} strings")

    apps = []
    for cfg_id, entries in sorted(index.items()):
        e = entries[0]
        if not e["name"]:
            continue
        banks, chain = effective(cfg_id, index)
        if not banks:
            continue
        # Actions an application defines itself take precedence over the
        # shipped ones, so the chain is walked nearest-first.
        actions = {}
        for c in chain:
            collect_actions(c["root"], actions)
        for aid, meta in base_actions.items():
            actions.setdefault(aid, meta)
        apps.append({
            "id": cfg_id,
            "name": strings.get(e["name"], e["name"]),
            "exe": e["exe"],
            "file": e["path"].name,
            "layers": [c["layer"] for c in chain],
            "chain": [c["path"].name for c in chain],
            "banks": banks,
            "actions": actions,
        })

    # Wide table: one row per app/bank/key.
    with (out_dir / "lcd-bindings-enterprise.tsv").open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh, delimiter="\t")
        w.writerow(["app", "exe", "config_id", "bank", "v3dk", "report", "bit",
                    "long_press", "action_id", "lcd_label", "icon", "from_file"])
        for a in apps:
            for bank, rows in sorted(a["banks"].items()):
                for v3dk, meta in keys.items():
                    action, src = rows.get(v3dk, ("", ""))
                    w.writerow([a["name"], a["exe"], a["id"], bank, v3dk,
                                meta["report"], meta["bit"],
                                "yes" if meta["long"] else "",
                                action, label_for(action, strings, a["actions"]),
                                icon_for(action, a["actions"]), src])

    # Per-application markdown, which is the readable form of the same thing.
    per_app = out_dir / "lcd-bindings"
    per_app.mkdir(exist_ok=True)
    for a in apps:
        slug = "".join(c if c.isalnum() or c in "-_" else "-" for c in a["file"][:-4])
        lines = [f"# {a['name']} — SpaceMouse Enterprise bindings", ""]
        if a["exe"]:
            lines.append(f"Executable `{a['exe']}` · config `{a['id']}`")
        lines += [
            f"Resolved from {len(a['chain'])} file(s): " +
            ", ".join(f"`{c}`" for c in a["chain"]),
            "",
            f"{len(a['banks'])} bank(s). A bank is a mode the application switches "
            "between, not a fallback.",
            "",
        ]
        for bank, rows in sorted(a["banks"].items()):
            bound = sum(1 for v in keys if rows.get(v, ("",))[0])
            lines += [f"## {bank}", "",
                      f"{bound} of {len(keys)} device keys bound.", "",
                      "| Key | Report/Bit | Action | LCD label | Icon |",
                      "|---|---|---|---|---|"]
            for v3dk, meta in keys.items():
                action, _ = rows.get(v3dk, ("", ""))
                bit = f"{meta['report']}/{meta['bit']}" + (" long" if meta["long"] else "")
                icon = icon_for(action, a["actions"])
                lines.append(f"| `{v3dk}` | {bit} | {'`'+action+'`' if action else '—'} "
                             f"| {label_for(action, strings, a['actions']) or '—'} "
                             f"| {icon or '—'} |")
            lines.append("")
        (per_app / f"{slug}.md").write_text("\n".join(lines) + "\n", encoding="utf-8")

    (out_dir / "lcd-bindings-index.json").write_text(json.dumps([
        {k: v for k, v in a.items() if k not in ("banks","actions")} | {"banks": sorted(a["banks"])}
        for a in apps], indent=2), encoding="utf-8")

    print(f"{len(apps)} applications -> {per_app}/")
    print(f"coverage: {sum(len(a['banks']) for a in apps)} banks")


if __name__ == "__main__":
    main()
