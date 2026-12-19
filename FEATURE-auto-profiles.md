# Feature brief: per-game auto profiles + unlimited profiles

For Claude Code working on TuxSir Redux. Follow CLAUDE.md as usual: **ask Owen at every major decision**, giving 2–4 options with a recommendation. Nothing new gets written to the controller until he approves the first test.

## The idea

GameSir Connect has no idea which game is running. TuxSir Redux runs in the tray on Linux, so it can see and react to it. Two linked features:

1. **Unlimited profiles.** The app's config library holds any number of profiles. The pad still only stores 4.
2. **Per-game auto switching.** When a game starts, the app puts the right profile on the pad. When the game closes, it switches back.

## Slots

- **Slots 1–3 are fixed:** Owen chooses which library profiles live there permanently. They work on any device, even without the app.
- **Slot 4 is the dynamic slot:** the app loads profiles into it as needed (game rules or manual picks). Let the user choose which slot is dynamic, or turn it off so all four are fixed.
- The app and tray always show what's in the dynamic slot, e.g. "Slot 4 (dynamic): Elden Ring". Explain that it keeps whatever was last loaded if the pad is used without the app.
- Back up the dynamic slot the first time it's taken over (same as the first-connect backup).

## Game detection

- **Steam:** read the Steam app ID from running processes (`SteamAppId` / `AppId=` in the environment or command line under `/proc`). Get game names (and icons if easy) from Steam's `appmanifest_*.acf` files.
- **Non-Steam** (Heroic, Lutris, etc.): match on executable name or path.
- Detect **running** games, not the focused window (focus on KDE Wayland needs a KWin script; later, if ever).
- A cheap poll every couple of seconds is fine.

## Switching rules

- **Simple rule:** game → one of the 4 onboard slots (one tiny profile-switch write).
- **Library rule:** game → a library profile, loaded into the dynamic slot.
- **Write only the bytes that differ** from what's already in the slot (diff against the current block). This keeps it fast and easy on the flash memory. Never rewrite a slot that's already correct.
- When the game closes, restore the previous active profile.
- **Owen's manual choice wins:** if he switches profile on the pad (M + right stick) during a game, don't fight it until the next launch.
- If the pad connects mid-game, apply the rule then.
- Show a desktop pop-up on any switch, automatic or on the pad: "Elden Ring: Slot 4".

## UI

- **Games panel:** installed Steam games plus manually added ones, each with a dropdown (fixed slot / library profile / no rule).
- **Profiles panel (advanced):** the full library, which three are pinned to slots 1–3, and which slot is dynamic.
- **Tray:** "Assign current game…", a quick-switch list of library profiles (loads into the dynamic slot), and a status line in the tooltip, e.g. "Auto: Elden Ring → Slot 4".

## Measure before building (gated tests, ask first)

1. How long does a full ~680-byte slot write take? And a typical diff-only write?
2. Does writing a slot while the pad is in use cause an input hiccup? If it does, switch only at game launch and never during play.
3. Do the still-guessed bytes in PROTOCOL.md hold a profile name? If so, write the library profile's name into the slot.

## Decisions to ask Owen

- Which to build first: simple rules, library rules, or both together (recommend library rules + dynamic slot, since simple rules are a subset).
- Which slot is the default dynamic slot (recommend 4).
- How non-Steam games are added (pick from running processes, browse for the executable, or both).
- Whether the pop-up should show on every pad profile switch, or only on automatic ones.
