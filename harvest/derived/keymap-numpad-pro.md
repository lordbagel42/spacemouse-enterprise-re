# Numpad Pro — complete key map

`256f:c665` · SI_CLASS_KEYBOARD · Supported
Inherits `ID_Standard_Keyboard`

29 key entries covering 26 distinct keys, read from
`Base.xml`. This is every key the device can report, not just the twelve the
properties panel lets you rebind.

`Report`/`Bit` is what the hardware sends. `Long` marks a key that exists only
as a long press of the key above it and shares its bit.

| Report | Bit | Long | ButtonID | V3DK | Label | LED |
|---|---|---|---|---|---|---|
| 1C | 193 |  | `HIDButton_193` | `V3DX_NP_F1` | 3Dx NumPad F1 |  |
| 1C | 194 |  | `HIDButton_194` | `V3DX_NP_F2` | 3Dx NumPad F2 |  |
| 1C | 195 |  | `HIDButton_195` | `V3DX_NP_F3` | 3Dx NumPad F3 |  |
| 1C | 196 |  | `HIDButton_196` | `V3DX_NP_F4` | 3Dx NumPad F4 |  |
| 1D | 193 | yes | `LongPressButton_193` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 194 | yes | `LongPressButton_194` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 195 | yes | `LongPressButton_195` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1D | 196 | yes | `LongPressButton_196` | `V3DK_VIRTUALLCD` | VirtualLCD |  |
| 1C | 359 |  | `HIDButton_197` | `V3DX_NP_EQUALS` | STR_V3DX_NP_EQUALS |  |
| 1C | 438 |  | `HIDButton_198` | `V3DX_NP_OPENPAREN` | STR_V3DX_NP_OPENPAREN |  |
| 1C | 439 |  | `HIDButton_199` | `V3DX_NP_CLOSEPAREN` | STR_V3DX_NP_CLOSEPAREN |  |
| 1C | 443 |  | `HIDButton_200` | `V3DX_NP_BACKSPACE` | STR_V3DX_NP_BACKSPACE |  |
| 1C | 444 |  | `HIDButton_201` | `V3DX_NP_DELETE` | STR_V3DX_NP_DELETE |  |
| 1C | 340 |  | `HIDButton_202` | `V3DX_NP_SLASH` | STR_V3DX_NP_SLASH |  |
| 1C | 341 |  | `HIDButton_203` | `V3DX_NP_STAR` | STR_V3DX_NP_STAR |  |
| 1C | 342 |  | `HIDButton_204` | `V3DX_NP_MINUS` | STR_V3DX_NP_MINUS |  |
| 1C | 343 |  | `HIDButton_205` | `V3DX_NP_PLUS` | STR_V3DX_NP_PLUS |  |
| 1C | 344 |  | `HIDButton_206` | `V3DX_NP_ENTER` | STR_V3DX_NP_ENTER |  |
| 1C | 345 |  | `HIDButton_207` | `V3DX_NP_1` | STR_V3DX_NP_1 |  |
| 1C | 346 |  | `HIDButton_208` | `V3DX_NP_2` | STR_V3DX_NP_2 |  |
| 1C | 347 |  | `HIDButton_209` | `V3DX_NP_3` | STR_V3DX_NP_3 |  |
| 1C | 348 |  | `HIDButton_210` | `V3DX_NP_4` | STR_V3DX_NP_4 |  |
| 1C | 349 |  | `HIDButton_211` | `V3DX_NP_5` | STR_V3DX_NP_5 |  |
| 1C | 350 |  | `HIDButton_212` | `V3DX_NP_6` | STR_V3DX_NP_6 |  |
| 1C | 351 |  | `HIDButton_213` | `V3DX_NP_7` | STR_V3DX_NP_7 |  |
| 1C | 352 |  | `HIDButton_214` | `V3DX_NP_8` | STR_V3DX_NP_8 |  |
| 1C | 353 |  | `HIDButton_215` | `V3DX_NP_9` | STR_V3DX_NP_9 |  |
| 1C | 354 |  | `HIDButton_216` | `V3DX_NP_0` | STR_V3DX_NP_0 |  |
| 1C | 355 |  | `HIDButton_217` | `V3DX_NP_DOT` | 3Dx NumPad DotComma |  |
