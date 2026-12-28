//! Starling's tests of graphics.rs, out of Sunrise's file (tools/starling/move_out.py).
#![allow(clippy::wildcard_imports)]

#[allow(unused_imports)]
use super::*;

#[test]
fn the_old_phone_defaults_go_to_the_window_size_and_other_scales_stay() {
    for (saved, now, changed) in [
        (70, 100, true),
        (85, 100, true),
        (75, 75, false),
        (100, 100, false),
    ] {
        let mut s = crate::settings::Settings::default();
        s.sunrise.resolution_scale = saved;
        assert_eq!(lift_old_mobile_resolution(&mut s), changed, "{saved}");
        assert_eq!(s.sunrise.resolution_scale, now, "{saved}");
    }
}

#[test]
fn a_pack_that_says_it_is_light_is_one_until_it_says_otherwise() {
    assert!(light_shader_pack("Starling Visuals v1.zip"));
    assert!(light_shader_pack("MakeUp-UltraFast-9.4"));
    let pack = "Tiny Glow 1.0.zip";
    assert!(!light_shader_pack(pack));
    note_light_shader_pack(pack, Some(" true "));
    assert!(light_shader_pack(pack));
    // The word is the pack's own: another pack with a similar name is not light.
    assert!(!light_shader_pack("Tiny Glow 2.0.zip"));
    note_light_shader_pack(pack, Some("false"));
    assert!(!light_shader_pack(pack));
    note_light_shader_pack(pack, Some("true"));
    note_light_shader_pack(pack, None);
    assert!(!light_shader_pack(pack));
}

#[test]
fn a_driver_crash_at_start_leaves_vulkan_for_opengl() {
    assert_eq!(after_driver_crash(GraphicsApi::Auto), GraphicsApi::OpenGl);
    assert_eq!(after_driver_crash(GraphicsApi::Vulkan), GraphicsApi::OpenGl);
    assert_eq!(after_driver_crash(GraphicsApi::OpenGl), GraphicsApi::OpenGl);
    assert_eq!(after_driver_crash(GraphicsApi::Dx12), GraphicsApi::Dx12);
}

#[test]
fn phones_start_lighter_by_tier() {
    use crate::system_stats::Tier;
    let mut low = crate::settings::Settings::default();
    apply_mobile_defaults(Tier::Low, &mut low);
    let mut high = crate::settings::Settings::default();
    apply_mobile_defaults(Tier::High, &mut high);
    assert_eq!((low.max_fps, high.max_fps), (60, 60));
    // How far each sees, and how much of it is real chunks (`crate::view_split`).
    assert_eq!((low.view_distance(), high.view_distance()), (6, 10));
    assert_eq!((low.render_distance, high.render_distance), (6, 6));
    assert_eq!(
        (low.sunrise.lod_distance, high.sunrise.lod_distance),
        (0, 10)
    );
    assert_eq!(
        (low.clouds.as_str(), high.clouds.as_str()),
        ("false", "fast")
    );
    // The window's size on every tier: below it the upscale pass costs more than it saves.
    assert_eq!(
        (low.sunrise.resolution_scale, high.sunrise.resolution_scale),
        (100, 100)
    );
    assert!(!low.sunrise.animated_textures && high.sunrise.animated_textures);
    // Auto-Jump on, as on Bedrock's touch screens.
    assert!(low.auto_jump && high.auto_jump);
    // Far terrain as coarse as Mobile on every tier.
    assert_eq!(
        (low.sunrise.far_detail, high.sunrise.far_detail),
        (FarDetail::Mobile, FarDetail::Mobile)
    );
    // The crowns' insides solid, their outer leaves cut out.
    assert_eq!(high.sunrise.leaf_culling, LeafCullingMode::Solid);
    // Doge Client's boosts, on every tier.
    for s in [&low, &high] {
        assert!(s.sunrise.render_boost() && s.sunrise.world_boost());
    }
    // What the options screens read back.
    let file = high.to_file();
    let back = crate::settings::Settings::from_file(file);
    assert_eq!(back.render_distance, 6);
    assert!(back.auto_jump);
}

#[test]
fn the_boosts_turn_on_off_and_leave_a_players_own_choice() {
    let plain = Graphics::default();
    assert!(!plain.render_boost() && !plain.world_boost());
    let mut g = plain.clone();
    g.set_render_boost(true);
    g.set_world_boost(true);
    assert!(g.render_boost() && g.world_boost());
    // Kept in the file, and off again as it was.
    let dir = tempfile::tempdir().unwrap();
    g.save(dir.path());
    assert_eq!(Graphics::load(dir.path()), g);
    g.set_render_boost(false);
    g.set_world_boost(false);
    assert_eq!(g, plain);
    // An installation from before: on once, unless the player had a hand on it.
    let mut old = plain.clone();
    assert!(old.boost_an_old_start());
    assert!(old.render_boost() && old.world_boost());
    let mut own = Graphics {
        entity_culling: EntityCullingMode::Synchronous,
        parallel_tick: ParallelTickMode::On,
        ..plain
    };
    assert!(!own.boost_an_old_start());
    assert_eq!(own.entity_culling, EntityCullingMode::Synchronous);
}

#[test]
fn the_whole_picture_gets_smaller_only_where_the_screen_can_enlarge_it() {
    let mut g = Graphics {
        resolution_scale: 75,
        ..Graphics::default()
    };
    assert_eq!(g.surface_scale(false), 1.0, "not offered here");
    offer_whole_screen(true);
    assert_eq!(g.surface_scale(false), 0.75);
    assert_eq!(g.surface_scale(true), 1.0, "a shader pack has its own size");
    let mut s = crate::settings::Settings {
        gui_scale: 4,
        ..Default::default()
    };
    s.sunrise = g.clone();
    assert_eq!(s.gui_scale_inputs().requested, 3, "as large to the eye");
    g.resolution_scale = 150;
    assert_eq!(g.surface_scale(false), 1.0, "more pixels stay the world's");
    g.resolution_scale = 50;
    g.dynamic_resolution = true;
    assert_eq!(g.surface_scale(false), 1.0);
    g.dynamic_resolution = false;
    g.whole_screen = false;
    assert_eq!(g.surface_scale(false), 1.0);
    offer_whole_screen(false);
}
