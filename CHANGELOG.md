# Changelog

## 1.2.0
- voltzz900's port rewritten on Horizon's mod API alone (no mixins), for Nightly 2026-11-22. The
  zoom logic (runtime.rs) is unchanged; the keys, field of view, mouse, wheel, spyglass and HUD use
  the API's hooks, and the 20 settings are on Options > Mods > Zoomify.
- Left out (the API can't reach them): the hand's field of view, the spyglass overlay, zooms past
  1 degree, the YACL config screen and `/zoomify`.
- Confirmed working in game on Nightly 2026-11-22.

## 1.1.1 (voltzz900)
- The original Horizon port, a mixin mod for Nightly 2026-11-08, with Zoomify's YACL screen.
