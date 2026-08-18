# Keyboard Pro — complete key map

`256f:c668` · SI_CLASS_KEYBOARD · Supported
Inherits `ID_Standard_Keyboard`

30 key entries covering 19 distinct keys, read from
`Base.xml`. This is every key the device can report, not just the twelve the
properties panel lets you rebind.

`Report`/`Bit` is what the hardware sends. `Long` marks a key that exists only
as a long press of the key above it and shares its bit.

| Report | Bit | Long | ButtonID | V3DK | Label | LED |
|---|---|---|---|---|---|---|
| 1C | 41 |  | `HIDButton_41` | `V3DX_F1` | 3Dx F1 |  |
| 1C | 42 |  | `HIDButton_42` | `V3DX_F2` | 3Dx F2 |  |
| 1C | 43 |  | `HIDButton_43` | `V3DX_F3` | 3Dx F3 |  |
| 1C | 44 |  | `HIDButton_44` | `V3DX_F4` | 3Dx F4 |  |
| 1C | 45 |  | `HIDButton_45` | `V3DX_F5` | 3Dx F5 |  |
| 1C | 46 |  | `HIDButton_46` | `V3DX_F6` | 3Dx F6 |  |
| 1C | 47 |  | `HIDButton_47` | `V3DX_F7` | 3Dx F7 |  |
| 1C | 48 |  | `HIDButton_48` | `V3DX_F8` | 3Dx F8 |  |
| 1C | 49 |  | `HIDButton_49` | `V3DX_F9` | 3Dx F9 |  |
| 1C | 50 |  | `HIDButton_50` | `V3DX_F10` | 3Dx F10 |  |
| 1C | 51 |  | `HIDButton_51` | `V3DX_F11` | 3Dx F11 |  |
| 1C | 52 |  | `HIDButton_52` | `V3DX_F12` | 3Dx F12 |  |
| 1C | 53 |  | `HIDButton_53` | `V3DX_MICROPHONE_MUTE` | Microphone Mute |  |
| 1C | 54 |  | `HIDButton_54` | `V3DX_FN` | STR_V3DX_FN |  |
| 1C | 474 |  | `HIDButton_55` | `V3DX_VOLUME_MUTE` | Volume Mute |  |
| 1C | 475 |  | `HIDButton_56` | `V3DX_VOLUME_DOWN` | Volume Down |  |
| 1C | 476 |  | `HIDButton_57` | `V3DX_VOLUME_UP` | Volume Up |  |
| 1C | 326 |  | `HIDButton_58` | `V3DX_PRINTSCREEN` | STR_V3DX_PRINTSCREEN |  |
| 1D | 41 | yes | `LongPressButton_41` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 42 | yes | `LongPressButton_42` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 43 | yes | `LongPressButton_43` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 44 | yes | `LongPressButton_44` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 45 | yes | `LongPressButton_45` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 46 | yes | `LongPressButton_46` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 47 | yes | `LongPressButton_47` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 48 | yes | `LongPressButton_48` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 49 | yes | `LongPressButton_49` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 50 | yes | `LongPressButton_50` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 51 | yes | `LongPressButton_51` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 52 | yes | `LongPressButton_52` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
