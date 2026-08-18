# iClone — SpaceMouse Enterprise bindings

Executable `iClone.exe` · config `ID_iClone`
Resolved from 5 file(s): `iClone.xml`, `AppDefCfg_S80_Navlib.xml`, `AppDefCfg.xml`, `SharedCfg.xml`, `Base.xml`

2 bank(s). A bank is a mode the application switches between, not a fallback.

## Default

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `V3DCMD_VIEW_FIT` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `AppCommand_ICLightqtCreateSpotLight` | Spot Light | embedded |
| `V3DK_BOTTOM` | 1D/3 long | `AppCommand_ICLightqtCreatePointLight` | Point Light | embedded |
| `V3DK_RIGHT` | 1C/5 | `AppCommand_ICMotionLayerqtActiveBlendWeightAction` | Active Blend Weight | embedded |
| `V3DK_LEFT` | 1D/5 long | `AppCommand_ICMotionLayerqtDeactiveBlendWeightAction` | Deactive Blend Weight | embedded |
| `V3DK_FRONT` | 1C/6 | `Macro_Undo` | Undo | — |
| `V3DK_BACK` | 1D/6 long | `Macro_Redo` | Redo | — |
| `V3DK_ROLL_CW` | 1C/9 | `Macro_Copy` | Copy | — |
| `V3DK_ROLL_CCW` | 1D/9 long | `Macro_Paste` | Paste | — |
| `V3DK_ISO1` | 1C/11 | `AppCommand_ICMotionLayerqtToggleMirrorControlAction` | Toggle Mirror Control | — |
| `V3DK_ISO2` | 1D/11 long | `AppCommand_ICCameraqtViewFaceAction` | Face | — |
| `V3DK_1` | 1C/13 | `AppCommand_ICMotionqtShowMotionLayerAction` | Edit Animation Layer | — |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_ICTimelineUIqtBreakAction` | Break | — |
| `V3DK_3` | 1C/15 | `AppCommand_ICTimelineUIqtAddKeyAction` | Add Key | — |
| `V3DK_4` | 1C/16 | `AppCommand_ICMotionqtFaceKeyAction` | Face Key | — |
| `V3DK_5` | 1C/17 | `AppCommand_ICTimelineUIGlobalqtAnimationLayerAction` | Animation Layer | — |
| `V3DK_6` | 1C/18 | `AppCommand_ICContentManager2qtContentManager2WindowAction` | Content Manager | — |
| `V3DK_7` | 1C/19 | `AppCommand_ICBasicsWorkingAreaqtMoveAction` | Move | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_ICBasicsWorkingAreaqtRotateAction` | Rotate | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_ICBasicsWorkingAreaqtScaleAction` | Scale | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_ICMotionqtRunFacePuppetAction` | Face Puppet | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_ICMotionqtMotionPuppetAction` | Motion Puppet | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_ICTimelineUIqtTimelineWindowAction` | Timeline | — |
| `V3DK_ESC` | 1C/23 | `KB_Esc` | Esc Key | [driver_images:KB_Esc.png] |
| `V3DK_ALT` | 1C/24 | `KB_Alt` | Alt Key | [driver_images:KB_Alt.png] |
| `V3DK_SHIFT` | 1C/25 | `KB_Shift` | Shift Key | [driver_images:KB_Shift.png] |
| `V3DK_CTRL` | 1C/26 | `KB_Ctrl` | Ctrl Key | [driver_images:KB_Ctrl.png] |
| `V3DK_ROTATE` | 1C/27 | `Driver_ToggleRotations` | Rotation On/Off | [driver_images:Driver_ToggleRotations.png] |
| `V3DK_ENTER` | 1C/36 | `KB_Enter` | Enter Key | [driver_images:KB_Enter.png] |
| `V3DK_DELETE` | 1C/37 | `KB_Delete` | Delete Key | — |
| `V3DK_VIEW_1` | 1C/103 | `AppCommand_ICTimelineUIqtOpenMotionTrackAction` | Show Motion Track | — |
| `V3DK_SAVE_VIEW_1` | 1D/103 long | `AppCommand_ICTimelineUIqtOpenExpressionTrackAction` | Show Expression Track | — |
| `V3DK_VIEW_2` | 1C/104 | `AppCommand_ICCameraqtSwitchToNextCamera` | Next Camera | embedded |
| `V3DK_SAVE_VIEW_2` | 1D/104 long | `AppCommand_ICCameraqtSwitchToPreviousCamera` | Previous Camera | embedded |
| `V3DK_VIEW_3` | 1C/105 | `AppCommand_ICCameraqtSwitchPreviewCustomCameraHotkey` | Preview / Custom Camera Switch | embedded |
| `V3DK_SAVE_VIEW_3` | 1D/105 long | `AppCommand_ICCameraqtMenuAddCameraAction` | Linear Camera | — |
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

