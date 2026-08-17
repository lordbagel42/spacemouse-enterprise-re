# How Onshape talks to 3DxWare on Windows

Onshape runs in a browser, so it cannot open the SpaceMouse's HID interface. Instead
3DxWare runs a small local HTTPS/WebSocket server, **3DxNLServer**, and the Onshape page
connects to it over the loopback interface. This document describes that link as observed
on a real install, and what it would take to reimplement the server side on Linux.

Companion documents: [SpaceMouse-Enterprise-Protocol.md](SpaceMouse-Enterprise-Protocol.md)
for the USB/HID and LCD layer, [RUNBOOK.md](RUNBOOK.md) for the shim.

**Measured on:** Windows 11 Pro 26200, 3DxWare 10.8.x, driver 17.9.13.2949,
`3DxNLServer.exe` reporting `Nl-Proxy v1.5.0.21893`, SpaceMouse Enterprise `256f:c633`,
Chrome, `cad.onshape.com` (build 1.219.86205), 2026-08-16.

Everything in [§2](#2-transport)–[§4](#4-the-side-channel) was verified directly against
that install unless a line says otherwise. [§5](#5-implementing-this-on-linux) is design,
not observation, and is marked as such.

---

## 1. Topology

```
   Onshape page (cad.onshape.com)
        |  3DconnexionJS 0.6.0, bundled into Onshape's own JS
        |
        |  wss://127.51.68.120:8182   WAMP v1 over TLS
        v
   3DxNLServer.exe            "Nl-Proxy", x86, its own process
        |
        |  internal 3Dconnexion IPC (not examined here)
        v
   3DxService.exe             profiles, button banks, the LCD
        |
        |  USB HID + WinUSB vendor interface
        v
   SpaceMouse Enterprise
```

Two things follow from this shape and both matter:

- **To 3DxService, the application in focus is `3DxNLServer.exe`, not the browser.** The
  profile is selected by the *reported application name* that NLServer passes along, which
  is why `3DxServiceState.xml` reads `app='Onshape' exe='3dxnlserver.exe'`. Chrome itself
  is irrelevant; a second browser would look identical.
- **A Drawing is a different application, not a different mode.** Onshape reports
  `Onshape` for Part Studios and Assemblies and `Onshape Drawings` for drawings, each with
  its own profile and its own `navlib\*.user.config`. Part Studio vs Assembly *is* a mode
  (see [§4.2](#42-actionset-is-the-button-bank-is-the-lcd-mode)); Drawing is not.

---

## 2. Transport

### 2.1 The loopback address

Everything is served on **`127.51.68.120`**, not `127.0.0.1`. The last three octets are
ASCII:

```
51 = '3'    68 = 'D'    120 = 'x'      ->  127.'3' 'D' 'x'
```

Any address in `127.0.0.0/8` is loopback on both Windows and Linux, so this is a free way
to get a stable, unambiguous name that will not collide with whatever else the user has on
`127.0.0.1`. It is hardcoded in the client as `this.host = "127.51.68.120"`.

### 2.2 TLS, and the part that actually matters

Onshape is served over HTTPS, so the browser will not open a `ws://` connection or an
`http://` XHR from that page — mixed content is blocked, and there is no exception for
loopback in this direction. Both endpoints are therefore TLS, which raises the real
problem: **what certificate can a localhost server present that a browser will accept?**

3Dconnexion's answer is to become a trust anchor on the machine at install time:

```
leaf    C=MO, S=Monaco, L=Monaco, O=3Dconnexion SAM,
        CN=3Dconnexion NL Server (auto-generated)
        SAN: IP Address=127.51.68.120, DNS Name=127.51.68.120
        validity 2026-06-02 .. 2028-06-01   (2 years)
        SHA-1 735209948EAF0D7789D9DFDC94DB19A6A8C1AA90

issuer  C=MO, S=Monaco, L=Monaco, O=3Dconnexion SAM,
        CN=3Dconnexion CA (auto-generated)
        SHA-1 96DE786421C1C3BE876B11923ECD05F99F8575B4
```

The CA is installed into **`LocalMachine\Root`** *and* `CurrentUser\Root` — the Windows
Trusted Root store. Chrome and Edge use that store, so `wss://127.51.68.120:8182` validates
cleanly with no browser configuration, no extension, and no user prompt.

"(auto-generated)" is literal: the key pair is generated on the machine at install time,
not shipped. Two machines have different CAs. That is the right call — a shipped private
key in a globally-trusted CA would be a catastrophe — but note what it means locally: a
CA capable of signing for *any* name is present in the root store, and its private key
lives on that machine. The leaf is constrained to `127.51.68.120` by its SAN; the CA is
not constrained by a name constraint extension.

TLS 1.2 was negotiated on both ports. TLS 1.3 was not offered by this build.

### 2.3 Discovery: port 8181

The client first makes a plain XHR:

```http
GET /3dconnexion/nlproxy HTTP/1.1
Host: 127.51.68.120:8181
Accept: application/json; charset=utf-8
```

```http
HTTP/1.1 200 OK
Server: 3DxNLServer
Access-Control-Allow-Origin: https://cad.onshape.com
Content-Type: application/json; charset=utf-8
Cache-Control: no-cache
X-Content-Type-Options: nosniff

{ "port" : 8182, "version" : "1.5.0.21893" }
```

`8181` is the well-known port (`this.defport = 8181` in the client); the WebSocket port is
whatever this response says. An implementation must serve this endpoint, but is free to
choose any port for the socket itself.

Two observations:

- **`Access-Control-Allow-Origin` is reflected, not allowlisted.** Sending
  `Origin: https://evil.example.com` returns that value back. Any origin the user visits
  can therefore enumerate the endpoint, learn the driver version, and open a session. The
  session grants motion data and the ability to drive the app's own view — read as: any
  web page you visit can tell whether you own a SpaceMouse. Worth knowing; not something
  this document proposes to change.
- **8181 is not always bound.** During this work it was listening, then stopped while 8182
  stayed up and Chrome's existing session kept working, then was listening again later.
  Clients that already know the port do not need it. Do not treat a closed 8181 as "the
  driver is down". Cause not established — see [§7](#7-open-questions).
- **8182 answers this endpoint too.** A plain `GET /3dconnexion/nlproxy` on 8182 returns
  the same JSON; it is only the presence of `Upgrade: websocket` that routes a request to
  the WebSocket handler. So the two ports are not "HTTP port" and "WebSocket port" — 8182
  is both, and 8181 is a discovery-only front door. A reimplementation can collapse them
  onto one port, but must still bind 8181 because that is what the client asks first.

### 2.4 3DxNLServer can be crashed by a local client

**Observed, and worth knowing before you probe anything.** During this work `3DxNLServer.exe`
died with an access violation:

```
The instruction at 0x00000000054D9AD3A referenced memory at 0x0000000004370008.
The memory could not be written.
```

It did not restart itself. The process was gone, both ports were unbound, and Onshape
stopped connecting entirely — the browser has nothing to fall back to.

**The trigger is killing 3DxService**, not anything on the wire. Two crashes were captured
in the Windows Application log, and both land 20–25 s after 3DxService was force-stopped as
part of the LCD handover:

```
11:39:34  3DxService killed (handover)
11:39:37  3DxService restarted
11:39:54  Faulting application name: 3DxNLServer.exe, version 1.5.25282.21893
```

An initial guess that probing caused it — malformed frames, or sessions abandoned without
`3dx_rpc:delete` — was wrong, and the event log is what corrected it. NLServer evidently
holds an IPC channel to 3DxService and does not survive the service disappearing from under
it. Restarting 3DxService does **not** bring NLServer back, so browser CAD stays dead
through a full browser restart: the thing it connects to no longer exists.

Anything that stops 3DxService therefore has to put NLServer back afterwards. `SmeApp.cs`
snapshots the running `3Dx*` helpers before the handover and restarts any that are missing,
on a timer, because the fault lands well after the restart rather than during it.

Two further consequences:

- **Recovery is simply to start it again.** Nothing else needs restarting, and no
  configuration is lost:

  ```powershell
  Start-Process 'C:\Program Files (x86)\3Dconnexion\3DxWare\3DxNLServer\bin\3DxNLServer.exe'
  ```

  Then reload the CAD tab. `tools\nlprobe.ps1` confirms the ports are back.

- **It fails silently from the user's side.** Nothing in the browser says the local server
  is gone; Onshape simply stops responding to the puck. Reloading the tab and restarting
  the browser both look like they should help and neither does.

`tools\nlclient.ps1` still sends `3dx_rpc:delete` in a `finally` block and `nlprobe.ps1`
still never opens a WAMP session — cheap hygiene, and worth keeping — but neither was the
cause here.

### 2.5 The WebSocket, and which WAMP

Port 8182 is a WebSocket endpoint. Offering no subprotocol is rejected:

```http
HTTP/1.1 400 Bad Request
Server: 3DxNLServer
No valid sub-protocol was offered. This server implements wamp.2.json
```

That error message is **misleading**. The server accepts both:

| `Sec-WebSocket-Protocol` offered | Result |
|---|---|
| `wamp` | `101`, negotiated `wamp` — **this is what Onshape uses** |
| `wamp.2.json` | `101`, negotiated `wamp.2.json` |
| `wamp.json`, `wamp.2.msgpack` | `400` |

`wamp` is WAMP **version 1** (Autobahn's original protocol), and it is the one that
carries the 3Dconnexion object model. Onshape ships `3DconnexionJS 0.6.0`, whose header
reads:

```
@license 3DconnexionJS
Copyright (c) 2013-2018 3Dconnexion. All rights reserved.
$Revision: 15458 $
```

and which drives an `ab.connect(...)` / `session.prefix(...)` / `session.call(...)`
Autobahn-v1 API.

Connecting with `wamp.2.json` and sending a well-formed WAMP 2 `HELLO` gets a `WELCOME`
back, but every subsequent `CALL`, `REGISTER` and `SUBSCRIBE` is **silently ignored** — no
result, no error, connection stays open. The WAMP 2 listener appears to be a shell with no
object model behind it. Anyone reimplementing a client should use `wamp`. (Malformed JSON
on either port does get a reaction: the server drops the connection without a close frame.)

The path is `/3dconnexion/3dmouse`, though the server also accepts `/` on 8182.

---

## 3. The WAMP v1 session

WAMP v1 frames are JSON arrays whose first element is a message type. The ones used here:

| ID | Name | Shape |
|---|---|---|
| 0 | `WELCOME` | `[0, sessionId, protocolVersion, serverIdent]` |
| 1 | `PREFIX` | `[1, prefix, uri]` |
| 2 | `CALL` | `[2, callId, procUri, ...args]` |
| 3 | `CALLRESULT` | `[3, callId, result]` |
| 4 | `CALLERROR` | `[4, callId, errorUri, errorDesc]` |
| 5 | `SUBSCRIBE` | `[5, topicUri]` |
| 8 | `EVENT` | `[8, topicUri, payload]` |

`callId` is a client-chosen opaque string; the server echoes it.

### 3.1 Opening

The server speaks first:

```json
[0,"bS5p2X8gs7B4Bv5f",1,"Nl-Proxy v1.5.0.21893 © 2000-2025 3Dconnexion. All rights reserved."]
```

The client then declares three CURIE prefixes. These are not decoration — every procedure
and topic name below is a CURIE that expands against them:

```json
[1,"3dx_rpc","wss://127.51.68.120/3dconnexion#"]
[1,"3dconnexion","wss://127.51.68.120/3dconnexion"]
[1,"self","https://cad.onshape.com/documents/<did>/w/<wid>/e/<eid>"]
```

Note the third: **`self:` expands to the page's own URL** (`window.location.href`). It
namespaces the callbacks the *server* makes back into the page, and it is per-document —
two Onshape tabs get different `self:` prefixes. The first two point at
`127.51.68.120` with no port, and are identifiers, not addresses; nothing dereferences
them.

### 3.2 Object lifecycle

Two objects are created in order. A **connexion** represents the client's link to the
driver; a **3dcontroller** represents one navigable viewport within it.

```json
>>> [2,"c1","3dx_rpc:create","3dconnexion:3dmouse","1.0"]
<<< [3,"c1",{"connexion":"q4DZOztF3vkeiEEa"}]
```

The version is a **bare string**, positionally. (Passing it as an object is one of the
shapes the server ignores in silence.)

```json
>>> [2,"c2","3dx_rpc:create","3dconnexion:3dcontroller","q4DZOztF3vkeiEEa",
     {"version":1.0,"name":"probe","rowMajorOrder":false}]
<<< [3,"c2",{"instance":3050919113}]
```

`connexion` is a **string**, `instance` is an **integer** — they are not interchangeable
and a parser that assumes either is quoted will break on the other. `name` is the label
the driver shows for the application; `rowMajorOrder` selects matrix convention (the
client's `nlOptions.rowMajorOrder = 2` bit, default column-major).

The client then subscribes to its controller's topic and announces focus:

```json
>>> [5,"3dconnexion:3dcontroller/3050919113"]
>>> [2,"c3","3dx_rpc:update","3dconnexion:3dcontroller/3050919113",{"focus":true}]
<<< [3,"c3",{}]
```

Focus is how the driver decides which of several connected clients receives motion; the
page sends `{"focus":false}` on blur. Teardown is
`[2,"c9","3dx_rpc:delete","3dconnexion:3dmouse/<connexion>"]`.

The four verbs are `3dx_rpc:create`, `3dx_rpc:read`, `3dx_rpc:update`, `3dx_rpc:delete`,
addressed at `3dconnexion:3dmouse`, `3dconnexion:3dcontroller`, and the instance-scoped
`3dconnexion:3dcontroller/<instance>` and `3dconnexion:3dmouse/<connexion>`.

### 3.3 The reverse channel

This is the part that is easy to get wrong. The driver needs to *read* state from the
application — where the camera is, how big the model is, what is selected — and to *write*
a new camera back. But the browser is the WebSocket client, so the driver cannot simply
call it.

The solution is to tunnel a call inside a pub/sub event. The server publishes to the
controller topic, and the payload is *itself* a WAMP-v1-shaped `CALL` array:

```json
<<< [8,"3dconnexion:3dcontroller/3050919113",
     [2,"uT8n196oDhJJuJPG","self:update","","hit.selectionOnly",false]]
```

Unpacking the inner array — indices are load-bearing, and index 3 is unused:

| Index | Meaning |
|---|---|
| 0 | `2`, i.e. `CALL` (the client checks `_MESSAGE_TYPEID_CALL`) |
| 1 | callId to echo |
| 2 | `self:read` or `self:update` |
| 3 | *(empty string in every frame observed)* |
| 4 | property name |
| 5 | value — **only present for `self:update`** |

The client replies on the main socket, not the topic:

```json
>>> [3,"uT8n196oDhJJuJPG",<value>]                          // answer to self:read
>>> [3,"uT8n196oDhJJuJPG",true]                             // ack of self:update
>>> [4,"<callId>","self:read#generic","<prop> unknown property"]   // refusal
```

Anything other than `self:read`/`self:update` is refused with
`[4, callId, "<proc>#generic", "unknown procedure"]`.

Observed live immediately after controller creation:

```
self:update  hit.selectionOnly = false
self:update  settings.changed  = 1
self:update  settings.changed  = 2
```

### 3.4 Property vocabulary

Taken verbatim from the client's dispatch tables — these are the complete sets it will
answer and accept.

**`self:read` — driver asks, application answers**

| Property | Meaning |
|---|---|
| `view.affine` | camera matrix (4×4, order per `rowMajorOrder`) |
| `view.constructionPlane` | active sketch/construction plane |
| `view.extents` | view bounding box |
| `view.fov` | field of view |
| `view.frustum` | frustum |
| `view.perspective` | perspective vs orthographic |
| `view.target` | look-at target |
| `view.rotatable` | whether rotation is currently allowed |
| `model.extents` | model bounding box — drives auto speed scaling |
| `pivot.position` | rotation pivot |
| `hit.lookat` | hit-test result |
| `selection.affine` / `selection.empty` / `selection.extents` | current selection |
| `pointer.position` | 2D pointer |
| `coordinateSystem` | application coordinate convention |
| `views.front` | what the app considers "front" |
| `frame.timingSource` / `frame.time` | frame clock |

**`self:update` — driver tells the application**

| Property | Meaning |
|---|---|
| `motion` | motion started/stopped (drives `onStartMotion`/`onStopMotion`) |
| `transaction` | begin/end a coalesced update |
| `view.affine` | **the new camera** — this is the navigation output |
| `view.extents`, `view.fov`, `view.target` | other view changes |
| `commands.activeCommand` | a button ran a command — how a keypress becomes an Onshape action |
| `pivot.position`, `pivot.visible` | pivot control |
| `hit.lookfrom`, `hit.direction`, `hit.aperture`, `hit.selectionOnly` | hit-test request |
| `selection.affine` | move the selection (object mode) |
| `events.keyPress` / `events.keyRelease` | raw button down/up |
| `settings.changed` | settings revision bumped; re-read |

Button codes arrive as integers in `events.keyPress`/`events.keyRelease`. The client
defines only two by name — `V3DK_MENU = 30` and `V3DK_FIT = 31` — matching the `V3DK_*`
numbering in the profile XML.

> **Not verified:** no motion was captured on the wire during this work. The emulated
> client reached steady state and answered the driver's `self:read` calls, but a real
> Onshape tab held focus throughout, and focus is what selects the motion recipient. The
> `view.affine` update path above is read from the client source, not observed. Anyone
> implementing this should confirm the matrix convention empirically before trusting it.

---

## 4. The side channel

The WAMP session carries navigation. It does **not** carry the application's command list
or its icons — those travel by a separate mechanism, and that mechanism is what puts
labels on the SpaceMouse Enterprise's LCD.

### 4.1 `Cfg\Ext`

While an application is connected, 3DxService maintains three files per session in
`%LOCALAPPDATA%\3Dconnexion\3DxWare\Cfg\Ext\`, named `<pid>.<syncid>.<kind>.xml`:

```
38096.407576592.commands.xml     20 KB
38096.407576592.images.xml      391 KB
38096.407576592.settings.xml      1 KB
```

All three carry the same header:

```xml
<AppInfo>
  <ExecutableName>3DxNLServer.exe</ExecutableName>
  <SyncID>1044615264</SyncID>
  <Transport>S80</Transport>
  <ProcessID>38096</ProcessID>
</AppInfo>
```

`Transport` is `S80` — the same tag that appears in the shipped profile chain as
`AppDefCfg_S80_Navlib.xml`, the default profile every navlib application inherits from.
The `SyncID` inside the file does **not** match the one in the filename; they are separate
counters.

- **`commands.xml`** — the application's entire command catalogue, grouped into
  `<ActionSet>`s. Onshape publishes `Sketch`, `Part Studio`, `Assembly` and `Default`,
  each with an `AppCmdID` and a display `Name` per command (`Part Studio-revolve` →
  "Revolve", `mate_FASTENED` → "Fastened mate"). This is what populates the assignment UI.
- **`images.xml`** — one base64 payload per `AppCmdID`. Onshape's are **SVG**, not PNG.
  160 icons in the session captured here.
- **`settings.xml`** — the live navigation settings, plus the mode (below).

These files are per-session and vanish; they cannot be reconstructed from an install
alone. `tools\dump-icons.ps1` collects them while they exist.

### 4.2 `ActionSet` is the button bank is the LCD mode

`settings.xml` ends with:

```xml
<Setting ID="ActionSet"><Value>Assembly</Value></Setting>
```

That single value is the whole mode mechanism:

```
Onshape ActionSet  ->  3DxService CurrentButtonBank  ->  profile <ButtonBank><ID>
     "Assembly"            "Assembly"                       Assembly bank
```

3DxService writes it to `<CurrentButtonBank>` in `3DxServiceState.xml`, and the profile's
matching `<ButtonBank>` decides what the twelve function keys do and what the LCD prints.
Switching from a Part Studio to an Assembly in the browser moves it within about 8
seconds, and the panel follows.

The other settings in that file are the navigation model the driver applies:
`MotionModel=Examine`, `AutoPivot`, `PivotVisibility=ShowMovingPivot`, `LockHorizon`,
`SuspendInput`, `LockTo3dviews`, `MoveObjects`, `SelectionFollower`, `FirstPersonEaseOut`,
`FloorQueryRate`, `LockSketchPlane`.

---

## 5. Implementing this on Linux

**This section is design, not observation.** Nothing here has been built or tested.

The goal is a daemon that presents the same surface to an unmodified browser, so that
`cad.onshape.com` connects to it exactly as it connects to 3DxNLServer on Windows. The
hard constraint is **no browser modification** — no extension, no userscript, no
`--ignore-certificate-errors`, no per-site flag. That rules out the userscript approach
taken by `spacenav-ws`, and it makes the certificate the first problem to solve, not the
last.

### 5.1 What has to be true

1. Something listens on `127.51.68.120:8181` (HTTPS) and a WebSocket port.
2. It presents a certificate for `127.51.68.120` that the browser already trusts.
3. It speaks WAMP v1 over the `wamp` subprotocol and implements the object model in §3.
4. It gets motion and button data from the device.
5. It answers Onshape's expectations well enough that Onshape keeps talking to it.

(1) is free — all of `127.0.0.0/8` is loopback on Linux, so binding `127.51.68.120` needs
no interface configuration or `ip addr add`. (3) and (5) are ordinary work. (4) has
existing solutions. (2) is the one worth thinking about.

### 5.2 The trust anchor

Mirror what the Windows installer does — generate locally, never ship a key:

1. At install time, generate a CA key pair **on the machine**.
2. Issue a leaf for `127.51.68.120` with both `IP:127.51.68.120` and
   `DNS:127.51.68.120` in the SAN, as 3Dconnexion does.
3. Install the CA into the trust stores the browsers actually read.

Step 3 is where Linux differs from Windows, because there is no single root store:

| Consumer | Store |
|---|---|
| Chrome / Chromium / Edge | NSS user DB: `certutil -d sql:$HOME/.pki/nssdb -A -t "C,," -n "3Dx Local CA" -i ca.pem` |
| Firefox | its own NSS DB, per profile: `~/.mozilla/firefox/<profile>/` |
| curl, most CLI tooling (Debian, Ubuntu) | `/usr/local/share/ca-certificates/` + `update-ca-certificates` |
| curl, most CLI tooling (Arch, Fedora, SUSE) | `/etc/ca-certificates/trust-source/anchors/` + `update-ca-trust` |

The last two rows are not interchangeable, and the distribution split is the easy mistake:
running Debian's `update-ca-certificates` on Arch silently does nothing useful. `smnld`
targets Arch and uses the `trust-source/anchors` path.

Note also that the system store is **not** what Chrome or Firefox read — both keep their
own NSS databases. A system-wide install therefore never removes the need for the
`certutil` line above; the two are additive, not alternatives.

This is a system trust-store operation, not a browser modification: no extension is
installed, no browser flag is set, and the browser is not patched or relaunched with
special arguments. It is the same category of action as `mkcert -install`. It is also the
step that deserves the loudest documentation, because it is genuinely security-relevant —
an unconstrained local CA is exactly the thing users should be told about rather than have
slipped past them.

**Recommended hardening over what Windows does:** add an X.509 **name constraint** to the
CA limiting it to `127.51.68.120`, so a leaked CA key cannot sign for `google.com`.
3Dconnexion's CA carries no such constraint. NSS honours name constraints, so this costs
nothing in compatibility.

Per-user installation (`$HOME/.pki/nssdb`) is preferable to system-wide: it needs no root
and limits the blast radius to one account.

### 5.3 Server responsibilities

```
GET  https://127.51.68.120:8181/3dconnexion/nlproxy
     -> {"port": <ws port>, "version": "..."}
        Access-Control-Allow-Origin: <echo the request Origin>
        Content-Type: application/json; charset=utf-8

WSS  wss://127.51.68.120:<ws port>/3dconnexion/3dmouse
     Sec-WebSocket-Protocol: wamp
```

Then implement §3: send `WELCOME`, accept `PREFIX`, implement `create`/`read`/`update`/
`delete` for `3dconnexion:3dmouse` and `3dconnexion:3dcontroller`, honour `SUBSCRIBE`, and
drive the client by publishing tunnelled `self:read` / `self:update` calls to
`3dconnexion:3dcontroller/<instance>`.

The minimum interesting loop is:

1. On `focus:true`, start polling the client: publish `self:read` for `view.affine`,
   `view.extents` and `model.extents`; collect the `[3, callId, value]` replies.
2. On device motion, integrate the six axes into the camera matrix — the navigation model
   (`Examine`, auto-pivot, speed scaled by `model.extents`) is yours to implement; this is
   the real work and it is what makes the result feel right or wrong.
3. Publish `self:update` with `view.affine` set to the new matrix.
4. On button press, publish `events.keyPress` with the `V3DK_*` code, or
   `commands.activeCommand` with an `AppCmdID` from `commands.xml` to trigger a named
   Onshape command directly.

Answer `settings.changed` and `hit.selectionOnly` (the driver sends both unprompted) and
do not error on properties you do not implement — reply `null` rather than `CALLERROR`
where the value is genuinely unknown.

### 5.4 Device input

Do **not** re-derive HID parsing. Either:

- **`spacenavd`** — the established free driver; gives 6-DOF and buttons over its own
  socket, and already handles the Enterprise's report layout; or
- **`hidraw` directly** — see [SpaceMouse-Enterprise-Protocol.md](SpaceMouse-Enterprise-Protocol.md)
  §2 for the report formats, including report `0x1C`, which is the only place the
  Enterprise's extended keys appear.

`spacenavd` is the right default. Reading `hidraw` yourself is only worth it if you also
want the LCD, which needs the WinUSB-equivalent vendor interface and is a separate problem.

### 5.5 What you do not get

Worth being explicit, because the Windows experience is more than navigation:

- **The LCD is not part of this protocol at all.** It is driven by 3DxService over the
  vendor interface from `LCDCfg.xml`. On Linux you would render it yourself; the shim in
  this repository is a working model of how.
- **Profiles, button banks and per-application assignment** are 3DxService's, not
  NLServer's. `ActionSet` in §4.2 is only a *name* Onshape publishes — deciding what
  button 7 does in Assembly mode is the driver's job, and on Linux it is yours.
- **`commands.xml` / `images.xml` are pushed by the application**, so a Linux
  implementation can capture the same catalogue and icons from a connected Onshape session
  — see `tools\dump-icons.ps1` for the shape.

### 5.6 Risks

- The protocol is **undocumented and unversioned in any public contract**. The client is
  `3DconnexionJS 0.6.0` pinned inside Onshape's bundle; if Onshape ships a newer one, the
  shapes above can change without notice.
- `3DconnexionJS` is under 3Dconnexion's SDK licence. Reading it to interoperate is one
  thing; redistributing it is another. Do not vendor it.
- The WAMP 2 listener exists but is inert. Do not build on it hoping it will be filled in.

---

## 6. How this was determined

So it can be re-run when a driver update changes something:

| Fact | Method |
|---|---|
| Ports, owning process | `Get-NetTCPConnection` filtered to the `3dx*` PIDs |
| Certificates, chain | `SslStream` handshake, `X509Certificate2`; `Cert:\*\Root` for the CA |
| CORS behaviour | raw TLS socket, hand-written `GET` with a forged `Origin` |
| Subprotocol negotiation | raw TLS socket, hand-written WebSocket upgrade, one offer per attempt |
| Discovery response | same, `GET /3dconnexion/nlproxy` |
| Procedure and property names | `strings` over `3DxNLServer.exe`, then Onshape's own bundle |
| Message shapes | `_3Dconnexion` source in `woolsthorpe.<hash>.js`, readable, only lightly minified |
| Live frames | `ClientWebSocket` with subprotocol `wamp`, full create/subscribe/focus sequence, answering `self:read` |
| Side channel | `Cfg\Ext\*.xml` while a session was live |
| Mode mapping | switching Onshape tabs and diffing `settings.xml` against `3DxServiceState.xml` |

The Onshape client is the single best reference: `_3Dconnexion` is shipped essentially
un-minified inside `woolsthorpe.<hash>.js`, comments and licence header intact. Search it
for `3dx_rpc:create`.

Everything above is reproducible from this repository:

| Tool | What it re-establishes |
|---|---|
| `tools\nlprobe.ps1` | §2 entire — ports, certificate, trust anchors, CORS, sub-protocol negotiation, discovery |
| `tools\nlclient.ps1` | §3 entire — a real WAMP v1 session through to steady state, answering `self:read` |
| `tools\pestrings.ps1` | the procedure and error URIs, from `3DxNLServer.exe` |
| `tools\dump-icons.ps1` | §4.1 — the pushed command catalogue and icons |
| `SmeShim.exe --dump-labels` | §4.2 — the `ActionSet` → bank → panel mapping |
| `harvest\3DconnexionJS-0.6.0.js` | §3.3 and §3.4 — the client, extracted from Onshape's bundle |

`nlprobe.ps1` is read-only and safe to run at any time. `nlclient.ps1` opens a real session
and takes focus, so close Onshape tabs before using it if you want to see motion.

---

## 7. Open questions

Questions 1–3 were **answered on 2026-08-17** by running
[`crates/nlserver`](crates/nlserver/README.md) — this repository's reimplementation of the
server described in §5 — against a real `cad.onshape.com` Assembly tab in an unmodified
Chrome on Arch Linux, and reading the frame log. The capture is in
[`harvest/onshape-capture/`](harvest/onshape-capture/).

1. ~~**Motion was never captured on the wire.**~~ **Answered.** Motion works, and the
   convention in §3.4 is correct as written: `view.affine` is a 16-element array, column-major
   when `rowMajorOrder` is false, and Onshape accepts it as the camera-to-world affine.
   1278 `view.affine` updates drove the camera in one session with no rejections. Onshape
   imposes no rate limit that was reachable — updates were sent as fast as the device
   produced samples, bracketed by `motion` true/false and a `transaction` pair.
2. ~~**What decides `rowMajorOrder`?**~~ **Answered.** The client passes
   `{"rowMajorOrder": false}` at controller creation and expects the *server* to honour it.
   Nothing transposes on Onshape's side; sending column-major to a controller created with
   `false` is correct.
3. ~~**Index 3 of the tunnelled call is always `""`.**~~ **Confirmed vestigial.** Every
   tunnelled call in a live session carried `""` there, and Onshape's client never read it.
   It must still be emitted — the client indexes positionally.
4. **Why does 8181 stop listening?** Still open. Not reproduced against our own server,
   which keeps both ports bound for the life of the process.
5. **The two `SyncID`s** — filename vs `<AppInfo>` — are different counters and neither's
   role is established. Windows-only; not visible on the wire.
6. **Multiple viewports.** Still open. Onshape created exactly one `3dcontroller` per tab
   in the observed session. Two tabs produce two independent *connexions*, each with one
   controller — which is why `smnld` arbitrates focus across connections, not just within
   one.

### Answered separately: how the command catalogue reaches the driver

§4.1 documents the catalogue as `Cfg\Ext\*.xml` files, because on Windows that is where it
was visible. Those files are 3DxService's rendering of it. **On the wire it is an ordinary
`3dx_rpc:update` on the controller**, carrying `commands.tree` (nested `{id, label, nodes}`)
and, in separate batches, `images` (`{id, index, type, data}` where `data` is base64 **SVG**).
`images[].id` joins to a `commands.tree` node `id`. `commands.activeSet` carries the mode and
is pushed on its own when the mode changes. Full detail and a capture:
[`harvest/onshape-capture/README.md`](harvest/onshape-capture/README.md).

This is what a Linux implementation needs in order to put Onshape's own button labels and
icons on the SpaceMouse Enterprise's LCD, and it is not derivable from an installed copy of
3DxWare — only from a live session.
