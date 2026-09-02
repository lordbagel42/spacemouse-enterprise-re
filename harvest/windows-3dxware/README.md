# Windows 3DxWare full harvest

A near-verbatim mirror of **everything on this Windows machine related to the SpaceMouse /
3Dconnexion 3DxWare stack** — driver, per-application plugins, config, profiles, icons, UI
(QML), docs, SDK bits, logs, and registry. Collected for reverse-engineering the Linux client.

- **Captured:** 2026-09-02, from the same machine as `investigation/windows/`.
- **Device:** SpaceMouse Enterprise (VID `256f` / PID `c633`), firmware 4.42.
- **3DxWare / Nl-Proxy:** 1.5.0.21893; driver/profile tool 17.9.13.2949; TDxNavLib 0.9.26113.2949.
- **Total:** ~631 MB, 1853 files. **This is a private-repo dump; licensing is intentionally
  ignored per the repo owner, to be scrubbed/curated later.** Vendor binaries are included
  verbatim (`.exe`/`.dll`/`.pyd`), so treat everything here as 3Dconnexion's copyrighted material.

## Layout (source → here)

| Here | Source on disk |
|---|---|
| `ProgramFiles/3Dconnexion/` | `C:\Program Files\3Dconnexion\` (470 MB — full driver + all per-app plugins) |
| `ProgramFiles-x86/3Dconnexion/` | `C:\Program Files (x86)\3Dconnexion\` (122 MB — 32-bit components, demo programs) |
| `LocalAppData/3Dconnexion/` | `%LOCALAPPDATA%\3Dconnexion\` (config cache, `3DxServiceState.xml`, LCDCfg, logs) |
| `AppData-Roaming/3Dconnexion/` | `%APPDATA%\3Dconnexion\` (**user profiles**, incl. `Cfg\Onshape.xml`) |
| `ProgramData/3Dconnexion/` | `%ProgramData%\3Dconnexion\` |
| `stray/` | 3Dx integrations living **inside other apps** (see below) |
| `registry/` | `.reg` exports of the 3Dconnexion keys + `TDxInput.Device` COM class |

## `stray/` — integrations outside the 3Dconnexion roots

- `Windows/System32/TDxNavLib.dll`, `Windows/SysWOW64/TDxNavLib.dll` — the **navlib core**
  ("3Dconnexion Navigation Library" 0.9.26113.2949): the DLL that actually speaks the protocol
  apps link against.
- `ProgramData/Autodesk/ApplicationPlugins/{3DxMaya, 3DxNavisworks.bundle, 3DxStudio.bundle}/`
  — full Autodesk plugin bundles (incl. `TDx.SpaceMouse.Navigation3D.dll`, the .NET navlib wrapper).
- `ProgramData/Autodesk/Revit/Addins/<2020..2026>/3Dconnexion.Revit.addin`,
  `ProgramData/Autodesk/Inventor Addins/3Dconnexion.Inventor64.addin` — addin manifests.
- `ProgramFiles/UltiMaker Cura 5.10.1/{share/cura/plugins/3DConnexion, pynavlib}/` — **Cura's
  Python navlib binding** (`NavlibClient.py`, `pynavlib_interface.py`, `_pynavlib*.pyd/.pdb`):
  a readable reference implementation of the navlib client contract.
- `ProgramData/chocolatey-superslicer/90-3dconnexion.rules` — SuperSlicer ships Linux udev rules.
- `StartMenu/…` — 3Dconnexion shortcuts. `Temp/Onshape.navlib.log` — a fresh navlib session log.

## Notes / caveats

- Copied with `robocopy /E` (locked running-driver files still copied cleanly: 0 failed).
- **Excluded false positives** from the drive sweep (matched a broad token but unrelated):
  `C:\Windows\System32\drivers\tdx.sys` (Windows TDI network driver), SolidWorks `CATDx*` (CATIA
  data-exchange), Office `*StdXC2R*` licenses, a KiCad footprint, a ShareX screenshot. The genuine
  SolidWorks 3Dx plugin is already inside `ProgramFiles/3Dconnexion/3DxWare/3DxSolidWorks/`.
- The 3DxUnity3D plugin source and `3DconnexionJS-0.6.0.js` were already in the repo under
  `harvest/3dxware-config/`; not duplicated here.
- Highlights for RE: `**/*.qml` (the 3DxWare UI is Qt/QML — readable), `**/Cfg/*.xml` (every app's
  command catalogue + key maps), `3DxLcdApplets/` (LCD applet assets), `**/*.png` icons.
