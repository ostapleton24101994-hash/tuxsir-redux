<p align="center">
  <img src="icons/tuxsir-redux-256.png" alt="TuxSir Redux logo: Tux sitting on a game controller" width="160">
</p>

<h1 align="center">TuxSir Redux</h1>

<p align="center">
  An open replacement for GameSir Connect on Linux: read and change the settings stored on a <b>GameSir Cyclone 2</b> controller, with no Windows required.
</p>

> **Unofficial.** Not affiliated with, endorsed by or supported by GameSir. The protocol was worked out only by watching the USB traffic between the official app and the controller. Use at your own risk.

---

## What it will do

GameSir Connect is the official tool for configuring GameSir controllers. It only runs on Windows, and the settings it changes live **on the controller itself**, so they follow the pad to any device. TuxSir Redux aims to do everything GameSir Connect does, from Linux:

- **Sticks:** deadzone and anti-deadzone, response curves (presets and fully custom), circle or raw trajectory, invert X/Y, X/Y sensitivity balance, output as stick / direction keys / mouse
- **Triggers:** deadzones and hair-trigger mode (off / adaptive / fixed)
- **Buttons:** remap any button, turbo, back paddles (L4/R4), a shift layer, keyboard, mouse and numpad keys, macros
- **Motion (gyro):** two setups (Aim and Tilt), activation method and button, axis mode, output as stick or mouse, deadzones and curves
- **Vibration** strength and **report rate** (250 / 500 / 1000 Hz)
- **Lights:** four animation slots, keyframes, a colour for each LED, brightness, speed, audio reactive, pick up to wake, sleep timer
- **Profiles:** four onboard profiles, switching, reset to default
- **Backup and restore** of the whole controller config to a file

Planned on top of that: a desktop app with a clickable controller picture, a system-tray icon showing the on-controller button shortcuts, and virtual controller modes, so that Linux can present the pad to games as an Xbox, PlayStation or Switch controller.

## Status

| Stage | State |
|---|---|
| Find the config channel | Done. It only exists in wired **XInput** mode (green light). |
| Capture rig (Windows VM + `usbmon`) | Done |
| Decode every setting in GameSir Connect | **Done**: see [PROTOCOL.md](PROTOCOL.md) |
| First write from Linux, backup and restore | Next |
| Library + command-line tool | Not started |
| Desktop app with tray icon | Not started |
| 2.4 GHz dongle and Bluetooth | Not started |

There is no app to install yet. If you're here for the protocol, it's all in [PROTOCOL.md](PROTOCOL.md).

**Tested with:** GameSir Cyclone 2, firmware 3.2.6, wired, XInput mode (USB ID `3537:1053`). GameSir Connect 1.14.2 was the reference.

## How it was decoded

The method is plain observation. Nothing from GameSir was decompiled, copied or redistributed.

1. GameSir Connect runs in a Windows virtual machine on a Linux PC. The controller is passed through to the VM over USB.
2. The Linux host records every USB packet between the app and the controller with `usbmon`.
3. **One setting is changed per recording.** For example: move the left-stick deadzone slider from 10 to 20, and nothing else. Comparing that recording with an idle one shows exactly which bytes changed.
4. Each setting is changed again to a second value to confirm how it's encoded (e.g. 10 → 20 → 0).
5. Every finding goes into [PROTOCOL.md](PROTOCOL.md) with its status: `guessed`, `confirmed by capture` or `confirmed by write`.

In short, the controller stores each profile as a block of about 680 bytes, and the lights as another block of 635. The app reads those blocks when it connects. When you move a slider it writes just the changed bytes, live, with a tiny "write N bytes at offset X" message. There's no separate save step.

### The captures are public

All 113 recordings are in [`captures/public/`](captures/public/), one per setting change, described in [`captures/INDEX.md`](captures/INDEX.md). They were cleaned with [`tools/sanitize_capture.py`](tools/sanitize_capture.py) before publishing:

- only traffic to and from the controller is kept (other devices on the same USB bus are dropped)
- the controller's serial number is replaced with zeros
- host details (OS version, capture program) are removed from the file headers

They're xz-compressed pcapng files and open in Wireshark as-is (or after `xz -d`). The helper [`tools/show_config_traffic.sh`](tools/show_config_traffic.sh) prints just the config messages:

```sh
xz -dc captures/public/096_lights_brightness.pcapng.xz > /tmp/096.pcapng
tools/show_config_traffic.sh /tmp/096.pcapng
```

Firmware updates were never captured or replayed, and never will be: this project does not touch firmware.

## How this was made: human + AI

This project is AI-assisted, and I want to be upfront about that.

I'm not a developer. I just wanted my controller to work properly on Linux. I worked through every option in GameSir Connect by hand, one change per capture: every slider, toggle, button mapping, macro, keyframe and LED colour. That's what produced every capture in this repo, and I wanted to make that work available.

[Claude](https://claude.ai) (Anthropic's AI, running as Claude Code) worked alongside me. It planned the method, set up the capture rig, started and stopped each recording, compared the bytes, and wrote the documentation and code. Every decision about the project went through me, and nothing was sent to the controller without my approval.

So: the reverse engineering is real and reproducible (the captures are all here, in case it's of use to anyone else), and the writing and code are mostly AI-generated.

## Safety

These rules apply to everything in this project:

- **No firmware.** No firmware or bootloader commands are captured, replayed or sent, ever. If GameSir Connect offers you a firmware update while you're helping with captures, decline it.
- **Back up first.** The tool will save the controller's full config before the first change, and you'll be able to restore it.
- **Only settings that are confirmed get written.** Settings marked `guessed` in PROTOCOL.md aren't written until they're confirmed.
- **No root needed** for normal use: access goes through a udev rule.

If your controller ever acts strangely, a paperclip in the **reset hole on the back** forces it to power off.

## Related projects

- [padctl](https://github.com/BANANASJIM/padctl): input mapping for Linux that already supports the Cyclone 2. It's a good choice for day-to-day use while this project gets built.
- [InputPlumber](https://github.com/ShadowBlip/InputPlumber): virtual controller devices on Linux. Likely to be used for the virtual-modes feature.

## Contributing

Owners of other GameSir controllers, or of the Cyclone 2 on other firmware versions, are especially welcome. A capture of GameSir Connect connecting to your pad, with no changes made, already shows whether the protocol matches. Please include the firmware version (shown in GameSir Connect → Information) and the connection mode.

## Credits and licence

- Tux was originally drawn by Larry Ewing using The GIMP. The TuxSir Redux logo is a derivative.
- GameSir, Cyclone 2 and GameSir Connect are trademarks of their owners and are mentioned here only to describe compatibility.
- Licence: to be decided before the first release.
