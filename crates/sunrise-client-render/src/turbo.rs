//! Doge Turbo: how far the world is drawn follows the frame time and the phone's heat.
//!
//! A phone's GPU is held back by the terrain's geometry (docs/starling-performance.md: about 6 ms
//! of a frame at distance 16 don't depend on the resolution), so a shorter distance is what makes
//! a slow scene fast. Changing the Render Distance setting meshes the whole world again, though,
//! which is a stutter of its own. Turbo leaves the chunks loaded and meshed as the setting asks
//! and only lowers how far they are drawn, with the fog and the entities following: nothing is
//! meshed again, and a step takes effect in the next frame.
//!
//! It never raises anything above the player's settings, and it changes no saved setting.
//!
//! Nothing here draws or reads the phone: the caller feeds it the frames and the thermal status.

/// How much Turbo may take away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TurboMode {
    #[default]
    Off,
    /// Down to 60% of the distance, and a lower frame cap only where the phone is very hot.
    Smooth,
    /// Down to 35% of the distance, sooner.
    Extreme,
}

impl TurboMode {
    pub const ALL: [TurboMode; 3] = [TurboMode::Off, TurboMode::Smooth, TurboMode::Extreme];
    pub fn name(self) -> &'static str {
        match self {
            TurboMode::Off => "off",
            TurboMode::Smooth => "smooth",
            TurboMode::Extreme => "extreme",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            TurboMode::Off => "Off",
            TurboMode::Smooth => "Smooth",
            TurboMode::Extreme => "Extreme",
        }
    }
    pub fn parse(s: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|m| m.name() == s)
            .unwrap_or_default()
    }
    /// The share of the distance drawn at each level, in percent.
    fn steps(self) -> &'static [i32] {
        match self {
            TurboMode::Off => &[100],
            TurboMode::Smooth => &[100, 85, 70, 60],
            TurboMode::Extreme => &[100, 80, 65, 50, 35],
        }
    }
    /// Slow windows in a row before a step down.
    fn patience(self) -> u32 {
        match self {
            TurboMode::Extreme => 1,
            _ => 2,
        }
    }
}

/// Never drawn shorter than this many chunks (or than the setting, where that is shorter).
pub const MIN_CHUNKS: i32 = 3;
/// Milliseconds of frames in one verdict.
const WINDOW_MS: f32 = 1_000.0;
/// Frames a window needs for a verdict.
const MIN_FRAMES: usize = 8;
/// A window is slow when its typical frame's work passes the target's frame time by this share.
const SLOW: f32 = 1.05;
/// A window has room when its typical frame's work is under this share of the target's: far from
/// `SLOW`, so the farther terrain that comes back does not make the frame slow again at once.
const ROOM: f32 = 0.70;
/// Windows with room, in a row, before a step back up.
const RECOVER: u32 = 8;
/// Android's thermal status: 3 is severe (the phone throttles), 4 critical.
const SEVERE: i32 = 3;
const CRITICAL: i32 = 4;

/// The level in use and what it has measured since the last verdict.
#[derive(Clone, Debug, Default)]
pub struct Turbo {
    mode: TurboMode,
    level: usize,
    work: Vec<f32>,
    window_ms: f32,
    slow: u32,
    room: u32,
    thermal: i32,
}

impl Turbo {
    /// One rendered frame of a loaded world: its whole time, the longer of its CPU and GPU work
    /// (without the wait a frame cap adds), and the thermal status where Android gives one.
    /// Answers the new level when this frame completed a window that changed it.
    pub fn observe(
        &mut self,
        mode: TurboMode,
        frame_ms: f32,
        work_ms: f32,
        target_fps: u32,
        thermal: Option<i32>,
    ) -> Option<usize> {
        if mode != self.mode {
            *self = Self {
                mode,
                ..Self::default()
            };
        }
        if mode == TurboMode::Off || !frame_ms.is_finite() || !work_ms.is_finite() {
            return None;
        }
        self.thermal = thermal.unwrap_or(0);
        self.window_ms += frame_ms;
        self.work.push(work_ms);
        if self.window_ms < WINDOW_MS || self.work.len() < MIN_FRAMES {
            return None;
        }
        self.window_ms = 0.0;
        self.work.sort_by(f32::total_cmp);
        // The median: a few slow frames (a chunk load, an autosave) don't move it.
        let typical = self.work[self.work.len() / 2];
        self.work.clear();
        let target = 1000.0 / target_fps.max(1) as f32;
        let hot = self.thermal >= SEVERE;
        if hot || typical > target * SLOW {
            self.slow += 1;
            self.room = 0;
        } else if typical < target * ROOM {
            self.room += 1;
            self.slow = 0;
        } else {
            self.slow = 0;
            self.room = 0;
        }
        let last = mode.steps().len() - 1;
        let next = if self.slow >= mode.patience() {
            (self.level + 1).min(last)
        } else if self.room >= RECOVER {
            self.level.saturating_sub(1)
        } else {
            return None;
        };
        self.slow = 0;
        self.room = 0;
        (next != self.level).then(|| {
            self.level = next;
            next
        })
    }

    /// How far the world is drawn, in chunks, for a render distance of `chunks`.
    pub fn distance(&self, chunks: i32) -> i32 {
        let share = self.mode.steps()[self.level];
        (chunks * share / 100).max(MIN_CHUNKS).min(chunks)
    }

    /// The frame cap for `limit` (260 is none): lower while the phone is so hot that Android
    /// slows it down, so it cools instead of stuttering.
    pub fn frame_limit(&self, limit: i32) -> i32 {
        match (self.mode, self.thermal) {
            (TurboMode::Off, _) => limit,
            (_, t) if t >= CRITICAL => limit.min(30),
            (_, SEVERE) => limit.min(45),
            _ => limit,
        }
    }

    pub fn level(&self) -> usize {
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(t: &mut Turbo, mode: TurboMode, seconds: u32, work: f32, thermal: Option<i32>) {
        for _ in 0..seconds * 60 {
            t.observe(mode, 1000.0 / 60.0, work, 60, thermal);
        }
    }

    #[test]
    fn off_changes_nothing() {
        let mut t = Turbo::default();
        run(&mut t, TurboMode::Off, 60, 80.0, Some(5));
        assert_eq!(
            (t.level(), t.distance(16), t.frame_limit(120)),
            (0, 16, 120)
        );
    }

    #[test]
    fn a_slow_scene_is_drawn_shorter_down_to_the_modes_floor() {
        let mut t = Turbo::default();
        run(&mut t, TurboMode::Smooth, 60, 30.0, None);
        assert_eq!(t.distance(20), 12);
        let mut t = Turbo::default();
        run(&mut t, TurboMode::Extreme, 60, 30.0, None);
        assert_eq!(t.distance(20), 7);
    }

    #[test]
    fn it_never_draws_past_the_setting_nor_under_the_minimum() {
        let mut t = Turbo::default();
        run(&mut t, TurboMode::Extreme, 60, 30.0, None);
        for chunks in 2..=32 {
            let d = t.distance(chunks);
            assert!(d <= chunks && d >= MIN_CHUNKS.min(chunks), "{chunks}: {d}");
        }
    }

    #[test]
    fn it_comes_back_when_there_is_room_and_holds_in_between() {
        let mut t = Turbo::default();
        run(&mut t, TurboMode::Smooth, 60, 30.0, None);
        // 14 ms of 16.7: no slow frames, but no room for more terrain either.
        run(&mut t, TurboMode::Smooth, 60, 14.0, None);
        assert_eq!(t.distance(20), 12);
        run(&mut t, TurboMode::Smooth, 60, 6.0, None);
        assert_eq!(t.distance(20), 20);
    }

    #[test]
    fn a_few_long_frames_do_not_move_it() {
        let mut t = Turbo::default();
        for i in 0..3_600 {
            let work = if i % 20 == 0 { 90.0 } else { 8.0 };
            t.observe(TurboMode::Extreme, 1000.0 / 60.0, work, 60, None);
        }
        assert_eq!(t.level(), 0);
    }

    #[test]
    fn a_hot_phone_draws_less_and_caps_the_frames() {
        let mut t = Turbo::default();
        run(&mut t, TurboMode::Smooth, 60, 6.0, Some(3));
        assert_eq!((t.distance(20), t.frame_limit(260)), (12, 45));
        run(&mut t, TurboMode::Smooth, 1, 6.0, Some(4));
        assert_eq!((t.frame_limit(260), t.frame_limit(20)), (30, 20));
        run(&mut t, TurboMode::Smooth, 60, 6.0, Some(1));
        assert_eq!((t.distance(20), t.frame_limit(260)), (20, 260));
    }

    #[test]
    fn modes_round_trip_by_name() {
        for mode in TurboMode::ALL {
            assert_eq!(TurboMode::parse(mode.name()), mode);
        }
        assert_eq!(TurboMode::parse("?"), TurboMode::Off);
    }
}
