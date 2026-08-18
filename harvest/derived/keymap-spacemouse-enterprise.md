# SpaceMouse Enterprise — complete key map

`256f:c633` · SI_CLASS_3DMOUSE · Supported
Inherits `ID_Standard_3D_Mouse`

51 key entries covering 40 distinct keys, read from
`Base.xml`. This is every key the device can report, not just the twelve the
properties panel lets you rebind.

`Report`/`Bit` is what the hardware sends. `Long` marks a key that exists only
as a long press of the key above it and shares its bit.

| Report | Bit | Long | ButtonID | V3DK | Label | LED |
|---|---|---|---|---|---|---|
| 1C | 1 |  | `HIDButton_1` | `V3DK_MENU` | Menu |  |
| 1C | 2 |  | `HIDButton_2` | `V3DK_FIT` | Fit |  |
| 1C | 3 |  | `HIDButton_3` | `V3DK_TOP` | T |  |
| 1D | 3 | yes | `LongPressButton_3` | `V3DK_BOTTOM` | B |  |
| 1C | 5 |  | `HIDButton_5` | `V3DK_RIGHT` | R |  |
| 1D | 5 | yes | `LongPressButton_5` | `V3DK_LEFT` | L |  |
| 1C | 6 |  | `HIDButton_6` | `V3DK_FRONT` | F |  |
| 1D | 6 | yes | `LongPressButton_6` | `V3DK_BACK` | Bk |  |
| 1C | 9 |  | `HIDButton_9` | `V3DK_ROLL_CW` | Roll + |  |
| 1D | 9 | yes | `LongPressButton_9` | `V3DK_ROLL_CCW` | Roll - |  |
| 1C | 11 |  | `HIDButton_11` | `V3DK_ISO1` | ISO1 |  |
| 1D | 11 | yes | `LongPressButton_11` | `V3DK_ISO2` | ISO2 |  |
| 1C | 13 |  | `HIDButton_13` | `V3DK_1` | 1 |  |
| 1D | 13 | yes | `LongPressButton_13` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 14 |  | `HIDButton_14` | `V3DK_2` | 2 |  |
| 1D | 14 | yes | `LongPressButton_14` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 15 |  | `HIDButton_15` | `V3DK_3` | 3 |  |
| 1D | 15 | yes | `LongPressButton_15` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 16 |  | `HIDButton_16` | `V3DK_4` | 4 |  |
| 1D | 16 | yes | `LongPressButton_16` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 17 |  | `HIDButton_17` | `V3DK_5` | 5 |  |
| 1D | 17 | yes | `LongPressButton_17` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 18 |  | `HIDButton_18` | `V3DK_6` | 6 |  |
| 1D | 18 | yes | `LongPressButton_18` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 19 |  | `HIDButton_19` | `V3DK_7` | 7 |  |
| 1D | 19 | yes | `LongPressButton_19` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 20 |  | `HIDButton_20` | `V3DK_8` | 8 |  |
| 1D | 20 | yes | `LongPressButton_20` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 21 |  | `HIDButton_21` | `V3DK_9` | 9 |  |
| 1D | 21 | yes | `LongPressButton_21` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 22 |  | `HIDButton_22` | `V3DK_10` | 10 |  |
| 1D | 22 | yes | `LongPressButton_22` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 77 |  | `HIDButton_77` | `V3DK_11` | STR_11 |  |
| 1D | 77 | yes | `LongPressButton_77` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 78 |  | `HIDButton_78` | `V3DK_12` | STR_12 |  |
| 1D | 78 | yes | `LongPressButton_78` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 23 |  | `HIDButton_23` | `V3DK_ESC` | Esc |  |
| 1C | 24 |  | `HIDButton_24` | `V3DK_ALT` | Alt |  |
| 1C | 25 |  | `HIDButton_25` | `V3DK_SHIFT` | Shift |  |
| 1C | 26 |  | `HIDButton_26` | `V3DK_CTRL` | Ctrl |  |
| 1C | 27 |  | `HIDButton_27` | `V3DK_ROTATE` | Rot |  |
| 1C | 36 |  | `HIDButton_36` | `V3DK_ENTER` | STR_Enter |  |
| 1C | 37 |  | `HIDButton_37` | `V3DK_DELETE` | STR_Delete |  |
| 1C | 103 |  | `HIDButton_103` | `V3DK_VIEW_1` | STR_View_1 |  |
| 1D | 103 | yes | `LongPressButton_103` | `V3DK_SAVE_VIEW_1` | STR_Save_View_1 |  |
| 1C | 104 |  | `HIDButton_104` | `V3DK_VIEW_2` | STR_View_2 |  |
| 1D | 104 | yes | `LongPressButton_104` | `V3DK_SAVE_VIEW_2` | STR_Save_View_2 |  |
| 1C | 105 |  | `HIDButton_105` | `V3DK_VIEW_3` | STR_View_3 |  |
| 1D | 105 | yes | `LongPressButton_105` | `V3DK_SAVE_VIEW_3` | STR_Save_View_3 |  |
| 1C | 175 |  | `HIDButton_175` | `V3DK_TAB` | STR_Tab |  |
| 1C | 176 |  | `HIDButton_176` | `V3DK_SPACE` | STR_Space |  |

## By function

**Function keys** — `V3DK_1`, `V3DK_2`, `V3DK_3`, `V3DK_4`, `V3DK_5`, `V3DK_6`, `V3DK_7`, `V3DK_8`, `V3DK_9`, `V3DK_10`, `V3DK_11`, `V3DK_12`

**Views** — `V3DK_FIT`, `V3DK_TOP`, `V3DK_BOTTOM`, `V3DK_LEFT`, `V3DK_RIGHT`, `V3DK_FRONT`, `V3DK_BACK`, `V3DK_ISO1`, `V3DK_ISO2`, `V3DK_ROLL_CW`, `V3DK_ROLL_CCW`, `V3DK_ROTATE`

**Saved views** — `V3DK_VIEW_1`, `V3DK_VIEW_2`, `V3DK_VIEW_3`, `V3DK_SAVE_VIEW_1`, `V3DK_SAVE_VIEW_2`, `V3DK_SAVE_VIEW_3`

**Keyboard modifiers** — `V3DK_ESC`, `V3DK_ENTER`, `V3DK_DELETE`, `V3DK_TAB`, `V3DK_SPACE`, `V3DK_SHIFT`, `V3DK_CTRL`, `V3DK_ALT`

**Menus** — `V3DK_MENU`

**Display** — `V3DK_VIRTUALLCD`

