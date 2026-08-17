# Onshape's pushed command catalogue and icons — captured from the wire

Captured 2026-08-17 from a live `cad.onshape.com` session (an Assembly tab) connected to
`smnld`, this repository's reimplementation of 3DxNLServer. This is the side channel that
[`Onshape-3DxWare-Protocol.md`](../../Onshape-3DxWare-Protocol.md) §4.1 could only observe
indirectly on Windows, as `Cfg\Ext\*.xml` files written by 3DxService. **These are the
actual wire frames.**

| File | What it is |
|---|---|
| `commands-tree.json` | The `commands.tree` payload, keyed by `activeSet`. Both `Default` and `Assembly` were pushed in this session, 200 nodes each. |
| `images-index.json` | Every `images[]` entry with its `data` field stripped — so `id`, `index` and `type` for all 296 icons. |
| `icons/` | All **296** SVGs Onshape pushed, named by their `id`. |

## On the icons

These are Onshape's artwork, captured from a session rather than authored here. They are
committed at the repository owner's direction so the LCD renderer has the full set to work
against offline. The same caveat that governs the rest of `harvest/` applies: this
repository is private for exactly this reason, and the icons should be stripped before any
public release. They are re-capturable at any time from a live session — run
`smnld serve --log <path>` and open a document — so deleting them costs nothing but a
reconnect.

## The shape, for whoever implements the LCD

The catalogue arrives as an ordinary `3dx_rpc:update` on the controller, not as anything
special:

```json
[2, "0.mj2h9ygyio", "3dx_rpc:update", "3dconnexion:3dcontroller/56363433",
 {"commands": {"activeSet": "Default",
               "tree": {"nodes": [{"id": "Sketch", "label": "Sketch",
                                   "nodes": [{"id": "Action_Id_Sketch", "label": "Commands",
                                              "nodes": [{"id": "extrude", "label": "Extrude"},
                                                        ...]}]}]}}}]
```

Icons arrive the same way, in batches:

```json
[2, "0.p593nl4sjts", "3dx_rpc:update", "3dconnexion:3dcontroller/56363433",
 {"images": [{"id": "extrude", "index": 0, "type": 3, "data": "<base64 SVG>"}, ...]}]
```

Three facts that make this directly usable:

- **`images[].id` joins to a `commands.tree` node `id`.** All 296 image ids matched a
  command id in this capture, with no misses. That join is label + icon per command, which
  is exactly what a button tile needs.
- **`activeSet` is the mode**, and it arrives both inside a full tree push and on its own
  as `{"commands": {"activeSet": "Assembly"}}` when the mode changes. It is the same value
  §4.2 traces through `CurrentButtonBank` to the LCD's button bank on Windows.
- **`data` is base64 SVG**, not PNG — `<?xml … <svg`. A renderer needs an SVG rasteriser,
  or has to fall back to text-only tiles.

## What differed from the protocol document's assumptions

- The client announces version **`"0.6.0"`** to `3dx_rpc:create 3dconnexion:3dmouse`, and
  `{"version": 0.6}` to the controller — not the `"1.0"` §3.2 shows, which was the probe's
  own value rather than Onshape's.
- Onshape sends `{"frame": {"timingSource": 1}}` immediately after subscribing, before any
  of the above.
- `rowMajorOrder` is `false` and `name` is `"Onshape"`, as §3.2 predicted.
