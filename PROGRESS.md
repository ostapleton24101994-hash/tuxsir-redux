# Progress

## Current phase
**Alpha is public; 0.3.5 is the newest** (2026-12-22). Every setting GameSir Connect shows is decoded and confirmed (Phases 0–5), the library and CLI (6), the app (7), the dongle (8) and the public release (9) are done. [ROADMAP.md](ROADMAP.md) is the plan from here.

Agreed order (Owen, 2026-12-21): 0.3.2 safety fixes, copy and update notice → Tools (health, calibration, diagnostics), presets, battery time → v0.4 background connection and per-game setups → v0.5 motion → Bluetooth someday.

**0.3.5 is published** (2026-12-22): live stream fix, padctl warning, starter and community presets, battery time left.

**In-app updates** are built for 0.3.6. Owen's decision (2026-12-22): the signing key lives in GitHub secrets, so releases are signed when they're built. The app checks the signature and the signed file name (`app/src-tauri/src/install.rs`), installs through apt / dnf / zypper with one password prompt, or swaps the AppImage. Before publishing, `release_files_are_signed` checks the draft's files.

**In-app updates** are built for 0.3.6. Owen's decision (2026-12-22): the signing key lives in GitHub secrets, so releases are signed when they're built. The app checks the signature and the signed file name (`app/src-tauri/src/install.rs`), installs through apt / dnf / zypper with one password prompt, or swaps the AppImage. Before publishing, `release_files_are_signed` checks the draft's files.

**Battery time left** is built (`crates/tuxsir-core/src/battery.rs`, `time_left` in `app/src-tauri/src/lib.rs`, learned rate in `~/Documents/TuxSir/battery.json`). Owen's decision (2026-12-22): on hover and in the tray, not in the top bar. Goes mostly by the last 15% used; the first 2 minutes after switching on or unplugging don't count. Checked with made-up drains and the levels from captures 113–123; a real play session on the dongle is still to come. Released in 0.3.5.

**Community presets** are built (`presets/community/`, `crates/tuxsir-core/src/share.rs` and `build.rs`, `app/src/components/SharePreset.vue`, form in `.github/ISSUE_TEMPLATE/share_preset.yml`). Owen's decisions (2026-12-22): built into each release rather than downloaded; controller buttons only. The app writes each part's description from its settings. How to add one: `presets/community/README.md`. Released in 0.3.5.

**Starter presets** are built (top of the Config library; files in `presets/`, `crates/tuxsir-core/src/preset.rs`, `app/src-tauri/src/presets.rs`, `app/src/components/StarterPresets.vue`). A preset only holds the settings it cares about, so inversion, remaps and vibration stay. Deadzones come from the last health check (8% without one). Owen loaded Shooter and Souls-style on the real pad (2026-12-22): the read-back matched, nothing else changed, undo works. That session also confirmed copying a whole profile to another slot on the real pad. Values are first guesses, still to be tuned by playing. Owen's decisions: sticks, triggers and gyro ticked by default, paddles and lights optional, one steady colour per preset (no animations). Released in 0.3.5. The **Controller health page** is built to the mock-up Owen approved (Settings → Tools; `crates/tuxsir-core/src/health.rs` measures, `app/src/health.ts` words it, history in `~/Documents/TuxSir/health.json`) and was tested by Owen on the real pad on the cable (2026-12-21). The hands-off step was checked on the real pad: left 1.7% and right 6.3% off centre, 1000 reports/s on the cable. Suggested deadzone = furthest rest position rounded up + 4, because a stick doesn't always settle in the same place (Owen's left stick: 0.8 to 3.5% within an hour).

**Diagnostic report** is built (Settings → Tools; `app/src-tauri/src/diagnostics.rs`). It works without a controller. Owen tried it on the cable, and with the cable out and the dongle still in (2026-12-22); copying works in the real window. The bug report form asks for it.

**Guided calibration** is built (Settings → Tools; `crates/tuxsir-core/src/calibrate.rs` follows the steps, `app/src/components/Calibrate.vue` shows them, ends with a health check). Owen calibrated the real pad while it was recorded (capture 141): right stick from 6.4% to 0.0% off centre, left 1.7% to 2.2%. Owen then used the page itself on the real pad (2026-12-22): right stick 0.8%, nothing confusing. The gyro calibration worked too (drift 23 to 0.4, tilt error 34° to 1°, read from the input stream; see PROTOCOL.md). The gyro page now reads that result by itself, and Owen tried that too (2026-12-22).

**Quit pop-up (fixed 2026-12-21; Owen's try was clean):** quitting sometimes showed "WebKitWebProcess has encountered a fatal error". WebKit's page process crashed in libEGL's cleanup while exiting (12 dumps since 2026-12-19, all in the same place, in the dev and installed versions). The cause is outside the app and it couldn't be reproduced on demand. Quit in the tray now ends that process outright, so the cleanup never runs (checked: it ran on 3 of 3 quits before, 0 of 7 after). Other ways of ending the app, like logging out, still take the old route.

**Live stream needs a heartbeat (found and fixed 2026-12-22, for 0.3.5):** the pad only sends its live input while something sends `0F F2` at least every 2 s. TuxSir never sent it; padctl did, which hid the problem here. Without padctl (or GameSir Connect) the app gets no battery level, live view, health check or stick readings during calibration. Tested on the dongle and the cable: heartbeats started the stream at once; it stopped 2 s after the last. Changing settings wasn't affected. Fixed with one heartbeat a second while connected (`heartbeat_loop` in `app/src-tauri/src/lib.rs`; Owen's choice), like GameSir Connect. Checked on the cable with padctl off. Owen saw live input on the dongle too. With the heartbeat running, the pad still switched off when left alone, about 14 minutes after it was last used (Owen is happy with that; which sleep time was set, 10 or 20 minutes, wasn't noted). Still to check: the battery play test. Watch for the level falling fast just after unplugging (99% to 95% in 14 minutes that evening).

**padctl bypasses button remaps (found 2026-12-22):** its Cyclone 2 file reads the buttons as physically pressed (bytes 58-60), so games don't see TuxSir's remaps in XInput mode. README corrected, and the Buttons and Paddles pages warn while padctl runs (`PadctlHint.vue`). Could be reported upstream (Owen's call).

## Next (agreed 2026-12-19 evening)

- ✓ Built 2026-12-19 night. **Build: follow on-pad changes live.** Decoded in captures 126–130 (PROTOCOL.md "On-pad changes: the pad announces them"): the pad sends `10 0F rec hi lo 00 len` when a combo changes something. Record 0x30 = active profile → ask `0F 0B`; anything else → re-read that record with the tested `0F 04` (no new command needed). Then refresh the screen; profile-switch pop-up (v0.3) can hang off the same event.
- ✓ Built 2026-12-19 night. **Build: wrong-mode hint** (Owen's idea, 2026-12-19): if a 054C:09CC (PS4 mode) or 057E:2009 (Switch mode) device is present whose bcdDevice matches GameSir's (3.26 wired, 1.16 dongle; real Sony/Nintendo pads report other versions) or whose product string is "Gamepad", show a **locked, greyed-out settings screen** (last-read settings visible) with a banner: the pad is in PS4/Switch mode, settings can only be changed in XInput mode, hold View + Menu until green, settings still apply in every mode. Unlocks by itself when it turns green (Owen's design). Gentler wording when unsure. bcdDevice follows the firmware: wired pad now reports 0x0356 on fw 3.5.6 (dongle 0x0116), so compare against the pad's firmware, not a fixed number.
- Also captured (131–134): light slot, zero deadzone, A/B swap (new byte 44, not in GameSir Connect: could become a TuxSir switch), turbo + clear (confirms trigger turbo bytes). Only paddle recording not captured.
- Firmware notice **parked** (2026-12-19, Owen): no public changelog; GameSir Connect asks pc-connect-update.gamesir-cdn.com over HTTPS at startup, before reading the pad's version (capture net/125, local only); its log (C:\Users\Public\GamesirConnect\sapjoyapis.dev.log) is device-detection errors only. Possible later: proxy in the VM.
- Manual found and saved locally (docs/reference/, git-ignored). All combos in data/shortcuts.json; mode switch is View + Menu.

## Reminders (Owen's, not on the roadmap)
- **Test later (Owen, 2026-12-19):** does the A/B X/Y swap also work in PS4 mode? (Would suit Japanese-style confirm/cancel.) Same method: View + Menu to blue, listen with evtest, hold M + A, listen again. No writes needed.
- Tray hover now shows only the 4 tray combos in short wording ("short" field in data/shortcuts.json); full list via the tray menu's Show shortcut hints (2026-12-19, Owen OK).
- **Investigate later:** in PS4 mode, Steam always shows the pad's battery as low (5%) whatever the real level. Likely GameSir's DS4 imitation fills the DS4 battery field (USB input report byte 30, low nibble 0–10; bit 4 = cable) wrongly. Plan: switch to PS4 mode (View + Menu until blue), read the input report and /sys/class/power_supply/ps-controller-battery-* passively, compare with the real level from XInput. Not TuxSir's bug; worth reporting to GameSir; v0.5 virtual DS4 would show the real level.
- Offer PROTOCOL.md upstream to padctl and InputPlumber when Owen is ready (posts under his name).

## Done
- 2026-12-22: **v0.3.5-alpha**: heartbeat that keeps the live stream running, padctl warning, starter presets, community presets, battery time left. Owen chose to release before the battery play test.
- 2026-12-22: **v0.3.4-alpha**: Tools section in Settings (controller health check, guided calibration, diagnostic report) and the WebKit quit fix. All three tools tried by Owen on the real pad.
- 2026-12-21: **v0.3.3-alpha**: named controllers (welcome box, colour, rename, name on backups and in the tray), white and black drawings matched to Owen's photo and description, one Backups window with a dropdown, tidier bottom bar, bigger settings cog. Tested by Owen on the dongle and the cable: same name both ways, no repeat welcome box or backup. The backup dropdown was only tried with a pretend controller. All per-model details are in crates/tuxsir-core/src/model.rs.
- 2026-12-21: **v0.3.2-alpha** tested by Owen on the pad (cable, firmware 3.5.6): first backup per controller, copy LT → RT, undo/redo, library load + undo, load into a profile not on screen (profile 4), restore, false low-battery fix, update check. After the tests all six records matched the starting backup byte for byte. Copying a whole profile to another slot not tried on the pad yet (same writing code).
- 2026-12-21: **v0.3.1-alpha published**; the unused v0.3.0-alpha draft release deleted (its git tag stays).
- 2026-12-21: Found in captures 117, 138 and 140: the dongle sends all-zero input reports while it has no pad, which the app read as 0% battery. Ignored from 0.3.2.
- 2026-12-19 night: **v0.3.1-alpha** tagged: profile names, undo/redo, A/B swap switch, short tray hover, captures 124–140.
- 2026-12-19 night: **Profile names** (local, profile-names.json; buttons, tray, pop-up), **undo/redo** (30 steps, cleared on profile switch or pad change), **A/B X/Y swap switch** built and tested by Owen. Swap: first write approved by Owen (`0f 03 01 00 2c 01 01`), backup before-abxy-swap-test.toml; works in **Switch mode only** (evtest), no effect in XInput. Left off. Captures 124–140 published (sanitiser takes several device numbers). Keyboard profile shortcuts **parked** (Owen: pad combos and app buttons are enough).
- 2026-12-19 night: **v0.3.0-alpha** tagged: live-following, wrong-mode lock screen, profile pop-up, tray icon colour, visual shortcut hints.
- 2026-12-19 night: **Live-following, wrong-mode lock screen, profile pop-up** built and tested by Owen on the dongle (profile cycling, vibration via M + D-pad, PS4-mode lock and unlock). **Visual shortcut hints** built (glyphs, hold/×2 badges, light-colour dots, group icons, MiniPad diagram lighting the buttons on hover); combos tested in captures 126–134 marked confirmed; "from the manual" badges removed at Owen's request (manual combos are trusted; status kept in the data file only). Owen: "really really good".
- 2026-12-19 evening: Owen updated the **dongle to firmware 1.2.1** via GameSir Connect (seamless; he redirected the updater device in time). Capture 139: all records identical, version reads "0121". README tested list updated.
- 2026-12-19: **v0.2.0-alpha**: battery (icon, tray, notifications), Set up controller access button (tested by Owen via TUXSIR_TEST_SETUP=1; duplicate /etc rule removed after), README screenshots (docs/screenshots), firmware 3.5.6 tested, install-command filename fix. AUR + Flathub moved to Later.
- 2026-12-19: **Battery feature built** (app header icon + %, charging bolt, tray hover line, low-battery notifications at 20%/10%). Owen confirmed the icon wired (95%, bolt) and on the dongle (no bolt). Low-battery notifications not yet seen for real.
- 2026-12-19 13:20–13:30: Backup `~/Documents/TuxSir/backups/before-firmware-update-3.2.6.toml`, then Owen updated the pad to **firmware 3.5.6** via GameSir Connect (cable). Capture 124: protocol unchanged, every setting kept. Write test on 3.5.6 passed (brightness 0 → 50 → 0, Owen saw the lights; full read matches the backup): 3.5.6 added to TESTED_FIRMWARE. Battery (input byte 36), charging (35) and active light slot (37) found.
- 2026-12-19: **v0.1.1-alpha** tagged (bug-fix release: autostart fix, new GitHub links).
- 2026-12-19: GitHub account renamed by Owen to **owens2410**; repo is now github.com/owens2410/tuxsir-redux. Links, remote and repo-local git identity (295241240+owens2410@users.noreply.github.com) updated; past commits left as they are. ROADMAP.md and FEATURE-auto-profiles.md (v0.4 design brief, from a Claude Desktop chat) added; issue templates added.
- 2026-12-19: **Fix:** autostart pointed at the dev build (blank page, localhost:1420 error at login) and a leftover dev launcher file in ~/.local/share/applications hid the installed app's launcher entry. Dev builds no longer register autostart; the installed app refreshes the autostart path on every start. Owen's local autostart entry repointed to /usr/bin/tuxsir-redux and dev launcher deleted (launcher confirmed by Owen).
- 2026-12-18 20:49–21:02: Wired XInput descriptors dumped; mode survey (Switch 057E:2009, PS4 054C:09CC) done. Pad left in XInput (green).
- 2026-12-18: Local folder linked to GitHub repo `owens2410/tuxsir-redux` (private). Icons pushed. `CLAUDE.md` is gitignored and stays local.
- 2026-12-18: Found existing work: padctl (input only, experimental Cyclone 2 config) and MiguelSanzBr/gamesir-cyclone2-linux (config protocol, MIT, derived from unpacking GameSir Connect).
- 2026-12-18: Dongle descriptor dumped (see PROTOCOL.md).

- Tray icon colour setting (2026-12-19): Match system theme (default; reads Plasma's [Colors:Window] ForegroundNormal, rechecked every 5 s), White, Black, Custom. Icon is drawn by the app (resvg → pixmap): Plasma ignored our IconThemePath and preferred the untagged system-installed icon. Confirmed by Owen.
## Decisions

- 2026-12-21 (Owen): Named controllers go on the roadmap (Tools and presets round), not in 0.3.2.
- 2026-12-21 (Owen): Naming design: ask for the colour or a custom name in a window on first connect; dismissing it gives "Cyclone 2", "Cyclone 2 (1)"… Lay it out so other controllers could be added, but don't build support for them (Owen only has a Cyclone 2 and won't buy others).
- 2026-12-21 (Owen): Background connection gets a notification. Health page, calibration and diagnostic report go under Settings. Update notice first (link only); an in-app **Install update** button later, which means revisiting package signing.
- 2026-12-19 (Owen): **No package signing for now.** The apt message he saw was the harmless "Download is performed unsandboxed as root" notice (installing a .deb from the home folder). Revisit later as signed repositories (apt repo on GitHub Pages + Fedora COPR), which also give automatic updates.
- 2026-12-19 (Owen): Roadmap: **virtual controller modes are v0.5**, straight after per-game profiles (v0.4), adding a per-game controller type and gyro pass-through. **No padctl management** in the app. Logo stays as it is (clean-up dropped). Other controllers left to contributors. Owen will update his pad's firmware through GameSir Connect after some housekeeping: back up first, then re-check the protocol with a fresh connect capture.
- 2026-12-19 (Owen): **Phase 9 release decisions:** licence GPL-3.0 (as GPL-3.0-or-later); first release ships .deb + .rpm + AppImage via GitHub Actions (AUR later); name stays **TuxSir Redux**; rewrite git history to scrub the controller serial (and the one Gmail-authored commit) before making the repo public; version **0.1.0-alpha**. (Owen)
- 2026-12-19 ~01:30: App design: layout A (controller centre, cards around) + slide-in panels; zones on the controller; Xbox silhouette with GameSir layout (from Owen's reference); LEDs drawn where they really are (1 left grip band, 2 Home ring, 3 right grip band, 4 dot under Home); paddles float below the pad. App behaviour: **live writes** like GameSir (auto-backup on first connect + Restore as safety net); **autostart on login by default** (in tray); unconfirmed settings **locked with an 'Allow unconfirmed settings' unlock**.
- 2026-12-19 ~01:00: Phase 7 framework: **Tauri + Vue**. Tray via the **ksni** crate (KDE StatusNotifierItem) instead of Tauri's built-in tray, because that can't show hover tooltips on Linux. Tested in experiments/tray-test: icon, rich HTML hover hints and right-click menu all work on KDE Plasma 6.6 Wayland (Owen confirmed).
- 2026-12-19 ~01:00: Phase 6: **Rust** for everything users install (library, CLI, later the app); Python only for research tools in tools/. Saved configs are **TOML**. CLI gets a **man page**. rustup installed in the home folder (no sudo).
- 2026-12-18 ~00:30: Phase 5: tiny test first (lights brightness), then restore. Write from the Linux host, verify in the VM afterwards. Restore profile 2 and lights; leave profile 3 with the app's defaults.
- 2026-12-18 ~23:50: Capture reset to default even though it wipes profile 2 and lights. Restore from `backups/000_record_*.bin` (made from capture 000) later as part of Phase 5, with approval.
- 2026-12-18: Commits use GitHub username + GitHub no-reply email (repo-local git config).
- 2026-12-18: Reverse engineer wired XInput mode first.
- 2026-12-18: Goal is to support **wired and wireless** (dongle, and Bluetooth if possible).
- 2026-12-18: Don't build on MiguelSanzBr's project. Use it only as a map of what to look for; everything in PROTOCOL.md must be confirmed by our own captures, and our code is our own.
- 2026-12-18: Phase 3 explanations: give the result plus a simple ELI5 of the protocol; full detail lives in PROTOCOL.md.
- 2026-12-18: Install padctl (v0.1.33 .deb). Install it *after* the Phase 0 baseline readings. Not yet installed.
- 2026-12-22 (Owen): padctl turned off on Owen's PC, including at login, because it bypassed the L4 remap. Linux's own xpad driver handles the pad now. Undo: `systemctl --user enable --now padctl`.

## Open issues
- Is the pad's serial number really different on every pad? Only one pad has been seen. If GameSir gives them all the same one, a second pad won't get its own first backup, and named controllers won't work. Ask someone with another Cyclone 2.
- Bluetooth recon blocked: this PC has no Bluetooth adapter (2026-12-19). Needs a USB Bluetooth adapter. Plan: pair (Home + A = Android per manual; Home + X / Y other modes), check the BT HID descriptor for usage page 0xFFF0, listen first.
- Lights currently differ from the original (capture 000): brightness 50 (was 0), slot I overwritten with Flow at speed 5 (original slot I body is in capture 000), active slot II (was I); slot II keyframe 1 LEDs set to white/pale, keyframes 5 → 4; pick up to wake off (was on); sleep timer 20 (was 10); audio reactive on (was off). Profile 2 and lights were then reset to app defaults (capture 111); profile 3 filled with app defaults (109). Restore from backups/ in Phase 5.
- Profile 2 motion: Aim activate button is FF (none) instead of baseline 00; Tilt curve points were tidied by the app on view (094). No functional change.
- Profile 2 R4 slot (337–338) is now 00 00 (not remapped); baseline was 01 12 (remapped to itself). Same behaviour. Restore exactly later if wanted.
- 2026-12-18 (capture 038): **just opening the Right Trigger tab made GameSir Connect write** RT curve points (bytes 542–547) from `39 40 80 80 C6 BF` (baseline) to `28 29 80 80 D7 D6`. It recomputes the points from its own model and saves them. Harmless, near-linear either way. Our tool must not write on view.
- Profile 2 left stick bytes 577–581 now hold WASD/LShift (from capture 031); baseline had 00s. No effect while output = left stick. Clear with reset-to-default or our own restore later.
- ~~2026-12-18 ~20:35: Controller unplugged from the cable (it was on a hub at USB 3-6.2) and since then won't light up or enumerate over the cable. Nothing had been sent to it (read-only recon only). Next: reboot, try another cable/port, charge.~~ **Fixed 20:47** by pressing the reset hole on the back (forces power-off). It then woke and connected wirelessly via the dongle in PS4 mode.
- Dongle is 3537:0575 when idle and 054C:09CC when the pad is in PS4 mode. Expect 3537:100b when the pad is in XInput mode (per other projects); to confirm.

## Phase 1 notes
- 2026-12-18: Existing libvirt VM `win10` found (q35, 8 GB, 6 vCPU, SATA qcow2 disk on SSD, QXL, SPICE USB redirection ×2, no snapshots). Owen had forgotten it.
- It is very slow because **AMD SVM is disabled in BIOS** (`SVM disabled (by BIOS) in MSR_VM_CR`, no /dev/kvm), so the domain runs as `type='qemu'` (software emulation).
- Plan: Owen enables SVM Mode in BIOS (MSI: OC → Advanced CPU Configuration → SVM Mode). Then (with approval) switch domain to `type='kvm'`, `cpu mode='host-passthrough'`, add Hyper-V enlightenments. Optional later: move disk SATA → virtio (needs virtio drivers in Windows; virtio-win ISO is in ~/Downloads).
- 2026-12-18 21:20: SVM enabled in BIOS by Owen; /dev/kvm present. VM switched to `type='kvm'`, host-passthrough CPU (1×3×2), Hyper-V enlightenments. No snapshot (Owen: doesn't care much about the VM). Old XML was saved in the session scratchpad only.
- 2026-12-18 decisions (Owen): use existing VM; GameSir Connect from GameSir's website; usbmon udev rule + `wireshark` group.
- Capture setup: tshark installed, `/etc/modules-load.d/usbmon.conf`, `/etc/udev/rules.d/60-usbmon.rules` (GROUP=wireshark, 0640), owen added to `wireshark` (use `sg wireshark -c …` until he re-logs in). AppArmor blocks `tshark` from /dev/usbmon* and from ~/Documents files: capture with `dumpcap`, read with `tshark -r - < file`.
- Passthrough: SPICE USB redirect (virt-manager → Virtual Machine → Redirect USB device). Host usbmon still sees all traffic.
- Rig test passed: capture 000 shows GameSir Connect reading firmware, active profile and all records. Controller firmware 3.2.6.

## Settings inventory (from Owen walking GameSir Connect, 2026-12-18; main screen only, sub-menus still to list)

- **Top bar:** profiles 1–4 (hint: M + right stick up/down switches on the pad) · settings (language; check for updates: later, maybe) · light/dark theme · information (firmware version, turbo on/off; our version should link to the GitHub repo) · firmware upgrade (**never implement or use**) · **reset to default (wanted)** · **button test (wanted)** · back.
- **Lights (top left):** profiles 1–4 (separate from the main profiles?) · presets: flow, rainbow, pulse, standoff, alarm, off · brightness slider · speed slider.
- **Centre:** controller picture with the current section highlighted · "Cyclone 2" + battery indicator · **report rate**: 250 / 500 / 1000 Hz.
- **Motion (top right):** X-axis output mode (yaw / roll) · activate method (off / hold to turn on / press to switch / always on) · activate button (any button) · output (sticks / X button? / mouse).
- **Triggers (bottom left):** LT and RT each: two-ended deadzone slider · hair trigger mode (off / adaptive / fixed).
- **Sticks (bottom middle):** L and R each: two-ended deadzone slider · anti-deadzone slider · output/input curve graph (click for more).
- **Buttons (bottom right):** remap face buttons · map back buttons (L4/R4) to any controller button · shift layer (Owen unsure how it works).
- GameSir Connect version **1.14.2**. Firmware-upgrade icon shows a red dot (update available): **do not accept**.
- Top-level tabs in detail view: Buttons · Sticks · Motion · Triggers · Vibrations · Lights (LB/RB page between them).
- **Lights (detail):** 4 animation slots I–IV (M + left stick left/right switches on the pad), copy-slot button · presets (flow, rainbow, pulse, standoff, alarm, off) · keyframes (add/remove, drag to reorder, play/pause) · 4 individually coloured LEDs (1 left, 2 top/home, 3 right, 4 bottom) · brightness · speed · audio reactive mode (off) · pick up to wake (on) · sleep when inactive for (10 min).
- **Motion (detail):** two gyro configs, Aim and Tilt (switched with LT/RT) · X-axis output mode · activate method · activate button · output · deadzone (initial/max) · anti-deadzone (initial/max) · curve adjustment (4 presets, last looks custom) · X/Y sensitivity scale (horizontal ↔ vertical balance) · invert X · invert Y · live gyro X/Y % readout.
- **Buttons (detail):** every button can be remapped: LT, LB, L3, D-pad ×4, View, Share, Menu, RT, RB, Y, B, A, X, R3, L4, R4. Current state: L4 → LB, R4 → R4.
- **Sticks (detail):** Left/Right tabs · deadzone (initial/max) · anti-deadzone (initial/max) · curve adjustment (4 presets) · stick trajectory: circle / raw · "Advanced Settings" button (not seen yet) · live X/Y % readout.
- **Triggers (detail):** Left/Right tabs · deadzone (initial/max; LT currently starts a little above 0 and ends a little below max) · anti-deadzone (initial/max) · curve adjustment (4 presets) · hair trigger: off / adaptive / fixed · live % gauge.
- **Vibrations:** left grip level · right grip level (both ~75%) · "try grip vibration" toggle (LT/RT to test). No trigger motors.
- Not seen yet: stick Advanced Settings, turbo, macros.
- Screenshots saved locally in `reference/gamesir-connect-screenshots/` (gitignored). Owen likes the visual style (clickable controller diagram, per-LED colour dots, live gyro view): use as Phase 7 inspiration.
- Screenshots of GameSir Connect stay local (GameSir's UI, don't commit them).

## Phase 7 UI ideas (from Owen)
- Packaging: one install ships both the `tuxsir` CLI (+ man page) and the TuxSir Redux app, sharing tuxsir-core (Owen, 2026-12-19).
- Config library: save the full controller setup (or one profile) to a file in a normal folder (e.g. ~/Documents/TuxSir/) and load it back in one click; per-game setups, easy sharing. GameSir Connect has no such option (Owen, 2026-12-18).
- Show how the controller is connected right now: wired / 2.4 GHz dongle / Bluetooth (Owen, 2026-12-18).
- Lights page: click an individual LED on the controller picture to colour it; show a live animated preview of the effect on the picture (Owen, 2026-12-18).
- Visual style of GameSir Connect: clickable controller diagram, per-LED colour dots, live gyro view.
- Button remapping: clicking a button on the home screen jumps straight to its picker; picking a target closes the picker in one click; clicking the selected target again removes the mapping. Keep this quick flow.
- Live input view on settings screens: pressing triggers or moving sticks shows position and % in real time. Comes from the 0x12 state stream; also powers the button test screen.

## Next
1. ~~Get the controller enumerating over the cable again.~~ Done. Wired descriptors dumped 20:49.
3. ~~Check modes other than XInput.~~ Done 2026-12-18: XInput, Switch, PS4 recorded over the cable. Config channel exists in XInput only. Android not reachable over the cable.
4. ~~Install padctl.~~ Done 2026-12-18 21:03: padctl 0.1.33 .deb installed, user service enabled. Pad claimed (xpad detached), virtual "Xbox Elite Series 2 GameSir" on event12. evtest confirmed sticks, triggers, ABXY, LB/RB, L3/R3, D-pad, L4/R4 (BTN_TRIGGER_HAPPY1/2). Not yet tested: stick Y direction, Home, Share, M. Undo: `systemctl --user disable --now padctl` (quick) or `sudo apt remove padctl`. Possible upstream contribution: padctl lists the Cyclone 2 as hardware-untested.
5. Ask Phase 1 decisions.
