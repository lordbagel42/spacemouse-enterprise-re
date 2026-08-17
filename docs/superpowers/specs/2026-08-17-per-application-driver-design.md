# A per-application driver — design

**Date:** 2026-08-17
**Status:** approved by standing instruction ("design it and then build it"), ready for planning
**Scope:** turn `smnld` from an Onshape-only server into a driver that does something useful
in *every* application, the way 3Dconnexion's own software does.

## The goal, restated from what actually matters

3Dconnexion's Windows software is useful in Chrome and Slack — applications with no 6-DoF
support at all — because the puck is not only a 3D mouse. Its buttons send **keystrokes and
macros to whatever window has focus**, and the LCD shows what those buttons currently do. The
6-DoF part is a bonus that only CAD applications consume.

We built the CAD half first and it works. This spec adds the half that makes the device worth
using all day.

## What each application actually needs — verified, not assumed

| Application | How it consumes the cap | What it needs from us |
|---|---|---|
| **Onshape** (browser) | Our WAMP server. No native access. | Motion over WAMP, commands, LCD |
| **BambuStudio** | **Opens the device itself via hidapi.** Verified: `Connected 3DConnexion device:`, `Unable to initialize hidapi library`, `skip_3dmouse_detect` in the AppImage's real binary. | **Stay off the cap** — it already works. LCD only, plus button keystrokes. |
| **OrcaSlicer** | Same — it is a BambuStudio fork, same strings. | Same. |
| **Blender** | **spnav protocol.** Verified: `$SPNAV_SOCKET`, `/etc/spnavrc`, `'spacenavd' found at "%s"`, and `SpaceMouseEnterprise` by name. | An spnav socket |
| **Chrome, Slack, everything else** | Nothing. | Buttons as keystrokes via uinput, LCD |

The BambuStudio row is the one that reshapes the design. An earlier draft of this work assumed
it had no support and would need us to drive it; that was wrong — I had grepped the AppImage's
FUSE wrapper rather than the binary inside it. It reads the device directly, so **the correct
behaviour is to route no motion at all to it** and let it be. Driving it too would double every
input.

## Feasibility, checked before designing

- **Focus tracking**: the session is **Hyprland**. `hyprctl activewindow -j` returns the focused
  window's `class` and `title`, and `.socket2.sock` streams `activewindow` events, so focus is
  push-based with no polling.
- **Synthetic input**: `/dev/uinput` exists and is `root:input` with the user in `input`, so a
  virtual keyboard and mouse can be created **without root**.
- **spnav**: Blender honours `$SPNAV_SOCKET`, so we can serve a user-owned socket path and
  never need `/var/run/spnav.sock` or root.

## Architecture

```
   Hyprland socket2 ──► focus ──┐
                                │  app class + title
   device (hidraw) ──► router ──┼──► onshape   WAMP session          (Onshape)
                                ├──► spnav     unix socket           (Blender, FreeCAD)
                                ├──► uinput    virtual kbd/mouse     (anything)
                                └──► passive   deliberately nothing  (BambuStudio, OrcaSlicer)
                                │
                                └──► panel     LCD, always, per-app content
```

One device, one router, four motion sinks and one always-on display. The router picks the sink
from the focused application's profile. Exactly one sink receives motion at a time — the same
rule that already governs focus between two Onshape tabs, generalised.

### New modules

- **`focus`** — connects to Hyprland's `.socket2.sock`, parses `activewindow>>class,title`
  lines, and publishes a `FocusedApp { class, title }` stream. Falls back to polling
  `hyprctl activewindow -j` if the socket is unavailable, and degrades to a fixed "unknown" app
  if neither works, so the daemon never depends on a specific compositor being present.
- **`uinput`** — creates one virtual keyboard and one virtual mouse via `/dev/uinput`. Parses
  key combinations (`ctrl+c`, `alt+Tab`, `super+shift+4`) into keycode sequences and emits
  press/release. No root; opens the node directly.
- **`spnav`** — serves the spnav protocol on a Unix socket, so Blender and FreeCAD see us as
  `spacenavd`. Path defaults to `$XDG_RUNTIME_DIR/smnld/spnav.sock`, with `/var/run/spnav.sock`
  used only if it is already writable (it will not be, and that is fine — `SPNAV_SOCKET` is the
  supported override and we print the exact export line to use).
- **`profiles`** — per-application configuration, matched on window class then title.

### Profile format

`$XDG_CONFIG_HOME/smnld/profiles.toml`:

```toml
[default]
motion = "uinput"          # harmless: no motion mapping unless keys are bound

[app.Blender]
motion = "spnav"

[app.BambuStudio]
motion = "none"            # it opens the device itself; driving it would double every input
V3DK_1 = "key:ctrl+z"
V3DK_2 = "key:ctrl+shift+z"

[app.Slack]
motion = "none"
V3DK_1 = "key:ctrl+c"
V3DK_2 = "key:ctrl+v"
V3DK_3 = "key:alt+Tab"

[app."Google-chrome"]
motion = "onshape"         # the WAMP session takes over when an Onshape tab has focus
V3DK_1 = "key:ctrl+c"
```

`motion` selects the sink. A button value is one of:

- `cmd:<id>` — an Onshape command (existing behaviour; a bare id still means this)
- `key:<combo>` — a keystroke through uinput, works in any application
- `v3dk:<n>` — a navlib `events.keyPress` code (existing `key:<n>` form, renamed for clarity
  now that `key:` means a keyboard combination; the old form is still accepted and mapped to
  `v3dk:` with a deprecation note, because breaking a config the user has already edited is
  worse than a slightly untidy name)
- `none`

### The LCD in this design

The panel already renders whatever `PanelModel` it is given. It now shows the **focused
application's** profile: its name in the info line, and its bound buttons on the tiles. For
BambuStudio that is the whole point — it cannot drive the LCD itself, so we do it while
staying off its cap.

## Correctness rules

- **Exactly one motion sink at a time.** Switching applications switches sinks atomically; a
  gesture in progress is ended cleanly on the old sink (`motion=false` / spnav zero event)
  before the new one begins, so neither side is left believing motion is still happening.
- **`motion = "none"` really means none.** No integration, no emission, nothing. This is what
  keeps BambuStudio from receiving doubled input.
- **uinput keys are released.** Every synthetic press has a matching release, including if the
  application loses focus mid-press, or a stuck modifier will ruin the user's session.
- **No blocking work on the motion path.** uinput writes, spnav writes and focus queries all
  happen off the async loop, exactly as the panel and catalogue persistence already do. This is
  the third time this rule has been violated in this project; it is written here as a rule
  rather than a lesson.
- **A missing compositor, missing uinput, or missing socket is never fatal.** Each sink
  degrades independently and the daemon logs once and carries on.

## Testing

| Layer | Test |
|---|---|
| `focus` | Hyprland event lines parse (`activewindow>>Slack,hq (Channel)`); a malformed line is ignored; the fallback path is selected when the socket is absent |
| `uinput` | Combo parsing: `ctrl+c`, `alt+Tab`, `super+shift+4`, bare `F5`; an unknown key name errors rather than emitting a wrong code; every press has a matching release |
| `spnav` | The wire encoding of a motion event matches the protocol's 8×`int32` layout; a button event encodes correctly; a disconnecting client does not take the server down |
| `profiles` | Class match wins over default; title is used only as a tiebreak; an unknown app falls back to `[default]`; a malformed file keeps the previous good profiles |
| router | Exactly one sink is active; switching sinks ends the gesture on the old one; `none` emits nothing at all |

Hardware- and compositor-dependent checks are `#[ignore]`d, as the existing crates do.

## Out of scope

- Compositors other than Hyprland get the polling fallback and the "unknown" app, not
  bespoke support. Adding sway or GNOME later is one function each.
- Recording macros. A binding is a single combination, not a sequence.
- Per-application LCD *layouts* beyond the twelve function keys.
