# nlserver — Onshape navigation on Linux

`smnld` is a local daemon that reimplements 3Dconnexion's **3DxNLServer**, the small
HTTPS/WebSocket server their Windows driver runs so that browser CAD can reach a SpaceMouse.
With it running, an **unmodified Chrome** on `cad.onshape.com` connects to us exactly as it
would to the real thing, and the SpaceMouse Enterprise's six axes drive the Onshape camera.

Protocol reference: [`Onshape-3DxWare-Protocol.md`](../../Onshape-3DxWare-Protocol.md).
Device layer: [`crates/spacemouse`](../spacemouse/README.md).

**Status: stage 2.** Navigation works, and so does the 640×150 LCD: `smnld serve` shows
Onshape's own command labels and icons on the panel and runs the twelve function keys. Every
other physical button — MENU, FIT, the view keys, ISO1/2, ROLL_CW/CCW, ESC/ALT/SHIFT/CTRL,
and the rest — is now reachable too; see [Every other button](#every-other-button) for what
that does and does not mean in practice. `smnld` also now drives **every other application**,
not only Onshape — see [Every application, not only Onshape](#every-application-not-only-onshape).
See [what is not here](#what-is-not-here-yet) for what's still missing.

## The trust anchor — read this before running `setup`

To speak TLS on `127.51.68.120`, `smnld` generates a certificate authority **on your
machine** and asks your trust stores to trust it. This is the same category of action as
`mkcert -install`, and it is genuinely security-relevant, so it is worth understanding
rather than skipping past.

What we do to bound it:

- The CA carries a **critical X.509 name constraint** permitting only
  `IP:127.51.68.120/255.255.255.255` and `DNS:127.51.68.120`, and excluding `rfc822Name`.
  A leaked key therefore cannot sign for `google.com`, and cannot mint an S/MIME identity.
  **3Dconnexion's own CA carries no such constraint.**
- The CA also carries `ExtendedKeyUsage: serverAuth`, so the chain is only usable for TLS
  server authentication.
- The private key is created at mode `0600` — set at creation, not chmodded afterwards, so
  there is no window in which it is world-readable — and never leaves the machine.
- `setup` prints every command it is about to run and waits for confirmation. `--yes`
  skips the prompt for scripted use.
- `setup` verifies the CA really is constrained *before* it claims so and *before* it
  installs anything.

To remove it again, from every store it was added to:

```sh
smnld setup --uninstall --stores nss,system
```

`--stores` takes `default` (= `nss,system`), `none`, or any comma list of `nss`, `system`,
`firefox`. **Per-user (`--stores nss`) is the tighter choice** — the system store is not
what Chrome or Firefox read anyway, since both keep their own NSS databases. Use
`--stores system` only if you also want curl and other CLI tooling to accept it.

## Usage

```sh
smnld setup                          # generate the CA and trust it (prompts first)
smnld serve --log frames.ndjson      # run the daemon
smnld serve --motion-hz 200          # ...at up to 200 view.affine updates/second
smnld status                         # ports, trust state, device presence
smnld panel --preview /tmp/x.png     # see the panel with no daemon and no device
smnld learn-keys                     # identify any button/scan code by pressing it
smnld apps                           # diagnose the per-application router (read-only)
```

Then restart your browser so it re-reads the NSS database, and open an Onshape document.

`serve` refuses to start if `spacenavd` is running — two drivers on one device means
doubled input, which is worse than none — and refuses if either port is already bound
rather than half-serving and reporting success.

The daemon is built not to need a manual restart: if the device is unplugged it keeps the
browser session alive and reconnects on a capped backoff; if it is absent at boot it waits
for one to appear rather than exiting.

## Motion rate

Four independent protocol-log captures of real Onshape sessions once measured the outgoing
`view.affine` interval at a hard-clamped 20.2 ms median (49.5 Hz, p10–p90 20.0–20.4 ms) — not
a distribution, a cap. The cause was `device.rs`'s read loop sleeping 20 ms after *every*
poll iteration, including ones that had just produced real motion, even though the device's
interrupt endpoint (`bInterval = 1` on a full-speed link) supports up to roughly 1 kHz. Worse,
each iteration drained only one queued report before sleeping, so a sustained burst let the
kernel buffer fill and every sample the daemon did process was progressively staler.

The fix has two parts:

- The reader no longer sleeps after an iteration that produced events — a connected device's
  read blocks on its own until the next report, so no artificial pacing is needed at all, and
  the old 20 ms sleep is now a 1 ms idle guard used only when a poll comes back genuinely
  empty (a pathological case for real hardware, whose read always blocks instead).
- `Session::on_motion` still integrates *every* sample into the camera the instant it arrives
  — `Examine::step` is cumulative, so nothing is ever lost — but only emits a `view.affine`
  once per `--motion-hz` (default **125 Hz**, i.e. every ~8 ms), coalescing the rest. This is
  comfortably above the 50 Hz users were feeling and far below the flood ceiling. A gesture
  that goes idle with motion integrated but not yet emitted (the idle timeout in `tick`, and a
  device disconnect) always flushes one final `view.affine` before `motion=false`, so the last
  fraction of a gesture is never silently dropped.

`--motion-hz <N>` tunes the emit cap without a rebuild. `0` is rejected outright — a
`view.affine` that never goes out is worse than a slow one — while anything above 500 is
clamped rather than rejected, since an overly enthusiastic value is still meaningful intent.

**A second, later measurement of live Onshape sessions found a different stutter** hiding
behind the fix above: motion flowed at a steady ~20 ms/sample, then stalled for 160-220 ms,
then resumed — 20% of steps over 4x the median, one 25x outlier. Correlating every stall with
what else was logged during it pinned the cause down exactly: each one coincided with an
inbound catalogue or icon push from Onshape, which used to run `Catalogue::from_tree`, write
the catalogue to disk, and write up to ~300 base64-decoded SVG icons to disk — synchronously,
on the very same async task that pumps motion (see "The catalogue" below for the fix moving
that off the task entirely). Because `Session::on_motion`'s `dt` is the real elapsed time
since the last sample, that stall turned into a single, 10x-oversized integration step the
instant the delayed sample finally landed: a stall, then a lurch.

`on_motion` now clamps `dt` at `MAX_INTEGRATION_DT` (50 ms — about three sample intervals at
the device's real ~62 Hz rate, `SpaceMouse-Enterprise-Protocol.md` §2.1) before ever handing
it to `Examine::step`. The user did not move the puck ten times farther during a scheduler
hiccup, so integrating as though they had was simply wrong; capping the step at what 50 ms of
real motion would produce means a stall now yields a slightly undershot step instead of an
overshoot — imperceptible, and, because it can only ever be too small, never itself a visible
jump. This clamp is a backstop as much as a fix: it holds even if something else someday
blocks the motion task again.

## The panel

`serve` drives the SpaceMouse Enterprise's 640×150 LCD with Onshape's own command labels
and icons, and runs the twelve function keys against whatever you've bound them to. All the
actual drawing is in [`crates/lcd`](../lcd/README.md) — read that for what a frame looks
like and why the daemon and `smconf` (the configurator) share it. This crate is the I/O
around it: persisting what Onshape pushes, loading what you've bound, and deciding when a
frame is worth sending.

**A missing or already-claimed display is not fatal.** `serve` logs one line
(`panel: no display (...); running without one`) and keeps navigating exactly as before —
the LCD is a bonus, not a dependency of the thing that actually matters. Nothing about
motion, focus arbitration or the protocol log changes if there is no panel at all.

**The catalogue** — Onshape's command tree and SVG icons, pushed live over the same
WebSocket — is captured by `Session` (`take_pushed_catalogue`/`take_pushed_icons`) and
persisted by `smnld serve` under `$XDG_DATA_HOME/smnld/catalogue` (`~/.local/share/smnld/catalogue`
if unset): one `catalogues/<ActionSet>.json` per ActionSet Onshape has ever announced, plus
every icon's raw SVG under `icons/<id>.svg`. Writes are atomic (`<file>.tmp` then rename),
because `smconf` may be reading these files while the daemon writes them. An icon pushed
mid-session is persisted *and* handed straight to the running panel's own `IconStore`
(`PanelDriver::add_icon`), so it appears on the LCD with no restart — the same as command
**labels**, which the daemon keeps in an in-memory catalogue cache updated on every push, so
`build_model` never reads through a stale on-disk snapshot either.

**All of that disk I/O runs on a dedicated worker thread, off the async task that pumps
motion** — the same "one owner, off the async task" pattern already used for the panel's own
USB writes (`spawn_panel_owner`). A single catalogue push can carry up to ~300 base64 SVG
icons; writing all of them synchronously used to block whichever task drained the push, which
was the very same task processing that connection's motion samples — see "Motion rate" above
for the stall-then-lurch this produced and measured. `drain_and_enqueue_pushed` is now the
entire async-side footprint: it only drains `Session`'s cheap, in-memory
`take_pushed_catalogue`/`take_pushed_icons` and hands the result to
`spawn_catalogue_persistence_owner`'s worker thread, which owns the `CatalogueStore` and does
`Catalogue::from_tree`, `save_catalogue`, every `save_icon`, and handing icons to the panel.
The worker reports back once a catalogue lands on disk so a separate listener task can update
the in-memory cache and re-run automatic default-binding population — never on the
per-connection motion loop either.

**`bindings.toml`** maps a physical key to a value, per ActionSet, at
`$XDG_CONFIG_HOME/smnld/bindings.toml` (`~/.config/smnld/bindings.toml` if unset). A value is
one of two forms:

```toml
[Assembly]
V3DK_1 = "extrude"     # an Onshape command id
V3DK_2 = "revolve"

[Default]
V3DK_1 = "extrude"
V3DK_FIT = "key:31"    # a raw navlib key code, sent as events.keyPress/keyRelease
V3DK_MENU = "key:30"
```

The plain form is an **Onshape command id** — the same string as in the pushed catalogue —
dispatched as `commands.activeCommand`, exactly as before. The `key:<n>` form is a **raw
navlib key code**: `smnld` sends it as `events.keyPress` on press and `events.keyRelease` on
release, per `Onshape-3DxWare-Protocol.md` §3.4, instead of a command. A value that starts
with `key:` but isn't followed by a plain integer (`"key:"`, `"key:abc"`) is treated as a
literal command id rather than rejected — a command could legitimately be named that.

`smnld serve` polls this file's mtime about once a second and reloads on change — no
restart needed after editing it by hand or through `smconf`. A malformed file **never**
blanks the panel: the previous good bindings stay in effect, and the parse error is printed
once, not on every poll. `Default` and `Assembly` use different id namespaces (plain ids
like `extrude` vs. prefixed ones like `Sketch-extrude`), so a binding is always looked up
under the ActionSet Onshape most recently announced — never blind, never crossed.

Pressing a bound key dispatches a tunnelled update carrying that value — `commands.activeCommand`
for a command binding, `events.keyPress` for a `key:<n>` binding — the same way the panel
highlights the pressed tile; releasing it sends the matching `events.keyRelease` for a
`key:<n>` binding (a command binding has no release counterpart and does nothing on
release, same as before). Pressing an unbound key does nothing, on purpose —
guessing at an unassigned key would be worse than silence. All of this only happens for
whichever connection currently holds process focus (the same rule that already governs
motion), since there is exactly one puck and it should drive exactly one tab at a time.

## Every other button

Beyond the twelve numbered function keys, the SpaceMouse Enterprise has MENU, FIT, six view
keys (TOP/LEFT/RIGHT/FRONT/BOTTOM/BACK), ISO1/ISO2, ROLL_CW/ROLL_CCW, ESC/ALT/SHIFT/CTRL, and
three mode toggles (ROTATE, PAN_ZOOM, DOM_AXIS) plus PLUS/MINUS — all delivered in the same
button-map report (`0x03`) as the numbered keys, HID usage 1..=31
(`SpaceMouse-Enterprise-Protocol.md` §2.5). Every one of them now resolves to a slot name —
`V3DK_MENU`, `V3DK_FIT`, `V3DK_TOP`, ... `V3DK_MINUS` — and can be bound in `bindings.toml`
exactly like the numbered keys, using either value form above. None of them appear on the
LCD (only the twelve numbered keys have a tile), so a physical press is the only feedback.

**MENU and FIT ship with defaults**, `key:30` and `key:31` — the two navlib key codes
Onshape's own client (`harvest/3DconnexionJS-0.6.0.js` lines 29–30) defines by name, so they
are the only two we know Onshape's application code special-cases at all. Every other key in
this family is deliberately left **unbound** by default: its navlib code has never been
observed on the wire, and shipping a guess would produce a silent no-op indistinguishable
from a bug. `smnld`'s automatic defaults never overwrite an existing binding — clearing
`V3DK_FIT`/`V3DK_MENU` by hand and leaving them empty is honoured on the next populate too.

**The view keys (TOP/LEFT/RIGHT/FRONT/BOTTOM/BACK/ISO1/ISO2/ROLL_CW/ROLL_CCW) cannot be bound
to a command at all** — Onshape's pushed command catalogue contains no view-navigation
commands (the only near-miss is "3D fit spline", a sketch tool, not a camera view), so there
is nothing for `commands.activeCommand` to point at. `events.keyPress`/`keyRelease` is their
only possible path, but their navlib codes are unknown, so `smnld` cannot ship defaults for
them — see the paragraph above and `SpaceMouse-Enterprise-Protocol.md` §2.5's note on why the
`Buttons.strings` index (this repo's own `V3DK_TOP = 16`, etc.) is *not* what belongs after
`key:`. If you determine one of these codes independently, `key:<n>` will dispatch it exactly
like `V3DK_FIT` does; nothing about `Session::press`/`release` is specific to those two keys.

**Whether any of this actually does anything in Onshape is not fully known, and this project
does not claim otherwise.** The shipped `3DconnexionJS` library's `onKeyPress`/`onKeyRelease`
handlers are no-ops that only log — Onshape's own application bundle must override them, and
the fact that it hardcodes exactly `V3DK_FIT`/`V3DK_MENU` by name (not a general lookup table)
suggests those two are the ones it actually special-cases, and that other codes may simply be
ignored. `smnld` implements the mechanism correctly and sends the right frames; whether
Onshape's client acts on a given code is between it and 3Dconnexion, and out of scope here.

Run `smnld learn-keys` to find out which physical key produces which slot (see below) before
binding anything — most of these keys have no LCD tile and no other way to identify.

**Keys 11 and 12 (and beyond) don't live in the 31-bit button map at all.** Per
`SpaceMouse-Enterprise-Protocol.md` §2.3/§2.5, everything past the ten numbered function
keys arrives only as a scan code in report `0x1C`, in a code space the protocol reference
never pins to `V3DK_*` names. `smnld` ships two defaults anyway — scan code `36` as
`V3DK_11`, `37` as `V3DK_12` — but these are inherited **verbatim and unverified** from the
Windows shim's own commented-out guess (`tools/theme.ini`, disabled there for the same
reason: nobody ever confirmed it against real hardware). Treat them as a starting point, not
a fact.

Override or extend them with a reserved `[extended-keys]` table in `bindings.toml`:

```toml
[extended-keys]
36 = "V3DK_11"
37 = "V3DK_12"
```

This table is never treated as an ActionSet, however it's named — `smnld` strips it out
before the rest of the file is parsed as bindings. Run `smnld learn-keys` to find your own
unit's real codes: it reads the device directly, with no daemon required, and prints each
scan code *and* every button-map press — including MENU, FIT, the view keys, and everything
else from the section above — next to whatever slot it currently maps to (or "unmapped"), so
you can settle a mapping, or just find out which physical key a given `V3DK_*` name is, in
about ten seconds instead of guessing.

One more thing worth knowing: report `0x1C` carries no press/release flag at all, and the
decoder never sees a "key up" for it either — an emptied slot decodes to scan code `0`,
which is dropped before it becomes an event. So a genuine release is not observable for
these keys. `smnld` treats every extended-key event as a momentary press: it dispatches the
bound command once and flashes the panel highlight rather than leaving a tile lit with no
release ever coming to clear it.

**Frames are event-driven, never streamed**, by design: the panel is refreshed after every
handled inbound frame, on a `bindings.toml` change, and on each key press/release, but
`PanelDriver::refresh` hashes the rendered bytes and skips the USB write whenever nothing
actually changed. A 30-second insurance resend (forced, bypassing that check) covers a
frame that got lost. This isn't optional politeness — the display is a full-speed USB
device, and saturating it can starve every other USB device sharing its controller.

### `smnld panel`

Renders the panel from whatever is already persisted, without running the daemon:

```sh
smnld panel --preview /tmp/panel.png              # render to a PNG; no USB at all
smnld panel --once                                # render and send exactly one real frame
smnld panel --preview /tmp/panel.png --action-set Assembly --theme light
```

`--preview` is the offline way to see the panel — on a machine with no SpaceMouse attached,
in CI, or just to check a binding without waking the device. `--once` is the online
equivalent for confirming the real display actually works. Both default to the first
persisted ActionSet (or `"Default"` if nothing has ever been persisted) and the dark theme.

## Every application, not only Onshape

3Dconnexion's own Windows driver is useful in Chrome and Slack — applications with no 6-DoF
support at all — because the puck is not only a 3D mouse: its buttons send keystrokes and
macros to whatever window has focus, and the LCD shows what those buttons currently do.
`smnld serve` now does the same thing on Linux, routed by whichever application the
compositor reports focused. See
[`docs/superpowers/specs/2026-08-17-per-application-driver-design.md`](../../docs/superpowers/specs/2026-08-17-per-application-driver-design.md)
for the design this implements.

**Focus tracking.** `serve` picks the best available source, push-based first: Hyprland's
`.socket2.sock`, then any wlroots compositor's `zwlr_foreign_toplevel_manager_v1` (sway,
river, Wayfire, ...), then X11 / XWayland's `_NET_ACTIVE_WINDOW`, then polling `hyprctl`, and
finally a single fixed "no app focused" state if none is reachable. An unsupported
environment never keeps the daemon from starting; it just runs without per-application
profiles. **Onshape does not depend on any of this** — its focus rides the WAMP session
itself, so it works on every desktop regardless of focus tracking. `smnld apps` reports which
source is active.

**`profiles.toml`**, at `$XDG_CONFIG_HOME/smnld/profiles.toml`
(`~/.config/smnld/profiles.toml` if unset), says what the SpaceMouse should do per
application, matched on window class:

```toml
[default]
motion = "spnav"           # the generic 6-DoF default: any libspnav app (Blender, FreeCAD, ...) just works

[app.Blender]
motion = "spnav"

[app.BambuStudio]
motion = "none"             # it opens the device itself; routing motion too would double input
V3DK_1 = "key:ctrl+z"

[app.Slack]
motion = "none"
V3DK_1 = "key:ctrl+c"
V3DK_2 = "key:ctrl+v"
V3DK_3 = "key:alt+Tab"

[app."Google-chrome"]
motion = "onshape"          # the WAMP session takes over when an Onshape tab has focus
```

`serve` writes a starter file with exactly this content the first time it runs against a
config directory that has none, and says so once.

`motion` picks exactly one of four sinks — the router guarantees only one is ever active at
a time, and switching applications ends a gesture in progress on the old sink cleanly first
(Onshape's own `motion=false` path, or a zero-motion spnav packet) before the new one starts.
Onshape is special-cased: whenever a browser tab holds the WAMP focus it wins over whatever
the OS-focused window would otherwise select, so the two never fight and no window-class
allowlist is needed for it:

- `"onshape"` — the WAMP session driving `cad.onshape.com`, exactly as described above.
- `"spnav"` — an spnav-protocol Unix socket `serve` opens at startup (see below), for Blender,
  FreeCAD and anything else linked against libspnav. Puck buttons pass through too, unless a
  profile binds the slot to something else. **This is the default sink** for any app without
  its own entry, so an unconfigured 6-DoF app behaves as it would against a real spacenavd.
- `"uinput"` — no motion mapping exists today; buttons bound to `key:` combos still work.
- `"none"` — **deliberately nothing**, not even integration. This is what keeps BambuStudio
  and OrcaSlicer working correctly: both open the SpaceMouse Enterprise's HID device
  themselves via `hidapi`, so routing motion to them as well would double every input.

Every other key in an app's table is a button slot (`V3DK_1`, `V3DK_MENU`, ..., the same
names `bindings.toml` uses), bound to one of:

- `cmd:<id>` — an Onshape command id, dispatched via `commands.activeCommand` exactly like a
  `bindings.toml` entry.
- `v3dk:<n>` — a raw navlib key code, dispatched via `events.keyPress`/`keyRelease`.
- `key:<combo>` — a real keystroke (`"ctrl+c"`, `"alt+Tab"`, `"super+shift+4"`, a bare
  `"F5"`) typed into whatever window has focus, via a virtual keyboard created through
  `/dev/uinput`. Works in any application, no browser or Onshape session required.
- `none`, or a slot simply omitted from the app's table — see below.

A slot with **no entry at all** for the focused app falls back to `bindings.toml`, so a
`profiles.toml` with nothing but `[default]` behaves exactly as before this feature existed.
An **explicit** `"none"` is different from an absent entry: it means the profile author
deliberately wants nothing there, and does not fall back either. `serve` polls
`profiles.toml`'s mtime the same way it polls `bindings.toml`, so edits apply live.

**The LCD follows focus.** While an app's `motion` is `"onshape"`, the panel shows Onshape's
own command labels and icons exactly as described above. For every other application, the
panel's info line names the focused app and its tiles show that app's own button bindings
instead (a plain `Key`/`V3dk`/`Command` label, no icon) — this is the whole point for
BambuStudio, which cannot drive the LCD itself.

**Every synthetic key press gets a release**, including when focus changes mid-press
(`VirtualKeyboard::release_all` runs on every focus change) and when the daemon receives
`Ctrl+C`. `/dev/uinput` is opened lazily, only once a `key:` binding is actually pressed; if
it is unavailable, `serve` logs once and every `key:` binding becomes a silent no-op for the
rest of the session rather than failing to start.

**Blender/FreeCAD**: `serve` opens an spnav-protocol Unix socket at
`$XDG_RUNTIME_DIR/smnld/spnav.sock` and prints the export line to use once at startup:

```sh
export SPNAV_SOCKET=/run/user/1000/smnld/spnav.sock
```

Run that in the shell Blender starts from (or add it to your shell profile) before
launching it. A bind failure (permission issue, path already in use) is logged once and
never fatal — Blender support is simply off for that session while every other sink keeps
working.

**`smnld apps`** is the diagnostic for all of this: it prints the currently focused app, how
focus is being tracked, the profile that resolves to, and the spnav socket's path and
reachability — with no daemon, no USB, and no port bound, so it is safe to run next to a
live `smnld serve`.

## Shaping — how the cap feels

Speed, response curve, deadzone, per-axis enable, invert and **per-axis scale**, dominant-axis
mode and the rotation lock. One shaping stage sits before the sink split, so every sink gets
the same treatment — before this, Blender received raw counts with no deadzone at all, and
Onshape's feel was three constants you could only change by rebuilding. See
[`docs/superpowers/specs/2026-08-20-motion-shaping-design.md`](../../docs/superpowers/specs/2026-08-20-motion-shaping-design.md)
for the design.

```toml
[shaping]                 # global defaults
speed = 1.0
curve = 1.5
deadzone = 0.08
invert = []               # e.g. ["ty", "rz"]
disabled = []
scale = { rz = 1.68 }     # per-axis multiplier on top of speed (Windows' per-axis Output Scale)
rotation_lock = false     # startup state of the Rot toggle
dominant = false          # startup state of the Dom toggle

[shaping.spnav]           # per-sink override
curve = 1.0               # spacenavd is linear and Blender scales on top of it

[app.Blender.shaping]     # per-application override
speed = 0.7
```

| Field | Accepted | Means |
|---|---|---|
| `speed` | `0 < n <= 10` | Overall gain, applied last |
| `curve` | `0.1 <= n <= 5` | Response exponent over the post-deadzone travel; `1.0` is linear |
| `deadzone` | `0 <= n < 1` | Fraction of full scale treated as centre |
| `invert` | any of `tx ty tz rx ry rz` | Axes to negate |
| `disabled` | any of `tx ty tz rx ry rz` | Axes to zero |

Anything outside those ranges is an error naming the value, as is an unknown axis name — and
as everywhere else in this file, a malformed config is reported and the previous good one
stays in force.

The tables are spelled `shaping`, not `motion`, because a profile table already has a
`motion` *key* holding the sink name: `motion` is where samples go, `shaping` is how they are
shaped on the way.

**Resolution is per field**, most specific first:

```
[app.<class>.shaping]  ->  [shaping.<sink>]  ->  [shaping]  ->  built-in
```

Per field, not per table — so `[app.Blender.shaping] speed = 0.7` above leaves
`[shaping.spnav] curve = 1.0` in force for Blender rather than reverting it.

### The pipeline, in order

The order is load-bearing, and each step is where it is for a reason:

1. Normalise to ±1 and clamp — the logical range is ±350 but the physical range is ±1400.
2. Deadzone, then curve — the cap does not return to exactly zero.
3. Zero `disabled` axes — **before** dominant selection, or a disabled axis wins the contest
   and zeroes the five you wanted.
4. Rotation lock: zero `rx`/`ry`/`rz` — same reason.
5. Dominant: keep the largest remaining deflection, zero the rest.
6. Negate `invert` axes.
7. Multiply by `speed × trim` — **last**, or it would change which axis dominant picked.

Dominant mode latches: an axis holds the slot until another beats it by 1.2×, and the latch
clears when motion returns to zero so each gesture picks freshly. Without that, two
near-equal axes swap at report rate and the axis under your hand flickers.

### The driver keys

Four actions change driver state. **One of them has a default binding, and the other three
deliberately do not** — the reason is worth reading before you go looking for the keys.

| Action | Default key | Does |
|---|---|---|
| `driver:rotation-lock` | **Rot** (V3DK 40) | Locks rotation — pan and zoom only |
| `driver:dominant` | *none* | Restricts motion to one axis at a time |
| `driver:speed-up` | *none* | Speed trim ×1.25, up to 4.0 |
| `driver:speed-down` | *none* | Speed trim ÷1.25, down to 0.1 |

The **Rotation Toggle** is a real dedicated key — the manual puts it "in the center between
the QuickView Buttons" — and it reports HID usage 27 / V3DK 40, confirmed on hardware.

There is **no Dom key and no `+`/`-` key on this device.** A sweep of every non-function
button on a real unit (all five QuickView, all three CustomView, all eight Keyboard
Modifiers, Menu and Fit) never reported usages 28–31; the manual agrees, putting *Dominant*
in the Advanced Settings panel and *Speed* on a slider. Those V3DK names are 3Dconnexion's
generic namespace, not this device's inventory. A default bound to a key that cannot fire
makes a feature look broken rather than unbound, so there isn't one — bind them yourself:

```toml
[app.Blender]
V3DK_5 = "driver:dominant"
V3DK_6 = "driver:speed-up"
V3DK_7 = "driver:speed-down"
```

`[shaping] dominant = true` and `[shaping] speed` are the direct equivalents of Windows'
checkbox and slider, and need no key at all.

This state is **global to the daemon and not persisted**: there is one Rot key and one LCD
chip showing one state, so a per-application flag would make the same key report different
things depending on focus. A restart returns everything to what `[shaping]` says, and the
trim to 1.0.

The LCD shows it: a **LOCK** chip while rotations are locked, a **DOM** chip in dominant
mode, and the trim appended to the mode text (`spnav ×1.3`) whenever it is not 1.0.

The Rot binding is built in rather than written into `profiles.toml`, deliberately: an
`[app.*]` table *replaces* `[default]` rather than merging with it, so a driver key placed in
`[default]` would work on the desktop and then silently stop working the moment an app with
its own table took focus. To change or disable it, give it an entry in that application's
profile — `V3DK_ROTATE = "none"` turns it off, `V3DK_ROTATE = "driver:dominant"` repurposes
it, and `V3DK_ROTATE = "key:ctrl+z"` makes it an ordinary keystroke.

## The protocol log

`--log <path>` appends every frame, in both directions, as newline-delimited JSON:

```json
{"t":1786962486823051,"dir":"rx","conn":"c5","frame":[1,"3dx_rpc","wss://127.51.68.120/3dconnexion#"]}
```

Frames are recorded **verbatim**, before decoding, with no interpretation. That is
deliberate. Onshape pushes its command catalogue and SVG icons over this link in a format
documented nowhere — not in the protocol reference, not in `3DconnexionJS` — and this log
is how we learn it. Interpreting frames at capture time would discard exactly what we are
looking for.

## What is not here yet

Named so nothing is assumed:


- **`smconf`, the native configurator**, lives in `crates/smconf` — a GUI for binding keys
  without hand-editing `bindings.toml`.
- Hit-test auto-pivot, `pivot.visible`, lock-horizon, first-person motion.
- Multiple simultaneous viewports per connexion. Onshape appears to use one.
- Onshape Drawings, which is a separate application identity with its own profile.
- Discovery on the WebSocket port. The real server answers it on both; we answer on 8181
  only, which is where the client asks first.
- A settings GUI in `smconf` for the shaping fields above (speed/curve/deadzone/invert/
  disabled/scale and the two toggles). They are all editable in `profiles.toml` by hand today;
  `smconf` still only edits button bindings and the panel theme.
- **Shaping:** motion to the `uinput` sink — the cap as a mouse or scroll wheel.
  `motion = "uinput"` still means buttons only.

## Design notes worth knowing

**`Session` is synchronous.** `Session::handle(Message) -> Vec<Message>` does no I/O and
returns no futures, so the entire protocol — create, subscribe, focus, the driver's opening
burst, motion bracketing — replays in unit tests with no browser, no TLS and no hardware.
The async loop in `bin/smnld.rs` is a thin shell that moves bytes.

**`connexion` is a string, `instance` is an integer.** They are separate newtypes with no
conversion between them. The protocol reference notes that a parser assuming either is
quoted breaks on the other, so the distinction is enforced by the type system.

**`nav` never sees `rowMajorOrder`.** The matrix convention is applied at the wire boundary
only, in `matrix_to_value`/`matrix_from_value`. The convention was never observed on a real
wire during the original reverse engineering, so if it turns out transposed, those two
functions are the entire fix.

**Only the `wamp` subprotocol is accepted.** The real server also accepts `wamp.2.json` and
then silently ignores every call — its WAMP 2 listener is an empty shell. We refuse it,
because accepting a protocol we do not implement turns a clear handshake failure into an
unexplained dead session.

**`Access-Control-Allow-Origin` reflects the request `Origin`.** That looks like a bug and
is not: the real server does it, and Onshape's page will not accept the response otherwise.
Any page you visit can therefore detect that you own a SpaceMouse. That is true of the
Windows driver too.

**Onshape's client does not implement `settings.changed`.** The Windows driver's opening
burst sends it twice, unprompted, right after `hit.selectionOnly`, and `smnld` used to
replicate that. A live-session protocol log caught Onshape's web client answering all 46
occurrences across two real sessions with `CALLERROR "settings.changed unknown property"` —
every single one was rejected. `hit.selectionOnly` is not rejected and is the only property
the burst still sends unprompted. This is a real protocol finding, not just noise removal:
whatever `settings.changed` configures on Windows, Onshape's browser client has no code path
for it at all.

## Testing

```sh
cargo test -p nlserver
cargo clippy -p nlserver --all-targets -- -D warnings
```

218 tests, none requiring the hardware or a browser (one `#[ignore]`d test drives a real
panel and is skipped by default). The trust-store tests run against a recording double and
never touch real stores. One test shells out to `openssl verify -x509_strict` to check the
certificate chain actually validates — the byte-inspecting tests around it cannot catch a
chain that has stopped verifying. `panel::build_model` is a pure function and its five
error-handling rules (no catalogue, unbound slot, bound-and-known, bound-but-stale, pressed)
are each covered with no device attached; `panel --preview` is itself a test fixture you can
run by hand with no hardware and no daemon.
