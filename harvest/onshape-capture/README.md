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
| `icons/` | **Three** representative SVGs only. |

## Why only three icons

Onshape pushed 296 SVGs. They are Onshape's artwork, and the same rule this repository
applies to `3DconnexionJS-0.6.0.js` applies here: read it to interoperate, do not vendor
it. Three are kept as format evidence — enough to write a renderer against. The full set is
re-capturable at any time by running `smnld serve --log <path>` and opening a document, so
nothing is lost by not storing it.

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
