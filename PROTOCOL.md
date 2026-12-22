# Cyclone 2 protocol

Status key: `guessed` / `confirmed by mirror` (a twin block whose position was proven by a capture, e.g. the right stick, and whose field was confirmed on the other twin) / `confirmed by capture` / `confirmed by write`.
Source notes: this file contains only what we observed ourselves. Other projects are referenced as hints, never as proof.

## Devices seen

| VID:PID | What | bcdDevice | Notes |
|---|---|---|---|
| 3537:1053 | Controller, wired, XInput mode | 3.26 | Product string "Xbox 360 Controller for Windows", serial (16 hex digits, unique per pad; removed), USB 2.0 full-speed, 500 mA. See "Wired interfaces" below. When the cable went in (20:48) the dongle dropped back to idle 0575. |
| 057E:2009 | Controller, wired, **Switch mode** (red light) | 3.26 | Seen 2026-12-18 20:58. Product "Gamepad". One HID interface (0), EP 0x82 IN / 0x02 OUT, 64 B. Bound by kernel `nintendo` driver (gyro exposed as "Gamepad (IMU)"). Standard Switch Pro descriptor (203 B): report IDs 0x30, 0x21, 0x81 in; 0x01, 0x10, 0x80, 0x82 out; vendor page 0xFF00 only. **No 0xFFF0 config channel** in this mode. Entered with Menu + Share (Owen), from XInput. |
| 054C:09CC | Controller, wired, **PS4 mode** (blue light) | 3.26 | Seen 2026-12-18 ~21:00. Product "Wireless Controller". One HID interface (0), EP 0x82 IN / 0x02 OUT, 64 B. Bound by kernel `playstation` driver. Standard DS4 v2 descriptor (467 B), vendor pages 0xFF00/02/05/80. **No 0xFFF0 config channel** (its 0x10/0x12 report IDs are DS4 feature reports, not GameSir's). Entered with Menu + Share from Switch mode. |
| 3537:0575 | 2.4 GHz dongle, **no controller connected** (idle) | 1.16 | Full-speed, 500 mA. One HID interface (0), EP 0x82 IN / 0x02 OUT, 64 B, 1 ms. |
| 054C:09CC | 2.4 GHz dongle, **controller connected in PS4 mode** | 1.16 | Seen 2026-12-18 20:47. Dongle re-enumerated with Sony DS4 v2 IDs, product "Wireless Controller", bound by kernel `playstation` driver (hidraw3). Descriptor not yet dumped. The dongle takes on the identity of the pad's current mode. |

Hints from other projects (unverified): wired 0x101D / 0x1053, 2.4 GHz 0x102A, dongle 0x100B.

## Dongle (3537:0575) HID report descriptor (114 bytes)

```
05 0c 09 01 a1 01 85 dd 15 00 25 01 09 e9 09 ea 75 01 95 02 81 02 75 01 95 06 81 01 c0
06 32 ff 09 74 a1 01 85 41 09 75 15 00 26 ff 00 95 3f 75 08 81 02 85 41 09 76 15 00 26 ff 00 95 3f 75 08 91 02 c0
06 f0 ff 09 40 a1 01 06 00 ff 09 00 85 10 15 00 26 ff 00 35 00 46 ff 00 75 08 95 3f 81 02 85 12 09 21 95 3f 81 02 85 0f 09 22 95 3f 91 02 c0
```

Decoded:

| Collection | Report ID | Direction | Size | Guess |
|---|---|---|---|---|
| Consumer (0x0C) | 0xDD | in | 1 B | Volume up/down bits |
| Vendor 0xFF32 | 0x41 | in + out | 63 B | Unknown second vendor channel |
| Vendor 0xFFF0 | 0x10 | in | 63 B | Config answers (`guessed`) |
| Vendor 0xFFF0 | 0x12 | in | 63 B | Gamepad state stream (see "Input stream") |
| Vendor 0xFFF0 | 0x0F | out | 63 B | Config commands (`guessed`) |

The 0xFFF0 layout matches what the other projects describe for wired, so wireless config through the dongle looks possible. `guessed`

## Wired (3537:1053) interfaces

| Interface | Class | Driver | Endpoints | Use |
|---|---|---|---|---|
| 0 | 0xFF/0x5D/0x01 (Xbox 360 vendor class) | `xpad` | 0x82 IN 32 B / 1 ms, 0x02 OUT 32 B / 8 ms | Normal gamepad input (Xbox 360 protocol) |
| 1 | HID | `usbhid` (hid-generic), hidraw | 0x84 IN 64 B / 1 ms, 0x04 OUT 64 B / 5 ms | Keyboard, consumer, mouse + vendor config channel |

hidraw nodes are `root:root 0600` by default, so a udev rule will be needed to open interface 1 without root.

## Wired (3537:1053) interface 1 HID report descriptor (214 bytes)

```
05 01 09 06 a1 01 85 03 05 07 19 e0 29 e7 15 00 25 01 75 01 95 08 81 02 75 08 95 01 81 01 05 07
19 00 2a ff 00 15 00 26 ff 00 75 08 95 06 81 00 05 08 19 01 29 03 25 01 75 01 95 03 91 02 95 05
91 01 c0 06 0c 00 09 01 a1 01 85 02 19 00 2b ff ff 00 00 15 00 27 ff ff 00 00 75 10 95 02 81 00
c0 05 01 09 02 a1 01 85 09 09 01 a1 00 05 09 19 01 29 05 15 00 25 01 95 05 75 01 81 02 95 01 75
03 81 01 05 01 09 30 09 31 16 01 80 26 ff 7f 75 10 95 02 81 06 09 38 15 81 25 7f 75 08 95 01 81
06 95 01 81 03 c0 c0 06 f0 ff 09 40 a1 01 06 00 ff 09 00 85 10 15 00 26 ff 00 35 00 46 ff 00 75
08 95 3f 81 02 85 12 09 21 95 3f 81 02 85 0f 09 22 95 3f 91 02 c0
```

| Collection | Report ID | Direction | Size | Guess |
|---|---|---|---|---|
| Keyboard | 0x03 | in (+ LED out) | 8 B | Buttons remapped to keyboard keys |
| Consumer | 0x02 | in | 2 × 16 bit | Media keys |
| Mouse | 0x09 | in | 5 buttons, X/Y 16 bit, wheel | Buttons/stick remapped to mouse |
| Vendor 0xFFF0 | 0x10 | in | 63 B | Config answers (`guessed`) |
| Vendor 0xFFF0 | 0x12 | in | 63 B | Gamepad state stream (see "Input stream") |
| Vendor 0xFFF0 | 0x0F | out | 63 B | Config commands (`guessed`) |

**Key finding:** the 0xFFF0 vendor collection (reports 0x0F / 0x10 / 0x12) is byte-for-byte identical on wired and on the idle dongle. The dongle's extra 0xFF32 / report 0x41 channel is not present on wired, so it is probably dongle-specific (pairing or dongle settings?). `guessed`

**Capture 138 (2026-12-19):** with the pad connected through the dongle (3537:100B), GameSir Connect never used report 0x41 (the channel only exists in the idle dongle's 0575 descriptor). It showed the dongle's firmware version, which comes in the normal `0F 09` answer: `10 0A` + UTF-16 "0356" (pad) "0116" (dongle). Most likely 0x41 is for pairing or dongle firmware updates while idle. **Not pursued** (firmware rule).

**Capture 140 (2026-12-19, dongle 1.2.1):** idle dongle (3537:0575) redirected to the VM with GameSir Connect open: the app sent it nothing and showed nothing. Pressing the dongle's pair button made it re-enumerate (still 0575, fell out of the VM); pairing (Home + Share on the pad) completed by radio with no USB traffic. Report 0x41 silent throughout. Conclusion: pairing is internal to the dongle; 0x41 is for GameSir's own tools (likely the dongle updater). Closed.

## Wireless: 2.4 GHz dongle (capture 112, 2026-12-19)

- With the pad connected to the dongle in **XInput mode** (green light), the dongle shows up as **3537:100B** ("Xbox 360 Controller for Windows", bcdDevice 1.16). Interface 0 is vendor class (XInput), interface 1 is HID. Idle it's 3537:0575; with the pad in PS4 mode it's 054C:09CC.
- Its interface 1 HID report descriptor is **byte-for-byte identical to the wired one** (214 bytes; reports 0x0F / 0x10 / 0x12 on usage page 0xFFF0).
- GameSir Connect configures the pad through the dongle with **exactly the same messages** as over the cable: `0F 09`, `0F 0B`, the `0F 04` reads, `0F 0D`. No extra framing, no dongle-only commands. Every record read through the dongle was identical to the cable read. `confirmed by capture`
- **The dongle shows the pad's serial number.** With the pad connected in XInput mode, the dongle (3537:100B) reports the same USB serial as the pad does on the cable (captures 112, 138 and 139 against 000 and 124; also seen in Linux, 2026-12-21), so the same pad can be recognised either way. The idle dongle (3537:0575) reports none. Only one pad has been checked, so that the number is unique per pad is still an assumption.
- So the dongle passes config messages straight through. **`confirmed by write`** (2026-12-19: `tuxsir` read all records and wrote lights slot I brightness through the dongle from Linux; read-back matched).
- **Firmware answer through the dongle has 8 digits:** pad `0326` (3.2.6) then the dongle's own `0116` (1.1.6, matching its USB bcdDevice 1.16).
- **Answers get lost now and then over the dongle.** GameSir Connect resends after ~200 ms (capture 112, 42.497 → 42.709), which is probably also why it sends every write twice. `tuxsir` waits 250 ms and resends up to 5 times. Resending is safe: reads change nothing, and a repeated write puts the same bytes in the same place.
- **Bluetooth:** not checked yet.

## First look at the config traffic (capture 000)

From `000_rig_test_connect.pcapng` (GameSir Connect connecting over wired XInput, no settings changed). PC → pad goes out on EP 0x04 as report 0x0F; pad → PC comes back on EP 0x84 as reports 0x10 / 0x12. All `confirmed by capture` unless marked.

| Count | PC → pad (first bytes) | Pad → PC answer | Meaning |
|---|---|---|---|
| 1 | `0F 09 00` | `10 0A 30 00 33 00 32 00 36 …` | Firmware version. ASCII digits separated by NULs: "0","3","2","6" → **3.2.6**, which matches USB bcdDevice 3.26. |
| 1 | `0F 0B 00` | `10 0C 02 …` | Active profile = 2 (`guessed`: numbering may be 0- or 1-based) |
| 12 each | `0F 04 nn hi lo 3A` for nn = 01–05 | `10 05 …` (71 total) | Read 0x3A = 58 bytes from record nn, offset hi:lo (0x0000, 0x003A, 0x0074 …). 12 reads × 58 = 696 bytes per record. |
| 11 | `0F 04 20 …` | `10 05 …` | Same read for record 0x20 (`guessed`: lighting) |
| 2 | `0F 0D 01 …` | none | Unknown (`guessed`: lighting preview) |
| 69 | `0F F2 00` | none | Heartbeat, about once a second. **Keeps the `0x12` state stream running** (see the live input section) |
| 68 497 | — | `12 80 …` | Gamepad state stream (constant) |

This matches the map from the other project's notes. Every field still needs a one-change capture before it counts as decoded.

## Talking to the pad from Linux (Phase 5, 2026-12-18)

- The config channel is the hidraw node whose report descriptor contains usage page 0xFFF0 (wired XInput: interface 1). padctl's udev rule already gives the logged-in user access.
- Write 64 bytes: report ID `0F` + 63 bytes. Read answers from the same node; skip the `12 …` state stream and wait for `10 05` (read answer) or `10 06` (write ack).
- **Read** `0F 04 rec hi lo len` (len ≤ 0x3A) → `10 05 rec hi lo len data…` **confirmed by write** (dumped profile 2 and lights; identical to what the app read in capture 000).
- **Backup and restore confirmed:** profile 2 and the lighting record were restored from the capture-000 backup, writing only the changed ranges, then read back and compared byte for byte: identical.
- Test tool: `tools/cyclone_raw.py` (dry run by default; `--send` to actually send).

## Write command (from capture 002)

`0F 03 <record> <offset hi> <offset lo> <length> <data…>` writes `length` bytes into a record at that offset. The pad answers `10 06 00` (ack). **`confirmed by write`** (2026-12-18, from Linux via hidraw: 64-byte output report, ID 0x0F; one write is enough, the app's repeat isn't needed)

- The app writes **live while a slider is dragged** (several writes per drag), and each write is sent twice about 200 ms apart (both acked).
- It writes only the byte range that changed: the length varied between 0x0E and 0x0C depending on which trailing bytes differed.
- No separate save or commit command was seen.

## Profile record: header (offsets 0–63)

Baseline (capture 000, profile 2): bytes 0–31 all 00; 32–35 `4B 4B 00 00`; 36–45 00; 46 `02`; 47–57 00.

| Offset | Baseline | Meaning | Status |
|---|---|---|---|
| 0–31 | 00… | Profile name? (empty). GameSir Connect has no way to name profiles (checked 2026-12-19), so probably unused; TuxSir keeps names locally. | guessed |
| **32** | **4B (75)** | **Left grip vibration %**: the app slider shows levels 0–4, stored as 0/25/50/75/100 (00/19/32/4B/64). Captures 048–049. | **confirmed by capture** |
| **33** | **4B (75)** | **Right grip vibration %**, same encoding (level 3 → 2 wrote 0x32). Capture 117. | **confirmed by capture** |
| 34–35 | 00 00 | ? (sent along with vibration by the on-pad vibration combo) | guessed |
| **44** | **00** | **A/B and X/Y swap** (on-pad: hold M + A 2 s): 0 off, 1 on. Not in GameSir Connect's UI. Capture 133. **Takes effect in Switch mode only** (2026-12-19, evtest via dongle: swap on → A sends BTN_EAST, X sends BTN_NORTH; off → BTN_SOUTH, BTN_WEST). No visible effect in XInput mode. Write `0f 03 01 00 2c 01 01` accepted and read back; the on-pad combo then flipped the same byte off. | **confirmed by write** |
| **46** | **02** | **Report rate:** 0 = 250 Hz, 1 = 500 Hz, 2 = 1000 Hz. Captures 045–047; the state stream rate changed instantly to match. | **confirmed by capture** (and by observed effect) |

Other command seen: `0F 0D 01 01` when the home screen opens (no answer). Possibly a lighting preview. `guessed`

## Profile record: left stick (record = profile number, 1–4)

Base offset 550 (0x0226). From the baseline read (capture 000, profile 2) and the change in capture 002:

| Offset | Baseline value | Meaning | Status |
|---|---|---|---|
| 550 | 01 | ? (stick block on?) | guessed |
| **551** | **00** | **Stick trajectory:** 0 = Circle, 1 = Raw. Captures 018–019. | **confirmed by capture** |
| 552 | 01 | ? (deadzone on?) | guessed |
| **553** | **0A (10)** | **Deadzone initial, %, 1 byte.** Captures 002–004: 10 → 20 (0x14) → 0 (0x00) → 10 (0x0A). | **confirmed by capture** |
| **554** | **64 (100)** | **Deadzone max, %.** Captures 005–006: 100 → 80 (0x50) → 100. | **confirmed by capture** |
| **555** | **00** | **Anti-deadzone initial, %.** Captures 007–008: 0 → 20 (0x14) → 0. | **confirmed by capture** |
| **556** | **64 (100)** | **Anti-deadzone max, %.** Captures 009–010: 100 → 80 (0x50) → 100. | **confirmed by capture** |
| 557 | 01 | ? (curve on?) Never changed. | guessed |
| **558** | **00** | **Curve preset:** 0 = linear, 1 = concave/convex, 2 = S-curve, 3 = custom (GameSir Connect's names, same for sticks and triggers). Captures 011, 013, 015, 017. | **confirmed by capture** |
| **559** | **64 (100)** | **Curve strength** (the unlabelled slider under presets 2/3), 0–100; 50 = straight line. Linear keeps 100. Captures 012, 014. | **confirmed by capture** |
| **560–569** | 00 00, 28 29, 80 80, D7 D6, FF FF | **5 curve points as (x, y) byte pairs on 0–255.** Ends are always (0,0) and (255,255). The app computes the middle three from preset + strength + deadzones and always sends them; the pad just uses the points. Custom (preset 3) lets you drag the middle three: capture 016 moved point 3 (bytes 564–565) from (128,128) to (116,176). | **confirmed by capture** |

| 570 | 01 | ? (output block on?) | guessed |
| **571** | **00** | **Invert X** (Advanced Settings): 0 off, 1 on. Captures 020–021. | **confirmed by capture** |
| **572** | **00** | **Invert Y**: 0 off, 1 on. Captures 022–023. | **confirmed by capture** |
| **573** | **32 (50)** | **X/Y sensitivity scale**, 0–100, 50 = even; lower = towards Horizontal. Captures 024–025. | **confirmed by capture** |
| **574** | **32 (50)** | **Mouse DPI** (used when output = mouse). 50 → 80 (0x50) → 50. Captures 033–034. | **confirmed by capture** |
| **575** | **01** | **Output target:** 1 = left stick, 2 = right stick, 3 = direction buttons, 4 = mouse. Captures 028, 029, 032, 035. | **confirmed by capture** |
| 576 | 00 | ? Never changed. | guessed |
| **577–581** | 00 00 00 ? ? | **Direction-button keys:** up, down, left, right, centre (stick click). Used when output = 3. D-pad preset wrote `01 02 03 04 FF`; WASD preset wrote `4F 5D 5C 5E 68`. Not cleared when the output changes back. Captures 030–031. | **confirmed by capture** |

Advanced Settings screen (screenshot 09): Output (target icon) · X/Y sensitivity scale · Invert X · Invert Y · Deadzone (initial/max). **That Deadzone is the same setting as the main one (offset 553/554), shown again: captures 026–027.**

**Right stick:** the same 32-byte layout at base offset **582** (= 550 + 32). Checked with the deadzone initial at 585 (captures 036–037). The other right stick fields are `confirmed by capture` for the left stick, so they are **`confirmed by mirror`** for the right.

Curve points seen:

| Setting | P2 | P3 | P4 |
|---|---|---|---|
| Linear (baseline, deadzone 10) | (40,41) | (128,128) | (215,214) |
| Preset 2 @ 100 | (94,23) | (176,79) | (232,161) |
| Preset 2 @ 50 | (57,59)* | (128,128) | (198,196) |
| Preset 3 @ 100 | (40,77) | (128,128) | (215,179) |

\* partly from the previous write; only the changed bytes were sent.

ELI5: the pad only stores five dots and joins them up. "Presets" and "strength" only exist in the app, which computes the dots, so our tool can offer any curve.

Example write (deadzone initial = 20, plus recomputed curve points):
`0F 03 02 02 29 0E | 14 64 00 64 01 00 64 00 00 29 29 81 80 D6` → ack `10 06 00`.

## Lighting record (record 0x20, 635 bytes)

Read at connect with `0F 04 20 …` like the profiles; written with `0F 03 20 hi lo len data`. Opening the Lights page does not re-read it.

| Offset | Baseline | Meaning | Status |
|---|---|---|---|
| **0** | 00 | **Active animation slot** 0–3 = I–IV (on the pad: M + left stick left/right) | **confirmed by capture** (100) |
| 1–124 | | Slot I | layout confirmed (096–099) |
| 125–248 | | Slot II | **confirmed by capture** (100–105) |
| 249–372 | | Slot III | guessed |
| 373–496 | | Slot IV | guessed |
| 497–620 | 05 05 03 64 … | Fifth slot-shaped block (copy buffer? default?) | guessed |
| **621** | 00 | **Audio reactive** 0 off / 1 on | **confirmed by capture** (108) |
| 622–625 | 01 FF FF FF | unknown | |
| **626** | 01 | **Pick up to wake** 0 off / 1 on | **confirmed by capture** (106) |
| **627** | 0A | **Sleep when inactive**, minutes (0x0A = 10, 0x14 = 20; app toggles between values) | **confirmed by capture** (107) |

**Slot layout** (offsets relative to slot start):

| +Offset | Meaning | Status |
|---|---|---|
| **+0** | **Number of keyframes** (1–8; a slot is 4 + 8 × 15 = 124 bytes). Rainbow = 8, Alarm = 6, Flow = 5, Pulse = 2, Standoff = 1, Off = 1. GameSir Connect's own editor stops at 5. Removing a keyframe only lowers this; its colours stay in memory. | **confirmed by capture** (099, 101, 105) |
| +1 | 05 in every slot seen (max keyframes? LED count?) | unknown |
| **+2** | **Speed**, stored as **20 − shown value** (shown 1 → 0x13, 10 → 0x0A, 5 → 0x0F) | **confirmed by capture** (097, 098) |
| **+3** | **Brightness** 0–100 | **confirmed by write** (slot II 100 → 50 → 5 from Linux; seen on the pad and in GameSir Connect) |
| **+4 …** | **Keyframes**, 15 bytes each (up to 5 = 75 bytes): five RGB colours in the order **LED 1, LED 3, (hidden/unused), LED 2, LED 4** | **confirmed by capture**: keyframe 1 colour by colour (101–104); keyframes 2–8 every 15 bytes (+19, +34 … +109) from the presets (099 Flow writes 5, 113 Rainbow writes all 8) |

LEDs as the app numbers them: 1 left, 2 top/home, 3 right, 4 bottom. The third colour in each keyframe isn't shown in the app.

**Presets are just keyframe sets.** There is no effect-type byte: a preset button writes a ready-made keyframe count + speed + colours, keeping the current brightness. Off = 1 keyframe, all black (`01 05 0A 64` + zeros). Flow = 5 keyframes, speed byte 03 (shown 17), colours (LED 1/2/3/4, hidden): `00FF00 FF0000 FFFF00 FF0000, 0000FF` · `0000FF FF8000 00FF80 FFFF00, FF0000` · `800080 FFFF00 0000FF 00FF00, FF80FF` · `FF0000 14FF01 FF0000 0000FF, 808000` · `FF0000 000FFF 808000 FF0080, 008000` (capture 099).

All six presets (shown speed; colours as LED 1 / 2 / 3 / 4; captures 099, 101, 113–116):

| Preset | Keyframes | Speed | Colours |
|---|---|---|---|
| Rainbow | 8 | 10 | all four LEDs together: FF0000, FFA500, FFFF00, 00FF00, 00FFFF, 0000FF, FF00FF, FF0000 |
| Pulse | 2 | 5 | `8000FF FF00C8 8000FF FF0000` · `0080FF 0080FF 0080FF 000000` |
| Standoff | 1 | 10 | `0040FF FFFFFF FF0500 FF0500` |
| Alarm | 6 | 18 | all four LEDs together: FF0000, 000000, FF0000, 000000, 000000, 000000 |
| Flow | 5 | 17 | above |
| Off | 1 | 10 | 000000 |

The app sends only the bytes that change, so a preset write may stop a few bytes short of its last keyframe when those bytes already match.

Clicking a preset makes the app write the whole slot body (header + colours) in one go (`0F 03 20 00 01 3A …` then `0F 03 20 00 3B 15 …` for Flow). The new preset keeps the current brightness.

## Profile record: motion (gyro)

Two 33-byte blocks: **Aim at 614**, **Tilt at 647**. Tilt's position is proven (activate byte, and the curve tidy in capture 094), so Tilt fields confirmed on Aim are **`confirmed by mirror`** too. Each one = 3 motion bytes + the same 30-byte layout as a stick block *without* the stick's first two bytes (i.e. stick offsets 552–581 → motion offsets +3…+32).

| Aim offset | Tilt | Baseline | Meaning | Status |
|---|---|---|---|---|
| **614** | **647** | 00 | **Activate method:** 0 off, 1 hold to turn on, 2 press to switch, 3 always on | **confirmed by capture** (084, 092, 094) |
| **615** | 648 | 00 | **Activate button** (button code, e.g. 0x13 = LT; FF = none) | **confirmed by capture** (085, 093) |
| **616** | 649 | 02 | **X-axis output mode (bit mask):** 1 = roll, 2 = yaw, 3 = yaw + roll. App cycles yaw → roll → yaw+roll. | **confirmed by capture** (087–089) |
| 617 | 650 | 01 | Deadzone on? | guessed |
| **618–621** | 651–654 | 0A 64 00 64 | **Deadzone initial / max / anti initial / anti max.** Aim deadzone initial 10 → 20 wrote 618 (capture 123); the rest **confirmed by mirror** (stick layout, with the block anchored at 618 and 640). | **confirmed by capture** (618) / **by mirror** |
| 622 | 655 | 01 | ? (curve on?) | guessed |
| **623–634** | 656–667 | 00 64 + 5 points | **Curve:** preset / strength / points | **confirmed by mirror** |
| 635 | 668 | 01 | ? | guessed |
| **636–637** | 669–670 | 00 00 | **Invert X / invert Y** | **confirmed by mirror** |
| **638** | 671 | 32 | **X/Y sensitivity scale** | **confirmed by mirror** |
| **639** | 672 | 32 | **Mouse DPI** | **confirmed by mirror** |
| **640** | 673 | 01 | **Output:** 1 left stick, 2 right stick, 3 direction buttons, 4 mouse | **confirmed by capture** (090–091, 093) |
| 641 | 674 | 00 | ? | guessed |
| **642–646** | 675–679 | 00… | **Direction keys** (up, down, left, right, centre) | **confirmed by mirror** |

The app tidies curve points just from viewing a tab (Tilt, capture 094; also RT in 038).

## Profile record: triggers

LT block at offset **494**, RT block at **522** (28 bytes each). RT's position is proven by capture 038 (the app tidied RT's curve points at 542–547, the mirror of LT's 514–519), so RT fields confirmed on LT are **`confirmed by mirror`** (all of them, after captures 118–122). Baseline (capture 000, profile 2), LT: `00 00 01 05 5F 00 64 00 00 00 00 00 00 0A 5A 01 00 64 00 00 39 40 80 80 C6 BF FF FF`

| LT offset | Baseline | Meaning | Status |
|---|---|---|---|
| **494–495** | **00 00** | **Turbo on / speed** (same as button slots). On-pad turbo clear zeroed them (capture 134). | **confirmed by capture** (cleared only) |
| 496 | 01 | ? (deadzone on?) | guessed |
| **497** | **05** | **Deadzone initial, %.** 5 → 20 → 5. Captures 038–039. | **confirmed by capture** |
| **498** | **5F (95)** | **Deadzone max, %.** 95 → 80 (capture 118). | **confirmed by capture** |
| **499** | **00** | **Anti-deadzone initial, %.** 0 → 10 (capture 121). | **confirmed by capture** |
| **500** | **64** | **Anti-deadzone max, %.** 100 → 80 (capture 122). | **confirmed by capture** |
| **501–502** | **00 00** | **Remap on / target 1** (same as button slots; key codes as in "Key codes"). LT → A wrote `01 09`; mapping back to LT wrote `00 00` (remap off). Captures 135–136. RT: 529–530 by mirror. | **confirmed by capture** |
| 503–505 | 00… | ? (target 2, target 3, continuous, as in button slots?) | guessed |
| **506** | **00** | **Hair trigger mode:** 0x00 off, 0x81 adaptive, 0x82 fixed (bit 7 = on, bit 0 = adaptive, bit 1 = fixed). Captures 040, 041, 044. | **confirmed by capture** |
| **507** | **0A (10)** | **Hair trigger initial, %.** 10 → 20 → 10. Captures 042–043. | **confirmed by capture** |
| **508** | **5A (90)** | **Hair trigger max, %.** 90 → 70 (capture 119). | **confirmed by capture** |
| 509 | 01 | ? (curve on?) Never changed. | guessed |
| **510–521** | 00 64, 00 00 39 40 80 80 C6 BF FF FF | **Curve:** preset (0 linear, 1 concave/convex, 2 S-curve, 3 custom) / strength / 5 points, as for the sticks. Linear → concave/convex wrote `01 64 00 00 5F 17 B1 4F EB A1` (capture 120). | **confirmed by capture** |

The app writes the deadzone together with recomputed curve points, exactly as for the sticks: `0F 03 02 01 F1 17 | 14 5F 00 64 …`.

## Macros (L4 and R4 only)

L4's macro area follows its 7-byte slot: offsets **183–334** (152 bytes). R4's follows at 342 (R4's slot at 335 is confirmed by capture 062, so the R4 macro is **`confirmed by mirror`**). Macros are written **only when Confirm is pressed** in the app's Macro tab (screenshots 16–18). Saving a macro **turns the button's normal remap off** (178–179 = 00 00, capture 077).

| L4 offset | Meaning | Status |
|---|---|---|
| **183** | **Macro flags:** bit 0 = on, bit 1 = long press (0 = single press), bit 2 = loop. Seen: 01, 03, 07, 06, 02, 00. | **confirmed by capture** (077, 080, 081, 082) |
| 184–185 | Loop time? Always 00 00; not exposed by the app. | guessed |
| **186** | **Number of actions** (max 30) | **confirmed by capture** (077, 079) |
| **187…** | **Actions, 5 bytes each:** `button | hold ms (u16 big-endian) | gap after ms (u16 BE)`. The button uses the key code tables above. | **confirmed by capture** (077–079) |

Example (capture 079), "A for 250 ms, wait 100, B for 100 ms":
`0F 03 02 00 BA 0B | 02 | 09 00 FA 00 64 | 0A 00 64 00 64`
The app shows the last action's gap as 0 but stores 100; presumably ignored.

**Clear All** (082) writes 183 onward with zeros: flags, loop time, count and the used action slots.

## Records and switching

- Records 1–4 = profiles, **record 5 = shift layer** (same layout as a profile). `confirmed by capture` (067: a shift-layer remap of A wrote record 5 offset 122).
- **`0F 07 n` = make record n active** (ack `10 06 00`). The app sends `0F 07 05` when you open the shift-layer view and `0F 07 02` when you leave it (back to the profile in use). Captures 064, 065, 067, 068. `confirmed by capture`
- **Shift key:** map any button to target 0xE7 (231) in the normal layer (capture 066: R4 slot 337–338 = 01 E7). While held, the pad uses record 5's mappings. There's no separate "shift enabled" byte; the mapping is all it takes. `confirmed by capture` (behaviour while held not tested on the pad)
- `0F 0D 01 01` is sent whenever the app's home screen or a layer change is shown (no answer). Meaning unknown. `guessed`

### Profile switching and reset (captures 109–111)

- **Switch profile:** `0F 07 n` (n = 1–4). Nothing else needed. `confirmed by capture`
- **Never-used profiles can be half-blank** (no curve points, outputs 0). The first time the app switches to one, it writes its defaults into it. Our tool should do the same.
- **Reset to default** has no command of its own. The app writes its default values over the current profile (offsets 34 to the end) and the lighting record (offsets 125–627). Profile bytes 0–33 are not touched. The exact default bytes are saved locally in `backups/app_defaults_writes.txt` (not published until we're sure they contain nothing device-specific). `confirmed by capture`

### On-pad changes: the pad announces them (captures 126–130, 2026-12-19)

When a setting is changed with a button combo on the pad, the pad sends, unasked, on the answer channel:

**`10 0F rec hi lo 00 len`**: "record `rec`, offset `hi:lo`, `len` bytes changed" (`len` is probably 16-bit, `00 len`). `confirmed by capture`

GameSir Connect then re-reads just that range with a **small read**: **`0F 10 rec hi lo len` → `10 11 rec hi lo len data…`**. `confirmed by capture` (same data as `0F 04` would give). It also shows a "sync successful" message.

| On-pad action | Announcement | What it points at | Captures |
|---|---|---|---|
| M + right stick up/down (profile ±1, wraps: up 1 → 4 → 3 → 2 → 1) | `10 0F 30 00 00 00 01` | record **0x30 = active profile** (virtual). The app asks `0F 0B 00` → `10 0C n` instead of `0F 10`. | 126, 127 |
| Hold M + LT 2 s (hair trigger toggle) | `10 0F 01 01 FA 00 03` | profile 1, offset 506–508 = LT hair trigger mode / initial / max. On: `81 0A 5A` (adaptive). Off: `01 0A 5A` (pad clears only bit 7; the app then tidied it to `00` with a normal write). | 128 |
| M + D-pad down/up (vibration level) | `10 0F 01 00 20 00 04` | profile 1, offsets 32–35 = grip vibration L/R (+ 2 bytes, 00). Steps 0/25/50/75/100 (00/19/32/4B/64), both grips together. A long press can step twice. | 129, 130 |

| M + left stick right/left (light slot) | `10 0F 20 00 00 00 01` | lighting record 0x20, offset 0 = **active light slot** (0 → 1 → 0); input stream byte 37 followed. | 131 |
| Hold M + LS 2 s (zero deadzone toggle) | `10 0F 01 02 26 00 07` | profile 1, offsets 550–556 (left stick). On: trajectory → Raw (551 = 1) and deadzone initial → 0 (553). Off: Circle and 10 % again (remembered, or a fixed default: unknown). The app then rewrote the curve points (562–566) to match. No separate "zero deadzone" byte. | 132 |
| Hold M + A 2 s (A/B and X/Y swap) | `10 0F 01 00 2C 00 02` | profile 1, **offset 44 = A/B X/Y swap** (0 off, 1 on); 45 = 00. **New**: not in GameSir Connect's UI. | 133 |
| Hold M + A (turbo on A) | `10 0F 01 00 78 00 02` | profile 1, offset 120–121 = A's slot turbo on / speed: `01 0A` (manual's "slow 8 Hz" is stored as 10). | 134 |
| Double-click M (clear turbo) | 8 notes, 16 ms apart: offsets 120 A, 127 B, 134 X, 141 Y, 92 LB, 99 RB, **494 LT, 522 RT**, 2 bytes each | All set to `00 00`. **Confirms trigger blocks start with turbo on / speed (494–495, 522–523).** During the burst the pad answered one `0F 10` with `10 06 01` (busy?); the app asked again ~200 ms later and got the data. | 134 |

The record number is the profile in use (here 1). Every combo flashes Home (red for turbo) and most give a short buzz.

Other things seen (capture 131): the **Share** button sends a keyboard report on interface 1, `03 0C 00 46`, i.e. **Win + Alt + PrintScreen** (Windows Game Bar screenshot), and `03 00…` on release; input stream byte 7 bit 0x02 at the same time.

Seen after profile switches (not needed by us): the first switch to never-used profile 4 made the app write its defaults into it (see "Profile switching and reset" above). On switches to profiles 1 and 2 it rewrote a few curve points that differed from its own maths by one step (e.g. 40 → 41), harmless rounding.

**For TuxSir:** watch the answer channel for `10 0F`. Record 0x30 → re-ask `0F 0B` and switch the shown profile. Anything else → re-read that range (or the whole record) and refresh the screen. Not yet seen: paddle recording (M + L4/R4); expected to work the same way. Expect bursts (several notes in a row) and an occasional busy answer `10 06 01`: wait for the burst to end and retry.

## Key codes

Gamepad codes from capture 052 (L4 mapped to each picker target in turn); keyboard codes from capture 031. All `confirmed by capture`.

| Code | Target | Code | Target |
|---|---|---|---|
| 0x01 | D-pad Up | 0x0B (11) | X |
| 0x02 | D-pad Down | 0x0C (12) | Y |
| 0x03 | D-pad Left | 0x0E (14) | View |
| 0x04 | D-pad Right | 0x0F (15) | Menu |
| 0x05 | LB | 0x10 (16) | Share |
| 0x06 | RB | 0x13 (19) | LT |
| 0x07 | Left stick click | 0x14 (20) | RT |
| 0x08 | Right stick click | 0xE6 (230) | Mic / mute |
| 0x09 | A | 0xE7 (231) | Shift (⇄) |
| 0x0A (10) | B | 0xFF | none |

Not offered by the picker: **0x12 (18) = R4** (baseline R4 slot was "remapped to R4": 337–338 = 01 12, capture 000/062). 13 and 17 are then very likely Home and L4 (`guessed`, high confidence).

### Mouse codes (capture 070)

| Code | Target |
|---|---|
| 0xC8 (200) | Left button |
| 0xC9 (201) | Middle button |
| 0xCA (202) | Right button |
| 0xCB (203) | Mouse button 5 (as clicked; recheck MB4/MB5 order) |
| 0xCC (204) | Mouse button 4 (as clicked; recheck) |
| 0xCD (205) | Scroll up |
| 0xCE (206) | Scroll down |

### Keyboard codes (captures 031, 071)

Codes count **row by row across the app's on-screen keyboard** (screenshot 14), starting at Esc = 50. Twelve predicted keys all matched (071), plus W/A/S/D/LShift from 031. `confirmed by capture` for the sampled keys; the rest follow from the pattern (`guessed`, high confidence).

| Row | Keys → codes |
|---|---|
| 1 | Esc 50, F1–F12 51–62 |
| 2 | ` 63, 1–9 64–72, 0 73, - 74, = 75, Backspace 76 |
| 3 | Tab 77, Q 78, W 79, E 80, R 81, T 82, Y 83, U 84, I 85, O 86, P 87, [ 88, ] 89, \ 90 |
| 4 | Caps 91, A 92, S 93, D 94, F 95, G 96, H 97, J 98, K 99, L 100, ; 101, ' 102, Enter 103 |
| 5 | LShift 104, Z 105, X 106, C 107, V 108, B 109, N 110, M 111, , 112, . 113, / 114, RShift 115 |
| 6 | LCtrl 116, Win 117, LAlt 118, Space 119, RAlt 120, RCtrl 121 |

### Numeric Keypad tab codes (captures 073–074, every key clicked)

| Code | Key | Code | Key |
|---|---|---|---|
| 122 | Insert | 137 | Numpad . |
| 123 | Home | 138 | Numpad Enter |
| 124 | Page Up | 139–148 | Numpad 0–9 |
| 125 | Delete | 149 | Play/Pause |
| 126 | End | 150 | Stop |
| 127 | Page Down | 151 | Next track |
| 128 | ↑ | 152 | Previous track |
| 129 | ↓ | 153 | Volume up |
| 130 | ← | 154 | Volume down |
| 131 | → | 155 | Mute |
| 132 | Num Lock | | |
| 133–136 | Numpad / * − + | | |

`confirmed by capture` (Play/Stop/Prev/Next and the volume keys were clicked in screen order; codes assigned from the icons in screenshot 15).

## Profile record: buttons

Each button has a 7-byte slot: `turbo_on turbo_hz remap_on target1 target2 target3 continuous`.

- **Main buttons:** slot for button code *n* (1–16) starts at **64 + (n − 1) × 7**. Order = code order: Up, Down, Left, Right, LB, RB, L3, R3, A, B, X, Y, Home, View, Menu, Share. Checked with A (code 9 → slot 120; remap wrote 122–123, capture 060). `confirmed by capture`
- **L4:** slot at **176**, followed by 152 bytes (macro?) up to 334.
- **R4:** slot at **335** (= 176 + 159). Remap wrote 338 (capture 062). `confirmed by capture`
- LT/RT have their own remap bytes inside the trigger blocks (not tested yet).

L4 is at offset **176**. Baseline L4: `00 00 01 05 …` (176–179).

| L4 offset | Baseline | Meaning | Status |
|---|---|---|---|
| **176** | **00** | **Turbo on** (1 = on). Captures 053–054. | **confirmed by capture** |
| **177** | **00** | **Turbo speed, Hz** (slider Off…30 Hz; 15 Hz = 0x0F). Off writes 176–177 = 00 00. | **confirmed by capture** |
| **178** | **01** | **Remap on** (0 = button does its normal job) | **confirmed by capture** (050: clicking the selected target again unmapped it → 178–179 = 00 00) |
| **179** | **05** | **Target 1** (code from the table above) | **confirmed by capture** (050–052) |
| **180** | **00** | **Target 2** ("Map multiple buttons": RB wrote 06, removing it wrote 00). Captures 058–059. | **confirmed by capture** |
| 181 | 00 | Target 3 (same pattern) | guessed (high confidence) |
| **182** | **00** | **Continuous trigger** (1 = on). Captures 055–056. | **confirmed by capture** |

The "Map multiple buttons (up to 3)" switch itself sends nothing; it only unlocks extra picks in the app (capture 057).

Button Advanced Settings (screenshot 11) also has tabs: Mouse, Keyboard, Numeric Keypad, Controller, Macro.

In the app, picking a target closes the picker straight away, and clicking the target that's already selected removes the mapping.

## Input stream (report 0x12)

Sent constantly at the report rate (250/500/1000 Hz) on the config node, wired and over the dongle (about 200/s seen over the dongle). **Only while something sends the heartbeat `0F F2` (zeros to 64 bytes):** over the dongle with padctl off and xpad in use, there was no stream at all; one heartbeat a second started it within about 10 ms at about 200/s, and it stopped 2 s after the last one (2026-12-22, **confirmed by write**). The same on the cable at 1000/s. GameSir Connect sends it once a second, padctl every 0.5 s. *Correction:* this used to say the stream needs something reading the gamepad interface, because stopping padctl stopped it; it was padctl's heartbeat. Config commands work either way. Reading it is passive: nothing is sent. **All-zero reports** (only the last byte set) come from the dongle while it has no pad to pass on (captures 117, 138, 140): not real input, ignore them. Decoded 2026-12-19 by reading the dongle from Linux while Owen moved one control at a time. **confirmed by observation**

| Byte | Meaning |
|---|---|
| 1, 2 | Left stick X, Y **as sent** (after deadzone/curve). 0–255, 0x80 centre, **Y 0 = up** |
| 3, 4 | Right stick X, Y as sent |
| 5 | Low nibble: D-pad hat (0 up, 2 right, 4 down, 6 left, odd = diagonals, 0xF centred). High nibble: 0x10 X, 0x20 A, 0x40 B, 0x80 Y |
| 6 | 0x01 LB, 0x02 RB, 0x04 LT pressed, 0x08 RT pressed, 0x10 View, 0x20 Menu, 0x40 L3, 0x80 R3 |
| 7 | 0x01 Home, 0x02 Share, 0x08 L4, 0x10 R4, 0x20 M (M also set byte 39 = 0x82 while held) |
| 8, 9 | LT, RT as sent, 0–255 |
| 10–12 | Constantly changing, not decoded. Probably a counter or timestamp for the motion data. |
| 13–18 | **Gyro**, three axes, 16-bit signed, little-endian, 0 when still. Which axis is which, and the scale, aren't decoded. **confirmed by observation** (the gyro calibration below took them to 0) |
| 19–24 | **Accelerometer**, three axes, 16-bit signed, little-endian. 8192 = 1 g; bytes 21–22 are the axis that points up when the pad lies flat. **Motion data is available in XInput mode.** **confirmed by observation** |
| 25–34 | Always 00 in every capture. Unknown. |
| **35** | **Charging:** 1 while a cable supplies power (PC port, or a wall charger with the pad still on the dongle), 0 on battery. 2026-12-19: dongle on battery = 0 (36 = 88); cable to PC = 1 (36 = 99); dongle + wall charger = 1 (36 = 100), GameSir Connect showing a charging symbol each time it was 1. The old wired captures (000–111) had 0 with 36 = 100: probably *full, not charging*. **confirmed by observation** |
| **36** | **Battery %** over the dongle: 0x58 = 88 while GameSir Connect showed 88% (2026-12-19), and it fell steadily through captures 112–123 (98 → 87). Jumped 88 → 99 the moment a cable went in (normal for a voltage-based estimate). While charging (byte 35 = 1), GameSir Connect shows a charging symbol and a percentage. **confirmed by observation** |
| **37** | **Active lighting slot** (0 = I, 1 = II …), the same as lighting record offset 0. Flipped 00 → 01 3 ms after the app wrote slot II in capture 100, and back to 00 after the Phase 5 lights restore. Not charging: stayed 00 when the cable went in. **confirmed by capture** (100) |
| 38–41 | Follow the lights: 0x33 ×3 at the start, 0x7F while the speed was being changed (097), changing fast while presets and LED colours were edited (099–105), all 00 with lights off. Probably the **live LED output**. 39 = 0x82 while M is held. `guessed` |
| 42–53 | Always 00. Unknown. |
| 54–57 | Left X, Y, right X, Y **raw** (before deadzone; jitters slightly at rest while 1–4 stay at 0x80) |
| 58–60 | Buttons **as physically pressed**, same bits as 5–7. Differ from 5–7 when remapped: L4 mapped to LB gave 60 = 0x08 but 6 = 0x01 |
| 61, 62 | LT, RT raw |

## Unknown: `0F 0D 01 01`

Sent by GameSir Connect on page changes (capture 117, too) and three times in capture 114, around the moment L4 was pressed on the controller (the app jumped to that button's page) and the Lights tab was clicked. No reply other than the usual. Probably UI-related (page or button-detect), not a setting. **Not decoded; never send it.**

## Mode switching (observed)

**Correction (2026-12-19):** the combo is **View + Menu** (the two middle buttons, held about 2 s, per the manual). Earlier notes and captures say "Menu + Share"; that was a mislabel of the same press. View + Menu cycles the wired mode: XInput (green) → Switch (red) → PS4 (blue) → XInput (2026-12-18, confirmed by enumeration). Android/HID mode is not in this cycle. Home + A (manual's Android combo) did nothing on wired (2026-12-18); Android mode is probably Bluetooth-only (the manual lists Home + A under Bluetooth pairing). Not explored further, per the no-guessing rule.

**Summary:** the 0xFFF0 config channel exists only in XInput mode (wired 3537:1053 and idle dongle 3537:0575). Switch and PS4 modes enumerate as genuine Nintendo/Sony IDs with standard descriptors and no config channel. The mode is remembered per connection type: wireless came up as PS4 while wired was XInput. The manual lists Home + X / Y / A instead and doesn't mention PS4 mode. Holding M shows the mode colour (confirmed: green in XInput).

**Dongle firmware 1.2.1 (2026-12-19):** Owen updated the dongle 1.1.6 → 1.2.1 through GameSir Connect (not captured). Capture 139 (normal connect over the dongle): `10 0A` now ends "0121"; USB bcdDevice 0x0121; all six records byte-identical to capture 138. Nothing else changed. `confirmed by capture`

**Settings apply in every mode.** The pad applies its active profile (remaps, paddles, deadzones, turbo…) internally before building the report for whichever mode it presents: L4/R4 mappings work in PS4 mode (Owen, 2026-12-19). Only configuring it is XInput-only.

## Stick and trigger calibration (capture 141, 2026-12-21)

Done entirely on the pad, with the button steps from the manual. **No command for it has been seen, and none is needed: TuxSir Redux only follows along.**

1. Hold View + Menu + Home. **2.0 s** after all three are down, the raw stick readings (bytes 54-57) jump to the centre, and Home flashes white slowly. Letting go changes nothing.
2. Press A with the sticks and triggers untouched: Home goes out. (Pressing A itself shook the sticks by up to 6 steps.)
3. Take both triggers and both sticks through their whole range, press A: Home comes back on in its normal colour.

- The input stream (report 0x12) keeps running throughout at the full rate, with sticks, triggers and physical buttons, and the pad sends no other message about it (no `10 0F` change note).
- **The raw readings are after calibration:** Owen's right stick rested at 120 (6.4% off) before and 128 (0.0%) afterwards.
- All six settings records were the same before and after, so the calibration isn't part of them and isn't in our backups. Where it's kept is unknown.
- Not tried: over the dongle, and stopping halfway.

### Gyro calibration (Owen, 2026-12-22; not recorded)

Pad lying flat, M + Share held for 3 s: Home flashed red and blue only briefly, then went back to its normal colour. Average readings lying still, from the input stream:

| | Gyro (13–18) | Accelerometer (19–24) |
|---|---|---|
| Before (captures 001–141) | −18 to −33, 2, 0 to 3 | about −1300, 12230, 8210 (1.8 g, 34° from flat: badly off) |
| After | 0.4, 0.0, 0.1 | 18, 8213, −123 (1.0 g, 0.9° from flat) |

So it sets both sensors, and takes the way the pad is lying as level.

## Firmware 3.5.6 (2026-12-19)

Owen updated the pad from 3.2.6 to **3.5.6** with GameSir Connect (wired). During the update the pad reconnected as its bootloader, `4C4A:2342` "BR23UBOOT1.00", which had to be redirected to the VM by hand. Nothing was captured during the update. Afterwards (capture 124):
- The firmware answer reads `30 00 33 00 35 00 36` → 3.5.6; USB bcdDevice 3.56.
- GameSir Connect sends exactly the same commands at connect as on 3.2.6 (capture 000).
- All four profiles, the shift layer and the lights came back **byte-for-byte identical** to the backup taken just before the update: the update kept every setting, and the record layouts are unchanged.
- The input stream layout is unchanged (sticks, buttons, battery, charging).
- Dongle firmware stays 1.1.6 (GameSir Connect offered no dongle update).

Reads: **confirmed by capture** on 3.5.6. Writes: **confirmed by write** on 3.5.6 (2026-12-19): lights slot I brightness 0 → 50 → 0 from Linux (`0F 03 20 00 04 01 32`, then `… 00`), both acked `10 06 00`, lights came on and went off on the pad; a full read afterwards matched the pre-update backup byte for byte.

- Unplugging the cable turns the pad **off** (2026-12-19, firmware 3.5.6); it doesn't fall back to the dongle until it's switched on again with Home.

## Open questions
- Byte 35 when charging finishes: still 1 at 100% on the charger, and GameSir Connect still shows the charging symbol (2026-12-19). The old wired captures had 0 at 100%, so it probably drops after topping off. Showing the symbol whenever byte 35 = 1 matches GameSir Connect.
- The active profile is **not** in the input stream (captures 109–110), but the pad announces on-pad switches with `10 0F 30 …` (captures 126–127), so no polling is needed.
- Profile header bytes 0–31 (profile name?) and 34–35; the "on?" bytes in the stick, trigger and motion blocks that never changed.
- Lighting: the fifth slot-shaped block (497–620), bytes 622–625, slot byte +1, the hidden third colour in each keyframe, slots III–IV (layout assumed).
- Button codes 13 and 17 (probably Home and L4); target 3 (181); the 152 bytes after the L4 slot (macro, partly decoded); LT/RT remap bytes.
- `0F 0D 01 01` (sent on page changes, no reply).
- The motion data in input stream bytes 10–24.
- Wireless came up in PS4 mode while wired came up in XInput. Does the pad keep a separate mode per connection type?
- Dongle 0x41 channel: silent while idle, during pairing and with a pad connected (captures 138, 140). Not used by GameSir Connect; closed.
