<p align="center">
  <img src="icons/tuxsir-redux-color.png" alt="TuxSir Redux logo: Tux sitting on a game controller" width="180">
</p>

<h1 align="center">TuxSir Redux</h1>

<p align="center">
  An open replacement for GameSir Connect on Linux: read and change the settings stored on a <b>GameSir Cyclone 2</b> controller, with no Windows required.
</p>

> **Unofficial.** Not affiliated with, endorsed by or supported by GameSir. The protocol was worked out only by watching the USB traffic between the official app and the controller. Use at your own risk.

---

<p align="center">
  <img src="docs/screenshots/main.png" alt="TuxSir Redux main window: a controller diagram with setting cards around it" width="800">
</p>

<p align="center">
  <img src="docs/screenshots/sticks.png" alt="Sticks panel with live stick position, deadzone sliders and response curve" width="395">
  <img src="docs/screenshots/buttons.png" alt="Buttons panel for remapping, turbo and continuous trigger" width="395">
</p>

## What it does

GameSir Connect is the official tool for configuring GameSir controllers. It only runs on Windows, and the settings it changes live **on the controller itself**, so they follow the pad to any device. TuxSir Redux does what GameSir Connect does, from Linux, as a desktop app and a command-line tool (`tuxsir`):

- **Sticks:** deadzone and anti-deadzone, response curves (presets and fully custom), circle or raw trajectory, invert X/Y, X/Y sensitivity balance, output as stick / direction keys / mouse
- **Triggers:** deadzones and hair-trigger mode (off / adaptive / fixed)
- **Undo / redo** for every change (Ctrl+Z)
- **Buttons:** remap any button, an A/B and X/Y swap for Switch mode, turbo, back paddles (L4/R4), a shift layer, keyboard, mouse and numpad keys, macros
- **Motion (gyro):** two setups (Aim and Tilt), activation method and button, axis mode, output as stick or mouse, deadzones and curves
- **Vibration** strength and **report rate** (250 / 500 / 1000 Hz)
- **Lights:** four animation slots, all six presets, up to 8 keyframes, a colour for each LED, brightness, speed, audio reactive, pick up to wake, sleep timer, with an animated preview
- **Profiles:** four onboard profiles, switching, reset to default, and names of your own ("Racing", "Souls")
- **Backup and restore** of the whole controller config to a file, automatically the first time it sees each controller, and again before anything is loaded or restored over your settings
- **Named controllers:** pick your pad's colour or give it a name the first time it connects. Backups say which controller they came from, and the drawing matches a white pad
- **Config library:** save setups by name and load them into any profile or the shift layer
- **Starter presets:** Shooter, Racing, Souls-style, Platformer / retro and Gyro aim. Tick which parts to load; the rest of your profile stays as it is
- **Community presets:** share a setup through a form on GitHub. Accepted ones are built into the next release
- **Copy** one stick or trigger to the other side, or a whole profile to another slot
- **App updates:** tells you when a new version is out (can be turned off). Click **Install update** and it downloads the right package, checks that it's genuine, and installs it after asking for your password. Nothing is installed by itself
- **Live view:** stick positions with deadzone rings, trigger travel, and a button tester that shows what you press and what games receive
- **Controller health check:** measures stick drift, stick reach, trigger travel and the real report rate, suggests a deadzone, and keeps a history so you can see drift creeping in
- **Guided calibration:** walks you through the controller's own stick, trigger and gyro calibration, then shows how it went
- **Diagnostic report** for bug reports, shown in full before you share it and without your controller's serial number
- **Battery:** level, charging and a rough time left (learned as you play) in the app and the tray, with a desktop notification at 20% and 10%
- **Tray icon** (KDE and other StatusNotifier desktops) with the on-controller button shortcuts on hover; matches your system theme (or pick a colour); starts on login, hidden in the tray
- **Shortcut hints:** every on-controller button combo, drawn with button glyphs, on a controller diagram that lights up the buttons
- **Follows the controller live:** change something with a combo on the pad (profile, vibration, hair trigger, turbo…) and the window updates, with an optional pop-up for profile switches
- **Wrong-mode warning:** if the pad is in PS4 or Switch mode, the window locks and shows how to get back to XInput mode (settings can only be changed there, but they apply in every mode)
- Works **wired** and over the **2.4 GHz dongle**, both in XInput mode

Planned: per-game profiles, and virtual controller modes, so that Linux can present the pad to games as an Xbox, PlayStation or Switch controller.

## Status

**Alpha (0.3.7-alpha).** Every setting in GameSir Connect is decoded, and the app and CLI read and write them on a real controller, wired and through the dongle. Expect rough edges.

**Tested with:** GameSir Cyclone 2, pad firmware 3.2.6 and 3.5.6, dongle firmware 1.1.6 and 1.2.1, XInput mode (USB IDs `3537:1053` wired, `3537:100B` dongle). GameSir Connect 1.14.2 was the reference. Other firmware versions get a warning before anything is written.

**XInput mode only** (green light; hold View + Menu to cycle modes). Switch and PS4 modes don't expose the settings channel.

## Install

Download from the [Releases page](https://github.com/owens2410/tuxsir-redux/releases):

- **Ubuntu, Debian, Mint, Pop!_OS:** the `.deb`: `sudo apt install ./tuxsir-redux*.deb`
- **Fedora, openSUSE:** the `.rpm`: `sudo dnf install ./tuxsir-redux*.rpm`
- **Anything else:** the `.AppImage`: `chmod +x tuxsir-redux*.AppImage` and run it

The `.deb` and `.rpm` also install the `tuxsir` command-line tool (`man tuxsir`) and a udev rule so the app works without root.

**AppImage users:** the AppImage can't install that rule itself. When you plug the controller in, the app shows a **Set up controller access** button: click it and enter your password once. Or do it by hand:

```sh
sudo tee /etc/udev/rules.d/70-tuxsir-redux.rules < packaging/linux/70-tuxsir-redux.rules
sudo udevadm control --reload-rules && sudo udevadm trigger
```

(The rule file is in this repo at [packaging/linux/70-tuxsir-redux.rules](packaging/linux/70-tuxsir-redux.rules).)

**Building from source:** Rust (stable), Node 22 and the Tauri prerequisites (`libwebkit2gtk-4.1-dev`, `librsvg2-dev`, `libxdo-dev`, `libssl-dev`), then `cd app && npm ci && npm run tauri build`. The CLI alone: `cargo build --release -p tuxsir`.

## How it was decoded

The method is plain observation. Nothing from GameSir was decompiled, copied or redistributed.

1. GameSir Connect runs in a Windows virtual machine on a Linux PC. The controller is passed through to the VM over USB.
2. The Linux host records every USB packet between the app and the controller with `usbmon`.
3. **One setting is changed per recording.** For example: move the left-stick deadzone slider from 10 to 20, and nothing else. Comparing that recording with an idle one shows exactly which bytes changed.
4. Each setting is changed again to a second value to confirm how it's encoded (e.g. 10 → 20 → 0).
5. Every finding goes into [PROTOCOL.md](PROTOCOL.md) with its status: `guessed`, `confirmed by capture` or `confirmed by write`.

In short, the controller stores each profile as a block of about 680 bytes, and the lights as another block of 635. The app reads those blocks when it connects. When you move a slider it writes just the changed bytes, live, with a tiny "write N bytes at offset X" message. There's no separate save step.

### The captures are public

All 142 recordings are in [`captures/public/`](captures/public/), one per setting change, described in [`captures/INDEX.md`](captures/INDEX.md). They were cleaned with [`tools/sanitize_capture.py`](tools/sanitize_capture.py) before publishing:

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
- **Back up first.** The app saves the controller's full config the first time it sees it, and **Backups → Restore** puts it back, checking every byte.
- **Only confirmed settings are unlocked.** Everything the app shows is confirmed by a capture (or by its mirror twin, see PROTOCOL.md). Anything still guessed is locked unless you turn on *Allow unconfirmed settings*.
- **No root needed** for normal use: access goes through a udev rule.
- **Private.** The app's only internet use is asking GitHub for the list of releases (at start and once a day) to tell you about updates, and downloading an update from there if you click **Install update**. No controller data or settings are sent. Turn it off in Settings.

If your controller ever acts strangely, a paperclip in the **reset hole on the back** forces it to power off.

## Related projects

- [padctl](https://github.com/BANANASJIM/padctl): input mapping for Linux that supports the Cyclone 2. In XInput mode it passes games the buttons as physically pressed (as of 0.1.33), so they don't see remaps made in TuxSir Redux. Turn it off if you want to use those.
- [InputPlumber](https://github.com/ShadowBlip/InputPlumber): virtual controller devices on Linux. Likely to be used for the virtual-modes feature.

## Roadmap

What's planned (battery in the tray, per-game profiles, automatic deadzones and more) is in [ROADMAP.md](ROADMAP.md).

## Contributing

Owners of other GameSir controllers, or of the Cyclone 2 on other firmware versions, are especially welcome. A capture of GameSir Connect connecting to your pad, with no changes made, already shows whether the protocol matches. Please include the firmware version (shown in GameSir Connect → Information) and the connection mode. The [issue form](../../issues/new/choose) asks for both. [CONTRIBUTING.md](CONTRIBUTING.md) has the details.

## Credits and licence

- Tux was originally drawn by Larry Ewing using The GIMP. The TuxSir Redux logo is a derivative.
- GameSir, Cyclone 2 and GameSir Connect are trademarks of their owners and are mentioned here only to describe compatibility.
- Licence: [GPL-3.0-or-later](LICENSE). You can use, change and share it; shared copies and changes must stay open source under the same licence.
