# Changelog

## 1.4.0
- Now a **WebAssembly mod**: it runs sandboxed in the game, needs no **Mods > Build** and no "allow
  native code", and can ride inside an instance zip (the Scraner pack carries it). The code is
  1.3.0's, unchanged: only the manifest moved from `[native]` to `[wasm]`.
- Install by hand into `horizon-mods\` (see the README). Remove the native 1.3.0 from
  `horizon-native-mods\` first and Build once. The launcher's Add from GitHub takes native mods only;
  1.3.0 stays on its release for anyone who wants the native version.
- A wasm mod gets about 100 ms per call: if the game stalls in the middle of one (a hitch while
  joining a server), Horizon turns the mod off until the game restarts.
- Confirmed working in game on Nightly 2026-12-04.

## 1.3.0
- Built for **Horizon Nightly 2026-12-04** (`8c40222`). The launcher refuses earlier versions on 12-04 ("made by an older tool"); this one is pinned to 12-04 and carries `uses.json` (made by Horizon's `cargo horizon-mod build`), so later Nightlies can build it without a rebuild while the API items it uses stay unchanged.
- Players still on Nightly 2026-11-22 keep 1.2.0.
- Internal rename (`Config` → `ZoomConfig`) so the launcher's API scan doesn't take the mod's own type for the API's. No behaviour change.
- Compiled and unit-tested against the 12-04 SDK; not yet tested in game on 12-04.

## 1.2.0
- voltzz900's port rewritten on Horizon's mod API alone (no mixins), for Nightly 2026-11-22. The
  zoom logic (runtime.rs) is unchanged; the keys, field of view, mouse, wheel, spyglass and HUD use
  the API's hooks, and the 20 settings are on Options > Mods > Zoomify.
- Left out (the API can't reach them): the hand's field of view, the spyglass overlay, zooms past
  1 degree, the YACL config screen and `/zoomify`.
- Confirmed working in game on Nightly 2026-11-22.

## 1.1.1 (voltzz900)
- The original Horizon port, a mixin mod for Nightly 2026-11-08, with Zoomify's YACL screen.
