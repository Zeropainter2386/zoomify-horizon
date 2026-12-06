# Zoomify 1.2.0 port notes

From voltzz900/MCRE-Mods `188cf56` (`zoomify/`, 1.1.1, a mixin mod for Nightly 11-08).
`src/runtime.rs` is its `mixins/zoomify/runtime.rs` unchanged (8 tests: `rustc --edition 2024
--test src/runtime.rs`). `src/lib.rs` replaces `glue.rs` with mod API hooks:

| Original (glue.rs, mixin) | Here |
|---|---|
| `key` (raw key events) | `register_key_mapping` x4, `is_down` / `consume_click` each frame |
| `frame` | `render_frame_pre` (its `elapsed`) |
| `fov` (Camera.calculateFov) | `compute_fov` (clamped by the game to 1..179 degrees) |
| `hand_fov` | none: the API has no hand FOV hook |
| `fov_modifier` | `compute_fov_modifier` |
| `look` (sensitivity, smooth camera) | `calculate_player_turn` |
| `scrolling` | `mouse_scrolling` (cancelled while zooming) |
| `gui_layer` | `gui_layer_pre` (every layer cancelled during the secondary zoom) |
| `spyglass` overlay | none: camera overlays are not HUD layers |
| audio.play | `play_local_sound(SoundPlay::ui(..))` |
| settings page + YACL screen | `register_setting` x20 (ranges, toggles, choices) |
| `/zoomify` | none |
