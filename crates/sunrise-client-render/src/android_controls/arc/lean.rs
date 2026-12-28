//! The Arc style's buttons learn where the player's thumbs land. A finger that misses a button and
//! presses it a moment later shows where the button was looked for; after a few such misses at the
//! same place, that place presses it too. The buttons stay where they are drawn, a learned place
//! is never one that belongs to anything else, and what was learned stays on the phone.
use super::{Layout, Part};
use std::time::Instant;

/// How far outside a button a miss still speaks of it, and how far its place reaches at most, in
/// heights of the screen (3 mm on a phone).
const NEAR: f32 = 0.06;
const MOST: f32 = 0.045;
/// The next press must follow a miss within this many seconds.
const SOON: f32 = 0.7;
/// How much one miss teaches, and how much a press where the button is drawn forgets.
const TEACH: f32 = 0.3;
const FORGET: f32 = 0.004;

/// Every part's lean, by [`Part`].
pub(super) type Leans = [[f32; 2]; Part::COUNT];

#[derive(Default)]
pub(in super::super) struct Lesson {
    missed: Option<([f32; 2], Instant)>,
    /// Something was learned since it was last saved.
    pub(super) fresh: bool,
}

fn size(v: [f32; 2]) -> f32 {
    v[0].hypot(v[1])
}

/// The part whose learned place `p` is in, `p` being on nothing.
pub(super) fn part_at(l: &Layout, leans: &Leans, p: [f32; 2]) -> Option<Part> {
    Part::LEARNS
        .into_iter()
        .filter_map(|part| {
            let lean = leans[part as usize];
            let away = size(l.gap(part, p)?);
            let shifted = [p[0] - lean[0], p[1] - lean[1]];
            (size(lean) > 0.002 && away <= NEAR && size(l.gap(part, shifted)?) < 1e-4)
                .then_some((part, away))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(part, _)| part)
}

impl Lesson {
    /// A finger landed at `p`: on `hit`, or on nothing.
    pub(super) fn landed(&mut self, l: &Layout, leans: &mut Leans, p: [f32; 2], hit: Option<Part>) {
        let Some(part) = hit else {
            self.missed = Some((p, Instant::now()));
            return;
        };
        let missed = self.missed.take();
        if !Part::LEARNS.contains(&part) {
            return;
        }
        let lean = &mut leans[part as usize];
        if let Some((at, when)) = missed
            && when.elapsed().as_secs_f32() <= SOON
            && let Some(gap) = l.gap(part, at)
            && (1e-4..=NEAR).contains(&size(gap))
        {
            // A little past the finger, for the next one to fall inside.
            let far = size(gap);
            let want = gap.map(|v| v / far * (far * 1.2).min(MOST));
            for i in 0..2 {
                lean[i] += (want[i] - lean[i]) * TEACH;
            }
            self.fresh = true;
        } else if l.gap(part, p).is_some_and(|gap| size(gap) < 1e-4) {
            *lean = lean.map(|v| v * (1.0 - FORGET));
        }
    }
}

/// `leans` as a file may hold them: numbers, and no longer than a lean gets.
pub(super) fn sane(leans: Leans) -> Leans {
    leans.map(|v| {
        if v.iter().all(|v| v.is_finite()) && size(v) <= MOST * 1.01 {
            v
        } else {
            [0.0; 2]
        }
    })
}
