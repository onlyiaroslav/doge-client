//! Doge Client's Light Far Chunks: Render Distance says how far the player sees, and the farther
//! part of it is a light copy of the terrain (`crate::lod`), with no mobs, ticking or meshing of
//! whole chunks. What is real up to there is what the game loads and simulates as before.
//!
//! The choice is `Graphics::view_distance`; `renderDistance` and `lodDistance` follow from it, so
//! every reader of those two stays as it is.
use crate::settings::Settings;

/// Up to here every chunk is real, and at least this many are when more are seen.
pub const ALL_REAL: u32 = 6;
/// The most real chunks, however far the view goes.
pub const MOST_REAL: u32 = 16;
/// The slider's stops: each chunk to vanilla's farthest, then wider steps to far terrain's.
pub const STOPS: [u32; 42] = {
    let far = [40, 48, 64, 96, 128, 192, 256, 384, 512, 768, 1024];
    let mut stops = [0; 42];
    let mut i = 0;
    while i < stops.len() {
        stops[i] = if i < 31 { i as u32 + 2 } else { far[i - 31] };
        i += 1;
    }
    stops
};

/// How many of `seen` chunks are real: half of them, from `ALL_REAL` to `MOST_REAL`.
pub fn real(seen: u32) -> u32 {
    if seen <= ALL_REAL {
        seen
    } else {
        (seen / 2).clamp(ALL_REAL, MOST_REAL)
    }
}

/// The stop at or past `seen`, as a slider's position.
pub fn position(seen: u32) -> f64 {
    let last = STOPS.len() - 1;
    let i = STOPS.iter().position(|&s| s >= seen).unwrap_or(last);
    i as f64 / last as f64
}

/// The stop at a slider's `position`.
pub fn at(position: f64) -> u32 {
    let last = STOPS.len() - 1;
    STOPS[(position.clamp(0.0, 1.0) * last as f64).round() as usize]
}

/// The stop `by` steps from `seen`.
pub fn step(seen: u32, by: i32) -> u32 {
    let last = STOPS.len() as i32 - 1;
    let i = STOPS
        .iter()
        .position(|&s| s >= seen)
        .unwrap_or(last as usize) as i32;
    STOPS[(i + by).clamp(0, last) as usize]
}

impl Settings {
    /// Whether Light Far Chunks is on.
    pub fn splits_view(&self) -> bool {
        self.sunrise.view_distance > 0
    }

    /// How far the player asked to see, in chunks.
    pub fn view_distance(&self) -> u32 {
        match self.sunrise.view_distance {
            0 => self.render_distance.max(0) as u32,
            seen => seen,
        }
    }

    /// Light Far Chunks on: `seen` chunks, the real ones and their light copy.
    pub fn set_view_distance(&mut self, seen: u32) {
        self.sunrise.view_distance = seen.clamp(STOPS[0], crate::lod::MAX_CHUNKS);
        self.share_view(real(self.sunrise.view_distance));
    }

    /// Turns Light Far Chunks on or off, seeing as far as before; off, no farther than vanilla.
    pub fn split_view(&mut self, on: bool) {
        if on {
            let seen = self.view_distance().max(self.sunrise.lod_distance);
            self.set_view_distance(seen);
        } else if self.splits_view() {
            self.render_distance = self.sunrise.view_distance.min(32) as i32;
            self.sunrise.lod_distance = 0;
            self.sunrise.view_distance = 0;
            self.sunrise.view_real = 0;
        }
    }

    /// Keeps the two distances to the choice, before a frame reads them. `whole`: nothing makes
    /// the light copy past the chunks that load (another's server without far terrain of its own),
    /// so every chunk seen is asked for, up to `MOST_REAL`. A distance set some other way (a
    /// preset, a mod, `sunrise-ctl`) becomes the choice. Whether anything changed.
    pub fn keep_view(&mut self, whole: bool) -> bool {
        let seen = self.sunrise.view_distance;
        if seen == 0 {
            return false;
        }
        let before = (seen, self.render_distance, self.sunrise.lod_distance);
        let last = self.sunrise.view_real;
        if last != 0 && self.render_distance != last {
            self.sunrise.view_distance = (self.render_distance.max(0) as u32).max(STOPS[0]);
        }
        let seen = self.sunrise.view_distance;
        self.share_view(if whole {
            seen.min(MOST_REAL)
        } else {
            real(seen)
        });
        before != (seen, self.render_distance, self.sunrise.lod_distance)
    }

    fn share_view(&mut self, real: u32) {
        let seen = self.sunrise.view_distance;
        self.render_distance = real as i32;
        self.sunrise.view_real = self.render_distance;
        self.sunrise.lod_distance = if seen > real { seen } else { 0 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_the_view_is_real_from_six_chunks_to_sixteen() {
        // The player's own examples, then the ends.
        for (seen, chunks) in [
            (8, 6),
            (12, 6),
            (20, 10),
            (32, 16),
            (1024, 16),
            (6, 6),
            (2, 2),
        ] {
            assert_eq!(real(seen), chunks, "{seen}");
        }
        let mut s = Settings::default();
        s.set_view_distance(20);
        assert_eq!((s.render_distance, s.sunrise.lod_distance), (10, 20));
        s.set_view_distance(5);
        assert_eq!((s.render_distance, s.sunrise.lod_distance), (5, 0));
        s.set_view_distance(9999);
        assert_eq!((s.render_distance, s.sunrise.lod_distance), (16, 1024));
    }

    #[test]
    fn off_and_on_again_see_as_far() {
        let mut s = Settings::default();
        s.render_distance = 10;
        s.split_view(true);
        assert_eq!((s.view_distance(), s.render_distance), (10, 6));
        s.split_view(false);
        assert_eq!((s.view_distance(), s.render_distance), (10, 10));
        assert_eq!(s.sunrise.lod_distance, 0);
        s.split_view(true);
        s.set_view_distance(256);
        s.split_view(false);
        assert_eq!((s.splits_view(), s.render_distance), (false, 32));
    }

    #[test]
    fn a_server_sends_real_chunks_and_another_hand_changes_the_view() {
        let mut s = Settings::default();
        s.set_view_distance(12);
        assert!(s.keep_view(true));
        assert_eq!((s.render_distance, s.sunrise.lod_distance), (12, 0));
        assert!(!s.keep_view(true));
        assert!(s.keep_view(false));
        assert_eq!((s.render_distance, s.sunrise.lod_distance), (6, 12));
        // A preset, or a mod.
        s.render_distance = 24;
        assert!(s.keep_view(false));
        assert_eq!((s.view_distance(), s.render_distance), (24, 12));
        // The choice alone, as `sunrise-ctl` or a file edited by hand sets it.
        s.sunrise.view_distance = 40;
        assert!(s.keep_view(false));
        assert_eq!((s.render_distance, s.sunrise.lod_distance), (16, 40));
        s.split_view(false);
        assert!(!s.keep_view(true));
    }

    #[test]
    fn every_stop_has_its_place_on_the_slider() {
        for (i, &stop) in STOPS.iter().enumerate() {
            assert_eq!(at(position(stop)), stop);
            assert!(i == 0 || STOPS[i - 1] < stop);
        }
        assert_eq!((step(8, 1), step(32, 1), step(1024, 1)), (9, 40, 1024));
        assert_eq!((step(2, -1), step(33, 0)), (2, 40));
    }
}
