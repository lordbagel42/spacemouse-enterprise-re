# nlserver — Onshape navigation on Linux

`smnld` is a local daemon that reimplements 3Dconnexion's **3DxNLServer**, the small
HTTPS/WebSocket server their Windows driver runs so that browser CAD can reach a SpaceMouse.
With it running, an **unmodified Chrome** on `cad.onshape.com` connects to us exactly as it
would to the real thing, and the SpaceMouse Enterprise's six axes drive the Onshape camera.

Protocol reference: [`Onshape-3DxWare-Protocol.md`](../../Onshape-3DxWare-Protocol.md).
Device layer: [`crates/spacemouse`](../spacemouse/README.md).

**Status: stage 2.** Navigation works, and so does the 640×150 LCD: `smnld serve` shows
Onshape's own command labels and icons on the panel and runs the twelve function keys. See
[what is not here](#what-is-not-here-yet) for what's still missing.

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
smnld status                         # ports, trust state, device presence
smnld panel --preview /tmp/x.png     # see the panel with no daemon and no device
smnld learn-keys                     # find your unit's real extended-key scan codes
```

Then restart your browser so it re-reads the NSS database, and open an Onshape document.

`serve` refuses to start if `spacenavd` is running — two drivers on one device means
doubled input, which is worse than none — and refuses if either port is already bound
rather than half-serving and reporting success.

The daemon is built not to need a manual restart: if the device is unplugged it keeps the
browser session alive and reconnects on a capped backoff; if it is absent at boot it waits
for one to appear rather than exiting.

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

**`bindings.toml`** maps a physical key to a command id, per ActionSet, at
`$XDG_CONFIG_HOME/smnld/bindings.toml` (`~/.config/smnld/bindings.toml` if unset):

```toml
[Assembly]
V3DK_1 = "extrude"
V3DK_2 = "revolve"

[Default]
V3DK_1 = "extrude"
```

`smnld serve` polls this file's mtime about once a second and reloads on change — no
restart needed after editing it by hand or through `smconf`. A malformed file **never**
blanks the panel: the previous good bindings stay in effect, and the parse error is printed
once, not on every poll. `Default` and `Assembly` use different id namespaces (plain ids
like `extrude` vs. prefixed ones like `Sketch-extrude`), so a binding is always looked up
under the ActionSet Onshape most recently announced — never blind, never crossed.

Pressing a bound key sends Onshape a tunnelled `commands.activeCommand` update carrying that
command's id, the same way the panel highlights the pressed tile; pressing an unbound key
does nothing, on purpose — guessing at an unassigned key would be worse than silence. Both
only happen for whichever connection currently holds process focus (the same rule that
already governs motion), since there is exactly one puck and it should drive exactly one
tab at a time.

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
scan code as you press it next to whatever it currently maps to (or "unmapped"), so you can
settle the mapping in about ten seconds instead of guessing.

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

## Testing

```sh
cargo test -p nlserver
cargo clippy -p nlserver --all-targets -- -D warnings
```

164 tests, none requiring the hardware or a browser (one `#[ignore]`d test drives a real
panel and is skipped by default). The trust-store tests run against a recording double and
never touch real stores. One test shells out to `openssl verify -x509_strict` to check the
certificate chain actually validates — the byte-inspecting tests around it cannot catch a
chain that has stopped verifying. `panel::build_model` is a pure function and its five
error-handling rules (no catalogue, unbound slot, bound-and-known, bound-but-stale, pressed)
are each covered with no device attached; `panel --preview` is itself a test fixture you can
run by hand with no hardware and no daemon.
