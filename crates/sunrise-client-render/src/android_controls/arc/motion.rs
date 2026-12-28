//! How a finger on the Arc style's touchpad turns the camera. The finger's moves are gathered as
//! they come and become a turn once a frame, so the turn depends on the finger and on the time
//! that passed, not on how many events the phone sends.
use std::time::Instant;

/// A brisk move from edge to edge of the pad turns this far, in degrees, at 100% and with the
/// sensitivities in the middle: a quarter from its middle to any edge.
const ACROSS: f32 = 180.0;
/// A slow finger turns this much less, to aim; on a block in reach (`Feel::brake`) less again.
const SLOW: f32 = 0.35;
const ON_BLOCK: f32 = 0.6;
/// Where slow ends and brisk begins, in heights of the screen a second.
const PACE: [f32; 2] = [0.05, 0.45];
/// The time over which the finger's speed is taken, in seconds.
const NOTICE: f32 = 0.03;
/// The longest smoothing, at 100%, in seconds.
const SOFTEST: f32 = 0.12;
/// A flick starts at this speed and is a full one at the second; it goes on for so many degrees,
/// slowing down over `FADE` seconds.
const FLICK: [f32; 2] = [2.0, 5.0];
const FLICK_TURN: f32 = 45.0;
const FADE: f32 = 0.12;
/// Turning round: how fast, in degrees a second.
const ROUND: f32 = 1100.0;
/// A tap on a turn wedge, and the longest wait for the second one, in seconds.
const TAP: f32 = 0.22;
const AGAIN: f32 = 0.28;

/// What the pad is and what the player set, for one frame.
#[derive(Clone, Copy)]
pub(super) struct Pad {
    /// From edge to edge, in heights of the screen.
    pub extent: f32,
    pub reach: f32,
    pub smooth: f32,
    pub on_block: bool,
}

#[derive(Default)]
pub(in super::super) struct Motion {
    /// What the finger moved since the last frame, in heights.
    drag: [f32; 2],
    /// Its speed, in heights a second.
    speed: [f32; 2],
    /// Degrees still to give, which smoothing holds back.
    rest: [f32; 2],
    /// Degrees a second that a flick still turns.
    glide: [f32; 2],
    /// Degrees left of turning round.
    round: f32,
    /// The last tap on a turn wedge: its side, when it ended and how far it turned the camera.
    tapped: Option<(f32, Instant, f32)>,
}

fn size(v: [f32; 2]) -> f32 {
    v[0].hypot(v[1])
}
/// 0 below `from`, 1 above `to`, and smooth between.
fn ease(v: f32, [from, to]: [f32; 2]) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Motion {
    pub(in super::super) fn drag(&mut self, by: [f32; 2]) {
        self.drag = [self.drag[0] + by[0], self.drag[1] + by[1]];
    }
    /// A finger came down: a flick stops under it.
    pub(in super::super) fn caught(&mut self) {
        self.glide = [0.0; 2];
        self.speed = [0.0; 2];
    }
    /// The finger left the pad, and the turn goes on if it left fast.
    pub(super) fn flicked(&mut self) {
        let speed = size(self.speed);
        let part = ((speed - FLICK[0]) / (FLICK[1] - FLICK[0])).clamp(0.0, 1.0);
        if part > 0.0 {
            // `glide * FADE` is all it will turn.
            self.glide = self.speed.map(|v| v / speed * part * FLICK_TURN / FADE);
        }
        self.speed = [0.0; 2];
    }
    /// The turn of a frame that took `dt` seconds, in degrees: right and down positive.
    pub(super) fn step(&mut self, dt: f32, pad: Pad) -> [f32; 2] {
        let dt = dt.clamp(0.001, 0.1);
        let drag = std::mem::take(&mut self.drag);
        let notice = 1.0 - (-dt / NOTICE).exp();
        for i in 0..2 {
            self.speed[i] += (drag[i] / dt - self.speed[i]) * notice;
        }
        let slow = if pad.on_block { SLOW * ON_BLOCK } else { SLOW };
        let pace = slow + (1.0 - slow) * ease(size(self.speed), PACE);
        let gain = ACROSS / pad.extent.max(0.05) * pad.reach * pace;
        let soft = pad.smooth.clamp(0.0, 1.0) * SOFTEST;
        let given = if soft > 0.0 {
            1.0 - (-dt / soft).exp()
        } else {
            1.0
        };
        let fade = (-dt / FADE).exp();
        std::array::from_fn(|i| {
            self.rest[i] += drag[i] * gain;
            let mut out = self.rest[i] * given;
            self.rest[i] -= out;
            // Too little to see: given at once, so a turn ends.
            if self.rest[i].abs() < 0.01 {
                out += std::mem::take(&mut self.rest[i]);
            }
            // The whole of what the glide turns in `dt`, so it does not depend on the frame rate.
            out += self.glide[i] * FADE * (1.0 - fade);
            self.glide[i] *= fade;
            if self.glide[i].abs() * FADE < 0.05 {
                self.glide[i] = 0.0;
            }
            out
        })
    }
    /// A tap on the `way` turn wedge ended, `held` seconds long, after turning `turned` degrees.
    pub(super) fn tap(&mut self, way: f32, held: f32, turned: f32) {
        self.tapped = (held <= TAP).then(|| (way, Instant::now(), turned));
    }
    /// A finger landed on the `way` turn wedge: whether that is the second tap, which turns the
    /// player round.
    pub(super) fn again(&mut self, way: f32) -> bool {
        let Some((before, at, turned)) = self.tapped.take() else {
            return false;
        };
        if before != way || at.elapsed().as_secs_f32() > AGAIN {
            return false;
        }
        self.round = way * (180.0 - turned).max(0.0);
        true
    }
    /// This frame's part of turning round, in degrees.
    pub(super) fn round(&mut self, dt: f32) -> f32 {
        let most = ROUND * dt.clamp(0.001, 0.1);
        let step = self.round.clamp(-most, most);
        self.round -= step;
        step
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAD: Pad = Pad {
        extent: 0.27,
        reach: 1.0,
        smooth: 0.2,
        on_block: false,
    };
    /// Moves a finger `far` heights to the right in `seconds` at `fps`, then lets the turn end.
    fn swipe(far: f32, seconds: f32, fps: f32, pad: Pad, lift: bool) -> f32 {
        let mut m = Motion::default();
        let n = (seconds * fps).round().max(1.0) as usize;
        let mut turned = 0.0;
        for _ in 0..n {
            m.drag([far / n as f32, 0.0]);
            turned += m.step(1.0 / fps, pad)[0];
        }
        if lift {
            m.flicked();
        }
        for _ in 0..(2.0 * fps) as usize {
            turned += m.step(1.0 / fps, pad)[0];
        }
        assert_eq!(m.step(1.0 / fps, pad), [0.0; 2], "a turn ends");
        turned
    }

    #[test]
    fn a_brisk_swipe_from_the_middle_to_the_edge_is_a_quarter_turn() {
        for fps in [30.0, 60.0, 120.0] {
            let quarter = swipe(0.135, 0.2, fps, PAD, true);
            assert!((75.0..=92.0).contains(&quarter), "{fps} fps: {quarter}");
            let half = swipe(0.27, 0.3, fps, PAD, true);
            assert!((160.0..=182.0).contains(&half), "{fps} fps: {half}");
        }
        // Softness delays a turn and takes nothing from it.
        let sharp = swipe(0.135, 0.2, 60.0, Pad { smooth: 0.0, ..PAD }, true);
        let soft = swipe(0.135, 0.2, 60.0, Pad { smooth: 1.0, ..PAD }, true);
        assert!((sharp - soft).abs() < 0.1, "{sharp} {soft}");
    }
    #[test]
    fn a_slow_finger_aims_finer_and_finer_still_on_a_block() {
        let slow = swipe(0.02, 1.0, 60.0, PAD, true);
        let block = swipe(
            0.02,
            1.0,
            60.0,
            Pad {
                on_block: true,
                ..PAD
            },
            true,
        );
        let brisk = 0.02 / PAD.extent * ACROSS;
        assert!((slow / brisk - SLOW).abs() < 0.03, "{slow} {brisk}");
        assert!((block / slow - ON_BLOCK).abs() < 0.03, "{block} {slow}");
        // A brisk move is the same on a block.
        let open = swipe(0.27, 0.2, 60.0, PAD, false);
        let over = swipe(
            0.27,
            0.2,
            60.0,
            Pad {
                on_block: true,
                ..PAD
            },
            false,
        );
        assert!((open - over).abs() < 6.0, "{open} {over}");
    }
    #[test]
    fn only_a_fast_lift_goes_on_and_a_finger_stops_it() {
        // An everyday swipe ends where the finger does.
        let held = swipe(0.2, 0.25, 60.0, PAD, false);
        assert!((swipe(0.2, 0.25, 60.0, PAD, true) - held).abs() < 0.1);
        for fps in [30.0, 60.0, 144.0] {
            let far = swipe(0.4, 0.08, fps, PAD, true) - swipe(0.4, 0.08, fps, PAD, false);
            assert!((5.0..=FLICK_TURN + 0.5).contains(&far), "{fps} fps: {far}");
        }
        let mut m = Motion::default();
        for _ in 0..6 {
            m.drag([0.1, 0.0]);
            m.step(0.016, PAD);
        }
        m.flicked();
        assert!(m.step(0.016, PAD)[0] > 0.0);
        m.caught();
        for _ in 0..60 {
            m.step(0.016, PAD);
        }
        assert_eq!(m.step(0.016, PAD), [0.0; 2]);
        // A finger that stopped before it lifted leaves nothing behind.
        for _ in 0..6 {
            m.drag([0.1, 0.0]);
            m.step(0.016, PAD);
        }
        for _ in 0..12 {
            m.step(0.016, PAD);
        }
        m.flicked();
        assert_eq!(m.glide, [0.0; 2]);
    }
    #[test]
    fn a_double_tap_turns_exactly_round() {
        let total = |m: &mut Motion| (0..200).map(|_| m.round(0.016)).sum::<f32>();
        let mut m = Motion::default();
        assert!(!m.again(1.0));
        m.tap(1.0, 0.1, 4.0);
        assert!(m.again(1.0));
        assert!((total(&mut m) - 176.0).abs() < 0.01);
        assert_eq!(m.round(0.016), 0.0);
        m.tap(-1.0, 0.1, 0.0);
        assert!(m.again(-1.0));
        assert!((total(&mut m) + 180.0).abs() < 0.01);
        // The other side, a long hold, or a third tap: no.
        assert!(!m.again(-1.0));
        m.tap(1.0, 0.1, 0.0);
        assert!(!m.again(-1.0));
        m.tap(1.0, 0.5, 0.0);
        assert!(!m.again(1.0));
        assert_eq!(total(&mut m), 0.0);
    }
}
