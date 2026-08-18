# SpaceMouse Pro — complete key map

`46d:c62b` · SI_CLASS_3DMOUSE · Supported
Inherits `ID_Standard_3D_Mouse`

23 key entries covering 17 distinct keys, read from
`Base.xml`. This is every key the device can report, not just the twelve the
properties panel lets you rebind.

`Report`/`Bit` is what the hardware sends. `Long` marks a key that exists only
as a long press of the key above it and shares its bit.

| Report | Bit | Long | ButtonID | V3DK | Label | LED |
|---|---|---|---|---|---|---|
| 03 | 0001 |  | `HIDButton_1` | `V3DK_MENU` | Menu |  |
| 03 | 0002 |  | `HIDButton_2` | `V3DK_FIT` | Fit |  |
| 03 | 0004 |  | `HIDButton_3` | `V3DK_TOP` | T |  |
| 03 | 0010 |  | `HIDButton_5` | `V3DK_RIGHT` | R |  |
| 03 | 0020 |  | `HIDButton_6` | `V3DK_FRONT` | F |  |
| 03 | 0100 |  | `HIDButton_9` | `V3DK_ROLL_CW` | Roll + |  |
| 03 | 1000 |  | `HIDButton_13` | `V3DK_1` | 1 |  |
| 03 | 2000 |  | `HIDButton_14` | `V3DK_2` | 2 |  |
| 03 | 4000 |  | `HIDButton_15` | `V3DK_3` | 3 |  |
| 03 | 8000 |  | `HIDButton_16` | `V3DK_4` | 4 |  |
| 03 | 00400000 |  | `HIDButton_23` | `V3DK_ESC` | Esc |  |
| 03 | 00800000 |  | `HIDButton_24` | `V3DK_ALT` | Alt |  |
| 03 | 01000000 |  | `HIDButton_25` | `V3DK_SHIFT` | Shift |  |
| 03 | 02000000 |  | `HIDButton_26` | `V3DK_CTRL` | Ctrl |  |
| 03 | 04000000 |  | `HIDButton_27` | `V3DK_ROTATE` | Rot |  |
| 16 | 00001000 | yes | `LongPressButton_13` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 16 | 00002000 | yes | `LongPressButton_14` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 16 | 00004000 | yes | `LongPressButton_15` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 16 | 00008000 | yes | `LongPressButton_16` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| — | — |  | `` | `` | — |  |
| — | — |  | `` | `` | — |  |
| — | — |  | `` | `` | — |  |
| — | — |  | `` | `` | — |  |
