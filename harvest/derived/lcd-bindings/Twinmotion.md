# Twinmotion — SpaceMouse Enterprise bindings

Executable `Twinmotion.*\.exe` · config `ID_Twinmotion`
Resolved from 4 file(s): `Twinmotion.xml`, `AppDefCfg.xml`, `SharedCfg.xml`, `Base.xml`

2 bank(s). A bank is a mode the application switches between, not a fallback.

## Default

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `AppCommand_CameraFocusSelection` | Zoom to selection | embedded |
| `V3DK_TOP` | 1C/3 | `AppCommand_ToggleTopView` | Toggle top view | embedded |
| `V3DK_BOTTOM` | 1D/3 long | `AppCommand_ToggleBottomView` | Toggle bottom view | embedded |
| `V3DK_RIGHT` | 1C/5 | `AppCommand_ToggleRightView` | Toggle right view | embedded |
| `V3DK_LEFT` | 1D/5 long | `AppCommand_ToggleLeftView` | Toggle left view | embedded |
| `V3DK_FRONT` | 1C/6 | `AppCommand_ToggleFrontView` | Toggle front view | embedded |
| `V3DK_BACK` | 1D/6 long | `AppCommand_ToggleBackView` | Toggle back view | embedded |
| `V3DK_ROLL_CW` | 1C/9 | `AppCommand_NextOrthoView` | Next ortho view | embedded |
| `V3DK_ROLL_CCW` | 1D/9 long | `AppCommand_NextOrthoView` | Next ortho view | embedded |
| `V3DK_ISO1` | 1C/11 | `AppCommand_ToggleCustomView` | Toggle custom view | embedded |
| `V3DK_ISO2` | 1D/11 long | `AppCommand_ToggleCustomView` | Toggle custom view | embedded |
| `V3DK_1` | 1C/13 | `AppCommand_MotionSpeedSlow` | Walk speed 3 | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_MotionSpeedMedium` | Cycle speed 4 | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_MotionSpeedFast` | Drive speed 5 | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_MotionSpeedVeryFast` | Fly speed 6 | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TogglePedestrianFly` | Pedestrian/drone toggle | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_BIMmotion` | Presenter/editor toggle | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_MaterialPicker` | Material picker | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_ToggleReplaceMatAndApplyObject` | Toggle material application mode | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TogglePaintEraser` | Vegetation paint | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_ShowHideHelpers` | Toggle helpers | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Undo` | Undo | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Redo` | Redo | embedded |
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

