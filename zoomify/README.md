# Zoomify for Horizon (mod API)

A zoom with smooth transitions, scroll zoom, spyglass rules and a slow cinematic secondary zoom.
A port of [Zoomify](https://github.com/isXander/Zoomify) by isXander, from voltzz900's Horizon port,
rewritten on Horizon's mod API (no mixins) for **Nightly 2026-12-04** (8c40222).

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

## Licence and credits

GNU LGPL 3.0 or later, as the original ([LICENSE](LICENSE), [COPYING](COPYING), [NOTICE](NOTICE)).
Zoomify: copyright isXander. Horizon port: voltzz900. Mod API rewrite: Zeropainter2386.
