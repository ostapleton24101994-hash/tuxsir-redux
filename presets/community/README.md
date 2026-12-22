# Community presets

Setups shared by people who use TuxSir Redux. They're built into the app: **Config library → Community presets**.

## Share yours

In the app, open **Config library**, then **Share … as a community preset**. Pick what to include, give it a name and the game it's for, and a filled-in form opens here on GitHub.

## What's allowed

- **Controller buttons only.** No keyboard keys, mouse buttons or macros, because a paddle could then type into someone else's computer.
- **No personal settings.** Inverted sticks and the like stay as each person has them. Only the deadzone you add on top of what your sticks need is shared.
- **One steady light colour,** or none.

The tests check every file in this folder, and the app writes the description of each part from the real settings.

## Adding one (maintainers)

Save the preset from the issue as `short-name.toml` in this folder, add `by = "github-name"` under `game`, and run `cargo test -p tuxsir-core share`.
