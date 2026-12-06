# Zoomify for Horizon (mod API)

A zoom with smooth transitions, scroll zoom, spyglass rules and a slow cinematic secondary zoom.
A port of [Zoomify](https://github.com/isXander/Zoomify) by isXander, from voltzz900's Horizon port,
rewritten on Horizon's mod API (no mixins) for **Nightly 2026-12-04** (8c40222), as a WebAssembly mod.
For Nightly 2026-11-22 use version 1.2.0.

## Install

Since 1.4.0 Zoomify is a **WebAssembly mod**: it runs sandboxed in the game, needs no **Mods > Build**
and no "allow native code".

**In the Scraner pack:** it's already inside the pack's zip and on.

**By hand:** download `zoomify-<version>.hmod` from [Releases](../../releases) and put it in your
instance's `horizon-mods\` folder (for Horizon's own instance, `%APPDATA%\horizon\horizon-mods\`).
Add the line `mod.zoomify:true` to `horizon-mods.txt` in the same instance folder, then Play.

**Coming from 1.3.0 or older (a native mod):** remove `zoomify.hmod` / `zoomify-*.hmod` (and
`zoomify.origin.json`) from `horizon-native-mods\` first, and press **Mods > Build** once, or two
Zoomifys load. The launcher's **Add from GitHub** takes native mods only, so it can't install 1.4.0;
if you want the native version, add the 1.3.0 release with it:
`https://github.com/Zeropainter2386/zoomify-horizon/releases/tag/V1.3.0`.

## Keys (Options > Controls > Zoomify)

- **C**: zoom (hold, or press to switch on and off: see the settings).
- **Mouse wheel while zooming**: zoom further in or out.
- **F6**: the secondary zoom, slow and cinematic; it hides the HUD.
- Scroll Zoom In / Out: unbound; for zooming by keys instead of the wheel.

Turn off Horizon's own zoom in Options > Extras if it uses the same key.

## Settings (Options > Mods > Zoomify)

Initial zoom, zoom in/out times and transitions, scroll zoom (steps, zoom per step, smoothness,
remember steps), hold or toggle, keybind scrolling, relative sensitivity, cinematic camera,
spyglass rules and sounds, and the secondary zoom's amount, times and HUD hiding. Defaults are
Zoomify's.

## Not in this version

The mod API doesn't reach these, so they keep vanilla's behaviour:
- the hand's field of view (the held item doesn't zoom);
- the spyglass overlay (shown only when you really use a spyglass);
- zooms past about 70x from a 70 degree view (the narrowest field of view is 1 degree);
- Zoomify's own config screen with its demo pictures, and `/zoomify`.

## Building from source

The mod is the folder [`zoomify/`](zoomify): a Horizon mod folder (`horizon-mod.toml`, `Cargo.toml`,
`Cargo.lock`, `src/`, `assets/`). Build it with Horizon's tool: `cargo horizon-mod build --wasm` in
`zoomify/` makes `target/horizon-mod/zoomify.hmod` (it needs Rust 1.99.1 with the
`wasm32-unknown-unknown` target and `rust-src`, and writes the module's hash into `horizon-mod.toml`).
`cargo test` runs the unit tests. [`zoomify/PORT-NOTES.md`](zoomify/PORT-NOTES.md) says what changed
from the port it is based on.

## Licence and credits

GNU LGPL 3.0 or later, as the original ([LICENSE](LICENSE), [COPYING](COPYING), [NOTICE](NOTICE)).
Zoomify: copyright isXander. Horizon port: voltzz900. Mod API rewrite: Zeropainter2386.

Unofficial: not made or supported by isXander or the Horizon team.
