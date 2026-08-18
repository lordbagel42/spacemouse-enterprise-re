# Fusion Electronics — SpaceMouse Enterprise bindings

Executable `Fusion360\.exe` · config `ID_STR_FUSION360_ELECTRONICS`
Resolved from 5 file(s): `Fusion360_Electronics.xml`, `AppDefCfg_S80_Navlib.xml`, `AppDefCfg.xml`, `SharedCfg.xml`, `Base.xml`

25 bank(s). A bank is a mode the application switches between, not a fallback.

## BoardLayoutEnvironementEaglePcbDesign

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
| `V3DK_1` | 1C/13 | `AppCommand_SwitchSchDocCmd` | Schematic | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_01f84152-9174-4829-a4a9-ef15e8f4602b` | Route & Draw RM | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::ManualRoute` | Route Manual | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::ToggleAddPanel` | Place Components | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::BoardShapePolyline` | Outline Polyline | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::BoardShapeSpline` | Outline Spline | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Unroute` | Unroute | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::Pattern` | Pattern | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Switch3dPcbDocCmd` | 3D PCB | embedded |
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

## BoardLayoutEnvironementEaglePcbDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_SwitchSchDocCmd` | Schematic | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_01f84152-9174-4829-a4a9-ef15e8f4602b` | Route & Draw RM | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::ManualRoute` | Route Manual | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::ToggleAddPanel` | Place Components | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::BoardShapePolyline` | Outline Polyline | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::BoardShapeSpline` | Outline Spline | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Unroute` | Unroute | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::Pattern` | Pattern | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Switch3dPcbDocCmd` | 3D PCB | embedded |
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

## BoardLayoutEnvironementEaglePcbLibrary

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
| `V3DK_1` | 1C/13 | `AppCommand_SwitchSchDocCmd` | Schematic | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_01f84152-9174-4829-a4a9-ef15e8f4602b` | Route & Draw RM | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::ManualRoute` | Route Manual | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::ToggleAddPanel` | Place Components | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::BoardShapePolyline` | Outline Polyline | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::BoardShapeSpline` | Outline Spline | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Unroute` | Unroute | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::Pattern` | Pattern | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Switch3dPcbDocCmd` | 3D PCB | embedded |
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

## BoardLayoutEnvironementEaglePcbManufacturing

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
| `V3DK_1` | 1C/13 | `AppCommand_SwitchSchDocCmd` | Schematic | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_01f84152-9174-4829-a4a9-ef15e8f4602b` | Route & Draw RM | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::ManualRoute` | Route Manual | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::ToggleAddPanel` | Place Components | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::BoardShapePolyline` | Outline Polyline | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::BoardShapeSpline` | Outline Spline | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Unroute` | Unroute | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::Pattern` | Pattern | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Switch3dPcbDocCmd` | 3D PCB | embedded |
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

## BoardLayoutEnvironementEaglePcbRulesDrcErc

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
| `V3DK_1` | 1C/13 | `AppCommand_SwitchSchDocCmd` | Schematic | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_01f84152-9174-4829-a4a9-ef15e8f4602b` | Route & Draw RM | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::ManualRoute` | Route Manual | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::ToggleAddPanel` | Place Components | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::BoardShapePolyline` | Outline Polyline | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::BoardShapeSpline` | Outline Spline | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Unroute` | Unroute | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::Pattern` | Pattern | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Switch3dPcbDocCmd` | 3D PCB | embedded |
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

## BoardLayoutEnvironementEaglePcbSimulate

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
| `V3DK_1` | 1C/13 | `AppCommand_SwitchSchDocCmd` | Schematic | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_01f84152-9174-4829-a4a9-ef15e8f4602b` | Route & Draw RM | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::ManualRoute` | Route Manual | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::ToggleAddPanel` | Place Components | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::BoardShapePolyline` | Outline Polyline | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::BoardShapeSpline` | Outline Spline | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Unroute` | Unroute | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::Pattern` | Pattern | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Switch3dPcbDocCmd` | 3D PCB | embedded |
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

## ElectronDeviceEnvironmentLbrDeviceTab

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
| `V3DK_1` | 1C/13 | `AppCommand_Electron::AddSymbol` | Add Symbol | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Electron::Package` | Add Package | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Name` | Name | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::Attribute` | Attribute | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::AddSimModel` | Add Spice Model | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::RemoveSimModel` | Remove Spice Model | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Display` | Display Layers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::LayerIncrement` | Next Layer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::LayerDecrement` | Previous Layer | embedded |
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

## ElectronDeviceEnvironmentLbrDocumentTab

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
| `V3DK_1` | 1C/13 | `AppCommand_Electron::AddSymbol` | Add Symbol | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Electron::Package` | Add Package | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Name` | Name | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::Attribute` | Attribute | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::AddSimModel` | Add Spice Model | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::RemoveSimModel` | Remove Spice Model | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Display` | Display Layers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::LayerIncrement` | Next Layer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::LayerDecrement` | Previous Layer | embedded |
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

## ElectronDeviceEnvironmentLbrManagementTab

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
| `V3DK_1` | 1C/13 | `AppCommand_Electron::AddSymbol` | Add Symbol | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Electron::Package` | Add Package | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Name` | Name | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::Attribute` | Attribute | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::AddSimModel` | Add Spice Model | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::RemoveSimModel` | Remove Spice Model | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Display` | Display Layers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::LayerIncrement` | Next Layer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::LayerDecrement` | Previous Layer | embedded |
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

## ElectronEmptyLbrEnvironmentLbrDocumentTab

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
| `V3DK_1` | 1C/13 | `AppCommand_Electron::NewDevice` | New Component | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Electron::NewSymbol` | New Symbol | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::NewPackage` | New Footprint | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::NewPackage` | New Footprint | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::LibraryManager` | Open Library Manager | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::CreateLibrary` | Push changes to managed library on library.io | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_Electron::ImportComponents` | Import Components | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::ImportSymbols` | Import Symbols | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::ImportFootprints` | Import Footprints | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Display` | Display Layers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::LayerIncrement` | Next Layer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::LayerDecrement` | Previous Layer | embedded |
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

## ElectronEmptyLbrEnvironmentLbrEmptyTab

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
| `V3DK_1` | 1C/13 | `AppCommand_Electron::NewDevice` | New Component | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Electron::NewSymbol` | New Symbol | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::NewPackage` | New Footprint | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::NewPackage` | New Footprint | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::LibraryManager` | Open Library Manager | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::CreateLibrary` | Push changes to managed library on library.io | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_Electron::ImportComponents` | Import Components | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::ImportSymbols` | Import Symbols | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::ImportFootprints` | Import Footprints | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Display` | Display Layers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::LayerIncrement` | Next Layer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::LayerDecrement` | Previous Layer | embedded |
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

## ElectronEmptyLbrEnvironmentLbrManagementTab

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
| `V3DK_1` | 1C/13 | `AppCommand_Electron::NewDevice` | New Component | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Electron::NewSymbol` | New Symbol | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::NewPackage` | New Footprint | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::NewPackage` | New Footprint | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::LibraryManager` | Open Library Manager | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::CreateLibrary` | Push changes to managed library on library.io | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_Electron::ImportComponents` | Import Components | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::ImportSymbols` | Import Symbols | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::ImportFootprints` | Import Footprints | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Display` | Display Layers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::LayerIncrement` | Next Layer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::LayerDecrement` | Previous Layer | embedded |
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

## ElectronFootprintEnvironmentLbrDocumentTab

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
| `V3DK_1` | 1C/13 | `AppCommand_Electron::Smd` | SMD Pad | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Electron::Line` | Line | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Name` | Name | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::AddText` | Text | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::Miter` | Miter | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::Split` | Split | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Display` | Display Layers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::LayerIncrement` | Next Layer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::LayerDecrement` | Previous Layer | embedded |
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

## ElectronFootprintEnvironmentLbrFootprintTab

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
| `V3DK_1` | 1C/13 | `AppCommand_Electron::Smd` | SMD Pad | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Electron::Line` | Line | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Name` | Name | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::AddText` | Text | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::Miter` | Miter | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::Split` | Split | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Display` | Display Layers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::LayerIncrement` | Next Layer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::LayerDecrement` | Previous Layer | embedded |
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

## ElectronFootprintEnvironmentLbrManagementTab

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
| `V3DK_1` | 1C/13 | `AppCommand_Electron::Smd` | SMD Pad | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Electron::Line` | Line | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Name` | Name | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::AddText` | Text | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::Miter` | Miter | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::Split` | Split | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Display` | Display Layers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::LayerIncrement` | Next Layer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::LayerDecrement` | Previous Layer | embedded |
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

## ElectronSymbolEnvironmentLbrDocumentTab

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
| `V3DK_1` | 1C/13 | `AppCommand_Electron::Pin` | Pin | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Electron::Line` | Line | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Name` | Name | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::AddText` | Text | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::Miter` | Miter | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::Split` | Split | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Display` | Display Layers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::LayerIncrement` | Next Layer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::LayerDecrement` | Previous Layer | embedded |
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

## ElectronSymbolEnvironmentLbrManagementTab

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
| `V3DK_1` | 1C/13 | `AppCommand_Electron::Pin` | Pin | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Electron::Line` | Line | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Name` | Name | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::AddText` | Text | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::Miter` | Miter | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::Split` | Split | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Display` | Display Layers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::LayerIncrement` | Next Layer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::LayerDecrement` | Previous Layer | embedded |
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

## ElectronSymbolEnvironmentLbrSymbolTab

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
| `V3DK_1` | 1C/13 | `AppCommand_Electron::Pin` | Pin | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Electron::Line` | Line | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Name` | Name | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::AddText` | Text | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::Miter` | Miter | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::Split` | Split | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Display` | Display Layers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::LayerIncrement` | Next Layer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::LayerDecrement` | Previous Layer | embedded |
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

## PCBDesignEnvironementCommon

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
| `V3DK_1` | 1C/13 | `AppCommand_NewElectronSchDocumentCommand` | New Schematic | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_ReferenceToSCHCmd` | Reference a Schematic document | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_NewElectronPcbDocumentCommand` | New PCB | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_ReferenceToPCBCmd` | Reference a PCB document | embedded |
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

## SchEditorEnvironementEagleSchDesign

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
| `V3DK_1` | 1C/13 | `AppCommand_SwitchPcbDocCmd` | 2D PCB | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_0d2137d2-74bb-4e50-bfc6-b9fb8ea4ba00` | Connect & Draw RM | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Net` | Net | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::ToggleAddPanel` | Place Components | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::InsertSch` | Insert Schematic | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::InsertDesignBlockToSch` | Insert Design Block | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Bus` | Add Bus | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::Pattern` | Pattern | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::Simulate` | Simulate | embedded |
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

## SchEditorEnvironementEagleSchDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_SwitchPcbDocCmd` | 2D PCB | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_0d2137d2-74bb-4e50-bfc6-b9fb8ea4ba00` | Connect & Draw RM | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Net` | Net | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::ToggleAddPanel` | Place Components | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::InsertSch` | Insert Schematic | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::InsertDesignBlockToSch` | Insert Design Block | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Bus` | Add Bus | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::Pattern` | Pattern | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::Simulate` | Simulate | embedded |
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

## SchEditorEnvironementEagleSchLibrary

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
| `V3DK_1` | 1C/13 | `AppCommand_SwitchPcbDocCmd` | 2D PCB | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_0d2137d2-74bb-4e50-bfc6-b9fb8ea4ba00` | Connect & Draw RM | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Net` | Net | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::ToggleAddPanel` | Place Components | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::InsertSch` | Insert Schematic | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::InsertDesignBlockToSch` | Insert Design Block | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Bus` | Add Bus | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::Pattern` | Pattern | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::Simulate` | Simulate | embedded |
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

## SchEditorEnvironementEagleSchValidate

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
| `V3DK_1` | 1C/13 | `AppCommand_SwitchPcbDocCmd` | 2D PCB | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_0d2137d2-74bb-4e50-bfc6-b9fb8ea4ba00` | Connect & Draw RM | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_Electron::Net` | Net | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_Electron::ToggleAddPanel` | Place Components | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Electron::InsertSch` | Insert Schematic | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Electron::InsertDesignBlockToSch` | Insert Design Block | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_PLM360SaveCommand` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Electron::Undo` | Undo | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Electron::Redo` | Redo | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Electron::Bus` | Add Bus | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Electron::Pattern` | Pattern | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Electron::Simulate` | Simulate | embedded |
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

