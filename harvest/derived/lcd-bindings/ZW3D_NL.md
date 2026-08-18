# ZW3D_NavLib — SpaceMouse Enterprise bindings

Executable `zw3d\.exe` · config `ID_ZW3D_NavLib`
Resolved from 5 file(s): `ZW3D_NL.xml`, `AppDefCfg_S80_Navlib.xml`, `AppDefCfg.xml`, `SharedCfg.xml`, `Base.xml`

20 bank(s). A bank is a mode the application switches between, not a fallback.

## 0

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_$CdFileNew` | New | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_!CdFileOpen3` | Open | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_~CdMdPrjCreate` | Mold Project | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_$CdFileImport` | Import | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_$CdFileInMulti` | Multi-Import | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_~VxImportConfig` | Import Config | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_$CdWorkFolder` | Working Folder | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_$CdZwAppLm` | License Manager | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_$CdFileSeparate` | File Separate | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_$SF=UiPartTable` | Library Publisher | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_$SF=UiAppMgr` | Application Manager | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_$CdFileOpenInCAD_Top` | ZWCAD | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 1

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_$NewObj=89` | Part/Assembly | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_$NewObj=90` | Drawing Sheet | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_$NewObj=200` | CAM Plan | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_$NewObj=70` | Sketch | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_$NewObj=121` | Equation Set | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_!CdRootCopy` | Copy to File | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_!CdRootMove` | Move to File | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_!CdRootDel` | Delete | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_~CdFixDb` | Fix Objects | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_$CdFileSeparate` | File Separate | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_$CdFileImport` | Import | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_$SF=UiBrBlock` | Block Manager | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 10

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_!CdProfNew` | Sketch | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_4160bceb-d6e2-4b13-8d75-b67e70895077` | Part Create | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_61f82fa1-0ec5-4a26-a318-7a10b4e92fb7` | Part Tools | — |
| `V3DK_4` | 1C/16 | `AppCommand_!CdAllMove` | Move | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!CdAllCopy` | Copy | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_!CdScale3D` | Scale | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!FtBoolSoloAdd` | Add Shape | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_!FtBoolRm` | Remove Shape | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_!FtBoolIsect` | Intersect Shape | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 11

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_~CdEcadEditPcb` | New/Edit Board | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_f678cb09-2868-4da8-a6bc-5446c6518b3a` | ECAD Assembly Component | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_6bf43f5e-d13e-45dd-8b9c-153fc7ea9512` | ECAD Assembly Tools | — |
| `V3DK_4` | 1C/16 | `AppCommand_$SF=Ui3DBom` | 3D BOM | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!CdPlane` | Datum Plane | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_$SF=AsInqAlnStat` | Constraint Status | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!CdPartRef` | Reference | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_$CdPlayRef` | Regen Ext Ref | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_$SF=UiLinkManager` | Link Manager | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 12

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_!CdProfNew` | Sketch | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_04cba523-412b-4052-82e4-9820a2d623d4` | ECAD Part Create | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_511dfdc1-fcdd-4a09-b66a-aa80dbd877a3` | ECAD Part Tools | — |
| `V3DK_4` | 1C/16 | `AppCommand_!CdAllMove` | Move | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!CdAllCopy` | Copy | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_!CdScale3D` | Scale | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!CdSmdFold` | Fold | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_!CdSmdUnFold` | Unfold | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_!CdSmdFlat` | Flatten | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 13

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_!CdInstPart3` | Insert | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_c4ac3bdb-44b5-466f-9304-ee223110cf07` | Assembly Component | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_868a955d-209c-4485-8766-9daa5d885f52` | Assembly Tools | — |
| `V3DK_4` | 1C/16 | `AppCommand_$SF=Ui3DBom` | 3D BOM | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!CdPlane` | Datum Plane | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_$SF=AsInqAlnStat` | Constraint Status | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!CdPartRef` | Reference | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_$CdPlayRef` | Regen Ext Ref | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_$SF=UiLinkManager` | Link Manager | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 14

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_!PipLayoutPip` | Routing | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_7d46254b-f3bb-432d-b1b0-4cfd5981d895` | Pipeline Route | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_562d78ee-0efc-482c-b9f7-5feacf92037e` | Pipeline Tools | — |
| `V3DK_4` | 1C/16 | `AppCommand_$SF=UiPipBomExport` | Routing BOM | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!CdPlane` | Datum Plane | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_$SF=AsInqAlnStat` | Constraint Status | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!CdPartRef` | Reference | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_$CdPlayRef` | Regen Ext Ref | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_$SF=UiLinkManager` | Link Manager | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 15

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_~HrnPartCreate` | Create Harness | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_eee350f3-cd01-4597-bc88-5416cb4811a8` | Harness Tools | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_868a955d-209c-4485-8766-9daa5d885f52` | Assembly Tools | — |
| `V3DK_4` | 1C/16 | `AppCommand_$SF=Hrn3DBom` | Harness 3D BOM | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!CdPlane` | Datum Plane | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_$SF=AsInqAlnStat` | Constraint Status | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!CdPartRef` | Reference | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_$CdPlayRef` | Regen Ext Ref | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_$SF=UiLinkManager` | Link Manager | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 16

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_!CdProfNew` | Sketch | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_56e0d044-9aae-4e4e-adab-b308578a518b` | Harness Part Create | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_b6ddfeab-2ff9-4cd2-afd2-8cf681526451` | Harness Part Edit | — |
| `V3DK_4` | 1C/16 | `AppCommand_!CdAllMove` | Move | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!CdAllCopy` | Copy | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_!CdScale3D` | Scale | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!CdPartRef` | Reference | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_!HrnRefPort` | Port Reference | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_!HrnRefLeadPath` | Path Reference | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 17

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_!CdProfNew` | Sketch | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_4160bceb-d6e2-4b13-8d75-b67e70895077` | Part Create | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_61f82fa1-0ec5-4a26-a318-7a10b4e92fb7` | Part Tools | — |
| `V3DK_4` | 1C/16 | `AppCommand_!CdAllMove` | Move | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!CdAllCopy` | Copy | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_!CdScale3D` | Scale | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!FtBoolSoloAdd` | Add Shape | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_!FtBoolRm` | Remove Shape | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_!FtBoolIsect` | Intersect Shape | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 18

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `Macro_New` | New | — |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `Macro_Open` | Open | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_23e83443-a99a-4cf6-b108-5b1521b2cc3e` | Motion RM | — |
| `V3DK_4` | 1C/16 | `AppCommand_!CdDstAll` | Distance | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!CdInqAngAll` | Angle | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_!WrInqArc3P` | Arc | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!MotInferCrt` | Interference Check | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_!MotTrkCrt` | Motion Track | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_!MotBandAnal` | Band Analysis | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 2

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_!CdProfNew` | Sketch | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_4160bceb-d6e2-4b13-8d75-b67e70895077` | Part Create | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_61f82fa1-0ec5-4a26-a318-7a10b4e92fb7` | Part Tools | — |
| `V3DK_4` | 1C/16 | `AppCommand_!CdAllMove` | Move | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!CdAllCopy` | Copy | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_!CdScale3D` | Scale | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!FtBoolSoloAdd` | Add Shape | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_!FtBoolRm` | Remove Shape | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_!FtBoolIsect` | Intersect Shape | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 3

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_!WrSmtDraw2D` | Draw | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_4e9efc5b-e54d-4373-9231-7ddc76ea89ec` | Sketch Drawing | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_d2fbca0b-2ad5-4b16-bd9f-f9ffbfb7dba1` | Sketch Curve | — |
| `V3DK_4` | 1C/16 | `AppCommand_$CdEditParent` | Exit | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_$CdCancelExit` | Cancel | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_!DmAll3D` | Quick Dimension | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!CdBlock2DCrt` | Make Block | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_!CdBlock2DInst` | Insert Block | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_$SF=UiBrBlock` | Block Manager | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 4

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_!WrSmtDraw2D` | Draw | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_06dae007-8914-47f9-8bf6-82577b83439b` | Sheet Drawing | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_1e4924dd-0bae-461e-8610-8ab782389b1e` | Sheet Annotate | — |
| `V3DK_4` | 1C/16 | `AppCommand_!WrMdMove2D` | Move | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!WrMdCp2D` | Copy | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_!WrMdScl2D` | Scale | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!DmAll` | Dimension | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_!CdShtTextCrt` | Text | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_!WrCrHat2D` | Cross Hatch | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 6

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_~PmGeomPop(11)` | Geometry | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_aa832015-ddf3-42a6-8579-c179d12fec34` | CAM Setup | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_551b334b-39fb-451e-83a5-cefdd46ea914` | CAM Feature | — |
| `V3DK_4` | 1C/16 | `AppCommand_~PmMachShow` | Machine Manager... | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_~PmToolShow` | Tool | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_~PmClearPop(11)` | Clearances | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_~PmRSetsPop(1)` | Hole | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_~PmRSetsPop(2)` | Mill2 | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_~PmRSetsPop(3)` | Mill3 | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 7

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `Macro_New` | New | — |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `Macro_Open` | Open | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_8dbc62b4-6743-4e4e-b180-e4f071740ced` | Animation RM | — |
| `V3DK_4` | 1C/16 | `AppCommand_!CdDstAll` | Distance | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!CdInqAngAll` | Angle | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_!WrInqArc3P` | Arc | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!AnimInferCrt` | Interference | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_!AnimTrkCrt` | Motion Track | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_!AnimBandAnal` | Band Analysis | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 8

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_!AsmExpAddStep` | Add Exploded Step | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_!AsmExpViewAuto` | Auto Explode | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_!AsmExpAddTrail` | Add Exploded Trail | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_!AsmExpAutoTrail` | Auto Exploded Trail | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_!AsmExpReuse` | Reuse Exploded View | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_!AsmSwitchExp` | Exploded View Video | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_!CdPMIBalloon` | Balloon | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_!CdTextFtr` | Text | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_!CdBalloonFtr` | Text Balloon | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_!CdTblUsrCrt` | User Table | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_!CdBomTblCrt` | BOM | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_~CdKeyShot` | KeyShot | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## 9

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_!WrCrLnPoly3D` | Polyline | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_05f051eb-8d93-475f-90fc-97ec1871122c` | Sketch3D Drawing | — |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_025e9bba-95dd-4e0c-9041-d00fdf891e4f` | Sketch3D Curve | — |
| `V3DK_4` | 1C/16 | `AppCommand_$CdEditParent` | Exit | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_$CdCancelExit` | Cancel | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_!DmAll3DPrf` | Quick Dimension | embedded |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Macro_Undo` | Undo | — |
| `V3DK_9` | 1C/21 | `Macro_Redo` | Redo | — |
| `V3DK_10` | 1C/22 | `AppCommand_!CdPrf3Ref` | Reference | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_!CdPrf3RefCvt` | Unlink Reference | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_!CdPlane` | Datum Plane | embedded |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## Default

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DCMD_VIEW_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DCMD_VIEW_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DCMD_VIEW_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DCMD_VIEW_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DCMD_VIEW_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DCMD_VIEW_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DCMD_VIEW_ROLLCW` | Roll View +90 | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DCMD_VIEW_ROLLCCW` | Roll View -90 | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DCMD_VIEW_ISO1` | ISO1 View | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DCMD_VIEW_ISO2` | ISO2 View | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `Driver_Toggle_3DxNumPad` | Virtual NumPad | [driver_images:Driver_Toggle_3DxNumPad.png] |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `Driver_Start_FileManager` | File Explorer | [driver_images:Driver_Start_FileManager.png] |
| `V3DK_3` | 1C/15 | `Driver_Start_Browser` | Internet | [driver_images:Driver_Start_Browser.png] |
| `V3DK_4` | 1C/16 | `Macro_Copy` | Copy | — |
| `V3DK_5` | 1C/17 | `Macro_Cut` | Cut | — |
| `V3DK_6` | 1C/18 | `Macro_Paste` | Paste | — |
| `V3DK_7` | 1C/19 | `Macro_AlignWindowLeft` | Align Window Left | [driver_images:Macro_AlignWindowLeft.png] |
| `V3DK_8` | 1C/20 | `Macro_AlignWindowRight` | Align Window Right | [driver_images:Macro_AlignWindowRight.png] |
| `V3DK_9` | 1C/21 | `Macro_TabApplication` | Cycle Apps | [driver_images:Macro_TabApplication.png] |
| `V3DK_10` | 1C/22 | `Macro_Undo` | Undo | — |
| `V3DK_11` | 1C/77 | `Macro_Redo` | Redo | — |
| `V3DK_12` | 1C/78 | `Macro_SelectAll` | Select All | — |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `V3DCMD_VIEW_1` | 3Dconnexion V1 Restore | [driver_images:V3DCMD_VIEW_1.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `V3DCMD_SAVE_VIEW_1` | 3Dconnexion V1 Save | [driver_images:V3DCMD_SAVE_VIEW_1.png] |
| `V3DK_VIEW_2` | 1C/104 | `V3DCMD_VIEW_2` | 3Dconnexion V2 Restore | [driver_images:V3DCMD_VIEW_2.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `V3DCMD_SAVE_VIEW_2` | 3Dconnexion V2 Save | [driver_images:V3DCMD_SAVE_VIEW_2.png] |
| `V3DK_VIEW_3` | 1C/105 | `V3DCMD_VIEW_3` | 3Dconnexion V3 Restore | [driver_images:V3DCMD_VIEW_3.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `V3DCMD_SAVE_VIEW_3` | 3Dconnexion V3 Save | [driver_images:V3DCMD_SAVE_VIEW_3.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

## ID_SharedButtonBank

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_TOP` | 1C/3 | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_BOTTOM` | 1D/3 long | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_RIGHT` | 1C/5 | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_LEFT` | 1D/5 long | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_FRONT` | 1C/6 | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_BACK` | 1D/6 long | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_ROLL_CW` | 1C/9 | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_ISO1` | 1C/11 | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_ISO2` | 1D/11 long | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_1` | 1C/13 | `Macro_New` | New | — |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `Macro_Open` | Open | — |
| `V3DK_3` | 1C/15 | `Macro_Save` | Save | — |
| `V3DK_4` | 1C/16 | `Macro_Copy` | Copy | — |
| `V3DK_5` | 1C/17 | `Macro_Cut` | Cut | — |
| `V3DK_6` | 1C/18 | `Macro_Paste` | Paste | — |
| `V3DK_7` | 1C/19 | `Macro_AlignWindowLeft` | Align Window Left | [driver_images:Macro_AlignWindowLeft.png] |
| `V3DK_8` | 1C/20 | `Macro_AlignWindowRight` | Align Window Right | [driver_images:Macro_AlignWindowRight.png] |
| `V3DK_9` | 1C/21 | `Macro_TabApplication` | Cycle Apps | [driver_images:Macro_TabApplication.png] |
| `V3DK_10` | 1C/22 | `Macro_Undo` | Undo | — |
| `V3DK_11` | 1C/77 | `Macro_Redo` | Redo | — |
| `V3DK_12` | 1C/78 | `Macro_LockScreen` | Lock Screen | [driver_images:Macro_LockScreen.png] |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_VIEW_2` | 1C/104 | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_VIEW_3` | 1C/105 | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `Driver_DevNull` | — | [driver_images:Driver_GarbageCan.png] |
| `V3DK_TAB` | 1C/175 | `KB_Tab` | Tab Key | [driver_images:KB_Tab.png] |
| `V3DK_SPACE` | 1C/176 | `KB_Space` | Space Key | [driver_images:KB_Space.png] |

