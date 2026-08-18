# Giotto — complete key map

`256f:c63c` · SI_CLASS_3DMOUSE · Prerelease
Inherits `ID_ProductID_C633`

48 key entries covering 37 distinct keys, read from
`Base.xml`. This is every key the device can report, not just the twelve the
properties panel lets you rebind.

`Report`/`Bit` is what the hardware sends. `Long` marks a key that exists only
as a long press of the key above it and shares its bit.

| Report | Bit | Long | ButtonID | V3DK | Label | LED |
|---|---|---|---|---|---|---|
| 1C | 1 |  | `HIDButton_1` | `V3DK_MENU` | Menu | 0 |
| 1C | 2 |  | `HIDButton_2` | `V3DK_FIT` | Fit | 29 |
| 1C | 3 |  | `HIDButton_3` | `V3DK_TOP` | T | 24 |
| 1D | 3 | yes | `LongPressButton_3` | `V3DK_BOTTOM` | B | 24 |
| 1C | 5 |  | `HIDButton_5` | `V3DK_RIGHT` | R | 27 |
| 1D | 5 | yes | `LongPressButton_5` | `V3DK_LEFT` | L | 27 |
| 1C | 6 |  | `HIDButton_6` | `V3DK_FRONT` | F | 26 |
| 1D | 6 | yes | `LongPressButton_6` | `V3DK_BACK` | Bk | 26 |
| 1C | 9 |  | `HIDButton_9` | `V3DK_ROLL_CW` | Roll + | 23 |
| 1D | 9 | yes | `LongPressButton_9` | `V3DK_ROLL_CCW` | Roll - | 23 |
| 1C | 11 |  | `HIDButton_11` | `V3DK_ISO1` | ISO1 | 22 |
| 1D | 11 | yes | `LongPressButton_11` | `V3DK_ISO2` | ISO2 | 22 |
| 1C | 13 |  | `HIDButton_13` | `V3DK_1` | 1 | 8 |
| 1D | 13 | yes | `LongPressButton_13` | `V3DK_LCDBUTTONMAP` | STR_V3DK_LCDBUTTONMAP | 8 |
| 1C | 14 |  | `HIDButton_14` | `V3DK_2` | 2 | 9 |
| 1D | 14 | yes | `LongPressButton_14` | `V3DK_LCDBUTTONMAP` | STR_V3DK_LCDBUTTONMAP | 9 |
| 1C | 15 |  | `HIDButton_15` | `V3DK_3` | 3 | 10 |
| 1D | 15 | yes | `LongPressButton_15` | `V3DK_LCDBUTTONMAP` | STR_V3DK_LCDBUTTONMAP | 10 |
| 1C | 16 |  | `HIDButton_16` | `V3DK_4` | 4 | 11 |
| 1D | 16 | yes | `LongPressButton_16` | `V3DK_LCDBUTTONMAP` | STR_V3DK_LCDBUTTONMAP | 11 |
| 1C | 17 |  | `HIDButton_17` | `V3DK_5` | 5 | 12 |
| 1D | 17 | yes | `LongPressButton_17` | `V3DK_LCDBUTTONMAP` | STR_V3DK_LCDBUTTONMAP | 12 |
| 1C | 18 |  | `HIDButton_18` | `V3DK_6` | 6 | 13 |
| 1D | 18 | yes | `LongPressButton_18` | `V3DK_LCDBUTTONMAP` | STR_V3DK_LCDBUTTONMAP | 13 |
| 1C | 19 |  | `HIDButton_19` | `V3DK_7` | 7 | 14 |
| 1D | 19 | yes | `LongPressButton_19` | `V3DK_LCDBUTTONMAP` | STR_V3DK_LCDBUTTONMAP | 14 |
| 1C | 20 |  | `HIDButton_20` | `V3DK_8` | 8 | 15 |
| 1D | 20 | yes | `LongPressButton_20` | `V3DK_LCDBUTTONMAP` | STR_V3DK_LCDBUTTONMAP | 15 |
| 1C | 21 |  | `HIDButton_21` | `V3DK_9` | 9 | 16 |
| 1D | 21 | yes | `LongPressButton_21` | `V3DK_LCDBUTTONMAP` | STR_V3DK_LCDBUTTONMAP | 16 |
| 1C | 22 |  | `HIDButton_22` | `V3DK_10` | 10 | 17 |
| 1D | 22 | yes | `LongPressButton_22` | `V3DK_LCDBUTTONMAP` | STR_V3DK_LCDBUTTONMAP | 17 |
| 1C | 77 |  | `HIDButton_77` | `V3DK_11` | STR_11 | 18 |
| 1D | 77 | yes | `LongPressButton_77` | `V3DK_LCDBUTTONMAP` | STR_V3DK_LCDBUTTONMAP | 18 |
| 1C | 78 |  | `HIDButton_78` | `V3DK_12` | STR_12 | 19 |
| 1D | 78 | yes | `LongPressButton_78` | `V3DK_LCDBUTTONMAP` | STR_V3DK_LCDBUTTONMAP | 19 |
| 1C | 23 |  | `HIDButton_23` | `V3DK_ESC` | Esc | 6 |
| 1C | 24 |  | `HIDButton_24` | `V3DK_ALT` | Alt | 2 |
| 1C | 25 |  | `HIDButton_25` | `V3DK_SHIFT` | Shift | 3 |
| 1C | 26 |  | `HIDButton_26` | `V3DK_CTRL` | Ctrl | 4 |
| 1C | 27 |  | `HIDButton_27` | `V3DK_ROTATE` | Rot | 25 |
| 1C | 36 |  | `HIDButton_36` | `V3DK_ENTER` | STR_Enter | 7 |
| 1C | 37 |  | `HIDButton_37` | `V3DK_DELETE` | STR_Delete | 20 |
| 1C | 175 |  | `HIDButton_175` | `V3DK_TAB` | STR_Tab | 5 |
| 1C | 176 |  | `HIDButton_176` | `V3DK_SPACE` | STR_Space | 1 |
| 1C | 177 |  | `HIDButton_177` | `V3DK_NORMAL` | STR_Normal | 28 |
| 1C | 178 |  | `HIDButton_178` | `V3DK_VIEWS` | STR_Views | 21 |
| 1D | 178 | yes | `LongPressButton_178` | `V3DK_SAVE_VIEWS` | STR_SaveViews | 21 |
