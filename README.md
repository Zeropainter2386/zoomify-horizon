# Zoomify for Horizon (mod API)

A zoom with smooth transitions, scroll zoom, spyglass rules and a slow cinematic secondary zoom.
A port of [Zoomify](https://github.com/isXander/Zoomify) by isXander, from voltzz900's Horizon port,
rewritten on Horizon's mod API (no mixins) for **Nightly 2026-12-04** (8c40222). For Nightly 2026-11-22 use version 1.2.0.

## Install

**From the launcher (recommended):** select your instance, then **Mods > Add from GitHub**, paste
`https://github.com/Zeropainter2386/zoomify-horizon` and confirm (it isn't reviewed by the Horizon team, so
the launcher asks you to allow native code once). Then **Mods > Build**. The launcher can update it
from later releases.

Command line: `horizon-launcher mods add-github https://github.com/Zeropainter2386/zoomify-horizon --trust-native-code`

**By hand:** download `zoomify-<version>.hmod` from [Releases](../../releases), put it in
`%APPDATA%\horizon\horizon-native-mods\` (remove older `zoomify-*.hmod`), add the line
`mod.zoomify:true` to `%APPDATA%\horizon\horizon-mods.txt`, then **Mods > Build**.

If Build can't download the SDK, start the launcher with the mirror (PowerShell):
`$env:HORIZON_SDK_BASE = "https://horizon-mirror.nikitagrimm.de"; horizon-launcher`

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
`Cargo.lock`, `src/`, `assets/`). Pack it with `python tools/pack_hmod.py zoomify out/zoomify.hmod`; the
launcher compiles it on **Mods > Build**. It uses the mod API only (no `[[native.mixin]]` rows), so no
horizon-mixins tool is needed. [`zoomify/PORT-NOTES.md`](zoomify/PORT-NOTES.md) says what changed from the
port it is based on.

## Licence and credits

GNU LGPL 3.0 or later, as the original ([LICENSE](LICENSE), [COPYING](COPYING), [NOTICE](NOTICE)).
Zoomify: copyright isXander. Horizon port: voltzz900. Mod API rewrite: Zeropainter2386.

Unofficial: not made or supported by isXander or the Horizon team.
