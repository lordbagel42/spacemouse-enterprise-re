# 3Dconnexion SpaceMouse Enterprise — USB Protocol

Reverse-engineered reference for building a Linux client with full device support,
including the **640×150 LCD** and the **on-device configuration channel**.

- **Device:** `256f:c633` (3Dconnexion SpaceMouse Enterprise)
- **Firmware/`bcdDevice` on the unit used here:** `0x0442`
- **Sources:** live USB/HID enumeration on Windows 11; static analysis of the macOS
  `3DconnexionHelper` (10.8.13 r3908) which retains Objective-C symbol names; and live
  read/write experiments against real hardware.
- **Verification status:** every claim marked ✅ was confirmed on hardware. Claims marked
  ⚠️ are derived from the driver binary but not independently exercised.

---

## 1. USB topology

`bNumConfigurations = 1`, one configuration, **two interfaces**. Windows' `usbccgp`
splits these into separate device nodes, and WinUSB reports a *filtered* configuration
descriptor containing only interface 0 — read the descriptor from the parent hub if you
need the whole thing.

Full configuration descriptor (57 bytes, as read from the hub):

```
09 02 39 00 02 01 00 80 96                 Configuration: 2 interfaces, bus-powered, 300 mA
  09 04 00 00 01 ff 00 00 00               Interface 0: class FFh vendor-specific, 1 endpoint
    07 05 01 02 40 00 01                     EP 0x01  BULK OUT, wMaxPacketSize 64, bInterval 1
  09 04 01 00 02 03 00 00 00               Interface 1: class 03h HID, subclass 0, protocol 0
    09 21 11 01 00 01 22 4a 01               HID descriptor, bcdHID 1.11, report desc 330 bytes
    07 05 82 03 10 00 01                     EP 0x82  INTERRUPT IN,  16 bytes, bInterval 1
    07 05 03 03 08 00 0a                     EP 0x03  INTERRUPT OUT,  8 bytes, bInterval 10
```

| Interface | Class | Endpoint | Purpose |
|---|---|---|---|
| **0** | `0xFF` vendor | `0x01` bulk OUT, 64 B | **LCD image transfer** (§3) |
| **1** | `0x03` HID | `0x82` int IN 16 B / `0x03` int OUT 8 B | Motion, buttons, configuration (§2, §4) |

Strings: `iManufacturer="3Dconnexion"`, `iProduct="SpaceMouse Enterprise"`, **no serial number**
(`iSerialNumber = 0`), so you cannot distinguish two units by USB serial.

Bulk max-packet is 64 bytes, i.e. this is a **full-speed (12 Mbit/s) device** despite
`bcdUSB = 0x0200`. That is the hard ceiling on display bandwidth.

### Linux notes

Interface 0 has no kernel driver and is claimed directly with libusb. Interface 1 binds to
`usbhid` and is reachable via `/dev/hidraw*`. A udev rule such as:

```
SUBSYSTEM=="usb", ATTR{idVendor}=="256f", ATTR{idProduct}=="c633", MODE="0660", TAG+="uaccess"
KERNEL=="hidraw*", ATTRS{idVendor}=="256f", ATTRS{idProduct}=="c633", MODE="0660", TAG+="uaccess"
```

gives an unprivileged session access to both. On interface 0 you only need
`libusb_claim_interface(handle, 0)` — there is **no** alternate-setting selection and
**no initialisation handshake** (§3.4).

---

## 2. Input reports (interface 1, EP `0x82`)

Top-level collection is Generic Desktop / **Multi-axis Controller** (`0x01` / `0x08`).
`InputReportByteLength = 13` including the leading report-ID byte.

### 2.1 Report `0x01` — motion ✅

13 bytes: report ID followed by **six signed little-endian 16-bit** axis values.

```
byte:  0    1  2    3  4    5  6    7  8    9 10   11 12
      0x01  X      Y      Z      Rx     Ry     Rz
```

- Logical range **−350 … +350**; physical range −1400 … +1400 (the HID descriptor declares
  a 4× physical scaling, which you can ignore and treat the logical value as the reading).
- Sent at roughly **62 Hz** while the puck is displaced (observed 16 ms spacing), and the
  device stops sending once it returns to centre — the final report is all-zero, so
  a client should treat "no reports" as "hold last value" and rely on the zero report
  to know motion ended.
- Axis semantics: X/Y/Z are translation, Rx/Ry/Rz rotation. Sign conventions follow the
  usual 3Dconnexion arrangement; the `Buttons.strings` table in the macOS bundle names the
  twelve directions (Right/In/Down/Tilt-Back/Roll-Left/Spin-CW and their opposites).

Example capture (real data):

```
01 f6 ff 00 00 32 00 ac ff eb 00 13 00
   X=-10   Y=0    Z=+50  Rx=-84 Ry=+235 Rz=+19
```

### 2.2 Report `0x03` — button bitmap ✅

5 significant bytes (padded to 13). **31 buttons**, HID Button-page usages `1..31`,
packed LSB-first starting at byte 1.

```
byte:  0    1        2        3        4
      0x03  b1..b8   b9..b16  b17..b24 b25..b31
```

Bit *n* (0-based) within that 31-bit field = HID button usage *n+1*. An all-zero report
means every button is released. The whole current state is sent on every change, so a
client should diff against the previous report rather than assume edge events.

### 2.3 Report `0x1C` — button scan code ✅

Emitted immediately after every `0x03` report (~5 ms later). Byte 1 is a **scalar button
code**, or `0x00` on release. The descriptor declares 256 Button-page usages, but only
byte 1 is ever populated and it behaves as a single integer, not a bitmap.

For buttons that exist in the 31-bit map, this code equals the **HID button index**:

```
03 00 10 00 00 ...   -> button #13 down
1c 0d 00 00 00 ...   -> 0x0d = 13
03 00 00 00 00 ...   -> all released
1c 00 00 00 00 ...   -> 0
```

**This report is not redundant — it is the only way to see the Enterprise's extra keys.** ✅

The Enterprise has more physical keys than the 31 usages of report `0x03`. For those keys
the device sends an all-zero `0x03` report *and* a `0x1C` report carrying a code **greater
than 31**:

```
03 00 00 00 00 ...   -> report 0x03 is ALL ZERO (nothing in the 31-bit map)
1c 4d 00 00 00 ...   -> 0x4d = 77  <- the actual keypress
```

So a client **must not** treat an all-zero `0x03` as "nothing happened" when it is
followed by a non-zero `0x1C`. Track button state from `0x03` for codes 1–31 and from
`0x1C` for codes above 31.

Codes observed for extended keys on this unit (each a distinct physical key, verified by
repeat-pressing): **36, 37, 77, 78, 103, 104, 175, 176**. All of them are now named — the
driver's own device table gives the mapping directly; see §2.5.

### 2.4 Report `0x1D` — long press ⚠️

Declared as 256 usages on vendor page `0xFF00`. Never observed firing here, including while
exercising the extended keys of §2.3 — those go through `0x1C`.

The driver's device table says what it is for: **`0x1D` is the long-press channel**. Every
long-press key in `Base.xml` carries `<ReportID>1D</ReportID>` with the same `<Number>` as
its short-press twin, distinguished by a `<LongPressMask>`:

```xml
<Button>
  <Event><ReportID>1C</ReportID><Number>3</Number></Event>
  <ButtonID>HIDButton_3</ButtonID><V3DKID>V3DK_TOP</V3DKID>
</Button>
<Button>
  <Event><ReportID>1D</ReportID><Number>3</Number><LongPressMask>00000004</LongPressMask></Event>
  <ButtonID>LongPressButton_3</ButtonID><V3DKID>V3DK_BOTTOM</V3DKID>
</Button>
```

That is why the Enterprise has no separate Bottom, Left, Back, Roll− or ISO2 key: each is a
long press of the key above it, sharing one bit. Sixteen of the device's forty keys are
reached this way.

This is read from configuration, **not confirmed on hardware** — `0x1D` stayed silent in
testing. The likely reason is that the timing is measured host-side, with the driver
deciding a press was "long" and the device never sending `0x1D` at all; a client that
implements long press by timing `0x1C` itself will behave correctly either way. Worth
re-testing by holding a view key for >500 ms with tracing on.

### 2.5 Button numbering and the V3DK mapping ✅

3Dconnexion's software refers to buttons by symbolic `V3DK_*` names, indexed by the table
in `3DconnexionHelper.app/Contents/Resources/en.lproj/Buttons.strings`. Indices 0–13 in
that table are the twelve motion directions plus the two "zero" pseudo-buttons, so the
physical keys begin at index 14.

**Verified relationship:** `V3DK index = HID button usage + 13`.

This was confirmed at four independent anchor points — Menu→#1, Fit→#2, keys 1–4→#13–16,
and Esc/Alt/Shift/Ctrl→#23–26 — all consistent.

| HID usage | V3DK idx | Name | HID usage | V3DK idx | Name |
|---|---|---|---|---|---|
| 1 | 14 | `V3DK_MENU` ✅ | 17 | 30 | `V3DK_5` |
| 2 | 15 | `V3DK_FIT` ✅ | 18 | 31 | `V3DK_6` |
| 3 | 16 | `V3DK_TOP` | 19 | 32 | `V3DK_7` |
| 4 | 17 | `V3DK_LEFT` | 20 | 33 | `V3DK_8` |
| 5 | 18 | `V3DK_RIGHT` | 21 | 34 | `V3DK_9` |
| 6 | 19 | `V3DK_FRONT` | 22 | 35 | `V3DK_10` |
| 7 | 20 | `V3DK_BOTTOM` | 23 | 36 | `V3DK_ESC` ✅ |
| 8 | 21 | `V3DK_BACK` | 24 | 37 | `V3DK_ALT` ✅ |
| 9 | 22 | `V3DK_ROLL_CW` | 25 | 38 | `V3DK_SHIFT` ✅ |
| 10 | 23 | `V3DK_ROLL_CCW` | 26 | 39 | `V3DK_CTRL` ✅ |
| 11 | 24 | `V3DK_ISO1` | 27 | 40 | `V3DK_ROTATE` (rotations on/off) |
| 12 | 25 | `V3DK_ISO2` | 28 | 41 | pan/zoom on/off |
| 13 | 26 | `V3DK_1` ✅ | 29 | 42 | dominant-axis on/off |
| 14 | 27 | `V3DK_2` ✅ | 30 | 43 | `V3DK_PLUS` |
| 15 | 28 | `V3DK_3` ✅ | 31 | 44 | `V3DK_MINUS` |
| 16 | 29 | `V3DK_4` ✅ | | | |

Higher V3DK indices exist in the table — 60 Enter, 61 Delete, 62–63 keys 11–12,
64–69 View 1/2/3 and their save variants, 70 Tab, 71 Space. These keys are delivered
via report `0x1C` only (§2.3), and **the `+13` offset does not extend to them**: the
observed `0x1C` codes (36, 37, 77, 78, 103, 104, 175, 176) do not correspond to those
V3DK indices under any constant offset, and code 36 collides with `V3DK_ESC`'s own
index while `V3DK_ESC` itself reports as `0x1C = 23`. The extended keys use a separate
code space.

**That code space is the driver's `HIDButton_N` numbering, and it is published.** ✅
`Base.xml` in the 3DxWare configuration tree carries a `<Device>` entry per product whose
`<ButtonInfo>` lists, for every physical key, the report ID, the code, and the `V3DK_*`
name. No key-by-key pressing was needed — the mapping was simply read out:

| `0x1C` code | V3DK | Long press (`0x1D`) |
|---|---|---|
| 36 | `V3DK_ENTER` | — |
| 37 | `V3DK_DELETE` | — |
| 77 | `V3DK_11` | `V3DK_VIRTUALLCD` |
| 78 | `V3DK_12` | `V3DK_VIRTUALLCD` |
| 103 | `V3DK_VIEW_1` | `V3DK_SAVE_VIEW_1` |
| 104 | `V3DK_VIEW_2` | `V3DK_SAVE_VIEW_2` |
| 105 | `V3DK_VIEW_3` | `V3DK_SAVE_VIEW_3` |
| 175 | `V3DK_TAB` | — |
| 176 | `V3DK_SPACE` | — |

Code **105** was not in the observed set only because View 3 went unpressed during capture;
it follows 103 and 104 exactly as expected. Codes 77, 78 and 103 are independently
corroborated by the driver's own telemetry, which logs presses by `HIDButton_N` and records
all three on this unit.

Note the numbering is *not* dense and not ordered by physical position: keys 11 and 12 sit
at 77–78, far from keys 1–10 at 13–22. Reading it out beats inferring it.

The full table — all 40 keys of the Enterprise, and 23 other devices — is in
[`harvest/derived/keymap-spacemouse-enterprise.md`](harvest/derived/keymap-spacemouse-enterprise.md),
regenerated by `tools/cfg_extract.py`.

---

## 3. The LCD display (interface 0, EP `0x01` bulk OUT)

This is the part with no public documentation. All of it is confirmed working on hardware.

### 3.1 Panel geometry ✅

| Property | Value |
|---|---|
| Resolution | **640 × 150** pixels |
| Pixel format | **BGR565**, 16 bpp, little-endian |
| Row stride | 1280 bytes (no padding) |
| Pixel data | 192 000 bytes |
| **Framebuffer length** | **192 512 bytes** (`0x2EE00`) |

The framebuffer you compress is `0x2EE00` bytes even though only the first 192 000 are
displayed. The trailing 512 bytes are ignored — 3Dconnexion's own driver `malloc()`s the
buffer without clearing it, so whatever garbage lands there is provably harmless. Send
zeros.

**BGR565, not RGB565** — blue occupies the high bits. From the driver's conversion loop:

```c
uint16_t px = ((b >> 3) << 11) | ((g >> 2) << 5) | (r >> 3);
fb[y*1280 + x*2 + 0] = px & 0xFF;   /* little-endian */
fb[y*1280 + x*2 + 1] = px >> 8;
```

Pixels outside the source image are written as `0x0000` (black); the driver clamps rather
than wraps.

### 3.2 Payload compression ✅

The payload is **zlib-compressed with the `Z_FIXED` strategy, with the 2-byte zlib header
stripped**. The reference driver calls:

```c
deflateInit2_(&s, Z_DEFAULT_COMPRESSION, Z_DEFLATED,
              15,        /* windowBits = 15 -> zlib wrapper */
              8,         /* memLevel */
              Z_FIXED,   /* strategy = 4  <-- REQUIRED */
              "1.2.12", sizeof(z_stream));
deflate(&s, Z_FINISH);
/* then transmits buffer+2, length total_out-2 */
```

So the wire payload is: **raw DEFLATE data followed by the 4-byte big-endian Adler-32**
of the *uncompressed* framebuffer. (windowBits 15 produces a zlib stream; skipping two
bytes removes its header but leaves the Adler-32 trailer intact.)

`Z_FIXED` is not a performance choice — **it is mandatory**. Tested on hardware:

| Block type | Result |
|---|---|
| Stored (BTYPE=00) | ✅ displays correctly |
| Fixed Huffman (BTYPE=01) | ✅ displays correctly |
| **Dynamic Huffman (BTYPE=10)** | ❌ **silently ignored — frame never appears** |

The firmware's inflate implements only stored and fixed-Huffman blocks. A dynamic-Huffman
frame is dropped with no error and no stall, so if your images never appear this is the
first thing to check. Anything built on stock zlib must pass `Z_FIXED`; anything built on
a hand-rolled encoder must emit `BTYPE=01` or `00`.

This also caps compression: fixed Huffman spends 8–9 bits per literal regardless of
symbol frequency. Measured on this panel — colour bars 70× (vs 91× with dynamic),
solid fill 157×, a photographic image ~13×.

### 3.3 Frame format ✅

Each frame is **two separate bulk transfers** on EP `0x01`:

**Transfer 1 — a 512-byte header:**

| Offset | Size | Value | Meaning |
|---|---|---|---|
| 0 | 1 | `0x11` / `0x15` | flags — see below |
| 1 | 1 | `0x0f` | constant |
| 2 | 4 | uint32 LE | **payload byte count** (transfer 2's length) |
| 6 | 5 | `00 00 00 00 00` | zero |
| 11 | 2 | `3f 01` | constant (`0x013F`) |
| 13 | 2 | `ef 00` | constant (`0x00EF`) |
| 15 | 1 | `0x0f` | constant |
| 16 | 496 | `00` | zero padding to 512 |

**Transfer 2 —** the payload from §3.2, exactly the length declared at offset 2.

Flag bits in byte 0:

- `0x01` — payload is compressed. The SpacePilot Pro uses `0x10` here and sends its
  framebuffer *uncompressed*, so this bit is the compression switch.
- `0x04` — **"first frame" / slide-in transition.** Set it and the device plays an
  animated wipe up the panel before showing the image.

So `0x15` = compressed + transition, `0x11` = compressed, no transition.

> **Practical warning.** Only ever set `0x04` on the first frame after claiming the
> interface. Setting it on every frame of an animation makes the device replay its wipe
> transition constantly, which looks like a bar scrolling up the screen and the image
> jumping between distant frames. This was observed and then fixed during this work.
> The method in the macOS driver that requests the effect is literally called
> `enableSlideEffect`, and its entire body clears the per-display "already sent a frame"
> flag so the next frame re-sets `0x04`.

The constants at offsets 11–14 (`0x013F` = 319, `0x00EF` = 239) look like a 320×240
bounding box and are **byte-identical in the SpacePilot Pro header**, whose panel really
is 320×240. They are therefore not SpaceMouse Enterprise geometry and appear to be an
inherited, ignored field. Reproduce them verbatim.

Note the 512-byte header is an exact multiple of the 64-byte max packet, so it ends on a
full packet with no short-packet terminator; the device relies on the fixed length. If
your payload length happens to be a multiple of 64 you may need a zero-length packet to
terminate it — WinUSB and libusb both handle this if you simply issue one transfer of the
exact length.

### 3.4 Opening the display ✅

There is no handshake. The macOS driver enumerates USB interfaces matching
`bInterfaceClass = 0xFF`, subclass 0, protocol 0, alternate setting 0, takes the **first**
match, calls `USBInterfaceOpen`, and writes to pipe reference 1 — which is the first
endpoint of that interface, i.e. **EP `0x01`**. No `SET_INTERFACE`, no vendor control
request, no mode-setting write. Claim it and start sending frames.

### 3.5 Throughput and refresh rate ✅

Measured on real hardware, driving frames as fast as they are accepted:

| Payload | Frame time | Rate |
|---|---|---|
| 1 222 B (solid colour) | 13.3 ms | **75 fps** |
| 14.6 kB (photo, avg) | 60 ms | **16.8 fps** |
| 192 531 B (uncompressed) | 714 ms | **1.4 fps** |

This fits `frame_time ≈ 13.3 ms + payload / 270 kB/s`. There is a fixed ~13 ms per-frame
cost and an effective throughput of about **270 kB/s** — roughly a quarter of the
full-speed bulk ceiling, so the limit is the device's inflate-and-blit, not the bus.

**Compressed size is what determines framerate.** Halving the payload nearly doubles the
rate. Improving the LZ77 match search past a chain length of ~128 is not worth it (18 188
→ 18 172 bytes at 16× the effort); reducing image entropy is far more effective.

For reference, 3Dconnexion's own driver **rate-limits itself to one frame every 0.5 s**
(1.0 s for the first frame) — see the delay table `{0.5, 1.0}` in `sendImage:toDisplay:`.
Nothing in the *device* requires that, and 16.8 fps of full-panel photographic video and
75 fps of low-entropy content were both sustained here without errors or resets. But see
the next section for why that self-imposed limit is not as silly as it looks.

### 3.7 The stream is stateful — a partial frame desyncs the device permanently ✅

**This is the most important robustness property of the protocol, and it is easy to hit.**

The device tracks the payload byte count declared in the header. If a writer stops
part-way through a payload — crash, kill, unplugged cable, cancelled transfer — the device
is left waiting for the remaining bytes. It then consumes the *next* frame's 512-byte
header as payload data, and every subsequent frame is offset. The panel shows permanent
noise and never self-recovers.

Verified on hardware: after force-killing a streaming writer, even a **stored
(uncompressed) solid-colour frame** rendered as noise, which rules out any encoder fault.

Recovery attempts that **do not** work:

| Attempt | Result |
|---|---|
| `WinUsb_AbortPipe` / `ResetPipe` / `FlushPipe` on the bulk pipe | no effect — host-side only |
| Sending several throwaway black frames after a pipe reset | no effect |
| `IOCTL_USB_HUB_CYCLE_PORT` on the parent hub | fails, error 31 (unsupported on this xHCI stack) |
| `CM_Query_And_Remove_SubTree` + `CM_Reenumerate_DevNode` | CONFIGRET 51, vetoed without admin |

The only thing that recovers it is **re-enumerating the device**: physically replugging, or
`pnputil /restart-device "<instance-id>"` from an elevated prompt.

Implications for a client:

- **Always finish the current frame before closing the handle.** Do not cancel an
  in-flight bulk transfer. On Linux, install a `SIGINT`/`SIGTERM` handler that lets the
  writer drain rather than exiting from the signal handler.
- Treat header+payload as one atomic unit. Never abandon it between the two writes.
- Because `libusb_reset_device()` triggers a USB port reset and re-enumeration, a Linux
  client *can* self-heal: call it on startup, or expose a "reset display" command. That is
  a real advantage over the Windows/WinUSB path, where the equivalent needs admin.
- A watchdog that resets on garbage is not possible from the host — there is no read
  endpoint and no status report, so the device's parser state is not observable.

### 3.8 Bus contention — this matters more than the framerate ✅

Because this is a **full-speed** device, sustained bulk traffic to the LCD can starve the
interrupt endpoints of *other* devices sharing the same USB controller. Observed directly
on the test machine: streaming at ~110 kB/s made the **entire system stutter**, including
keystrokes, because the laptop's internal keyboard sits on the same xHCI root hub as the
SpaceMouse:

```
SpaceMouse Enterprise   PCIROOT(0)#PCI(1400)#USBROOT(0)#USB(8)
internal keyboard       PCIROOT(0)#PCI(1400)#USBROOT(0)#USB(6)
```

Dropping to **~30 kB/s removed the stutter entirely** with no other change. This is almost
certainly why 3Dconnexion caps its own driver at 2 fps: on a full-speed device that shares
a controller with input hardware, bandwidth politeness matters more than refresh rate.

Guidance for a client:

- Default to a conservative byte rate (**~48 kB/s** was comfortable here) rather than a
  frame rate, since payload size varies hugely with content.
- **Skip unchanged frames.** A static image should cost zero bandwidth. In practice a
  desktop mirror skips the large majority of frames.
- Check the topology before going fast. On Linux compare the bus/port path of the
  SpaceMouse against your input devices:
  ```
  for d in /sys/bus/usb/devices/*; do
      printf '%s %s:%s\n' "$d" "$(cat $d/idVendor 2>/dev/null)" "$(cat $d/idProduct 2>/dev/null)"
  done
  ```
  If the SpaceMouse is on a **different controller** from the keyboard/mouse, high frame
  rates are safe.
- Requesting an unreachable rate is harmless — you simply get the ceiling. Asking for
  90 fps yielded a measured 30.2 fps on a ~5 kB payload, matching the model exactly.

### 3.6 Worked example

```c
/* 1. build the framebuffer */
uint8_t fb[0x2EE00] = {0};
for (int y = 0; y < 150; y++)
  for (int x = 0; x < 640; x++) {
      uint16_t px = ((b>>3)<<11) | ((g>>2)<<5) | (r>>3);
      fb[y*1280 + x*2]     = px & 0xFF;
      fb[y*1280 + x*2 + 1] = px >> 8;
  }

/* 2. compress: MUST be Z_FIXED */
z_stream s = {0};
s.next_in = fb; s.avail_in = sizeof fb;
s.next_out = zbuf; s.avail_out = compressBound(sizeof fb);
deflateInit2_(&s, Z_DEFAULT_COMPRESSION, Z_DEFLATED, 15, 8, Z_FIXED,
              ZLIB_VERSION, sizeof s);
deflate(&s, Z_FINISH);
deflateEnd(&s);
size_t payload_len = s.total_out - 2;      /* drop the 2-byte zlib header */
uint8_t *payload   = zbuf + 2;

/* 3. header */
uint8_t hdr[512] = {0};
hdr[0]  = first_frame ? 0x15 : 0x11;
hdr[1]  = 0x0f;
hdr[2]  = payload_len & 0xFF;
hdr[3]  = (payload_len >> 8)  & 0xFF;
hdr[4]  = (payload_len >> 16) & 0xFF;
hdr[5]  = (payload_len >> 24) & 0xFF;
hdr[11] = 0x3f; hdr[12] = 0x01;
hdr[13] = 0xef; hdr[14] = 0x00;
hdr[15] = 0x0f;

/* 4. two bulk writes to EP 0x01 */
libusb_bulk_transfer(h, 0x01, hdr,     512,         &n, 1000);
libusb_bulk_transfer(h, 0x01, payload, payload_len, &n, 1000);
```

---

## 4. Configuration — HID feature reports (interface 1)

The on-device configuration channel is **HID feature reports on the vendor-defined usage
page `0xFF00`**, not the bulk interface. `FeatureReportByteLength = 8` including the
report-ID byte, but each report has its own shorter true length and should be sent at
that length.

On Linux, use `HIDIOCSFEATURE` / `HIDIOCGFEATURE` on `/dev/hidraw*`, with the report ID
as the first byte of the buffer.

### 4.1 Report map

| ID | Data bytes | R/W | Meaning |
|---|---|---|---|
| `0x05` | 1 | W only | unknown |
| `0x06` | 1 | R/W | unknown; reads `0x03` |
| `0x07` | 1 | W only | unknown |
| `0x08` | 7 | R | device identity — reads `4b 00 01 07 b8 12 c5`, static |
| `0x09` | 7 | R | **live raw sensor values** (see below) |
| `0x0A` | 7 | R | **live raw sensor values** (see below) |
| `0x0B` | 1 | W only | unknown |
| `0x0F` | 1 | W only | **splash screen** — driver writes `0x01` ✅ |
| `0x11` | 1 | W only | **LCD brightness, 0…100** ✅ |
| `0x13` | 1 | R/W | unknown; reads `0x1a` |
| `0x14` | 4 | R/W | **device behaviour block** — driver writes `fc ff 07 1c` ✅ |
| `0x15` | 1 | R/W | **driver writes `0x64` (100)** ✅ |
| `0x19` | 4 | W only | unknown |
| `0x1A` | 7 | R/W | unknown; reads all zero |

`0x09` and `0x0A` **changed between two consecutive reads with the puck untouched**, so
they are live telemetry, not stored calibration. `0x09` reads around `0x7F–0x86` and
`0x0A` around `0xB3–0xC0` — consistent with raw ADC readings from the six-DoF optical
sensor. Useful for diagnostics; do not write them.

⚠️ **Do not fuzz the write-only reports.** `0x05`, `0x07`, `0x0B` and `0x19` are never
read back, and some of the reports in this range plausibly touch factory calibration.
They were deliberately left unprobed here.

### 4.2 LCD brightness — report `0x11` ✅

Two bytes: `{0x11, level}`, `level` = **0…100**.

```
11 00   -> off
11 32   -> 50 %
11 64   -> 100 % (driver default)
```

The 0–100 scale is established by the driver writing the literal `0x64` as its
initialisation value; confirmed on hardware (level `0x01` is dramatically dimmer, `0x32`
reads as a natural mid level).

### 4.3 Splash screen — report `0x0F` ⚠️

Two bytes `{0x0f, 0x01}`. The macOS method is
`configureDisplaySplash:brightness:withLevel:`, and it writes `0x0F = 1` when the splash
flag is set, then `0x11 = level`. Reads back as unsupported, so it is write-only.

### 4.4 Base configuration sequence ✅

The macOS driver applies this **only** to product ID `0xC633` — the Enterprise. It bails
out immediately for `0xC62B`, `0xC631`, `0xC632`, `0xC638`, which need no base
configuration. It runs **2 seconds after the device is connected**
(`performBlock:afterDelay:` with a delay of 2.0 if the device connected less than 2 s ago,
otherwise immediately), then sends three feature reports with **entirely constant** data:

```
11 64                 /* brightness = 100 */
14 fc ff 07 1c        /* device behaviour block */
15 64                 /* = 100 */
```

If all three succeed it sets an internal `baseConfigurationDone` flag. Nothing here is
derived from user preferences — the values are compile-time literals.

**Independently corroborated:** reading reports `0x14` and `0x15` back off the live device
returns `14 fc ff 07 1c` and `15 64`, byte-for-byte identical to what the disassembly
shows being written. A Linux client should replay exactly these three writes at startup.

### 4.5 LED — output report `0x04` ✅

The blue status LED is driven by a **2-byte output report** (`OutputReportByteLength = 2`)
on report ID `0x04`:

```
04 00   -> LED off
04 01   -> LED on
```

Confirmed by blinking it on hardware. In the driver this is a table-driven write —
report type and ID come from a per-product-ID table, and the payload byte is an LED
bitmask cached per device — so on other 3Dconnexion models the ID may differ, and the
value is a mask rather than a boolean. On Linux, write it to `/dev/hidraw*` (an output
report, so a plain `write()` with the report ID first) or via `libusb` interrupt OUT
EP `0x03`.

---

## 5. Host-side configuration model

Separate from the device, 3Dconnexion's *software* configuration is a per-application
profile system. A Linux client does not have to adopt it, but reading it lets you import
existing user profiles and reuse 3Dconnexion's per-app defaults.

- **Windows:** one XML file per application in
  `C:\Program Files\3Dconnexion\3DxWare\3DxWinCore\Cfg\*.xml`
- **macOS:** `3DxCommands.plist` (XML, per-application command tables) and
  `3DxDefaults.plist` (binary plist holding `options`, `settings`, `macros`, `state`,
  `leds`, `axisMax`, …), from
  `/Library/Application Support/3Dconnexion/3DxWare/Settings.zip`

Structure of a Windows profile:

```xml
<AppCfg CfgFormatVersion="1.3">
  <CfgProperties>
    <ID>ID_STR_BLENDER</ID>
    <InheritsFromID>ID_Default_Cfg</InheritsFromID>   <!-- profile inheritance -->
  </CfgProperties>
  <AppInfo>
    <Signature>
      <ExecutableName>BLENDER\.exe</ExecutableName>    <!-- regex, matches the app -->
      <Transport>RawInput</Transport>                  <!-- or KMJ -->
    </Signature>
  </AppInfo>
  <Settings>
    <ResponseCurve>1.7</ResponseCurve>                 <!-- axis response exponent -->
    <ScaleRx>0.69</ScaleRx> <ScaleRy>0.69</ScaleRy> <ScaleRz>0.69</ScaleRz>
  </Settings>
  <MacroTable>
    <MacroEntry><ID>SetParent</ID>
      <KeyStroke><Modifiers><Modifier>Control</Modifier></Modifiers><Key>13</Key></KeyStroke>
    </MacroEntry>
  </MacroTable>
  <Devices>
    <Device>
      <ID>ID_Standard_3D_Mouse</ID>
      <ButtonBank Default="true">
        <ID>Default</ID>
        <Button>
          <Input><ActionID>V3DK_FIT</ActionID></Input>          <!-- §2.5 -->
          <Output><ActionID>Macro_Blender_Fit</ActionID></Output>
        </Button>
      </ButtonBank>
    </Device>
  </Devices>
</AppCfg>
```

Key points:

- Buttons are referenced by the **symbolic `V3DK_*` names** of §2.5, so the HID-usage
  mapping in that table is what connects a profile to actual hardware bits.
- `InheritsFromID` chains profiles; `ID_Default_Cfg` is the root. Resolve inherited
  entries before applying.
- Applications are matched by **regex on the executable name**, and there is an
  `AlternateButtonBank` / `UseAlternateButtonBank` mechanism for shifted button layers.
- `Output/ActionID` values are namespaced: `Macro_*` (a keystroke sequence from
  `MacroTable`), `Driver_*` (driver-internal actions such as `Driver_ShowDriverGUI`),
  and application-specific command IDs.
- `Settings` carries per-application axis tuning: a `ResponseCurve` exponent and per-axis
  scale factors.

### 5.1 `ButtonActions` — labels and icons live in the profile ✅

Alongside `MacroTable`, a profile can carry a `ButtonActions` block. This is where an
application's own commands get a human-readable name **and an inline icon**, so rendering a
button label needs no external string table:

```xml
<ButtonActions>
  <ButtonAction Type="AppCommand">
    <ID>AppCommand_Part Studio-revolve</ID>            <!-- matches Output/ActionID -->
    <Name>Revolve</Name>                               <!-- the display label -->
    <Image Type="Data">
      <Data encoding="base64">iVBORw0KGgo...</Data>    <!-- 24x24 PNG -->
    </Image>
    <AppCmdID xml:space="preserve">Part Studio-revolve</AppCmdID>
  </ButtonAction>
</ButtonActions>
```

Actions with no entry here are named by convention instead: `Driver_*` are driver-internal,
`Macro_*` reference `MacroTable`, and the driver's own 129 glyph PNGs in
`3DxWinCore/Cfg/images/3DxService/` are matched by ActionID (`Driver_VolumeUp.png`,
`Macro_Copy.png`) or by `V3DK` name (`V3DK_FIT.png`, `KB_Esc.png`).

Note also that `ButtonBank` has an `<ID>` (`Default`, `Part Studio`, `Assembly`, …) and a
profile normally carries several. Which one is live is **not** in the profile.

### 5.2 `3DxServiceState.xml` and `LCDCfg.xml` — the live state ✅

3DxService writes two files that describe what it is currently doing, both under
`%LOCALAPPDATA%\3Dconnexion\3DxWare\Cfg\`:

| File | What it tells you |
|---|---|
| `3DxServiceState.xml` | focused application, its `ExecutableName` and `ProcessID`, the **profile file path** bound to the device, and the **live `CurrentButtonBank`**. Also firmware version, serial number and the device's HID path. |
| `LCDCfg.xml` | what 3DxService wants on the LCD: `LCDIntensity`, the layout colours, the `InfoLine` (focused app name + icon source), the motion `Filters`, and all 39 button slots in display order. |

Both are rewritten as focus and the button map change, which makes them a usable source for
a client that wants to reproduce the native LCD content without touching 3Dconnexion's USB
traffic — this is what `tools/SmeShim.cs` does.

Two practical notes:

- **`LCDCfg.xml` is output only.** Editing it achieves nothing: 3DxService deletes the file
  and regenerates it from internal state (observed ~80 s later), dropping any added keys.
  The full `<Layout>` key set `strings -el` finds in `3DxService.exe` is
  `BackColor ButtonBackColor ButtonForeColor ButtonPressBackColor ButtonStyle ForeColor
  LCDIntensity TextSize`, and `ButtonBackColor` is **absent from the file as written** —
  which is very likely why the button tiles render light with black text.
- `<Image><Source>` is either a literal path (icon extracted from the binary) or a
  `[namespace:file]` token resolved against the `xmlns:` declarations on the root element,
  which hold plain directory paths rather than URIs:

```
xmlns:driver_images="C:/Program Files/.../3DxWinCore/Cfg/./images/3DxService/"
xmlns:device_images="C:/Program Files/.../3DxWinCore/Cfg/../images/"
```

The 39 slots of the Enterprise, in the order `LCDCfg.xml` lists them, incidentally confirm
that the report-`0x1C`-only keys of §2.3 are first-class buttons:

```
MENU FIT TOP LEFT RIGHT FRONT BOTTOM BACK ROLL_CW ROLL_CCW ISO1 ISO2
1 2 3 4 TAB SPACE 5 6 7 8 9 10 ESC 11 ALT 12 SHIFT CTRL ROTATE
SAVE_VIEW_1 SAVE_VIEW_2 SAVE_VIEW_3 ENTER DELETE VIEW_1 VIEW_2 VIEW_3
```

### 5.3 The rotation lock ✅

The key labelled **Rot** — `V3DK_ROTATE`, report `0x1C` code 27 — is what locks the view so
the puck pans and zooms but will not rotate. It is bound to `Driver_ToggleRotations`
("Rotation On/Off") in **759 of the 777 application banks**, so it is effectively universal;
the handful of exceptions are applications that repurpose it (Chrome's own `Default` bank
sends `KB_Tab`, for instance, though its shared bank keeps the toggle).

`Driver_ToggleRotations` is `Type="Driver"`. That matters: **3DxService consumes the press
itself**. It never reaches the focused application, so an application cannot observe the
lock changing or refuse it.

**The state is published in `LCDCfg.xml` as `<PanZoom>`, not `<Rotation>`.** Confirmed by
watching the file across repeated presses:

| | `Rotation` | `PanZoom` | `Dominant` |
|---|---|---|---|
| unlocked | `true` | `false` | `false` |
| **locked** | `true` | **`true`** | `false` |

`<Rotation>` held `true` through every toggle and has never been seen `false`; its meaning
is still unknown, and it is **not** the lock flag. `<Dominant>` belongs to the separate
dominant-axis filter and stayed `false`.

Nothing is sent to the device. There is no LED for this key on the Enterprise, no feature
report changes, and the state is absent from `3DxServiceState.xml` — its per-application
`<CurrentAxisBank>` stays empty even while the lock is engaged. The flag lives in
3DxService's memory and surfaces only through `LCDCfg.xml`.

**So the filtering is host-side.** The device goes on reporting all six axes exactly as
before; the driver zeroes the three rotation components on the way to the application. A
Linux client must implement the lock itself — there is no report to send, nothing to read
back, and no way to ask the device what state it is in.

**The lock is global, not per-application.** ✅ Engaged once, `<PanZoom>` then stayed `true`
across a dozen focus changes — a terminal, Bambu Studio, the desktop and an Onshape assembly
— with the key never touched again:

```
04:13:33  app=Bambu Studio  bank=Default   PanZoom=true
04:13:43  app=Onshape       bank=Assembly  PanZoom=true
04:13:51  app=Desktop       bank=Default   PanZoom=true
04:13:57  app=Onshape       bank=Assembly  PanZoom=true
04:26:48  app=Chrome        bank=Default   PanZoom=true
```

That last line is thirteen minutes later, in a fourth application, still set — so the flag
is genuinely held by the driver rather than re-derived per profile. It also shows the
Onshape/Chrome distinction: the profile reads `Onshape` only while the Onshape client holds
the navigation focus, and plain `Chrome` otherwise.

That also explains the earlier readings where the flag appeared to follow focus. `LockApp`
and `SearchHost` reported `false` not because they remembered their own state but because
**the driver reports the filter inactive when there is no navigable application** — those two
are the lock screen and the search overlay. The desktop, which has a real profile, reports
`true` like everything else.

### `<Rotation>` is the application's rotatability, not the user's setting ⚠️

`<Rotation>` finally moved, and it was nothing to do with the lock key. Inside an Onshape
assembly it flipped by itself while the model was being worked on, with `<PanZoom>` held
steady:

```
04:14:11  app=Onshape  bank=Assembly  Rotation=false  PanZoom=true
04:14:12  app=Onshape  bank=Assembly  Rotation=true   PanZoom=true
04:14:21  app=Onshape  bank=Assembly  Rotation=false  PanZoom=true
04:14:28  app=Onshape  bank=Assembly  Rotation=true   PanZoom=true
```

This matches navlib's `view.rotatable` — "whether rotation is currently allowed" — which the
*application* reports to the driver (§4 of the Onshape reference lists it among the
`self:read` properties). Onshape drives it from sketch context, and this machine's navlib
profile has `LockSketchPlane=true`, so entering a sketch plane withdraws rotation and the
flag drops. It had read `true` in every earlier capture simply because no navlib application
had been in focus.

So the two fields answer different questions: **`<PanZoom>` is what the user asked for,
`<Rotation>` is what the application will currently accept.** The inference from
`view.rotatable` is consistent with everything observed but has not been confirmed by
driving Onshape's sketch mode deliberately.

### Reading the two state files together ⚠️

`LCDCfg.xml` and `3DxServiceState.xml` are **not updated atomically**. Polling both produced
combinations that cannot be real — `app=Bambu Studio` with `bank=Assembly`, an Onshape-only
bank — because the two files were read either side of an update. A client that joins them
must tolerate a stale pairing for a frame or two, or re-read until they agree.

The driver defines four sibling toggles that work the same way, none of which the
Enterprise gives a dedicated key: `Driver_ToggleTranslations` ("Pan Zoom On/Off"),
`Driver_ToggleDominantFilter` ("Dominant On/Off"), `Driver_TogglePanOnly` and
`Driver_ToggleZoomOnly`. Underneath sits a family of 19 named `AxisFilter_*` modes
(`RotationOnly`, `TranslationOnly`, `XOnly`, `DominantSetOfSix`, …) selected per device by
`<AxisFilter>` in `Base.xml`, which is `None` for the Enterprise by default.

### 5.4 Where the LCD colours are not ⚠️

`3DxService.en-US.resources.dll` was harvested on the assumption that it held the `STR_*`
label table. It does not: its resource directory has four `RT_STRING` blocks holding 13
strings, all service messages ("Driver not running.", "Battery: %d%% remaining"). The
`STR_*` tokens and the real source of the LCD colours are elsewhere — `3DxSmartUi.exe` is
the likely owner, and locating them is still open.

---

## 6. Summary for implementers

Minimum viable Linux client:

1. **Motion and buttons** — open `/dev/hidraw*`, read 13-byte reports. `0x01` → six
   signed LE16 axes (±350). `0x03` → 31-bit button bitmap. Map bits to `V3DK` via
   *index + 13*.
2. **LED** — output report `04 01` / `04 00`.
3. **Configuration** — at startup send feature reports `11 64`, `14 fc ff 07 1c`,
   `15 64`. Set brightness any time with `11 <0..100>`.
4. **Display** — claim interface 0 with libusb, then per frame: build a 640×150 BGR565
   framebuffer padded to 192 512 bytes, deflate it **with `Z_FIXED`**, strip the 2-byte
   zlib header, write a 512-byte header declaring the payload length, then write the
   payload. Set byte 0 to `0x15` on the very first frame and `0x11` for every frame after.

The two things most likely to waste your time, both confirmed here: **dynamic-Huffman
deflate is silently discarded**, and **leaving the `0x04` header bit set produces a
constant wipe animation**.

Note that buttons beyond the 31-bit map appear **only** in report `0x1C` (§2.3), so a
client that reads just report `0x03` will silently miss a third of the Enterprise's keys.

### Still open

- Why report `0x1D` never fires, given the driver's config assigns it to long press (§2.4).
  Best guess is that long-press timing is decided host-side and the device never sends it.
- Meaning of feature reports `0x05`, `0x07`, `0x0B`, `0x13`, `0x19`, `0x1A`, and of the
  individual bytes of the `0x14` behaviour block.
- Whether the LCD supports partial-rectangle updates. The constants at header offsets
  11–14 look like a bounding box but are identical across two devices with different
  panel sizes, which argues against it — though it would be the single biggest available
  framerate win if some variant of those fields is live.
- The 330-byte raw HID report descriptor was not captured: Windows' `usbccgp` and the hub
  driver both refuse interface-targeted `GET_DESCRIPTOR` for a claimed HID interface
  (error 31). Everything in §2 comes from the parsed `HidP_*` capability data instead.
  On Linux it can simply be read from
  `/sys/class/hidraw/hidraw*/device/report_descriptor`.
- Where the `STR_*` label table and the LCD colours are actually stored (§5.4). Not in the
  harvested resources DLL; `3DxSmartUi.exe` is the likely owner.
- Whether `<Rotation>` really is navlib's `view.rotatable` (§5.3). The correlation is good
  — it only ever moved inside a navlib application — but it was not confirmed by driving
  Onshape's sketch mode deliberately.
- What `<Rotation>` in `LCDCfg.xml` actually means, and whether the rotation lock is global
  or per-application (§5.3). The lock itself turned out to live in
  `<PanZoom>` (§5.3); `<Rotation>` has never been observed as anything but `true`.
