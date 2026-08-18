# Inventor — SpaceMouse Enterprise bindings

Executable `INVENTOR.EXE` · config `ID_STR_INVENTOR`
Resolved from 4 file(s): `Inventor.xml`, `AppDefCfg.xml`, `SharedCfg.xml`, `Base.xml`

28 bank(s). A bank is a mode the application switches between, not a fallback.

## AEC_Exchange:Environment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_AEC_Exchange:Command:Connector:Cable` | Cable Tray Connector | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_AEC_Exchange:Command:Connector:Conduit` | Conduit Connector | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_AEC_Exchange:Command:Connector:Duct` | Duct Connector | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_AEC_Exchange:Command:Connector:Pipe` | Pipe Connector | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_AEC_Exchange:Command:Connector:Electrical` | Electrical Connector | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_PartUCSCmd` | UCS | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_AEC_Exchange:Command:AuthorComponent` | Author Building Components | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_AEC_Exchange:Command:ShareDesignPackage` | Export Building Components | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_AEC_Exchange:Command:Connector:Cable` | Cable Tray Connector | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_AEC_Exchange:Command:Connector:Conduit` | Conduit Connector | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## AMxAssemblyEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DK_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DK_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DK_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DK_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DK_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DK_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DK_ROLL_CW` | Roll + | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DK_ROLL_CCW` | Roll - | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DK_ISO1` | ISO1 | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DK_ISO2` | ISO2 | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_AssemblyPlaceComponentCmd` | Place Component | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_f6953ef6-60f7-4445-b37c-d0f885dc6a68` | Relationships and Pattern | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_2baf073d-ea1f-40c0-af97-6f877d1ea3fd` | Design Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_PartWorkPlaneCmd` | Work Plane | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_PartWorkAxisCmd` | Work Axis | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_PartWorkPointCmd` | Work Point | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_AssemblyInsertConstraintCmd` | Constraint | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_AssemblyJointComponentCmd` | Joint | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_AssemblyPatternComponentCmd` | Pattern Component | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_AssemblyBillOfMaterialsCmd` | Bill of Materials | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## AMxAssemblySketchEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_AppDimensionWrapperCmd` | General Dimension | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_20954066-e60c-4859-b0d7-24528462b866` | Create Group Drawing Sket | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_7de0cc81-7ce7-4aa3-9fd9-53847ab0c9b2` | Drawing Sketch Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_Finish2dSketchCmd` | Finish Sketch | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_SketchParallelWrapperCmd` | Parallel | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_SketchConcentricConstraintCmd` | Concentric | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_SketchLineWrapperCmd` | Line | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_SketchTrimWrapperCmd` | Trim | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_SketchFilletCmd` | Fillet | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_SketchChamferCmd` | Chamfer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## AMxWeldmentEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DK_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DK_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DK_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DK_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DK_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DK_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DK_ROLL_CW` | Roll + | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DK_ROLL_CCW` | Roll - | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DK_ISO1` | ISO1 | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DK_ISO2` | ISO2 | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_AssemblyPlaceComponentCmd` | Place Component | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_f6953ef6-60f7-4445-b37c-d0f885dc6a68` | Relationships and Pattern | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_AssemblyPatternComponentCmd` | Pattern Component | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_PartWorkPlaneCmd` | Work Plane | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_PartWorkAxisCmd` | Work Axis | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_PartWorkPointCmd` | Work Point | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_AssemblyInsertConstraintCmd` | Constraint | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_AssemblyWeldPrepFeatureGroupCmd` | Preparation | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_AssemblyWeldBeadFeatureGroupCmd` | Welds | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_AssemblyWeldMachineFeatureGroupCmd` | Machining | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## AMxWeldmentFeatureEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_AppReturnPreviousCmd` | Return | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_60cfc985-a1cf-48b2-9a34-b833912c746c` | Welds Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_7ce23a26-2e60-49c5-946a-92d12cb9eb11` | Preparation and Machining | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_PartWorkPlaneCmd` | Work Plane | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_PartWorkAxisCmd` | Work Axis | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_PartWorkPointCmd` | Work Point | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_WeldmentFilletWeldCmd` | Fillet Weld | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_WeldmentCosmeticWeldCmd` | Cosmetic Weld | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_WeldmentWeldingSymbolCmd` | Welding Symbol | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_AssemblyWeldEndCapCmd` | End Fill | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## Archon:Env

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
| `V3DK_1` | 1C/13 | `AppCommand_Archon:Render` | Render Image | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_Archon:ViewImage` | View Last Image | embedded |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_76b57ec2-b04a-42aa-b898-ae2d1493e986` | Animate Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_Archon:Animate` | Animation Timeline | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_Archon:ComponentKey` | Animate Components | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_Archon:ParameterKey` | Animate Parameters | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_Archon:RenderAnimation` | Render Animation | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_Archon:Lighting` | Studio Lighting Styles | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Archon:Camera` | Camera | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_Archon:LocalLights` | Local Lights | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_Archon:ParameterMgr` | Parameter Favorites | embedded |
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

## DLxDrawingEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `Driver_Disabled` | Disabled | — |
| `V3DK_BOTTOM` | 1D/3 long | `Driver_Disabled` | Disabled | — |
| `V3DK_RIGHT` | 1C/5 | `Driver_Disabled` | Disabled | — |
| `V3DK_LEFT` | 1D/5 long | `Driver_Disabled` | Disabled | — |
| `V3DK_FRONT` | 1C/6 | `Driver_Disabled` | Disabled | — |
| `V3DK_BACK` | 1D/6 long | `Driver_Disabled` | Disabled | — |
| `V3DK_ROLL_CW` | 1C/9 | `Driver_Disabled` | Disabled | — |
| `V3DK_ROLL_CCW` | 1D/9 long | `Driver_Disabled` | Disabled | — |
| `V3DK_ISO1` | 1C/11 | `Driver_Disabled` | Disabled | — |
| `V3DK_ISO2` | 1D/11 long | `Driver_Disabled` | Disabled | — |
| `V3DK_1` | 1C/13 | `AppCommand_AppDimensionWrapperCmd` | General Dimension | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_9344e5c8-4557-4ffb-80d2-af492291b90c` | Create Group Drawing | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_5887e753-da8f-421d-9907-b41e4834c141` | Drawing Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_DrawingBreakOutViewCmd` | Break Out | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_DrawingBrokenViewCmd` | Break | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_DrawingSliceViewCmd` | Slice | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_DrawingSectionViewCmd` | Section View | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_DrawingGeneralNoteCmd` | Text | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_DrawingHoleThreadNotesCmd` | Hole / Thread Notes | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_DrawingChamferNoteCmd` | Chamfer Note | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## DLxDrawingSketchEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `Driver_Disabled` | Disabled | — |
| `V3DK_BOTTOM` | 1D/3 long | `Driver_Disabled` | Disabled | — |
| `V3DK_RIGHT` | 1C/5 | `Driver_Disabled` | Disabled | — |
| `V3DK_LEFT` | 1D/5 long | `Driver_Disabled` | Disabled | — |
| `V3DK_FRONT` | 1C/6 | `Driver_Disabled` | Disabled | — |
| `V3DK_BACK` | 1D/6 long | `Driver_Disabled` | Disabled | — |
| `V3DK_ROLL_CW` | 1C/9 | `Driver_Disabled` | Disabled | — |
| `V3DK_ROLL_CCW` | 1D/9 long | `Driver_Disabled` | Disabled | — |
| `V3DK_ISO1` | 1C/11 | `Driver_Disabled` | Disabled | — |
| `V3DK_ISO2` | 1D/11 long | `Driver_Disabled` | Disabled | — |
| `V3DK_1` | 1C/13 | `AppCommand_AppDimensionWrapperCmd` | General Dimension | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_20954066-e60c-4859-b0d7-24528462b866` | Create Group Drawing Sket | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_7de0cc81-7ce7-4aa3-9fd9-53847ab0c9b2` | Drawing Sketch Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_Finish2dSketchCmd` | Finish Sketch | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_SketchParallelWrapperCmd` | Parallel | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_SketchConcentricConstraintCmd` | Concentric | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_SketchLineWrapperCmd` | Line | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_SketchTrimWrapperCmd` | Trim | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_SketchFilletCmd` | Fillet | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_SketchChamferCmd` | Chamfer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## DXxPresentationEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DK_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DK_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DK_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DK_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DK_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DK_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DK_ROLL_CW` | Roll + | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DK_ROLL_CCW` | Roll - | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DK_ISO1` | ISO1 | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DK_ISO2` | ISO2 | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_PublisherNewStoryboardCmd` | New  Storyboard | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_PublisherCreateViewCmd` | New  Snapshot View | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_PublisherTweakCmd` | Tweak  Components | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_PublisherRecordCameraCmd` | Capture Camera | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_PublisherCreateDrawingViewCmd` | Create  Drawing View | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_PublisherInsertModelCmd` | Insert Model | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_PublisherPublishVideoCmd` | Video | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_PublisherPublishRasterCmd` | Raster | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_PublisherComponentOpacityCmd` | Opacity | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_PublisherUpdateViewCameraCmd` | Update  Camera | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppApplicationOptionsCmd` | Application Options | embedded |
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
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DK_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DK_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DK_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DK_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DK_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DK_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DK_ROLL_CW` | Roll + | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DK_ROLL_CCW` | Roll - | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DK_ISO1` | ISO1 | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DK_ISO2` | ISO2 | [driver_images:V3DK_ISO2.png] |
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

## DynamicSimulationEnvironmentInternalName

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_DynamicSimulation_IDS_CMD_ADD_JOINT` | Insert Joint | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_DynamicSimulation_IDS_CMD_CONVERT_CONTRAINTS` | Convert Assembly Constraints | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_DynamicSimulation_IDS_CMD_MECHANISM_STATUS` | Mechanism Status and Redundancies | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_DynamicSimulation_IDS_CMD_GRAPHER` | Output Grapher | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_DynamicSimulation_IDS_CMD_AVI` | Publish Movie | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_DynamicSimulation_IDS_CMD_STUDIO_SYNCHRO` | Publish to Studio | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_DynamicSimulation_IDS_CMD_ADD_FORCE` | Force | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_DynamicSimulation_IDS_CMD_ADD_TORQUE` | Torque | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_DynamicSimulation_IDS_CMD_OPTIONS` | Dynamic Simulation Settings | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_DynamicSimulation_IDS_CMD_MENU_SIMULATION_PANEL` | Simulation Player | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## FEA Environment Internal Name

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_FeaCreateSimCmd` | Create Study | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_940c5f07-1661-4079-80f1-fa617d69f7e0` | Prepare and Constraints | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_a70a4516-5cc9-464d-af60-263083aaaf0d` | Loads and Mesh Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_FeaSimulateCmd` | Simulate | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_FeaBuildThinElementCmd` | Midsurface | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_FeaCreateOffsetCmd` | Offset | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_FeaCreateLoadForceCmd` | Force Load | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_FeaCreateLoadPressureCmd` | Pressure Load | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_FeaMeshPlotCmd` | Mesh View | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_FeaSimulationSettingsCmd` | Stress Analysis Settings | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## FWxMainFrameEnvironment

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
| `V3DK_1` | 1C/13 | `AppCommand_AppFileNewCmd` | New | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_AppFileOpenCmd` | Open | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_AppShowHomeBaseCmd` | Home | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_AppApplicationOptionsCmd` | Application Options | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_AppCustomizeCmd` | Customize User Interface | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_AppMacrosCmd` | Macros | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppAddInManagerCmd` | Add-In Manager | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_CCV2EditorButton` | Content Center Editor... | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_CCV2BatchPublishButton` | Batch Publish... | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_iLogic.iCopy` | iLogic Design Copy | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TutorialGalleryCmd` | Tutorial Gallery | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_ToleranceAnalysis:HelpCmd` | Help | embedded |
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

## FrameAnalysisEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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

## HSL:Cable:AssemblyEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_HSL:Cable:Create_Route` | Create Segment | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_493cc3da-094c-4e15-9498-9efa4b5af73c` | Create and Route Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_HSL:Cable:Import_Wirelist` | Import Harness Data | embedded |
| `V3DK_4` | 1C/16 | `Macro_d16e4f2c-c23b-4466-b303-1349191c298d` | Finish Cable and Harness | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_HSL:Cable:CMD_Route_Wires` | Route | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_HSL:Cable:Unroute_Wire` | Unroute | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_HSL:Cable:Create_Wire` | Create Wire | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_HSL:Cable:Create_Cable` | Create Cable | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_HSL:Cable:Auto_Route_Wires` | Automatic Route | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_HSL:Cable:Display_Centerline` | Centerline Display | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## MBxSheetMetalEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DK_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DK_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DK_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DK_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DK_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DK_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DK_ROLL_CW` | Roll + | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DK_ROLL_CCW` | Roll - | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DK_ISO1` | ISO1 | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DK_ISO2` | ISO2 | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_PartNewSketchCmd` | 2D Sketch | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_816ada1c-096f-43d5-8233-31c5839fa932` | Create Group Sheet Metal | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_e50a439c-03b0-4051-9e92-ee88aaf082e5` | Sheet Metal Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_PartWorkPlaneCmd` | Work Plane | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_PartWorkAxisCmd` | Work Axis | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_PartWorkPointCmd` | Work Point | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_SheetMetalFaceCmd` | Face | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_SheetMetalFlangeCmd` | Flange | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_PartSwitchRepresentationCmd` | Go to Flat Pattern | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_SheetMetalStylesCmd` | Sheet Metal Defaults | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## MoldCoreCavityEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_MoldOrientation` | Adjust Orientation | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_9b884202-dfdb-4157-8384-bb7bba4fbed3` | Parting Design Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_MoldGatePoint` | Gate Location | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_MoldShrinkage` | Part Shrinkage | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_MoldCorePin` | Place Core Pin | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_MoldInsert` | Create Insert | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_MoldWorkpiece` | Define Workpiece Setting | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_MoldPatchingSurface` | Create Patching Surface | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_MoldFlowExport` | Export | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_MoldPlaceInsert` | Place Insert | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## MoldEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DK_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DK_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DK_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DK_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DK_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DK_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DK_ROLL_CW` | Roll + | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DK_ROLL_CCW` | Roll - | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DK_ISO1` | ISO1 | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DK_ISO2` | ISO2 | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_MoldPlaceMoldablePart` | Plastic Part | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_2358d02d-cc1a-4f98-bd1a-6c35517cb13f` | Mold Layout Group | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_98a228b8-2170-40f1-8245-d8ec566b852a` | Mold Assembly | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_MoldCoolingChannelCheck` | Cooling Channel Check | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_MoldFlowMoldShrinkage` | Mold Shrinkage | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_MoldAuthorMoldBase` | Mold Base Author | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_MoldRunnerSketch` | Auto Runner Sketch | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_MoldCoreCavityDesign` | Core/Cavity | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_MoldMoldBase` | Mold Base | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_MoldFlowExport` | Export | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## PMx3DPrintEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_App3DPrintSetOrientationCmd` | Set Orientation | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_App3DPrintSetPositionCmd` | Set Position | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_PartPartitionCmd` | Partition | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_PartDirectCmd` | Direct Edit | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_PartWorkAxisCmd` | Work Axis | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_PartWorkPointCmd` | Work Point | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_App3DPrintOptionsCmd` | 3D Print Options | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_App3DPrintShowMeshEdgesCmd` | Mesh Edges | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_App3DPrintExportCmd` | Export to STL | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_PartWorkPlaneCmd` | Work Plane | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## PMxPartEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DK_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DK_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DK_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DK_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DK_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DK_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DK_ROLL_CW` | Roll + | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DK_ROLL_CCW` | Roll - | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DK_ISO1` | ISO1 | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DK_ISO2` | ISO2 | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_PartNewSketchCmd` | 2D Sketch | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_1500a14b-ee3d-4ffb-8ce3-8420badb7af6` | Create Group Part | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_35d32197-d1b1-463e-b1bd-f5d19f659127` | Part Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_PartWorkPlaneCmd` | Work Plane | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_PartWorkAxisCmd` | Work Axis | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_PartWorkPointCmd` | Work Point | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_PartExtrudeCmd` | Extrude | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_PartFilletCmd` | Fillet | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_PartRevolveCmd` | Revolve | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_PartSweepCmd` | Sweep | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## PMxPartFlatPatternEditEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_PartNewSketchCmd` | 2D Sketch | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_fe561b1a-fdd2-4aea-96c2-bca2a9bc2c86` | Create Group Flat Pattern | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_8680f532-95c6-4085-9b70-5248f7b38ce2` | Flat Pattern Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_PartWorkPlaneCmd` | Work Plane | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_PartWorkAxisCmd` | Work Axis | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_PartWorkPointCmd` | Work Point | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_PartExtrudeCmd` | Extrude | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_SheetMetalCutCmd` | Cut | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_PartSwitchRepresentationCmd` | Go to Flat Pattern | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_SheetMetalStylesCmd` | Sheet Metal Defaults | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## PMxPartSketch3dEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_AppDimensionWrapperCmd` | General Dimension | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_4c995fd1-2ea8-45a5-8267-a27d34922fad` | Draw Group | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_1a5bd415-a370-46d2-821b-a6a1d1a2cc74` | 3D Sketch Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_Finish3DSketch` | Finish 3D Sketch | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_SketchParallelWrapperCmd` | Parallel | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_SketchPerpendicularWrapperCmd` | Perpendicular | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_SketchLineWrapperCmd` | Line | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_SketchTrimWrapperCmd` | Trim | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_Sketch3DMoveCmd` | 3D Transform | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_SketchTangentWrapperCmd` | Tangent | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## PMxPartSketchEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
| `V3DK_TOP` | 1C/3 | `V3DK_TOP` | Top View | [driver_images:V3DK_TOP.png] |
| `V3DK_BOTTOM` | 1D/3 long | `V3DK_BOTTOM` | Bottom View | [driver_images:V3DK_BOTTOM.png] |
| `V3DK_RIGHT` | 1C/5 | `V3DK_RIGHT` | Right View | [driver_images:V3DK_RIGHT.png] |
| `V3DK_LEFT` | 1D/5 long | `V3DK_LEFT` | Left View | [driver_images:V3DK_LEFT.png] |
| `V3DK_FRONT` | 1C/6 | `V3DK_FRONT` | Front View | [driver_images:V3DK_FRONT.png] |
| `V3DK_BACK` | 1D/6 long | `V3DK_BACK` | Back View | [driver_images:V3DK_BACK.png] |
| `V3DK_ROLL_CW` | 1C/9 | `V3DK_ROLL_CW` | Roll + | [driver_images:V3DK_ROLL_CW.png] |
| `V3DK_ROLL_CCW` | 1D/9 long | `V3DK_ROLL_CCW` | Roll - | [driver_images:V3DK_ROLL_CCW.png] |
| `V3DK_ISO1` | 1C/11 | `V3DK_ISO1` | ISO1 | [driver_images:V3DK_ISO1.png] |
| `V3DK_ISO2` | 1D/11 long | `V3DK_ISO2` | ISO2 | [driver_images:V3DK_ISO2.png] |
| `V3DK_1` | 1C/13 | `AppCommand_SketchGeneralDimensionCmd` | General Dimension | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_b63b7e87-858b-43da-b7ef-9ca78de508d6` | Create Group 2D Sketch | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_9cdf106f-176d-4877-98da-475070b1073b` | 2D Sketch Tools | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_FinishSketch` | Finish 2D Sketch | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_SketchParallelConstraintCmd` | Parallel | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_SketchConcentricConstraintCmd` | Concentric | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_SketchLineWrapperCmd` | Line | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_SketchTrimWrapperCmd` | Trim | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_SketchFilletCmd` | Fillet | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_SketchChamferCmd` | Chamfer | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## PMxPartTSplineEnvironment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_TSplineEditFormCmd` | Edit Form | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_16b34c03-fdde-4039-a6a5-a3823e4e026c` | Create Group | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `RadialMenu_MenuRM_a2ea3582-e317-4281-a283-484094bfc9db` | Modify Group | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_4` | 1C/16 | `AppCommand_FinishTSplineCmd` | Finish Freeform | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_TSplineMirrorInternalCmd` | Symmetry | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_TSplineReflectMirrorCmd` | Mirror | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_TSplineCreateBoxCmd` | Create Freeform Box | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_TSplineAddMiniDistanceCmd` | Add Distance | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_TSplineMakeUniformCmd` | Make Uniform | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_TSplineToggleRenderModeCmd` | Toggle Smooth | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## Piping Run Environment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_HSL:Piping:CreateRoute` | New Route | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_HSL:Piping:PlaceFitting` | Place Fitting | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_HSL:Piping:ConnectFittings` | Connect Fittings | embedded |
| `V3DK_4` | 1C/16 | `Macro_8d2a7040-573e-4b70-adba-e15d810f2061` | Finish Tube and Pipe | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_CCV2PlaceButton` | Place from Content Center... | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_CCV2ReplaceButton` | Replace from Content Center... | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_HSL:Piping:StyleEditor` | Tube &amp; Pipe Styles | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_HSL:Piping:PopulateRoute` | Populate Route | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_CADC:TpXmlReporter:IsogenCmd` | ISOGEN Output | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_CCV2RSCButton` | Refresh Standard Components... | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## Piping Runs Environment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_HSL:Piping:CreatePipeRun` | Create Pipe Run... | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `RadialMenu_MenuRM_18b25027-0080-404e-b173-cc1886923b37` | Component and Relationshi | [driver_images:HIDMouse_RadialMenu.png] |
| `V3DK_3` | 1C/15 | `AppCommand_AssemblyMoveComponentCmd` | Move Component | embedded |
| `V3DK_4` | 1C/16 | `Macro_8d2a7040-573e-4b70-adba-e15d810f2061` | Finish Tube and Pipe | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_AssemblyShowRelationshipsCmd` | Show | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_AssemblyHideAllRelationshipsCmd` | Hide All | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_AssemblyInsertConstraintCmd` | Constraint | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_AssemblyPatternComponentCmd` | Pattern Component | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_AssemblyBillOfMaterialsCmd` | Bill of Materials | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_CADC:TpXmlReporter:IsogenCmd` | ISOGEN Output | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_AppParametersCmd` | Parameters | embedded |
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

## ToleranceAnalysis:Environment

40 of 40 device keys bound.

| Key | Report/Bit | Action | LCD label | Icon |
|---|---|---|---|---|
| `V3DK_MENU` | 1C/1 | `Driver_ShowDriverGUI` | Properties... | [driver_images:Driver_ShowDriverGUI.png] |
| `V3DK_FIT` | 1C/2 | `App_ResetYourView` | Fit | [driver_images:V3DK_FIT.png] |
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
| `V3DK_1` | 1C/13 | `AppCommand_ToleranceAnalysis:PartMeasurementCmd` | New Stackup | embedded |
| `V3DK_VIRTUALLCD` | 1D/13 long | `Driver_Toggle_3DxLCD` | Virtual LCD | [driver_images:Driver_Toggle_3DxLCD.png] |
| `V3DK_2` | 1C/14 | `AppCommand_ToleranceAnalysis:PartFeatureCmd` | Add Feature | embedded |
| `V3DK_3` | 1C/15 | `AppCommand_ToleranceAnalysis:SaveCameraCmd` | Take Snapshot | embedded |
| `V3DK_4` | 1C/16 | `AppCommand_ToleranceAnalysis:ShowViewCmd` | Show Snapshot | embedded |
| `V3DK_5` | 1C/17 | `AppCommand_ToleranceAnalysis:GenerateReportCmd` | Generate Report | embedded |
| `V3DK_6` | 1C/18 | `AppCommand_ToleranceAnalysis:SettingsCmd` | Settings | embedded |
| `V3DK_7` | 1C/19 | `AppCommand_AppFileSaveCmd` | Save | embedded |
| `V3DK_8` | 1C/20 | `AppCommand_ToleranceAnalysis:ImportXmlCmd` | Import | embedded |
| `V3DK_9` | 1C/21 | `AppCommand_ToleranceAnalysis:ExportXmlCmd` | Export | embedded |
| `V3DK_10` | 1C/22 | `AppCommand_PartSwitchRepresentationCmd` | Go to Flat Pattern | embedded |
| `V3DK_11` | 1C/77 | `AppCommand_AppMeasureDistanceCmd` | Measure | embedded |
| `V3DK_12` | 1C/78 | `AppCommand_ToleranceAnalysis:HelpCmd` | Help | embedded |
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

