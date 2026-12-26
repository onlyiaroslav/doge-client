//! The Stats overlay's numbers from the game (sunrise_client::stats_overlay), its panel over the
//! HUD, and the `perf` and `overlay` control commands.
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use sunrise_client::{
    Result,
    hud::HudBatch,
    stats_overlay::{Frames, StatsView},
    system_stats::Sampler,
    ui_theme::Ui,
};

pub(super) const HELP: &[&str] = &[
    "perf                           frames (1% low), CPU/GPU time, memory, chunks, meshing, draws, temperatures, throttling",
    "overlay off|stats              the Stats overlay (everything perf reports)",
];

/// How often the GPU allocator's report is taken: it walks every allocation.
const GPU_MEMORY_EVERY: Duration = Duration::from_secs(1);
/// How often Turbo asks Android for the thermal status.
const THERMAL_EVERY: Duration = Duration::from_secs(2);

#[derive(Default)]
pub(super) struct Perf {
    /// The Stats overlay shows (the three-finger tap, `overlay stats`).
    shown: bool,
    frames: Frames,
    system: Sampler,
    /// The GPU allocator's (allocated, reserved) bytes, and when they were taken.
    gpu_memory: Option<(Option<u64>, Option<u64>, Instant)>,
    /// The thermal status Turbo last read, and when.
    thermal: Option<(Instant, Option<i32>)>,
}

impl crate::game::ClientGame<'_> {
    /// The last system sample (memory, temperatures, throttling), taken on the sampler's own
    /// thread: nothing else of the Stats overlay is gathered.
    pub(super) fn system_sample(&self) -> sunrise_client::system_stats::SystemSample {
        self.client.stats_overlay.system.latest()
    }
    pub(super) fn stats_view(&mut self) -> StatsView {
        let now = Instant::now();
        if let Some(r) = &self.client.renderer.0
            && self
                .client
                .stats_overlay
                .gpu_memory
                .is_none_or(|(.., at)| now.duration_since(at) >= GPU_MEMORY_EVERY)
        {
            let report = r.device.generate_allocator_report();
            self.client.stats_overlay.gpu_memory = Some((
                report.as_ref().map(|m| m.total_allocated_bytes),
                report.as_ref().map(|m| m.total_reserved_bytes),
                now,
            ));
        }
        let (gpu_allocated, gpu_reserved) = self
            .client
            .stats_overlay
            .gpu_memory
            .map_or((None, None), |(a, r, _)| (a, r));
        let stages = self.client.streaming.stages();
        let stage = |name: &str| stages.iter().find(|(n, _)| *n == name).map_or(0, |s| s.1);
        StatsView {
            frames: self.client.stats_overlay.frames.summary(),
            system: self.client.stats_overlay.system.latest(),
            gpu_allocated,
            gpu_reserved,
            chunks: self.world.chunks.len(),
            meshed_sections: self.client.streaming.meshed_total,
            streaming_queue: stage("queued"),
            meshing: stage("meshing"),
            pending_uploads: self.client.pending_uploads.0.len(),
            draw_calls: self
                .client
                .renderer
                .0
                .as_ref()
                .map_or(0, |r| r.section_draw_calls),
            drawn_sections: self
                .client
                .renderer
                .0
                .as_ref()
                .map_or(0, |r| r.drawn_sections),
            render_distance: self.client.streaming.radius,
            backend: self
                .client
                .renderer
                .0
                .as_ref()
                .map_or_else(String::new, |r| format!("{:?}", r.info.backend)),
            gpu: self
                .client
                .renderer
                .0
                .as_ref()
                .map_or_else(String::new, |r| r.info.name.clone()),
        }
    }

    /// A drawn frame's times, for the Stats overlay's frames.
    pub(super) fn stats_frame(&mut self, frame_ms: f32, cpu_ms: f32, gpu_ms: Option<f32>) {
        self.client
            .stats_overlay
            .frames
            .record(frame_ms, cpu_ms, gpu_ms);
        self.turbo_frame(frame_ms, cpu_ms, gpu_ms);
        let smart = self.client.settings.sunrise.smart_cores;
        if let Some(did) = sunrise_threads::cores::set_smart(smart) {
            log::info!("Doge Client: Smart Cores {did}");
        }
    }

    /// Doge Client: Turbo's verdict on one rendered frame. Only a loaded world counts: a chunk
    /// load's slow frames would read as a slow scene.
    fn turbo_frame(&mut self, frame_ms: f32, cpu_ms: f32, gpu_ms: Option<f32>) {
        let mode = self.client.settings.sunrise.turbo;
        if mode != sunrise_client::turbo::TurboMode::Off
            && (self.client.screen != super::Screen::Playing
                || self.client.streaming.terrain_loading())
        {
            return;
        }
        // The frame cap is the target, or Target FPS without one.
        let target = match self.client.settings.max_fps {
            capped @ 1..260 => capped,
            _ => self.client.settings.sunrise.target_fps,
        };
        let work = cpu_ms.max(gpu_ms.unwrap_or(0.0));
        let read = &mut self.client.stats_overlay.thermal;
        if mode != sunrise_client::turbo::TurboMode::Off
            && read.is_none_or(|(at, _)| at.elapsed() >= THERMAL_EVERY)
        {
            *read = Some((
                Instant::now(),
                sunrise_client::system_stats::thermal_status(),
            ));
        }
        let thermal = read.and_then(|(_, status)| status);
        if let Some(level) = self
            .client
            .turbo
            .observe(mode, frame_ms, work, target, thermal)
        {
            log::debug!("Doge Client: Turbo level {level}");
        }
    }

    /// The Stats overlay's panel, when it shows.
    pub(super) fn draw_stats_overlay(&mut self, batch: &mut HudBatch) {
        if !self.client.stats_overlay.shown {
            return;
        }
        let view = self.stats_view();
        let mut ui = Ui::new(&self.client.gui.atlas, batch, (-1.0, -1.0));
        view.draw(&mut ui);
        ui.finish();
    }

    /// The three-finger tap: the Stats overlay on, or the overlay off.
    pub(super) fn toggle_stats_overlay(&mut self) {
        self.client.stats_overlay.shown = !self.client.stats_overlay.shown;
    }

    pub(super) fn perf_command(&mut self, words: &[&str]) -> Result<Option<Value>> {
        match words.first().copied() {
            Some("perf") => Ok(Some(self.stats_view().json())),
            Some("overlay") => {
                let shown = match words.get(1).copied() {
                    Some("off") => false,
                    Some("stats") => true,
                    other => {
                        return Err(format!(
                            "overlay takes off or stats, not {}",
                            other.unwrap_or("nothing")
                        )
                        .into());
                    }
                };
                self.client.stats_overlay.shown = shown;
                Ok(Some(json!({ "ok": true, "overlay": words[1] })))
            }
            _ => Ok(None),
        }
    }
}
