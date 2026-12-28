//! Starling's part of graphics.rs, out of Sunrise's file (tools/starling/move_out.py): what Starling
//! adds there lives here, so a sync with Sunrise meets only the `mod` line.
#![allow(clippy::wildcard_imports)]

#[allow(unused_imports)]
use super::*;

/// Written beside it on Android before the renderer opens its device, and removed once it has
/// presented a frame (`gfx::Renderer::forget_start_marker`). Found at the next start, the
/// graphics driver took the game down while starting (a native crash the game can't catch,
/// like the PowerVR GE8320's in `vkQueueSubmit`), so Auto and Vulkan become OpenGL ES.
pub const RENDERER_MARKER: &str = "sunrise-renderer-pending";

/// How Android says the process that left a start marker written at a time ended: `Some(true)` a
/// crash or an ANR, `Some(false)` anything else (closed, swiped away, killed in the background),
/// `None` when it can't say. The platform sets it at the start (`android::exit_after`).
pub static EXIT_AFTER: std::sync::OnceLock<fn(std::time::SystemTime) -> Option<bool>> =
    std::sync::OnceLock::new();

/// Whether the process that left a start marker written at `written` ended otherwise than in a
/// crash or an ANR, as far as Android says: a start the player closed before its first frame is
/// not the driver's doing, and keeps the graphics API (a Mali-G57 went to OpenGL ES at 5 fps after
/// such starts, 30/11). Unknown counts as a crash, as every marker did before.
pub fn ended_without_crash(written: Option<std::time::SystemTime>) -> bool {
    written
        .and_then(|at| EXIT_AFTER.get().and_then(|exit_after| exit_after(at)))
        .is_some_and(|crashed| !crashed)
}

/// The `RENDERER_MARKER`s this process wrote ([`note_start_marker`]).
pub(super) static START_MARKERS: std::sync::Mutex<Vec<std::path::PathBuf>> =
    std::sync::Mutex::new(Vec::new());

/// A `RENDERER_MARKER` written for a renderer that is starting, for the panic hook to find.
pub fn note_start_marker(marker: &Path) {
    START_MARKERS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(marker.to_owned());
}

/// For the panic hook (`crash::install`): the markers go, as a panic is the game's, which the
/// hook just caught, not the driver's. A start that panicked before its first frame (a mod's hook
/// asking for what had not loaded yet, 2026-11-16) sent every start after it to OpenGL ES.
pub fn forget_start_markers_after_panic() {
    let markers = std::mem::take(
        &mut *START_MARKERS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    for marker in markers {
        let _ = fs::remove_file(marker);
    }
}

pub(super) static MALI_FAST_TERRAIN_WANTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// The Mali Fast Terrain switch (experimental) as `sunrise-graphics.txt` had it when it was read:
/// the renderer a start opens takes Adreno's terrain paths on Mali with it (`gfx::adreno`).
pub fn mali_fast_terrain_wanted() -> bool {
    MALI_FAST_TERRAIN_WANTED.load(std::sync::atomic::Ordering::Relaxed)
}

pub(super) static SUBMIT_THREAD_WANTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);

/// The Submit Thread switch as `sunrise-graphics.txt` had it when it was read: whether the renderer
/// a start opens may hand its frames to the submit thread (`gfx::submit::wanted`). A player whose
/// game stutters or closes with it turns it off (a Mali-G57 closed going to the background, 30/11).
pub fn submit_thread_wanted() -> bool {
    SUBMIT_THREAD_WANTED.load(std::sync::atomic::Ordering::Relaxed)
}

pub(super) static MALI_FAST_TERRAIN_OFFERED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Whether the last renderer opened Mali behind Android's Vulkan, where the switch does something.
pub fn offer_mali_fast_terrain(on: bool) {
    MALI_FAST_TERRAIN_OFFERED.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn mali_fast_terrain_offered() -> bool {
    MALI_FAST_TERRAIN_OFFERED.load(std::sync::atomic::Ordering::Relaxed)
}

static SECTION_MODELS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// The GPU the last renderer opened, by its name: a Mali-G57 drew the chests, signs and the like
/// kept in their sections' own buffers (`vs_static_entity`) stretched, with the lids of chests and
/// shulker boxes out of place (Starling's #1401 and #1533).
pub fn note_section_models(gpu: &str) {
    let on = !(cfg!(target_os = "android") && gpu.contains("Mali"));
    SECTION_MODELS.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Whether this GPU draws cached block entity models from their sections' own buffers.
pub fn section_models() -> bool {
    SECTION_MODELS.load(std::sync::atomic::Ordering::Relaxed)
}

static WHOLE_SCREEN_OFFERED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Whether the last renderer opened draws on Android's Vulkan, where a swapchain smaller than the
/// window is scaled to it by the display's hardware ([`Graphics::surface_scale`]).
pub fn offer_whole_screen(on: bool) {
    WHOLE_SCREEN_OFFERED.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn whole_screen_offered() -> bool {
    WHOLE_SCREEN_OFFERED.load(std::sync::atomic::Ordering::Relaxed)
}

impl Graphics {
    /// How much of the window the whole picture is drawn at, 1 for all of it: Resolution Scale
    /// below 100% with Whole Screen Resolution, unless something needs the world at a size of its
    /// own (`pack`: a shader pack runs).
    pub fn surface_scale(&self, pack: bool) -> f32 {
        let whole = self.whole_screen
            && whole_screen_offered()
            && !pack
            && !self.dynamic_resolution
            && self.upscaling == Upscaling::Native;
        if whole {
            (self.resolution_scale.clamp(25, 100)) as f32 / 100.0
        } else {
            1.0
        }
    }
}

pub(super) static RAY_TRACING_WANTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// The Ray Tracing switch (experimental, #470) as `sunrise-graphics.txt` had it when it was
/// read (`Graphics::load`): the device a renderer opens asks for ray queries with it, so a
/// change applies at the next start.
pub fn ray_tracing_wanted() -> bool {
    RAY_TRACING_WANTED.load(std::sync::atomic::Ordering::Relaxed)
}

pub(super) static RAY_TRACING_OFFERED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Whether the adapter offers hardware ray tracing (`Features::EXPERIMENTAL_RAY_QUERY`):
/// set when the renderer opens its device. The Ray Tracing switch is greyed out where it
/// is false, whatever `sunrise-graphics.txt` says.
pub fn offer_ray_tracing(on: bool) {
    RAY_TRACING_OFFERED.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn ray_tracing_offered() -> bool {
    RAY_TRACING_OFFERED.load(std::sync::atomic::Ordering::Relaxed)
}

pub(super) static RAY_TRACING_MISSING: std::sync::Mutex<Option<String>> =
    std::sync::Mutex::new(None);

/// Why the adapter offers no ray queries, for the settings screen: the missing device
/// extensions `open_backend` enumerated, if it could (`None`: not enumerated, e.g. the
/// graphics API is not Vulkan). Overwritten on every device open.
pub fn set_ray_tracing_missing(missing: Option<&[&str]>) {
    *RAY_TRACING_MISSING
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = missing.map(|m| m.join(", "));
}

/// [`set_ray_tracing_missing`]'s message, if one was recorded.
pub fn ray_tracing_missing() -> Option<String> {
    RAY_TRACING_MISSING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

/// The profile that fits the pack to the device (`game/shader_packs.rs`): a phone's until the
/// player picks another.
pub const AUTO_PROFILE: &str = "auto";

/// The most of the screen's resolution Auto draws the world at on this device.
pub fn auto_shader_scale() -> f32 {
    use crate::system_stats::Tier;
    static SCALE: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *SCALE.get_or_init(|| match Tier::here().unwrap_or(Tier::High) {
        Tier::High => 0.5,
        Tier::Mid => 0.4,
        Tier::Low => 0.3,
    })
}

/// The packs whose `shaders.properties` said `starling.light = true` as they last loaded
/// (`note_light_shader_pack`), by folder or zip name.
static DECLARED_LIGHT: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// A pack made to be cheap, which keeps the player's resolution and draws no depth first:
/// Starling Visuals and MakeUp Ultra Fast by their names, and any pack that says so of itself
/// (`starling.light = true`), from its first load on.
pub fn light_shader_pack(name: &str) -> bool {
    let plain = name.replace(['-', '_', ' '], "").to_ascii_lowercase();
    plain.starts_with("starlingvisuals")
        || plain.starts_with("makeup")
        || DECLARED_LIGHT
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .any(|n| n == name)
}

/// What a loading pack's `shaders.properties` says of itself: `starling.light = true`, Starling's
/// own key (Iris and OptiFine ignore it), is a creator's word that the pack is made to be cheap
/// (docs/creators/visuals.md), so Auto leaves its resolution alone and terrain draws no depth
/// first. Any other value, or none, takes the word back.
pub fn note_light_shader_pack(name: &str, value: Option<&str>) {
    let declared = value.is_some_and(|v| v.trim() == "true");
    let mut light = DECLARED_LIGHT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    light.retain(|n| n != name);
    if declared {
        light.push(name.to_owned());
    }
}

/// The graphics API a start uses after the last one died in the driver before its first frame
/// (`RENDERER_MARKER`): Vulkan's, chosen or by Auto, gives way to OpenGL ES; a player who chose
/// OpenGL keeps it, so the setting never swings back.
pub(super) fn after_driver_crash(api: GraphicsApi) -> GraphicsApi {
    match api {
        GraphicsApi::Auto | GraphicsApi::Vulkan => GraphicsApi::OpenGl,
        other => other,
    }
}

/// A phone's first start: settings for its tier instead of the desktop's (measured on a
/// Snapdragon 8 Gen 2 at 3200x1440; slower tiers scaled down from it).
///
/// The frame cap is 60: a steady 60 runs cooler than 70 to 90 that dips, and the display
/// follows the cap. Mobs think on the render thread, so the simulation distance stays short:
/// at 12 the ticks of a few hundred mobs made every third frame late. Clouds cost the GPU
/// 1.7 ms of a frame at any distance, fancy leaves are overdraw on tiled GPUs, and animated
/// textures are mixed on the CPU each frame.
pub fn apply_mobile_defaults(tier: crate::system_stats::Tier, s: &mut crate::settings::Settings) {
    use crate::system_stats::Tier;
    let high = tier == Tier::High;
    s.max_fps = 60;
    s.render_distance = match tier {
        Tier::High => 10,
        Tier::Mid => 8,
        Tier::Low => 6,
    };
    s.simulation_distance = if high { 8 } else { 6 };
    s.clouds = if high { "fast" } else { "false" }.into();
    s.particles = if high { 1 } else { 2 };
    s.entity_shadows = high;
    s.biome_blend = if high { 1 } else { 0 };
    s.mipmap_levels = if high { 4 } else { 2 };
    s.entity_distance = match tier {
        Tier::High => 1.0,
        Tier::Mid => 0.75,
        Tier::Low => 0.5,
    };
    s.cutout_leaves = high;
    s.weather_radius = if high { 5 } else { 3 };
    // Bedrock's touch default: the stick walks up a block without the jump button.
    s.auto_jump = true;
    s.graphics_preset = "custom".into();
    let g = &mut s.sunrise;
    g.preset = Preset::Custom;
    // Every tier at the window's own size, the world drawn straight to the screen. Below it the
    // world goes to a target of its own and a full-screen pass scales it up, which costs a phone
    // more than the pixels save: its GPU is held back by geometry (below), and on a Moto G51
    // (Adreno 619, Low tier) the 70% this gave the Low tier ran far slower than 100% (a player's
    // report, 2026-11-19). The Resolution Scale slider still lowers it.
    g.resolution_scale = 100;
    g.animated_textures = tier != Tier::Low;
    // Doge Client: a slow scene or a hot phone draws less far, with nothing meshed again.
    g.turbo = match tier {
        Tier::Low => crate::turbo::TurboMode::Extreme,
        _ => crate::turbo::TurboMode::Smooth,
    };
    // A phone's GPU is held back by geometry, which far terrain is most of: on the Snapdragon 8
    // Gen 2 at render distance 8 and LOD distance 128, Full drew the frame in 29 to 31 ms of GPU
    // and Mobile in 19 (render distance 8 alone, 15.5).
    g.far_detail = FarDetail::Mobile;
    // Starling: the leaves inside a crown draw solid, the outer ones keep their cutout, so a crown
    // looks full from outside. Hidden (faces behind two leaf layers dropped) was the default and
    // took 18.7 to 15.5 ms of GPU on the Snapdragon 8 Gen 2, but its crowns showed the sky through
    // the outer leaves' gaps where the faces behind were gone, which players found ugly.
    g.leaf_culling = LeafCullingMode::Solid;
    // Doge Client: nothing of these shows.
    g.set_render_boost(true);
    g.set_world_boost(true);
    // Where the phone has slow cores to stay off.
    g.smart_cores = sunrise_threads::cores::offered();
    // Doge Client: the distances above are what is seen, its farther part a light copy.
    s.split_view(true);
}

/// Doge Client's two boosts: what makes the game lighter and leaves the picture and the world's
/// rules as they are. Each is a switch over settings of its own, which stay the player's.
impl Graphics {
    /// Mobs and particles behind walls aren't drawn, and chests, signs, banners and the like are
    /// built once instead of each frame.
    pub fn render_boost(&self) -> bool {
        self.entity_culling != EntityCullingMode::Off
            && self.particle_culling != ParticleCullingMode::Off
            && self.block_entity_caches().into_iter().all(|on| on)
    }
    pub fn set_render_boost(&mut self, on: bool) {
        self.entity_culling = if on {
            EntityCullingMode::Asynchronous
        } else {
            EntityCullingMode::Off
        };
        self.particle_culling = if on {
            ParticleCullingMode::Asynchronous
        } else {
            ParticleCullingMode::Off
        };
        self.cache_shulker_boxes = on;
        self.cache_decorated_pots = on;
        self.cache_bells = on;
        self.cache_chests = on;
        self.cache_banners = on;
        self.cache_copper_golem_statues = on;
        // On without the boost too: Sunrise's own default.
        self.cache_signs = true;
    }
    fn block_entity_caches(&self) -> [bool; 7] {
        [
            self.cache_shulker_boxes,
            self.cache_signs,
            self.cache_decorated_pots,
            self.cache_bells,
            self.cache_chests,
            self.cache_banners,
            self.cache_copper_golem_statues,
        ]
    }
    /// A heavy world tick is shared among cores, with the same result (`ParallelTickMode::Auto`).
    pub fn world_boost(&self) -> bool {
        self.parallel_tick != ParallelTickMode::Off
    }
    pub fn set_world_boost(&mut self, on: bool) {
        self.parallel_tick = if on {
            ParallelTickMode::Auto
        } else {
            ParallelTickMode::Off
        };
    }
    /// Both, for an installation from before they came: on, where the player had left everything
    /// they cover as it was. Whether it changed anything.
    pub fn boost_an_old_start(&mut self) -> bool {
        let before = self.clone();
        let untouched = self.entity_culling == EntityCullingMode::Off
            && self.particle_culling == ParticleCullingMode::Off
            && self
                .block_entity_caches()
                .into_iter()
                .filter(|on| *on)
                .count()
                <= 1;
        if untouched {
            self.set_render_boost(true);
        }
        if self.parallel_tick == ParallelTickMode::Off {
            self.set_world_boost(true);
        }
        *self != before
    }
}

/// A phone that started before every tier began at the window's own size: the 70% (Low tier) or
/// 85% (Mid tier) its first start saved goes to 100. Run once per installation (game.rs keeps the
/// marker); a player who had picked one of them on the slider picks it again. Whether it changed.
pub fn lift_old_mobile_resolution(s: &mut crate::settings::Settings) -> bool {
    let g = &mut s.sunrise;
    let old_default = matches!(g.resolution_scale, 70 | 85);
    if old_default {
        g.resolution_scale = 100;
    }
    old_default
}

impl Graphics {
    /// The shader pack and profile chosen: `SUNRISE_SHADER_PACK`'s, for development, else the
    /// Shader Packs page's.
    pub fn shader_choice(&self) -> Option<(String, String)> {
        let env = |key: &str| std::env::var(key).ok().filter(|v| !v.is_empty());
        let pack = env("SUNRISE_SHADER_PACK")
            .or_else(|| Some(self.shader_pack.clone()).filter(|p| !p.is_empty()))?;
        let profile = match self.shader_profile.as_str() {
            "" => env("SUNRISE_SHADER_PROFILE").unwrap_or_else(|| {
                if cfg!(target_os = "android") {
                    AUTO_PROFILE.to_owned()
                } else {
                    String::new()
                }
            }),
            "default" => String::new(),
            profile => profile.to_owned(),
        };
        Some((pack, profile))
    }
}

/// `INTEGRATED_LOD_DISTANCE` at Mobile far detail, whose far terrain costs a fraction of Full's
/// (on a Snapdragon 8 Gen 2 at LOD distance 128: 3 ms of GPU a frame against 14). A phone goes as
/// far as its player asks: Render Distance says how far that is (`crate::view_split`).
pub const INTEGRATED_MOBILE_LOD_DISTANCE: u32 = if cfg!(target_os = "android") {
    crate::lod::MAX_CHUNKS
} else {
    256
};
