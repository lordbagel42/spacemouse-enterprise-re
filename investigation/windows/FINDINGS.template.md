# 3DxWare Windows capture — findings

> Copy this to `FINDINGS.md` and fill every section with **quoted evidence** (actual frames,
> file lines, timestamps). "Looks like" is not an answer; paste what you saw.

## Environment

- Windows version:
- 3DxWare / 3DxService version (from a profile's `<DriverVersion>`):
- Device firmware / serial (from `3DxServiceState.xml` `DeviceInfoList`):
- Chrome version; Onshape document type used (Part Studio / Assembly):
- Were the Onshape button assignments factory defaults or user-customized? (evidence:)

## A1 — Discovery

- `nlproxy.json` contents:
- WebSocket port returned:
- `Access-Control-Allow-Origin` header value:
- Any TLS caveat (did plain `curl` trust the cert without `-k`?):

## Q1 — Absolute or incremental `view.affine`? (headline)

- 5+ consecutive `view.affine` values from the slow pure-pan gesture (paste verbatim):
- Classification (absolute pose / incremental delta) and the reasoning:
- Cross-check vs SDK docs (Part E):

## Q2 — Cadence

- Timestamps of consecutive `view.affine` frames (paste):
- Median interval / Hz:
- Fixed rate, HID-rate (~62 Hz), or bursty?

## Q3 — Gesture bracketing

- Exact frame sequence from `motion`-on to `motion`-off (paste the whole short gesture):
- One transaction per update, or one spanning the gesture?

## Q4 — Convention

- `rowMajorOrder` announced by the controller (from the `create 3dcontroller` frame):
- Row- or column-major? camera-to-world or world-to-camera? (how you determined it:)

## Q5 — self:read polling

- Which properties the driver reads at gesture start, in order:
- Any mid-gesture or periodic reads (which, how often):
- Properties read that our client does NOT (`coordinateSystem`, `views.front`, `frame.*`, …):

## Q6 — Pivot / hit-test

- Hit-test frames (`hit.lookfrom`/`direction`/`aperture`/`selectionOnly`, then `hit.lookat`):
- `pivot.position` / `pivot.visible` behavior:

## Q7 — Speed / scale

- `model.extents` and `view.extents` values:
- Camera translation over ~1 s for your deflection (approx):
- Profile `<OverallScale>` and per-axis `<Scale>` (esp. Rz):

## Q8 — Button → wire-code table

| Physical key | events.keyPress code | commands.activeCommand id | nothing on wire? |
|---|---|---|---|
| Menu |  |  |  |
| Fit |  |  |  |
| 1 … 12 |  |  |  |
| Top/Left/Right/Front/Bottom/Back |  |  |  |
| Roll CW / Roll CCW |  |  |  |
| ISO1 / ISO2 |  |  |  |
| Esc / Alt / Shift / Ctrl |  |  |  |
| Rotation toggle |  |  |  |
| Enter / Delete / Tab / Space |  |  |  |
| View 1/2/3, Save-view 1/2/3 |  |  |  |

## Q9 — Extended keys

- Wire behavior of keys 11/12, View*, Save-view*, Enter, Delete, Tab, Space:
- Their profile bindings (from Cfg / profile XML):

## Q10 — Shipped Onshape defaults

- The factory Onshape button bank / command assignments (paste the ButtonBank XML):

## Cfg\Ext capture

- `settings.xml` full contents (the `MotionModel`, `AutoPivot`, `ActionSet`, etc.):
- `ActionSet` value while a Part Studio was open vs. while an Assembly was open:

## What the Linux client should change

For each question above, state whether the current Linux assumption
(see `../../Onshape-3DxWare-Protocol.md` and `crates/nlserver/README.md`) is correct, and if
not, the exact correct behaviour:

1. view.affine absolute/incremental →
2. cadence →
3. bracketing →
4. convention →
5. reads →
6. pivot →
7. speed →
8. button codes →
9. extended keys →
10. defaults →
