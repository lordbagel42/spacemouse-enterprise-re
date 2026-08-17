# Onshape navigation on Linux — design

**Date:** 2026-08-17
**Status:** approved, ready for implementation planning
**Scope of this spec:** **Stage 1 only** — the local server Onshape connects to, and
six-axis navigation of the Onshape camera. Stages 2 (the LCD GUI) and 3 (button dispatch)
are described only far enough to keep Stage 1's interfaces honest; each gets its own spec.

## Goal

Make the SpaceMouse Enterprise drive `cad.onshape.com` in an unmodified Chrome on Linux,
by reimplementing the local server that 3DxWare provides on Windows.

The hard constraint, inherited from
[`Onshape-3DxWare-Protocol.md`](../../../Onshape-3DxWare-Protocol.md) §5, is **no browser
modification** — no extension, no userscript, no `--ignore-certificate-errors`, no per-site
flag. Onshape's own page, unchanged, must connect to us exactly as it connects to
3DxNLServer on Windows.

Protocol reference: [`Onshape-3DxWare-Protocol.md`](../../../Onshape-3DxWare-Protocol.md)
for the WAMP link, [`SpaceMouse-Enterprise-Protocol.md`](../../../SpaceMouse-Enterprise-Protocol.md)
for the device.

## Why this is a new build and not a port

The dark-mode shim (`tools/SmeShim.cs`) renders a themed 640×150 GUI — an info line plus
labelled, icon-bearing button tiles with live press highlighting. It is the thing this work
ultimately serves. But both of its inputs are Windows-only:

- Its **frame content** comes from `LCDCfg.xml`, which 3DxService writes.
- Its **labels and icons** come from the active application's profile `ButtonActions` block.

Neither exists on Linux, and neither does 3DxNLServer. So the shim's content source has to
be replaced by **Onshape itself**, speaking over the WAMP session — which means the session
has to exist before the GUI can be designed at all. That dependency is what makes this
Stage 1.

## Key findings that shape the design

### The command catalogue push format is unknown

[`Onshape-3DxWare-Protocol.md`](../../../Onshape-3DxWare-Protocol.md) §4.1 documents the
command catalogue and its SVG icons as `Cfg\Ext\*.xml` files — but those are files
*3DxService* writes, not wire format. The WAMP properties Onshape uses to *push* that
catalogue are **not** in `harvest/3DconnexionJS-0.6.0.js`: its dispatch table at line 64
covers only the inbound direction, and `update3dcontroller` (line 258) takes an arbitrary
object whose keys are chosen by Onshape's own bundle.

This is the input Stage 2 needs, and guessing it would mean specifying the GUI against a
fiction. **Stage 1 therefore ships a protocol log as a first-class deliverable**, not as a
debugging afterthought: it is the instrument that makes Stage 2 designable.

### Motion has never been observed on the wire

§3.4 of the protocol reference marks the `view.affine` path **not verified** — it is read
from the client source, with a real Onshape tab holding focus throughout the original
capture. The matrix convention is therefore an assumption until Stage 1 confirms it. The
design must make that assumption cheap to correct: `nav` is pure math behind an interface,
and a transposition fix must not ripple.

### The repo's Linux trust-store instructions are for the wrong distribution

§5.2 gives `/usr/local/share/ca-certificates/` + `update-ca-certificates`. That is Debian.
The target machine is **Arch**, where the system anchor path is
`/etc/ca-certificates/trust-source/anchors/` and the refresh command is `update-ca-trust`.
Correcting that line in the protocol document is part of this work.

Note also that the p11-kit system store is **not** what Chrome reads. Chrome and Firefox
use their own NSS databases, so a system-wide install does not remove the need for
`certutil` against `~/.pki/nssdb`. Both are required; neither substitutes for the other.

### `spacenavd` is installed but inactive

Verified on the target machine: `systemctl is-active spacenavd` → `inactive`,
`is-enabled` → `disabled`. `smnld` can own the device outright through hidraw, which is
also what preserves the report `0x1C` extended keys that evdev drops. `smnld` must still
detect a running `spacenavd` and refuse to fight it rather than producing doubled input.

### Relationship to the SDK spec

[`2026-08-14-spacemouse-sdk-design.md`](2026-08-14-spacemouse-sdk-design.md) plans a root
daemon `smoused` owning the USB device, with user-session processes above it. That daemon
**does not exist yet** — only `crates/spacemouse` was built. `smnld` therefore opens the
device directly via `crates/spacemouse`.

When `smoused` lands, `smnld` becomes one of its session clients and stops touching hidraw.
To keep that migration cheap, all device access in `smnld` goes through a single
`device::Source` trait; swapping hidraw for a `smoused` control-socket client is then one
implementation, not a refactor.

## Architecture

A new workspace crate `crates/nlserver`, binary `smnld`, depending on `crates/spacemouse`.

```
  Chrome (cad.onshape.com, unmodified)
       |  1. GET https://127.51.68.120:8181/3dconnexion/nlproxy   -> {"port":8182,...}
       |  2. wss://127.51.68.120:8182/3dconnexion/3dmouse, subprotocol "wamp"
       v
  smnld
   ├── cert       CA + leaf generation, trust-store install/uninstall
   ├── discovery  the nlproxy endpoint, on both ports
   ├── wamp       WAMP v1 framing and CURIE resolution
   ├── objects    3dmouse / 3dcontroller lifecycle, focus arbitration
   ├── reverse    tunnelled self:read / self:update, callId correlation
   ├── nav        the Examine model (pure math, no I/O)
   ├── device     motion and buttons, via crates/spacemouse
   └── protolog   NDJSON capture of every frame, both directions
       |
       v
  SpaceMouse Enterprise (hidraw)
```

Each module is independently testable, and only `discovery`, `wamp` and `device` touch I/O.

### Module contracts

**`cert`** — `generate() -> (CaCert, LeafCert)`, `install(&CaCert, Stores)`,
`uninstall(Stores)`. Generation uses `rcgen`. The CA carries an X.509 **name constraint**
limiting it to `127.51.68.120`; the leaf carries both `IP:127.51.68.120` and
`DNS:127.51.68.120` in its SAN, mirroring 3Dconnexion's leaf. Private keys are written
`0600` under `$XDG_DATA_HOME/smnld/` and never leave the machine.

**`discovery`** — serves `GET /3dconnexion/nlproxy` on **both** 8181 and the WebSocket port,
returning `{"port": <the configured WebSocket port>, "version": "<ours>"}` — the value is
read from configuration, never hardcoded, so `--port` cannot desynchronise discovery from
the socket it advertises. Served with `Content-Type: application/json; charset=utf-8`
and `Access-Control-Allow-Origin` echoing the request `Origin`. Echoing is what the real
server does (§2.3) and Onshape depends on it. A request carrying `Upgrade: websocket` on
8182 routes to `wamp` instead.

**`wamp`** — encodes and decodes the seven message types in use (`WELCOME` 0, `PREFIX` 1,
`CALL` 2, `CALLRESULT` 3, `CALLERROR` 4, `SUBSCRIBE` 5, `EVENT` 8). Holds the per-session
prefix table and resolves CURIEs against it. Rejects a connection offering no subprotocol
or an unknown one; accepts `wamp`.

**`objects`** — the object model. Two distinct newtypes, because the wire is not uniform:

| Object | Handle | Wire type |
|---|---|---|
| `3dconnexion:3dmouse` | `ConnexionId` | **string** |
| `3dconnexion:3dcontroller` | `InstanceId` | **integer** |

Conflating them is the documented failure mode (§3.2), so they are separate types with no
mutual `From`. Implements `3dx_rpc:create`, `read`, `update`, `delete`, honours `SUBSCRIBE`
on `3dconnexion:3dcontroller/<instance>`, and tracks `focus` so that exactly one controller
receives motion.

**`reverse`** — the tunnelled-call channel. Publishing a read is an `EVENT` whose payload is
itself a `CALL` array:

```
[8, "3dconnexion:3dcontroller/<instance>", [2, "<callId>", "self:read", "", "view.affine"]]
```

Index 3 is the empty string in every observed frame and is emitted as such. `self:update`
adds the value at index 5. Replies arrive on the **main socket**, not the topic, as
`[3, callId, value]`; refusals as `[4, callId, "self:read#generic", "..."]`. `reverse`
correlates callIds to pending futures and applies a timeout so an unanswered read cannot
wedge the session.

**`nav`** — pure math, described below.

**`device`** — a `Source` trait yielding `MotionSample { axes: [f32; 6], t: Instant }` and
button events, implemented over `crates/spacemouse`'s event stream.

**`protolog`** — appends one NDJSON record per frame:
`{"t": <micros>, "dir": "rx"|"tx", "conn": <id>, "frame": <verbatim JSON>}`. Enabled with
`--log <path>`. Deliberately verbatim: its purpose is to be re-read later by Stage 2 for a
format nobody has specified yet, so interpretation at capture time would lose information.

## The session, step by step

1. Server sends `WELCOME`: `[0, "<sessionId>", 1, "smnld <version>"]`.
2. Client sends three `PREFIX` frames. `self:` expands to the page URL and is **per-tab**;
   two Onshape tabs are two independent sessions and the prefix table is per-connection.
3. `3dx_rpc:create` `3dconnexion:3dmouse` with a bare positional version string →
   `{"connexion": "<string>"}`.
4. `3dx_rpc:create` `3dconnexion:3dcontroller` with `(connexion, {version, name,
   rowMajorOrder})` → `{"instance": <integer>}`. `rowMajorOrder` is recorded per controller
   and decides the matrix convention on every subsequent exchange.
5. `SUBSCRIBE` to `3dconnexion:3dcontroller/<instance>`.
6. `3dx_rpc:update` `{"focus": true}` → `{}`.
7. On focus, replay the driver's unprompted opening (§3.3): `self:update
   hit.selectionOnly=false`, then `settings.changed=1`, then `settings.changed=2`.
8. Read the starting camera: `self:read` for `view.affine`, `view.extents`,
   `model.extents`, `view.perspective`, `view.target`.
9. Motion loop, below.
10. Teardown on `3dx_rpc:delete` `3dconnexion:3dmouse/<connexion>`, or on socket close.

Unimplemented `self:read` properties reply `null` rather than `CALLERROR` (§5.3) —
erroring on an unknown property is a documented way to make the client give up.

## The Examine navigation model

`view.affine` is the 4×4 camera-to-world affine. Columns 0–2 are the camera's right, up and
back axes in world space; column 3 is its position. Serialisation order follows the
controller's `rowMajorOrder` flag, applied at the boundary only — `nav` works in one
internal convention and never sees the flag.

Given rotation submatrix `R`, position `pos`, pivot `p`, normalised input `t` and `r`, and
elapsed `dt`:

```
scene   S  = diagonal of model.extents          (fallback view.extents, then 1.0)
pan/zoom   v = k_t * S * t                       units/sec, k_t = 0.5 default
rotation   w = k_r * r                           rad/sec,   k_r = 1.5 default

ΔR      = axis-angle composition of w * dt, in camera frame
ΔR_world = R * ΔR * Rᵀ
pos'    = p + ΔR_world * (pos - p)
R'      = R * ΔR
pos'   += R' * (v * dt)
```

Rotating the offset by a world-frame rotation is what makes orbit preserve the distance to
the pivot exactly, which is the property test. Translation is applied after rotation and in
the *new* camera frame, so pan tracks the view the user is now looking at.

Pivot is `view.target` when the client supplies one, else the centre of `model.extents`.
Scaling translation by the scene diagonal is what makes a bracket and a full assembly both
feel right; rotation is scale-free and stays absolute.

Raw axes are deadzoned at 0.08 of full scale, then shaped by
`sign(x) * ((|x| - dz) / (1 - dz))^1.5` for fine control near centre. Integration uses real
elapsed time, not a per-event constant, so feel does not change with event rate.

`R` is re-orthonormalised by Gram–Schmidt every 64 updates to bound drift over long
sessions.

Motion is bracketed so Onshape coalesces it: `self:update motion=true` and a `transaction`
begin on the first non-zero sample, `view.affine` updates while moving, then `transaction`
end and `motion=false` after the axes have been at rest for 250 ms.

## Error handling and recovery

The system must never reach a state that needs a manual restart to leave.

| Failure | Response |
|---|---|
| Device unplugged | `device` reports the drop, motion stops cleanly with `motion=false`; reconnect loop retries with backoff and resumes without dropping the WAMP session |
| Client socket closes mid-transaction | Session torn down, controller instances released, focus cleared |
| `self:read` never answered | Per-call timeout; the read resolves to `None` and navigation continues on the last known camera rather than blocking |
| Port already bound | Refuse to start with a message naming the owning process, rather than half-serving |
| `spacenavd` running | Refuse to start and say so — doubled input is worse than no input |
| Malformed frame from client | Log verbatim to `protolog`, reply `CALLERROR` where a callId exists, never panic |
| Camera matrix goes non-finite | Reject the update, keep the last good matrix, log once |

The last row matters because a NaN reaching `view.affine` would corrupt Onshape's camera
with no way back short of reloading the tab.

## Testing

The WAMP and object layers are tested **without a browser**. The frame sequences in
§3.1–§3.3 of the protocol reference are transcribed verbatim into fixtures; a test client
replays them against an in-memory transport and asserts our responses. This mirrors how
`crates/spacemouse` already tests its display transport against a capture double.

| Layer | Test |
|---|---|
| `wamp` | Round-trip encode/decode of all seven message types; unknown subprotocol rejected; CURIE resolution against the three real prefixes |
| `objects` | The §3.2 create sequence produces a string connexion and an integer instance; `delete` releases; focus is exclusive across two controllers |
| `reverse` | A tunnelled `self:read` correlates to its reply; an unanswered call times out rather than hanging; index 3 is emitted as `""` |
| `nav` | Property tests: orbit preserves pivot distance; zoom introduces no rotation; zero input is a fixed point; `R` stays orthonormal over 10⁴ random updates; non-finite input is rejected |
| `cert` | SAN carries both `IP:` and `DNS:` forms; name constraint present; leaf verifies against the CA |
| `discovery` | `Origin` is echoed; the JSON matches the observed shape byte-for-byte; the advertised port tracks `--port` |
| `device` | A test `Source` yields scripted samples; a mid-stream drop produces a clean `motion=false` and resumes |
| `protolog` | Every frame appears once, in order, with the original JSON preserved exactly |

Hardware- and browser-dependent checks are `#[ignore]`d, following the existing crate's
convention, and run explicitly.

End-to-end verification is a real Chrome against real Onshape, driven through Claude in
Chrome, with the protocol log as the evidence.

## CLI surface

```
smnld setup [--stores nss,system] [--uninstall]   generate and trust the local CA
smnld serve [--log <path>] [--port 8182]          run the daemon
smnld status                                      ports, trust state, device presence
```

`setup` prints exactly what it is about to install and where, before doing it.

## Out of scope for Stage 1

Named so they are not accidentally half-built:

- The LCD GUI (Stage 2) and button → command dispatch (Stage 3).
- Hit-test auto-pivot (`hit.lookfrom` / `hit.direction` / `hit.aperture`), `pivot.visible`,
  lock-horizon, first-person motion model.
- Multiple simultaneous viewports. The model permits several controllers per connexion;
  Onshape appears to use one, and behaviour with more is untested.
- The WAMP 2 listener. It exists on the real server but is inert (§2.5); building on it is
  explicitly warned against.
- Onshape Drawings, which is a separate application identity with its own profile.

## Questions Stage 1 answers

Recorded so the capture is checked for them rather than gathered twice:

1. **The matrix convention** — row vs column major in practice, and whether the driver or
   the client transposes. Protocol reference open question #2.
2. **The motion update rate** Onshape tolerates, and whether `transaction` bracketing
   changes it.
3. **How Onshape pushes its command catalogue and SVG icons.** The Stage 2 blocker.
4. Whether `settings.changed` prompts a re-read we must answer.
5. Whether index 3 of the tunnelled call is ever non-empty. Open question #3.

## Risks

- **The protocol is undocumented and unversioned.** `3DconnexionJS` is pinned inside
  Onshape's bundle; a newer one can change these shapes without notice.
- **`3DconnexionJS` is under 3Dconnexion's SDK licence.** Reading it to interoperate is
  fine; vendoring it is not. It stays in `harvest/` as reference only.
- **A trusted local CA is a real security surface.** The name constraint bounds it to
  `127.51.68.120`, which is strictly tighter than 3Dconnexion's own unconstrained CA, and
  `smnld setup --uninstall` removes it from every store it was added to. Installing
  system-wide, as chosen here, widens the blast radius to every user and CLI tool on the
  machine; the constraint and the uninstall path are what keep that bounded.
