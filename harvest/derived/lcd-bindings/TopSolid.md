# TopSolid — SpaceMouse Enterprise bindings

Executable `TopSolid.exe` · config `ID_TopSolid`
Resolved from 5 file(s): `TopSolid.xml`, `AppDefCfg_S80_Navlib.xml`, `AppDefCfg.xml`, `SharedCfg.xml`, `Base.xml`

20 bank(s). A bank is a mode the application switches between, not a fallback.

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

## TopSolid.Cad.Design.DB.Bom.Documents.BomDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Cad.Design.UI.Bom.Commands.BomCommand` | Assembly | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Cad.Design.UI.Bom.Columns.DefineDisplayedPropertiesCommand` | Columns | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cad.Design.UI.Bom.Indexes.IndexRules.IndexRulesCommand` | Index Rules | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cad.Design.UI.Bom.Indexes.ReinitializeBomIndexesCommand` | Reinitialize Bill of Material Indexes | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cad.Drafting.UI.Documents.MultipleDraftings.MultipleDraftingsMenuCommand` | Multiple Draftings | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cad.Design.UI.SheetMetal.Unfolding.MultipleUnfoldings.MultipleUnfoldingsMenuCommand` | Multiple Unfoldings | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Cad.Design.UI.Bom.ShowMode.ShowTopLevelModeCommand` | Top level | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Cad.Design.UI.Bom.ShowMode.ShowMultiLevelsModeCommand` | Multi-levels | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Cad.Design.UI.Bom.ShowMode.ShowFlatModeCommand` | Flat | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Cad.Design.UI.Bom.ShowMode.ShowAssemblyOnlyModeCommand` | Assembly Only | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Cad.Design.UI.Bom.Options.ScrapingModeCommand` | Scraping | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Cad.Design.UI.Bom.Options.IsSortFrozenCommand` | Sort Frozen | embedded |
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

## TopSolid.Cad.Design.DB.Documents.AssemblyDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Sketching.ContourCommand` | Contour | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Sketching.RectangleCommand` | Rectangle | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Sketching.CircleCommand` | Circle | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cad.Design.UI.Positioning.AutomaticPositioningCommand` | Constraint | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cad.Design.UI.Commands.CreateInPlacePartCommand` | In Place Part | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cad.Design.UI.Shapes.ExtrudedBars.ExtrudedBarCommand` | Extruded Bar | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Kernel.UI.D3.Sketches.ConstructionTools.Planes.OffsetPlaneCommand` | Offset Plane | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Kernel.UI.D3.Frames.OffsetFrameCommand` | Offset Frame | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Cad.Design.UI.Repetitions.RepetitionCommand` | Repetition | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Booleans.TrimCommand` | Trim | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Booleans.TrimByProfileCommand` | Trim by Profile | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Cad.Design.UI.Drillings.Operations.PartsDrillingCommand` | Drilling | embedded |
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

## TopSolid.Cad.Design.DB.Documents.PartDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Sketching.ContourCommand` | Contour | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Sketching.RectangleCommand` | Rectangle | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Sketching.CircleCommand` | Circle | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Extruded.ExtrudedCommand` | Extruded | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Revolved.RevolvedCommand` | Revolved | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Pipes.PipeCommand` | Pipe | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Kernel.UI.D3.Sketches.ConstructionTools.Points.OffsetPointCommand` | Offset Point | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Kernel.UI.D3.Sketches.ConstructionTools.Planes.OffsetPlaneCommand` | Offset Plane | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Kernel.UI.D3.Frames.FrameByPointAnd2DirectionsCommand` | Frame by Point and 2 Directions | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Cad.Design.UI.Drillings.Operations.DrillingCommand` | Drilling | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Pockets.PocketCommand` | Pocket | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Bosses.BossCommand` | Boss | embedded |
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

## TopSolid.Cad.Design.DB.Explosions.Documents.ExplodedDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Cad.Design.UI.Explosions.ExplosionGroups.ExplosionGroupCommand` | Group | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Cad.Design.UI.Explosions.Displacements.ExistingExplodedInclusionCommand` | Include Existing Explosions | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cad.Design.UI.Explosions.Displacements.TranslationDisplacementCommand` | Translation | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cad.Design.UI.Explosions.Displacements.RotationDisplacementCommand` | Rotation | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cad.Design.UI.Explosions.Displacements.AxialDisplacementCommand` | Axial Displacement | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cad.Design.UI.Explosions.Displacements.SphericalDisplacementCommand` | Spherical Displacement | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Cad.Design.UI.Explosions.Displacements.RadialDisplacementCommand` | Radial Displacement | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Cad.Design.UI.Explosions.ExplosionLines.ExplosionLineCommand` | Explosion Line | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Cad.Design.UI.Explosions.MountingStages.AutomaticMountingStagesCommand` | Automatic Mounting Stages | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Cad.Design.UI.Explosions.MountingStages.PreviewMountingStagesCommand` | View Mounting Stages | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Cad.Design.UI.Explosions.Motions.AutomaticAnimationCommand` | Automatic Animation | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Cad.Design.UI.Explosions.Motions.PlayAnimationCommand` | Play Animation | embedded |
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

## TopSolid.Cad.Design.DB.Studio.Documents.StudioDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Cad.Design.UI.Environments.EnvironmentCommand` | Environment | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Kernel.UI.D3.Cameras.RenderingCameraCommand` | Rendering Camera | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Kernel.UI.D3.Modeling.Lights.PointLightCommand` | Point Light | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Kernel.UI.D3.Modeling.Lights.SpotLightBy2PointsCommand` | Spot Light | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Kernel.UI.D3.Modeling.Lights.SkyLightCommand` | Sky Light | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Kernel.UI.D3.Modeling.Lights.IESLightBy2PointsCommand` | IES Light | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Cad.Design.UI.Studio.Materials.PartsMaterialAndCoatingCommand` | Parts Material and Coating | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Cad.Design.UI.Studio.Coatings.FacesCoatingCommand` | Faces Coating | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Kernel.WG.Commands.EnvironmentAsBackgroundCommand` | Environment as Background | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Kernel.UI.RenderingStyles.RenderingStyleCommand` | Rendering Style | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Kernel.UI.PostProcessingStyles.PostProcessingStyleCommand` | Post-Processing Style | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Cad.Design.UI.Studio.RealisticRendering.RealisticRenderingCommand` | Realistic Rendering | embedded |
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

## TopSolid.Cad.Drafting.DB.Documents.DraftingDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Cad.Drafting.UI.Dimensions.DimensionCommand` | Dimension | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Cad.Drafting.UI.Detailing.Drillings.DrillingRichTextCommand` | Drilling Note | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cad.Drafting.UI.Views.Axes.ManualAxisCommand` | Manual Axis | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cad.Drafting.UI.Bom.BomTableCommand` | Bill of Material Table | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cad.Drafting.UI.Detailing.Bom.BomRichTextCommand` | Bill of Material Index | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cad.Drafting.UI.Detailing.RichTexts.RichTextCommand` | Rich Text | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Cad.Drafting.UI.Views.Auxiliaries.AuxiliaryViewCommand` | Auxiliary View | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Cad.Drafting.UI.Views.CrossSections.StartCrossSectionCommand` | Cross Section | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Cad.Drafting.UI.Views.CrossSections.LocalCrossSections.StartLocalCrossSectionCommand` | Local Cross Section | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Cad.Drafting.UI.Views.InterruptedViews.StartInterruptedViewCommand` | Interrupted View | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Cad.Drafting.UI.Views.CroppedViews.StartCroppedViewCommand` | Cropped View | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Cad.Drafting.UI.Views.Details.StartDetailViewCommand` | Detail View | embedded |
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

## TopSolid.Cad.Electrode.DB.Documents.ElectrodesDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Cad.Electrode.UI.Commands.ElectrodeWizardCommand` | Electrode Wizard | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Cad.Electrode.UI.Shell.ShellCommand` | Shells | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cad.Electrode.UI.ErodingShapes.ErodingShapesCommand` | Eroding Shape | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cad.Electrode.UI.Electrodes.ElectrodeCreationCommand` | Electrode | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cad.Electrode.UI.OrientationMarkers.OrientationMarkersCommand` | Orientation Markers | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cad.Electrode.UI.PropertyData.PropertyDataCommand` | Electrode Properties | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Sketches.Sketching.EdgesCopyCommand` | Edges Copy | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Filled.FilledCommand` | Filled | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Removing.RemovingCommand` | Removing | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Extension.ExtensionCommand` | Extension | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Sew.SewCommand` | Sew | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Analysis.AnalyzeNormalCommand` | Analyze Normal | embedded |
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

## TopSolid.Cad.Mold.DB.Documents.MoldDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Sketching.ContourCommand` | Contour | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Cad.Design.UI.Commands.CreateInPlacePartCommand` | In Place Part | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cad.Mold.UI.Heels.HeelCommand` | Heel | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cad.Mold.UI.Pins.PinCommand` | Pin | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cad.Mold.UI.Cooling.Circuit.CoolingCircuitCommand` | Cooling Circuit | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cad.Mold.UI.Runner.Circuit.RunnerCircuitCreationCommand` | Runner Circuit | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Cad.Mold.UI.AngularPins.AngularPinCommand` | Angle Pin | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Cad.Mold.UI.AngularPins.PocketProcess.AngularPinPocketProcessCommand` | Angle Pin Pocket | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Cad.Tooling.UI.Markings.DrillingsMarkingCommand` | Drillings Marking | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Cad.Design.UI.Repetitions.RepetitionCommand` | Repetition | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Booleans.TrimCommand` | Trim | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Booleans.TrimByProfileCommand` | Trim by Profile | embedded |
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

## TopSolid.Cad.Progress.DB.Documents.ProgressDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Cad.Design.UI.Commands.CreateInPlacePartCommand` | In Place Part | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Cad.Design.UI.Shapes.Extruded.InPlaceExtrudedPartsCommand` | In Place Extruded Parts | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cad.Progress.UI.Dies.CuttingDies.PartsCuttingDieCommand` | Cutting Die | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cad.Progress.UI.Dies.BendingDies.PartBendingDieCommand` | Bending Die | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cad.Progress.UI.Punches.PartsPunchCommand` | In Place Punches | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cad.Tooling.UI.PassingProcesses.PassingProcessCommand` | Passing Process | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Cad.Progress.UI.Punches.Heads.HeadCommand` | Head | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Cad.Progress.UI.StandardCuttingComponents.StandardCuttingComponentsCommand` | Cutting components | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Cad.Tooling.UI.Springs.SpringsCommand` | Springs | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Cad.Design.UI.Repetitions.RepetitionCommand` | Repetition | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Booleans.TrimCommand` | Trim | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Booleans.TrimByProfileCommand` | Trim by Profile | embedded |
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

## TopSolid.Cad.Split.DB.Documents.SplitBlocksDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Cad.Split.UI.PartingLines.PartingEdgesCommand` | Parting Edges | — |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Cad.Split.UI.PartingLines.VertexProfile.VertexProfileCommand` | Vector Profile | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cad.Split.UI.PartingSurfaces.PartingSurfaceCommand` | Parting Surface | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cad.Split.UI.PartingSurfaces.InsertSurfacesCommand` | Insert Surfaces | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cad.Split.UI.Blocks.PartingShellsCommand` | Parting Shells | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cad.Split.UI.Blocks.PartingShapesCommand` | Parting Shapes | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Sketches.Sketching.EdgesCopyCommand` | Edges Copy | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Filled.FilledCommand` | Filled | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Removing.RemovingCommand` | Removing | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Imprints.ImprintCommand` | Imprint | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Extension.ExtensionCommand` | Extension | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Analysis.AnalyzeNormalCommand` | Analyze Normal | embedded |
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

## TopSolid.Cad.Strip.DB.Documents.StripDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Cad.Strip.UI.StationsPreparations.StationShapeCommand` | Station shape | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Cad.Strip.UI.StationsPreparations.StationsPreparationShapesManagementCommand` | Station Shapes Management | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cad.Design.UI.SheetMetal.Operations.BendsDelimiting.BendDelimitingCommand` | Delimiting of Bend | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cad.Design.UI.SheetMetal.Operations.BendsUnbending.BendUnbendingCommand` | Unbending of Bend | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cad.Strip.UI.Operations.BendModification.BendModificationCommand` | Bend Modification... | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cad.Strip.UI.Operations.InternalFormingAndHoleRemovings.InternalFormingAndHoleRemovingCommand` | Hole Removing | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Cad.Strip.UI.Strips.Optimizing.StripOptimizingCommand` | Strip Optimizing | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Cad.Strip.UI.Strips.StripCommand` | Strip | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Cad.Strip.UI.Strips.CreatePunchingPlanarSketchCommand` | Punching Sketch | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Cad.Strip.UI.Strips.Sketching.PunchingNotchCommand` | Punching Notch | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Cad.Strip.UI.Operations.Punchings.PunchingCommand` | Punching | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Cad.Strip.UI.Creations.PilotsSketch.PilotsSketchCommand` | Pilots | embedded |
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

## TopSolid.Cad.Wood.DB.Documents.PanelDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Sketching.ContourCommand` | Contour | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Sketching.RectangleCommand` | Rectangle | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cad.Wood.UI.Panels.PanelCommand` | Panel | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cad.Wood.UI.Cutting.PartsCuttingCommand` | Cutting | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cad.Wood.UI.Shaping.PartsGrooveCommand` | Groove | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cad.Wood.UI.Shaping.PartsRabbetCommand` | Rabbet | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Cad.Wood.UI.Shaping.PartsMouldingCommand` | Moulding | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Cad.Design.UI.Shapes.Pockets.PartsPocketCommand` | Pocket | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Cad.Design.UI.Shapes.Markings.PartsProviderMarkingCommand` | Marking | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Cad.Design.UI.Drillings.Operations.PartsDrillingCommand` | Drilling | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Cad.Design.UI.Repetitions.RepetitionCommand` | Repetition | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Analysis.AnalyzeGeometryCommand` | Analyze Geometry | embedded |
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

## TopSolid.Cae.Kernel.DB.Documents.FeaAnalysisPreparationDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Cae.Kernel.UI.DisteneMeshes.DisteneMesherCommand` | Mesh | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Cae.Kernel.UI.Structurals.ModifyShellsStructuralsCommand` | Modify Shells | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cae.Kernel.UI.Structurals.ModifyBeamsStructuralsCommand` | Modify Beams | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cae.Kernel.UI.EndUserProperties.Loads.UniformSurfaceLoadCommand` | Surface Load | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cae.Kernel.UI.EndUserProperties.Supports.ClampDisplacementCommand` | Clamp | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cae.Kernel.UI.Analyses.AnalysisSolverStartingCommand` | Solver | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Booleans.TrimCommand` | Trim | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.FacesModifications.FacesModificationCommand` | Faces Modification | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.FacesCopy.FacesCopyCommand` | Faces | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Imprints.ImprintCommand` | Imprint | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Removing.RemovingCommand` | Removing | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Extension.ExtensionCommand` | Extension | embedded |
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

## TopSolid.Cam.NC.Kernel.DB.PartSetting.Documents.PartSettingDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Cad.Design.UI.Commands.CreateInPlacePartCommand` | In Place Part | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Cad.Design.UI.Commands.CreateInPlaceAssemblyCommand` | In Place Assembly | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cad.Design.UI.Disassembly.DisassemblyCommand` | Disassembly | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Sketches.Sketching.EdgesCopyCommand` | Edges Copy | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Filled.FilledCommand` | Filled | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.PartSetting.Commands.PartSettingCommand` | Edit Part NC | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.PartSetting.GrindingReserve.GrindingReserveCommand` | Grinding reserve | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Analysis.AnalyzeGeometryCommand` | Analyze Geometry | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Analysis.AnalyzeCurvatureCommand` | Analyze Curvature | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Analysis.AnalyzeNormalCommand` | Analyze Normal | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Kernel.UI.D3.Shapes.Analysis.AnalyzeFaceTypeCommand` | Analyze Face Type | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Cad.Design.UI.Tolerancing.Dimensions.DimensionCommand` | Dimension | embedded |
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

## TopSolid.Cam.NC.MillTurn.DB.Documents.MillTurnDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.Machines.Commands.NCMachineSelectionCommand` | Select a Machine | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.Machines.Commands.ToolManagerCommand` | Tool Manager | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.Commands.EnvironmentCreationMenuCommand` | Part Environment Creation | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cam.NC.MillTurn.UI.EndMilling.Commands.EndMillingOperationCommand` | End Milling | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cam.NC.MillTurn.UI.SideMilling.Commands.SideMillingOperationCommand` | Side Milling | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cam.NC.MillTurn.UI.PointToPoint.Commands.PointToPointOperationCommand` | Hole Machining | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.Annex.Commands.EnvironmentOperationCommand` | Environment Management | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Cam.NC.MillTurn.UI.Commands.NCPartRepositioningCommand` | Part Repositioning | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.Program.Commands.NCProgramManagementCommand` | Program Management | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.Commands.Method.MethodExecuteCommand` | Method Execution | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.Verify.Commands.VerifyAllMenuCommand` | Verify all operations | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.PostProcessors.Commands.PostProcessorCommand` | Generate G-Code | embedded |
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

## TopSolid.Cam.NC.Wire.DB.Documents.WireDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.Machines.Commands.NCMachineSelectionCommand` | Select a Machine | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.Commands.EnvironmentCreationMenuCommand` | Part Environment Creation | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.Annex.Commands.EnvironmentOperationCommand` | Environment Management | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Cam.NC.Wire.UI.Commands.WireSetupCommand` | Set wire geometry | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Cam.NC.Wire.UI.Commands.ThreadGeometryCreationCommand` | Thread geometry | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Cam.NC.Wire.UI.CornerConditions.CornerConditionsCreationCommand` | Corner conditions | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Cam.NC.Wire.UI.Cutting.Commands.CuttingOperationCommand` | Cutting | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Cam.NC.Wire.UI.Commands.Method.WireMethodExecuteCommand` | Apply Method | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Cam.NC.Wire.UI.Features.WireFeaturesSearcherCreationCommand` | Wire features analyze | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.Verify.Commands.VerifyAllMenuCommand` | Verify all operations | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.Program.Commands.NCProgramManagementCommand` | Program Management | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Cam.NC.Kernel.UI.PostProcessors.Commands.PostProcessorCommand` | Generate G-Code | embedded |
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

## TopSolid.Kernel.DB.D2.Modeling.Documents.DrawingDocument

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Drawing.ContourCommand` | Contour | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Drawing.LineCommand` | Line | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Drawing.RectangleCommand` | Rectangle | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Drawing.CircleCommand` | Circle | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Texts.TextCommand` | Text | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Sketching.ProfileCommand` | Profile | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Drawing.SectionCommand` | Section | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Drawing.TrimCommand` | Trim | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Drawing.OffsetCommand` | Offset | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Drawing.RepetitionCommand` | Repetition | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Drawing.TransferCommand` | Transfer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Kernel.UI.D2.Sketches.Drawing.TransformCommand` | Transform | embedded |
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

## TopSolid.Kernel.WX.StartPage.StartTabPage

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
| `V3DK_1` | 1C/13 | `AppCommand_TopSolid.Pdm.UI.Connections.ConnectionCommand` | Connexion | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_TopSolid.Pdm.UI.Items.CreateNewDocumentCommand` | Nouveau document | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_TopSolid.Pdm.UI.Projects.NewProjectCommand` | Nouveau projet | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_TopSolid.Pdm.UI.Projects.ProjectsCommand` | Projets | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TopSolid.Pdm.UI.Projects.LibrariesCommand` | Bibliothèques | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TopSolid.Pdm.UI.Packages.ImportPackageAsReplicationCommand` | Importer projet | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_TopSolid.Pdm.UI.Search.QuickSearchCommand` | Recherche rapide | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TopSolid.Kernel.WX.Commands.SearchCommandCommand` | Rechercher commande | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TopSolid.Kernel.WX.Options.ApplicationOptionsCommand` | Options | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TopSolid.Kernel.WX.Protection.Commands.LicensesCommand` | Licences | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TopSolid.Kernel.WX.Commands.WhatsNewCommand` | Nouveautés | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_TopSolid.Kernel.WX.Commands.HelpCommand` | Aide | embedded |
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

