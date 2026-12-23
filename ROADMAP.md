# TuxSir Redux roadmap

Where the project is heading. Some of this catches up with GameSir Connect, but most of it goes **beyond** it, because a Linux app running in the background can do things the official app can't.

Nothing here has a date attached. Milestones are rough groupings, and the order may change. Ideas and feedback are welcome: open an issue.

---

## ✅ v0.1: Released (alpha)

- [x] Every setting in GameSir Connect decoded and confirmed: sticks, triggers, buttons, paddles, shift layer, macros, motion, vibration, report rate, lights, profiles
- [x] Desktop app (Tauri + Vue) and `tuxsir` CLI with a man page
- [x] Wired and 2.4 GHz dongle support (XInput mode)
- [x] Backup on first connect, byte-checked restore
- [x] Config library: save setups by name and load them into any profile
- [x] Live view: sticks, triggers, button tester
- [x] KDE tray icon with on-controller shortcut hints on hover (colour follows the system theme)
- [x] Visual shortcut hints: button glyphs, light colours and a controller diagram that lights the buttons
- [x] Follows combos pressed on the pad live (profile, vibration, hair trigger, turbo, lights…)
- [x] Locked screen when the pad is in PS4 or Switch mode, with how to get back to XInput
- [x] Unconfirmed settings locked by default
- [x] .deb, .rpm and AppImage built automatically
- [x] All 142 captures published, sanitised

## ✅ v0.2: Polish and reach (released as 0.2.0-alpha)

- [x] Screenshots in the README
- [x] In-app **"Set up controller access"** button for AppImage users (installs the udev rule via `pkexec`)
- [x] Issue template asking for firmware version and connection mode
- [x] **Latest firmware (3.5.6):** back up, update the maintainer's pad through GameSir Connect, re-check the protocol with a fresh capture, and add the new version to the tested list

## Unknowns to identify

Bits of the protocol seen in captures but not yet understood. Some may be features GameSir Connect doesn't show. They are worked out by listening (captures), never by guessing writes.

- [x] **Battery level:** byte 36 of the input stream (confirmed against GameSir Connect over the dongle; on the cable the pad reports "charging" instead)
- [x] **Byte 37:** the active lighting slot, not charging
- [x] **Charging:** byte 35 (1 while plugged in, wired or on the dongle with a wall charger)
- [ ] **Live LED output:** bytes 38–41 seem to follow the lights as they animate (could drive a live preview in the app)
- [x] **Profile name:** GameSir Connect can't name profiles, so the empty 32 bytes are probably unused; TuxSir will keep names on the PC
- [ ] **Hidden lighting data:** a fifth animation slot, a hidden third colour in each keyframe, and a few unexplained bytes
- [ ] **Never-changed switches:** several "on?" bytes in the stick, trigger and motion settings that the app never touches
- [ ] **Home and L4 button codes** (13 and 17, probably; GameSir Connect doesn't offer them as targets), a third remap target. LT/RT remaps ✓ (captures 135–136)
- [ ] **`0F 0D 01 01`:** a command the app sends on page changes. Probably just UI
- [x] **The dongle's second channel** (report 0x41): only exists while the dongle is idle and GameSir Connect doesn't use it with a pad connected; probably pairing or dongle updates. Not pursued
- [ ] **Motion data** in the input stream (also listed under v0.5)

## ✅ v0.3: Desktop integration (released as 0.3.0-alpha and 0.3.1-alpha)

Things GameSir Connect can't do:

- [x] **Battery:** icon in the app that fills/empties and changes colour (green / amber below 50% / red below 20%) with the percentage and a charging bolt; percentage in the tray hover text; a desktop notification at 20% and 10%
- [x] **Profile-switch pop-up:** switching on the pad (M + right stick) shows a desktop notification (can be turned off in Settings; shows the profile name)
- [x] **Profile names:** call the onboard profiles "Racing" or "Souls" instead of 1–4 (double-click a profile button; kept on the PC, shown in the tray and the pop-up)
- [ ] ⏸ *Parked 2026-12-19 (Owen): the pad has its own combos and the app has buttons, so not needed for now.* **Switch profiles from the keyboard or scripts:** KDE global shortcuts, a D-Bus interface and `tuxsir profile` commands
- [x] **Undo:** a short history of recent changes, since writes are live (Ctrl+Z / Ctrl+Shift+Z, buttons in the footer)
- [x] **A/B and X/Y swap switch** (Switch mode; the pad's hold M + A, not offered by GameSir Connect)
- [ ] ⏸ *Parked 2026-12-19: GameSir publishes no firmware list or changelog on its website; GameSir Connect asks one encrypted server (pc-connect-update.gamesir-cdn.com) at startup, before it reads the pad's version, and its only log file has nothing on updates. Next try, if ever: a proxy in the VM.* **Firmware update notice (information only):** show the pad's and dongle's firmware versions, say when GameSir has released something newer, show the changelog if GameSir publishes one (GameSir Connect shows a short "update explanation" before updating; find where it fetches it by recording only the addresses the app contacts during its update check, never the firmware download), say whether TuxSir Redux has been tested with the new version, and link to GameSir's own update route (GameSir Connect on Windows, or in a Windows VM)

## ✅ v0.3.2: Safety and tidy-ups (released as 0.3.2-alpha)

- [x] **Safer loading:** loading a setup from the library can be undone, and the settings it replaces are backed up first (restoring a backup does the same)
- [x] **A first backup for every controller,** not only the first one ever connected
- [x] **Firmware warning** when restoring a backup made on a different firmware version
- [x] **No false low-battery warning** when the pad drops off the dongle
- [x] **Copy to…:** left stick ↔ right stick, LT ↔ RT, one profile to another
- [x] **Pick where to load:** each setup in the Config library has a dropdown for profile 1–4 or the shift layer
- [x] **App update notice:** says when a new TuxSir Redux is out, with a link to the download page. Can be turned off
- [x] Tests run on every change, not only at release time; a CONTRIBUTING guide

## ✅ v0.3.3: Named controllers (released as 0.3.3-alpha)

- [x] **Named controllers:**
  - [x] A small welcome window the first time a pad connects: says its settings were backed up, and offers a colour ("Cyclone 2 (Black)") or a name of your own. Dismiss it and the pad is simply "Cyclone 2", the next one "Cyclone 2 (1)", and so on. Rename any time
  - [x] The name shows in the app and on that pad's backups in the Restore list, with a warning before restoring one pad's backup onto another
  - [x] A pad is recognised by its serial number, on the cable and through the dongle
  - [x] The drawing matches the pad: white with gold and orange accents, or black with dark silver
  - [x] Model name, colours, USB IDs and tested firmware kept together in one list, so a contributor could add another GameSir pad later. Only the Cyclone 2 is supported and tested
- [x] **Tidier bottom bar:** Backup and Restore are one Backups window, Undo and Redo are arrows, and what was there twice is gone
- [x] **Backups window:** pick a backup from a dropdown with readable names ("Before loading into profile 4"), with the log always in view

## Tools and presets

- [x] **Live input fixed** (released as 0.3.5-alpha): the app now keeps the controller's live input running by itself, instead of only getting it while padctl was running
- [x] **padctl warning** (0.3.5-alpha) on the button pages, because games miss the pad's remaps while it runs
- [x] **Tools section in Settings** (released as 0.3.4-alpha):
  - [x] **Controller health page:** stick drift at rest, circularity, trigger travel and the real report rate. Repeating it over time shows whether drift is creeping in
  - [x] **Automatic deadzone:** leave the sticks alone for 5 seconds and get the smallest deadzone that hides their resting noise (built into the health page)
  - [x] **Guided calibration:** walks through the pad's own calibration combos with live stick readings (changes nothing itself), and shows before and after
  - [x] **Diagnostic report:** versions, firmware, connection and system details for bug reports, never the serial number. Shown in full first, then copied or saved
- [x] **Starter presets** (0.3.5-alpha)**:** Shooter, Racing, Souls-style, Platformer / retro, Gyro aim. Tick which parts to load (sticks, triggers, gyro, back paddles, a light colour); the rest of the profile stays as it is
- [x] **Community presets** (0.3.5-alpha)**:** share a profile from the Config library through a form here. Accepted ones are built into the next release. Controller buttons only, no keyboard keys or macros
- [x] **Battery time left** (0.3.5-alpha)**:** a rough "about 8 hours left" when you hover over the battery, in the tray and in the low battery notification. Shown only after watching the level drop by about 5%, and remembered for each controller
- [x] **One copy at a time** (0.3.7-alpha)**:** opening the app while it's in the tray brings back its window instead of starting a second copy
- [x] **Install updates from the app** (0.3.6-alpha)**:** an **Install update** button that downloads the right package, checks it's genuine, and installs it after asking for the password. Releases are signed from 0.3.6 on, so this works for the updates after it

## v0.4: Per-game profiles and unlimited profiles

The big one. [Design notes](FEATURE-auto-profiles.md).

- [ ] **First: connect in the background.** Today the window starts the connection. Move it into the background part of the app, with a "controller connected" notification (can be turned off), so switching works with the window closed
- [ ] **Unlimited profiles** in the app. Pin your favourites to slots 1–3, and slot 4 becomes a **dynamic slot** that the app loads profiles into
- [ ] **Full game setups:** a setup can hold a profile, the shift layer and the lights together. The pad shares one shift layer and one set of lights between all four profiles, so without this a game couldn't have its own. A preset's light colour would then follow the profile
- [ ] **Automatic per-game switching:** spots Steam games (and Heroic, Lutris and others) as they start, puts the right profile on the pad, and switches back when the game closes
- [ ] Your choice on the pad always wins over the automatic one
- [ ] **Games panel** to assign profiles, plus **"Assign current game"** in the tray menu
- [ ] Only the bytes that differ are written, to keep switches fast and easy on the controller's memory

## v0.5: Motion and virtual controller modes

Builds on v0.4. The pad's own mode switch (View + Menu) works, but the settings channel only exists in XInput mode: in Switch or PS4 mode the pad pretends to be a genuine Nintendo or Sony controller and can't be configured. Instead, the pad stays in XInput and Linux presents it to games as a different controller.

- [ ] **Decode the motion data** in the pad's input stream (it's there in XInput mode, layout not worked out yet)
- [ ] **Motion server for emulators (DSU):** gives gyro to emulators such as Cemu and Dolphin while buttons and sticks work as usual. An addition to the virtual controllers, not a replacement: normal games don't use it
- [ ] **Present the pad as an Xbox, PlayStation or Switch controller** (likely via InputPlumber), for the right button prompts, while TuxSir Redux keeps full control of settings, and **pass gyro through** to games
- [ ] **Per-game controller type:** a game rule can say "slot 4, and appear as a PlayStation controller"

## v0.6: Smarter tuning

- [ ] **Record macros by doing them:** press record, perform the combo on the controller, done
- [ ] **Compare two configs:** a plain list of what's different ("Left deadzone 10 → 4, L4: LB → A")
- [ ] **Share configs in the app:** export and import TOML files from the app, so people can post setups for particular games (`tuxsir export` / `tuxsir import` already do this on the command line)

## Once the planned versions are done

- [ ] **Fresh README screenshots,** taken from the last planned version (the current ones are from before 0.3.3)

## Later

- [ ] **Bluetooth, for completeness:** listen to what the pad does differently over Bluetooth and write it down. Settings almost certainly can't be changed that way: the manual only lists PS4, Switch and Android modes over Bluetooth, and PS4 and Switch have no settings channel on the cable. Needs a Bluetooth adapter
- [ ] **AUR package** (`tuxsir-redux-bin`, from the .deb) and **Flathub** (maybe)
- [ ] **Lights that react:** follow the KDE accent colour, or change colour with battery level. This depends first on checking whether lights can be changed without a permanent save, to avoid wearing out the controller's flash memory
- [ ] **Other GameSir controllers:** contributions welcome from owners (see Contributing in the README). The maintainer only has a Cyclone 2

## Never

- Installing firmware updates, or anything that touches firmware or the bootloader. TuxSir Redux will tell you an update exists, and point you to GameSir's own tools to install it.
