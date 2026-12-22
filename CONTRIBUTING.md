# Contributing

Thanks for helping. You don't need to be a developer: trying the app and saying what happened is useful.

## Report a bug or suggest something

Use the [issue forms](../../issues/new/choose). Please include the controller's firmware version (in the app's Settings, or `tuxsir info`) and whether you're on the cable or the dongle. Check [ROADMAP.md](ROADMAP.md) before suggesting a feature. Remove your controller's serial number from anything you post.

## Share a preset

Made a good setup for a game? In the app, open **Config library**, then **Share … as a community preset**. [What's allowed](presets/community/README.md).

## Help with another controller or firmware version

A recording of GameSir Connect connecting to your pad, with nothing changed, already shows whether the protocol matches. The README explains [how the recordings are made](README.md#how-it-was-decoded).

- Change **one setting per recording**.
- Clean recordings with [`tools/sanitize_capture.py`](tools/sanitize_capture.py) before sharing them: it removes the serial number and other USB devices.
- Add findings to [PROTOCOL.md](PROTOCOL.md) with their status (`guessed`, `confirmed by capture` or `confirmed by write`).

## Rules that don't bend

- **No firmware.** Nothing that captures, replays or sends firmware or bootloader commands.
- **Only observed traffic.** No decompiled or copied GameSir code.
- **No guessed writes.** Only send messages the official app was seen sending, and never write to the controller just because a screen was opened.
- **Settings are backed up before they're overwritten,** and every write is read back and checked.

## Code

| Folder | What's in it |
|---|---|
| `crates/tuxsir-core` | The protocol, settings and backups |
| `crates/tuxsir-cli` | The `tuxsir` command |
| `app/src-tauri` | The desktop app's background part and tray icon |
| `app/src` | The window (Vue) |

You need Rust (stable), Node 22 and the libraries listed under "Building from source" in the README.

```sh
cargo test --workspace            # no controller needed
cd app && npm ci
TUXSIR_DEMO=1 npm run tauri dev   # sample data, never touches the controller
```

`TUXSIR_READONLY=1` connects to a real controller but refuses every write.

GitHub runs the tests on every pull request. Say in the pull request whether you tried it on a real controller, and on which firmware. Contributions are licensed under GPL-3.0-or-later, like the rest of the project.
