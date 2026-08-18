# PrusaSlicer — SpaceMouse Enterprise bindings

Executable `prusa-slicer\.exe` · config `ID_PrusaSlicer`
Resolved from 4 file(s): `prusa-slicer.xml`, `AppDefCfg.xml`, `SharedCfg.xml`, `Base.xml`

2 bank(s). A bank is a mode the application switches between, not a fallback.

## Default

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `Macro_a71b4433-82c8-48ef-9a52-370a161b6a60` | FIT | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `Macro_68842f62-6972-400f-817d-6218c5252e0b` | Top | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `Macro_5c144578-d3f4-48ac-8cc6-085c6dc43a66` | Bottom | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `Macro_e9132daf-49ac-481d-bb11-b85d69a7857b` | Right | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `Macro_2814c79f-98ef-4799-b172-16e419405610` | Left | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `Macro_29e0cf1a-1266-4c39-a027-1eb50926c98e` | Front | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `Macro_fa1c7b7a-2a32-479b-8345-e1ae088a93da` | Back | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DK_ROLL_CW` | Roll + | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DK_ROLL_CCW` | Roll - | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `Macro_80fbd42c-a7a4-42a1-ae48-45b572c4d0c3` | ISO | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DK_ISO2` | ISO2 | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `Macro_dcb009d8-fc94-4bae-a276-1d3908d77d78` | Move | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `Macro_fadef152-a834-4b15-9db4-ac5338d0258e` | Scale | embedded |
| `V3DK_3` | 1C/15 | `Macro_c44c2d57-6912-4654-b26b-982acc166fa5` | Rotate | embedded |
| `V3DK_4` | 1C/16 | `Macro_8d34c2b4-d507-4191-a589-b31aa0b02f86` | Place on face | embedded |
| `V3DK_5` | 1C/17 | `Macro_cf9439a1-f187-49e9-91cd-22f43f455e5a` | Paint-on supports | embedded |
| `V3DK_6` | 1C/18 | `Macro_5457c64f-9a4a-46ab-9d5d-e91dbfd05a05` | Slice | embedded |
| `V3DK_7` | 1C/19 | `Macro_ce82d208-abe7-4e47-a21b-93fb47948805` | Add | embedded |
| `V3DK_8` | 1C/20 | `Macro_0f85f99b-5c50-4a92-91e3-0a54f3000a40` | Export G-code | embedded |
| `V3DK_9` | 1C/21 | `Macro_98dadc17-6e83-4599-9bd3-1c002d4bbc9b` | Undo | embedded |
| `V3DK_10` | 1C/22 | `Macro_fe1856ef-d72d-4b8a-a92f-7d29b04323c3` | Redo | embedded |
| `V3DK_11` | 1C/77 | `Macro_92f25902-3c46-4fa6-86a7-aa2666b651f9` | Arrange | embedded |
| `V3DK_12` | 1C/78 | `Macro_9cedd6e8-7172-47c0-87d6-9d9499db612f` | Delete All | embedded |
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

