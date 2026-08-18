# DentalCAD — SpaceMouse Enterprise bindings

Executable `DentalCADApp\.exe` · config `ID_STR_EXOCADDENTAL`
Resolved from 4 file(s): `ExoCADDental.xml`, `AppDefCfg.xml`, `SharedCfg.xml`, `Base.xml`

2 bank(s). A bank is a mode the application switches between, not a fallback.

## Default

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | — |
| `V3DK_TOP` | 1C/3 | `V3DK_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DK_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DK_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DK_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DK_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DK_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `Macro_ExoCADDental_PageUp` | Roll model + | — |
| `V3DK_ROLL_CCW` | 1D/9 long | `Macro_ExoCADDental_PageDown` | Roll model - | — |
| `V3DK_ISO1` | 1C/11 | `V3DK_ISO1` | ISO1 | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DK_ISO2` | ISO2 | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `HIDMouse_Middle` | Set center | — |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `Macro_ExoCADDental_MeasurementTool` | Measurement tool | — |
| `V3DK_3` | 1C/15 | `Macro_ExoCADDental_DistanceTool` | Show distance | — |
| `V3DK_4` | 1C/16 | `Macro_ExoCADDental_ClipPlaneTool` | Cut view | — |
| `V3DK_5` | 1C/17 | `Macro_ExoCADDental_PageUp` | Roll model + | — |
| `V3DK_6` | 1C/18 | `Macro_ExoCADDental_PageDown` | Roll model - | — |
| `V3DK_7` | 1C/19 | `Macro_Save` | Save | — |
| `V3DK_8` | 1C/20 | `Driver_Start_Browser` | Internet | [driver_images:Driver_Start_Browser.png] |
| `V3DK_9` | 1C/21 | `Macro_TabApplication` | Cycle Apps | [driver_images:Macro_TabApplication.png] |
| `V3DK_10` | 1C/22 | `Driver_Start_FileManager` | File Explorer | [driver_images:Driver_Start_FileManager.png] |
| `V3DK_11` | 1C/77 | `Driver_Toggle_3DxNumPad` | Virtual NumPad | [driver_images:Driver_Toggle_3DxNumPad.png] |
| `V3DK_12` | 1C/78 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `Driver_Disabled` | Disabled | — |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `Driver_Disabled` | Disabled | — |
| `V3DK_VIEW_2` | 1C/104 | `Driver_Disabled` | Disabled | — |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `Driver_Disabled` | Disabled | — |
| `V3DK_VIEW_3` | 1C/105 | `Driver_Disabled` | Disabled | — |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `Driver_Disabled` | Disabled | — |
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

