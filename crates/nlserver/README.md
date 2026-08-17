# nlserver — Onshape navigation on Linux

`smnld` is a local daemon that reimplements 3Dconnexion's **3DxNLServer**, the small
HTTPS/WebSocket server their Windows driver runs so that browser CAD can reach a SpaceMouse.
With it running, an **unmodified Chrome** on `cad.onshape.com` connects to us exactly as it
would to the real thing, and the SpaceMouse Enterprise's six axes drive the Onshape camera.

Protocol reference: [`Onshape-3DxWare-Protocol.md`](../../Onshape-3DxWare-Protocol.md).
Device layer: [`crates/spacemouse`](../spacemouse/README.md).

**Status: stage 1.** Navigation works. The LCD is not driven by this crate yet — see
[what is not here](#what-is-not-here-yet).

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
```

Then restart your browser so it re-reads the NSS database, and open an Onshape document.

`serve` refuses to start if `spacenavd` is running — two drivers on one device means
doubled input, which is worse than none — and refuses if either port is already bound
rather than half-serving and reporting success.

The daemon is built not to need a manual restart: if the device is unplugged it keeps the
browser session alive and reconnects on a capped backoff; if it is absent at boot it waits
for one to appear rather than exiting.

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

- **The LCD.** Driving the 640×150 panel with Onshape's own button labels and icons is
  stage 2, and it depends on what the protocol log reveals about the catalogue push.
- **Buttons → Onshape commands.** Stage 3.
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

122 tests, none requiring the hardware or a browser. The trust-store tests run against a
recording double and never touch real stores. One test shells out to
`openssl verify -x509_strict` to check the certificate chain actually validates — the
byte-inspecting tests around it cannot catch a chain that has stopped verifying.
