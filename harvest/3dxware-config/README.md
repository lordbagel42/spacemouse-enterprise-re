# 3DxWare configuration dump

Every 3Dconnexion configuration file on this machine, copied verbatim on 2026-08-18 from
3DxWare 10.9.x (driver 17.9.13.2949, config format 1.3) on Windows 11.

The point of keeping a copy is that these files are the driver's own answer to "what does
each key do, and what does the LCD print on it". Reading them beats guessing, and a copy
does not move when the driver updates.

## Layout

The directories mirror 3DxWare's own search order, which `Global.xml` calls the `CfgChain`.
Earlier layers win.

| Directory | Source | Role |
|---|---|---|
| `roaming/` | `%APPDATA%\3Dconnexion\3DxWare\` | Per-user overrides. Writable, and the only layer the properties panel edits. |
| `programdata/` | `%PROGRAMDATA%\3Dconnexion\3DxWare\` | ISV layer — profiles an application vendor installs. Read-only. |
| `program-files/` | `%PROGRAMFILES%\3Dconnexion\3DxWare\3DxWinCore\` | Shipped defaults. The bulk of the content. Read-only. |
| `local/` | `%LOCALAPPDATA%\3Dconnexion\3DxWare\` | Live state, not configuration. See below. |
| `code/` | various | Plugin source 3Dconnexion ships in readable form. |

A user file and a shipped file routinely share a config ID and form an overlay pair — the
user file holds only what was changed and points `InheritsFromID` at *its own* ID. That
self-reference means "stop here", not "recurse"; read it the other way and every bank
disappears.

## The files that matter

**`program-files/Cfg/Base.xml`** (339 KB) is the important one. It holds three master
lists: every axis action, every button action, and a `<Device>` table per product giving
the physical key layout — HID report ID, bit number, long-press mask, LED index, and the
`V3DK_*` name a binding refers to. This is where the full key map comes from, including
the keys the properties panel never offers to rebind.

**`program-files/Cfg/<App>.xml`** — 286 application profiles. Each maps `V3DK_*` to an
action, grouped into *banks*. A bank is a mode the application switches between (Onshape
has Sketch, Assembly, Part Studio, Render Studio, Drawing), not a fallback: only a bank
literally named `Default` may be merged underneath another.

**`program-files/Cfg/en-US.xml`** and the other four locales — the `STR_*` string table,
1416 entries, which turns tokens into the text the LCD prints.

**`local/Cfg/LCDCfg.xml`** is written by the driver, not read by it: it is the panel's
current contents, regenerated (deleted and recreated, not updated in place) on every
change. `local/3DxServiceState.xml` one level up is the only record of the live button
bank. `local/Cfg/sp3.lcdcfg.tiff` is the driver's page cache — 16 uncompressed RGB pages
of exactly 640×150, the panel's true geometry.

`local/AppUsageStats.redacted.xml` is telemetry, kept only because it records real button
presses by `HIDButton_N` and so independently confirms the scan-code mapping. The machine's
MAC address has been replaced with `REDACTED-MAC`; nothing else was altered.

## Derived from this

`../derived/` holds what the two scripts in `tools/` produce, and is the readable form:

- `keymap-*.md` — complete physical key map per device, 24 devices
- `lcd-bindings/*.md` — per-application binding tables, 282 applications
- `lcd-bindings-enterprise.tsv` — the same as one queryable table
- `actions.tsv` — the 425 bindable actions

Regenerate both with:

```bash
python3 tools/cfg_extract.py harvest/3dxware-config/program-files/Cfg harvest/derived
python3 tools/lcd_bindings.py harvest/3dxware-config harvest/derived
```

## Provenance and licence

These files are 3Dconnexion's, copied unmodified (the one redaction above excepted) from a
licensed installation for interoperability research. They are not redistributable as a
driver and carry 3Dconnexion's copyright.
