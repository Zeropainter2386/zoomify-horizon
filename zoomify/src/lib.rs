//! Zoomify for Horizon Nightly 2026-11-22, on the mod API alone (no game internals, no mixins),
//! so the launcher builds it without the horizon-mixins tool.
//!
//! `runtime.rs` (the zoom, its transitions, the scroll zoom, the spyglass rules and the settings)
//! is voltzz900's port of isXander's Zoomify, unchanged. This file replaces its game glue
//! (`glue.rs`) with the mod API's hooks:
//! - the keys: `register_key_mapping`, read each frame with `is_down` / `consume_click`;
//! - the zoom itself: `compute_fov` divides the world's field of view;
//! - the mouse: `calculate_player_turn` (relative sensitivity, cinematic camera);
//! - the wheel while zooming: `mouse_scrolling`;
//! - the spyglass: `compute_fov_modifier` and the player's hands and inventory;
//! - the secondary zoom hiding the HUD: `gui_layer_pre`;
//! - the settings: Options > Mods > Zoomify (`register_setting`), in place of YACL's screen.
//!
//! What the API can't reach, and so is left out: the hand's own field of view, drawing or
//! hiding the spyglass overlay (camera overlays are not HUD layers), and a field of view below
//! 1 degree (the hook takes 1 to 179).

#[allow(dead_code)] // the original's settings-page helpers (labels, clicks) stay for its tests
mod runtime;

use mod_api::{
    CalculatePlayerTurnEvent, ClientHost, ComputeFovEvent, ComputeFovModifierEvent, Flow, Hand,
    GuiLayerPreEvent, Hooks, KeyRegistration, MouseScrollingEvent, Registrar, RegistrationContext,
    RenderFramePreEvent, SettingSpec, SoundPlay,
};
use runtime as zf;
use std::sync::Mutex;

const ID: &str = zf::ID;

#[derive(Default)]
struct Mod;

// ---- settings: Options > Mods > Zoomify --------------------------------------------------------

const KEY_CHOICES: [&str; 2] = ["hold", "toggle"];
const SPYGLASS: [&str; 4] = ["combine", "override", "only_holding", "only_carrying"];
const SOUNDS: [&str; 4] = ["never", "always", "only_spyglass", "with_overlay"];

fn label(key: &str) -> String {
    format!("zoomify.setting.{key}")
}

fn specs() -> Vec<SettingSpec> {
    let d = zf::Settings::default();
    let transition_default = |t: zf::Transition| zf::Transition::ALL.iter().position(|x| *x == t).unwrap_or(0);
    let transitions = || zf::Transition::ALL.iter().map(|t| format!("zoomify.transition.{}", t.stored()));
    let range = |k: &str, min: f64, max: f64, step: f64, default: f64| {
        SettingSpec::range(k, label(k), min, max, step, default).tooltip(format!("{}.tooltip", label(k)))
    };
    let toggle = |k: &str, default: bool| SettingSpec::toggle(k, label(k), default).tooltip(format!("{}.tooltip", label(k)));
    let choice = |k: &str, prefix: &str, options: &[&str], default: usize| {
        SettingSpec::choice(k, label(k), options.iter().map(|o| format!("zoomify.{prefix}.{o}")), default)
            .tooltip(format!("{}.tooltip", label(k)))
    };
    vec![
        // Behaviour
        range("initial_zoom", 1.0, 50.0, 1.0, f64::from(d.initial_zoom)),
        range("zoom_in_time", 0.0, 5.0, 0.05, d.zoom_in_time),
        range("zoom_out_time", 0.0, 5.0, 0.05, d.zoom_out_time),
        SettingSpec::choice("zoom_in_transition", label("zoom_in_transition"), transitions(), transition_default(d.zoom_in_transition)),
        SettingSpec::choice("zoom_out_transition", label("zoom_out_transition"), transitions(), transition_default(d.zoom_out_transition)),
        // Scrolling
        toggle("scroll_zoom", d.scroll_zoom),
        range("scroll_step_count", 0.0, 50.0, 1.0, f64::from(d.scroll_step_count)),
        range("zoom_per_step", 100.0, 500.0, 5.0, f64::from(d.zoom_per_step)),
        range("scroll_smoothness", 0.0, 100.0, 5.0, f64::from(d.scroll_smoothness)),
        toggle("retain_zoom_steps", d.retain_zoom_steps),
        // Controls
        choice("key_behaviour", "key_behaviour", &KEY_CHOICES, 0),
        toggle("keybind_scrolling", d.keybind_scrolling),
        range("relative_sensitivity", 0.0, 150.0, 5.0, f64::from(d.relative_sensitivity)),
        toggle("cinematic_camera", d.cinematic_camera > 0),
        // Spyglass
        choice("spyglass", "spyglass", &SPYGLASS, 0),
        choice("sounds", "sounds", &SOUNDS, 3),
        // Secondary zoom
        range("secondary_amount", 1.0, 50.0, 1.0, f64::from(d.secondary_amount)),
        range("secondary_in_time", 0.0, 30.0, 0.5, d.secondary_in_time),
        range("secondary_out_time", 0.0, 30.0, 0.25, d.secondary_out_time),
        toggle("secondary_hide_hud", d.secondary_hide_hud),
    ]
}

/// The player's settings, through the text form the original's `Settings::read` takes.
fn read_settings(host: &dyn ClientHost) -> zf::Settings {
    zf::Settings::read(|key| {
        let pick = |list: &[&str]| host.setting_choice(key).and_then(|i| list.get(i as usize)).map(|s| (*s).to_owned());
        match key {
            "zoom_in_transition" | "zoom_out_transition" => host
                .setting_choice(key)
                .and_then(|i| zf::Transition::ALL.get(i as usize))
                .map(|t| t.stored().to_owned()),
            "key_behaviour" => pick(&KEY_CHOICES),
            "spyglass" => pick(&SPYGLASS),
            "sounds" => pick(&SOUNDS),
            // Not offered here (the API can't reach them): the defaults stay.
            "affect_hand_fov" | "overlay" => None,
            _ => host
                .setting_f64(key)
                .map(|v| v.to_string())
                .or_else(|| host.setting_bool(key).map(|b| b.to_string())),
        }
    })
}

// ---- the state between hooks -------------------------------------------------------------------

struct State {
    settings: Option<zf::Settings>,
    zoom: Option<zf::Zoom>,
    /// Wheel steps taken while zooming, acted on in the next frame.
    wheel: i32,
}

static STATE: Mutex<State> = Mutex::new(State { settings: None, zoom: None, wheel: 0 });

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

impl State {
    fn settings(&mut self, host: &dyn ClientHost) -> zf::Settings {
        *self.settings.get_or_insert_with(|| read_settings(host))
    }
}

/// The local player's spyglass: in a hand, anywhere on them, in use. None with no player.
fn spyglass_state(host: &dyn ClientHost) -> Option<zf::SpyglassState> {
    let player = host.local_player()?;
    let living = host.living(player.entity())?;
    let is_spyglass = |stack: &mod_api::ItemStack| stack.count() > 0 && stack.item().id(host) == "minecraft:spyglass";
    let in_hand = |hand| living.hand_item(host, hand).is_some_and(|s| is_spyglass(&s));
    let holding = in_hand(Hand::Main) || in_hand(Hand::Off);
    let carrying = holding || player.inventory(host).unwrap_or_default().iter().any(is_spyglass);
    let scoping = host.local_item_use().is_some_and(|u| in_hand(u.hand));
    Some(zf::SpyglassState { holding, carrying, scoping, first_person: host.camera_type().is_first_person() })
}

// ---- hooks -------------------------------------------------------------------------------------

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        let _ = cx;
        for (name, default) in zf::KEYS {
            r.register_key_mapping(
                KeyRegistration::new(name, default).label(&format!("zoomify.key.{name}")).category("zoomify.category"),
            );
        }
        for spec in specs() {
            let _ = r.register_setting(spec);
        }
    }

    /// A setting changed on the mod's page: read them again.
    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut mod_api::SettingChangedEvent<'_>) {
        let _ = event;
        state().settings = Some(read_settings(host));
    }

    /// Each frame: the keys, the spyglass, the original's tick and its zoom divisor; the
    /// spyglass sounds it asks for.
    fn render_frame_pre(&self, host: &mut dyn ClientHost, event: &mut RenderFramePreEvent) {
        let playing = host.playing() && host.local_player().is_some();
        let spyglass = if playing { spyglass_state(host) } else { None };
        let input = zf::Input {
            key_down: playing && host.is_down(ID, "zoom"),
            presses: u32::from(host.consume_click(ID, "zoom") && playing),
            secondary_presses: u32::from(host.consume_click(ID, "secondary") && playing),
            zoom_in_presses: i32::from(host.consume_click(ID, "zoom_in") && playing),
            zoom_out_presses: i32::from(host.consume_click(ID, "zoom_out") && playing),
            spyglass,
        };
        let sounds = {
            let mut st = state();
            let s = st.settings(host);
            let wheel = std::mem::take(&mut st.wheel);
            let zoom = st.zoom.get_or_insert_with(|| zf::Zoom::new(&s));
            if wheel != 0 && zoom.zooming {
                zoom.mouse_zoom(&s, wheel);
            }
            zoom.frame(&s, input, event.elapsed.as_secs_f64())
        };
        for sound in sounds {
            let id = match sound {
                zf::Sound::Use => "minecraft:item.spyglass.use",
                zf::Sound::Stop => "minecraft:item.spyglass.stop_using",
            };
            let _ = host.play_local_sound(&SoundPlay::ui(id), 0);
        }
    }

    /// The zoom: the world's field of view over the divisor (1 degree at the narrowest).
    fn compute_fov(&self, host: &dyn ClientHost, event: &mut ComputeFovEvent) {
        let _ = host;
        let d = state().zoom.as_ref().map_or(1.0, |z| z.divisor);
        if d > 1.0 && event.degrees.is_finite() && event.degrees > 0.0 {
            event.degrees = (event.degrees / d as f32).max(1.0);
        }
    }

    /// The spyglass's own zoom is left out when Zoomify zooms for it.
    fn compute_fov_modifier(&self, host: &dyn ClientHost, event: &mut ComputeFovModifierEvent<'_>) {
        let spyglass = state().settings.map_or(zf::Spyglass::Combine, |s| s.spyglass);
        if spyglass != zf::Spyglass::Combine
            && host.camera_type().is_first_person()
            && matches!(event.player.using, Some((mod_api::client::camera::UseItem::Spyglass, _)))
        {
            event.modifier = 1.0;
        }
    }

    /// The mouse: slower over the zoom, and the cinematic camera while zooming.
    fn calculate_player_turn(&self, host: &dyn ClientHost, event: &mut CalculatePlayerTurnEvent) {
        let mut st = state();
        let s = st.settings(host);
        if let Some(z) = &st.zoom {
            event.mouse_sensitivity = z.sensitivity(&s, event.mouse_sensitivity);
            event.cinematic_camera_enabled = z.smooth_camera(&s, event.cinematic_camera_enabled);
        }
    }

    /// The wheel while zooming zooms (and the hotbar stays).
    fn mouse_scrolling(&self, host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) -> Flow {
        let mut st = state();
        let s = st.settings(host);
        if !s.scroll_zoom || s.keybind_scrolling || !st.zoom.as_ref().is_some_and(|z| z.zooming) {
            return Flow::Continue;
        }
        let delta = event.accumulated[0] + event.accumulated[1];
        if delta == 0 {
            return Flow::Continue;
        }
        st.wheel += delta;
        Flow::Cancel
    }

    /// The secondary zoom hides the HUD, as F1 does.
    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        let mut st = state();
        let s = st.settings(host);
        if s.secondary_hide_hud && st.zoom.as_ref().is_some_and(|z| z.secondary) {
            return Flow::Cancel;
        }
        let _ = event;
        Flow::Continue
    }
}
