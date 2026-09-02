# 3DxWare on Windows — ground-truth capture for a Claude agent

You are a Claude agent running on a **Windows** machine that has:

- 3Dconnexion **3DxWare / 3DxService** installed and running (the real driver).
- A **SpaceMouse Enterprise** (`256f:c633`) plugged in and working.
- **Google Chrome** and an **Onshape** account (a document you can open).
- Claude Code (or equivalent) with shell + file tools, and Node.js (or Bun).

This repo is a Linux reimplementation of that driver (`crates/nlserver` = the Onshape
navigation daemon `smnld`; `crates/spacemouse` = the HID/LCD driver). We have a protocol
reconstruction in [`../../Onshape-3DxWare-Protocol.md`](../../Onshape-3DxWare-Protocol.md)
and [`../../SpaceMouse-Enterprise-Protocol.md`](../../SpaceMouse-Enterprise-Protocol.md),
built without ever watching the *real* driver move an Onshape camera on the wire. Your job
is to **capture that ground truth** and answer a fixed list of questions so we can make the
Linux client behave *exactly* like Windows.

## Hard constraints

1. **No reboot.** Do not install anything that needs a reboot to take effect. In particular
   **do not install USBPcap / Wireshark USB capture** (its driver needs a reboot). Everything
   below is software-level and reboot-free.
2. **Non-destructive.** Do not uninstall, stop, or reconfigure 3DxService. Do not edit its
   profiles. Read-only, except for the throwaway Chrome debug profile you create.
3. **Bring back raw data, not just prose.** Commit the actual capture files alongside your
   written findings so we can re-derive conclusions.

## What to produce

Create these files on this branch and commit them:

```
investigation/windows/captures/nlproxy.json          # discovery response (Part A1)
investigation/windows/captures/wamp-frames.jsonl      # full WAMP frame log (Part A2/A3/B)
investigation/windows/captures/wamp-<gesture>.jsonl   # one file per scripted gesture (A3)
investigation/windows/captures/cfg-ext/               # copies of the live Cfg\Ext XML (Part C)
investigation/windows/captures/3DxServiceState.xml    # (Part C)
investigation/windows/captures/*.profile.xml          # relevant profiles (Part C)
investigation/windows/captures/sdk-notes/             # navlib/SI SDK doc excerpts (Part E)
investigation/windows/FINDINGS.md                     # answers to the checklist (fill the template)
```

`FINDINGS.md` is the deliverable that matters most. A filled-in template is at
[`FINDINGS.template.md`](FINDINGS.template.md) — copy it to `FINDINGS.md` and answer every
question with evidence (quote the exact frames / file lines you saw).

---

## The questions to answer (why we are doing this)

The Linux client currently makes these assumptions. **Confirm or refute each with captured
evidence.** These are the whole point of the exercise.

1. **Is `view.affine` absolute or incremental?** We send the *full new camera matrix* every
   update (absolute), because `harvest/3DconnexionJS-0.6.0.js` appears to *set* the camera
   from it. The user suspects it should be incremental (deltas). **Settle it:** during a slow,
   steady, single-axis gesture, are consecutive `view.affine` values full world poses that
   drift smoothly, or small near-identity deltas? (See A3 — this is the headline question.)
2. **At what cadence does the real driver push `view.affine`?** We emit at a fixed
   `--motion-hz` (default 125, service uses 1000) off a steady integrator. What does Windows
   actually do — fixed rate? one-per-HID-report (~62 Hz)? bursty? Record inter-frame
   timestamps.
3. **How is a gesture bracketed?** We send `motion=true` … `transaction 1` … updates …
   `transaction 0` … `motion=false`. Confirm the exact open/close sequence and whether each
   `view.affine` is wrapped in its own transaction or one spans the gesture.
4. **`rowMajorOrder`** — what value does the controller announce, and is the 16-element
   `view.affine` row- or column-major, camera-to-world or world-to-camera?
5. **Which `self:read` properties does the driver poll, and how often?** We read `view.affine`,
   `view.extents`, `model.extents`, `view.target`, `view.perspective` at gesture start. Does
   Windows re-read every gesture? mid-gesture? poll `pivot.position`, `hit.lookat`,
   `coordinateSystem`, `views.front`, `frame.*`?
6. **Pivot / hit-test.** Do gestures issue `hit.lookfrom`/`hit.direction`/`hit.aperture`/
   `hit.selectionOnly` then read `hit.lookat`? What `pivot.visible` behavior?
7. **Speed scaling.** Capture `model.extents`/`view.extents` values and the resulting
   translation/zoom magnitudes for a known deflection, so we can match the speed curve. Note
   the profile's `OverallScale` and any per-axis `Scale` (esp. `Rz`).
8. **Full button → wire-code table.** For **every** physical button, capture the
   `events.keyPress`/`events.keyRelease` integer sent on the wire. Our map is unverified past
   `V3DK_FIT=31`/`V3DK_MENU=30`; the numbered keys go via `commands.activeCommand` not
   keyPress — confirm. **This is what fixes keybindings.**
9. **Extended keys** (keys 11/12, View 1/2/3, Save-view 1/2/3, Enter, Delete, Tab, Space):
   what do they send on the wire, and (Part C) what does the profile bind them to?
10. **Shipped Onshape defaults.** What button bank / command assignments does 3Dconnexion ship
    for Onshape out of the box (not a user's edits)?

---

## Part A — Capture the WAMP WebSocket (the core)

Onshape talks to the driver over a **TLS WebSocket on the loopback** address
`127.51.68.120` (last three octets are ASCII `3`,`D`,`x`). Discovery is HTTPS on `8181`; the
WebSocket is on the port that discovery returns (observed `8182`), subprotocol `wamp`. The CA
that signs the localhost cert is already in this machine's trust store (the installer put it
there), so Chrome trusts it and `curl` will too.

### A1. Discovery response

```powershell
curl.exe -s "https://127.51.68.120:8181/3dconnexion/nlproxy" -H "Origin: https://cad.onshape.com" -o investigation\windows\captures\nlproxy.json
type investigation\windows\captures\nlproxy.json
```

Record the returned `{ "port": …, "version": … }` and the response headers (esp.
`Access-Control-Allow-Origin`). If `curl` rejects the cert, add `--ssl-no-revoke`; only add
`-k` as a last resort and say so in FINDINGS (it means the CA is not where we expect).

### A2. Attach to Chrome and log frames (no reboot, no proxy)

Chrome DevTools sees every WebSocket frame, including `wss://` to loopback. Drive it over the
DevTools Protocol so the log is complete and timestamped.

1. Close all Chrome windows, then launch a **dedicated** debug instance with a throwaway
   profile (so you never touch the user's real profile):

   ```powershell
   & "C:\Program Files\Google\Chrome\Application\chrome.exe" `
     --remote-debugging-port=9222 `
     --user-data-dir="$env:TEMP\onshape-cdp"
   ```

2. In that window, sign in to Onshape and open a **Part Studio**. Confirm the puck already
   moves the model (it will — this is the real driver). Leave the tab focused.

3. Install the one dependency and run the capture script (committed next to this file):

   ```powershell
   cd investigation\windows
   npm init -y ; npm i chrome-remote-interface
   node capture-wamp.mjs
   ```

   It appends every 3Dconnexion WebSocket frame to `captures\wamp-frames.jsonl` as
   `{t, dir, url, payload}` where `dir` is `recv` (driver→browser) or `sent`
   (browser→driver). Leave it running for all of Part A/B, or restart it per gesture writing
   to a per-gesture file (`node capture-wamp.mjs wamp-panX.jsonl`).

If `chrome-remote-interface` cannot be installed, fall back to **manual** capture: DevTools →
Network → filter **WS** → click the `3dmouse` connection → **Messages** tab → right-click →
*Save all as HAR* (or copy the message list). Note in FINDINGS that timestamps may be coarser.

### A3. Scripted gestures — the motion model

Perform these one at a time. Before each, note the wall-clock start; after, stop ~2 s later.
Save each to its own file so frames are easy to read.

1. **Slow pure pan +X**: push the cap gently and steadily to the right for ~2 s, release.
2. **Slow pure yaw**: twist about the vertical axis steadily for ~2 s.
3. **Slow pure zoom**: push straight down/in for ~2 s.
4. **Combined**: pan + twist together (tests multi-axis; the user reports multi-axis feels
   rough on Linux).

For each, from the frame log determine and record in FINDINGS:

- The **exact opening handshake**: which `self:read`s the driver issues, in order, and the
  browser's replies (`view.affine`, `model.extents`, etc. — copy the actual values).
- Whether the driver sends `motion` true, a `transaction` open, then `view.affine` updates,
  then `transaction` close, then `motion` false — and whether each update is its own
  transaction.
- The `view.affine` sequence: paste **5+ consecutive matrices** verbatim. Classify:
  **absolute** (each is a full camera-to-world pose, values large/world-scale, changing
  smoothly) or **incremental** (each near identity, i.e. a delta). This answers Question 1.
- **Cadence**: list the `t` timestamps of consecutive `view.affine` frames; compute the median
  interval (Hz). Is it fixed or does it track the ~62 Hz HID rate? (Question 2.)
- Any mid-gesture `self:read` (re-reading the camera or extents partway through).

### A4. Speed / scale

From gesture 1's frames, record the `model.extents` and `view.extents` values and the total
translation the camera underwent for your (rough) deflection. We want the ratio
`camera-translation-per-second : model-diagonal : deflection` so the Linux speed curve can be
matched. Also copy the active profile's `<OverallScale>` and any `<Axis><Output><Scale>` (esp.
`Rz`, which the harvested Onshape profile sets to `1.68`) from Part C.

---

## Part B — Buttons and keybindings

With the frame capture (A2) running and the Onshape tab focused:

### B1. Every button, one at a time

Press and release each physical button individually, pausing ~1 s between so the frames are
unambiguous. Narrate which physical key you pressed (Menu, Fit, the twelve function keys 1–12,
the view keys Top/Left/Right/Front/Bottom/Back, Roll CW/CCW, ISO1/ISO2, Esc, Alt, Shift, Ctrl,
the Rotation-toggle, the QuickView and CustomView keys, Enter, Delete, Tab, Space). For each,
record from the wire:

- Any `events.keyPress` / `events.keyRelease` — the **integer code** sent.
- Any `commands.activeCommand` — the **AppCmdID string** sent.
- Whether nothing is sent (button handled entirely driver-side, e.g. rotation toggle).

Produce a table **physical key → {keyPress code | activeCommand id | nothing}**. This is the
authoritative keybinding map we are missing.

### B2. Extended keys

Keys 11/12, View 1/2/3, Save-view 1/2/3, Enter, Delete, Tab, Space appear on the device only
in HID report `0x1C` (see `SpaceMouse-Enterprise-Protocol.md` §2.3/§2.5) and their code→name
mapping is **unknown** to the Linux client. Capture what each sends on the WAMP wire (B1),
**and** their profile bindings (Part C). If you can obtain the raw `0x1C` code without a reboot
(you generally cannot while 3DxService owns the device — do not fight it), note it; otherwise
the wire behavior + profile binding is enough.

### B3. Shipped defaults vs. user edits

Note whether the machine's Onshape button assignments are factory defaults or user-customized
(ask the user, or check `<LastChange>` in the profile). We want the **factory** Onshape
mapping; if this machine is customized, still record it but flag it.

---

## Part C — Config & state files (read-only, no reboot)

While an Onshape session is **live** (the ephemeral `Cfg\Ext` files exist only then), copy:

```powershell
$dst = "investigation\windows\captures"
Copy-Item "$env:LOCALAPPDATA\3Dconnexion\3DxWare\Cfg\Ext\*" "$dst\cfg-ext\" -Recurse
Copy-Item "$env:LOCALAPPDATA\3Dconnexion\3DxWare\Cfg\*.xml" "$dst\" -ErrorAction SilentlyContinue
# 3DxServiceState.xml and LCDCfg.xml locations vary by version; search:
Get-ChildItem "$env:LOCALAPPDATA\3Dconnexion" -Recurse -Include 3DxServiceState.xml,LCDCfg.xml,*.profile.xml,*Navlib*.xml |
  Copy-Item -Destination $dst
```

The `Cfg\Ext\<pid>.<syncid>.{commands,images,settings}.xml` triple is the application's command
catalogue, icons, and live navigation settings (`MotionModel`, `AutoPivot`, `PivotVisibility`,
`LockHorizon`, `MoveObjects`, …, and the `ActionSet` value). Copy them **while** a Part Studio,
then an Assembly, are open, and note the `ActionSet` value in each — that is how the mode/LCD
follows the tab. Redact nothing; these are the exact inputs the Linux driver must reproduce.

---

## Part D — HID rate (only if reboot-free)

The definitive device report rate/format needs a USB capture, but USBPcap needs a reboot —
**skip it.** Instead:

- Treat the **`view.affine` cadence** from A3 as the effective motion rate the app receives.
- Record the endpoint's declared interval from Device Manager → the SpaceMouse → Details →
  *"Bus relations"*/USB descriptors if visible, or from the 3Dconnexion SDK docs (Part E). The
  Linux side already reads `bInterval = 1` (up to ~1 kHz) but sees the firmware emit ~62 Hz
  on-change; confirm the on-change rate if any 3DxWare diagnostic/log exposes it
  (`%LOCALAPPDATA%\3Dconnexion\...\Logs`, if present — copy any relevant log lines).

## Part E — SDK / navlib reference (definitive motion semantics)

If the 3Dconnexion SDK or its docs are on the machine (look under
`C:\Program Files\3Dconnexion\`, `C:\Program Files (x86)\3Dconnexion\`, and any `navlib` /
`3DxWare SDK` folder), copy the parts that state the **motion model contract** — especially
whether the camera affine the app receives is absolute (a pose) or a relative motion, the
coordinate convention, and the frame timing. `navlib`'s headers/docs describe
`motion`, `view.affine`, `transaction`, and the coordinate system precisely. Excerpt them into
`captures/sdk-notes/`. This is the authoritative answer to Question 1/3/4 to cross-check
against what you observed on the wire.

## Part F — If you are on macOS instead

The mac 3DxWare bundle has the same WAMP behaviour (capture via Chrome/Safari the same way) and
additionally ships **`3DconnexionHelper.app/Contents/Resources/en.lproj/Buttons.strings`**,
which names the `V3DK_*` indices — copy it. Note that (per `SpaceMouse-Enterprise-Protocol.md`
§2.5) the `Buttons.strings` index is a *local UI* numbering, **not** the `events.keyPress` wire
code (Onshape's `V3DK_FIT`/`V3DK_MENU` are `31`/`30`, off by 16 from that table) — so still do
Part B to get the wire codes.

---

## Handing results back

1. Copy `FINDINGS.template.md` → `FINDINGS.md` and answer every question with quoted evidence.
2. Commit the `captures/` files and `FINDINGS.md` on this branch (`investigate/windows-3dxware`)
   and push. If any capture is large, note its path and size rather than truncating it.
3. In `FINDINGS.md`, end with a short **"What the Linux client should change"** section: for
   each of the 10 questions, say whether our current assumption (linked above) is correct, and
   if not, what the exact right behaviour is.
