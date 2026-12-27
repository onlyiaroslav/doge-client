//! Doge Client's touch controls: the default layout for two thumbs, what the stick does past its
//! ring, and the look while the Doge UI pack is on (sprites `doge/touch/*`, drawn by
//! packaging/doge-ui/make.py). A layout the player changed keeps every control where it is.
use super::{Control, Mode, Settings, TouchControls};
use crate::hud::{HudAtlas, HudBatch, rgba};

/// Past the ring by this much, straight up, and letting go keeps the run going.
pub(super) const LOCK: f32 = 1.6;
/// The ring comes after the finger once it is this far out, so turning back answers at once.
pub(super) const FOLLOW: f32 = 1.95;
/// The middle of the stick where a resting thumb does nothing.
pub(super) const REST: f32 = 0.14;

/// Where the right thumb's arc and the stick stand, with the opacity and what dragging on them
/// does: control, centre, size, opacity, turns the camera, stays on once tapped.
const PLACES: [(Control, [f32; 2], f32, f32, bool, bool); 7] = [
    (Control::Move, [0.135, 0.74], 0.34, 0.9, false, false),
    (Control::Jump, [0.925, 0.80], 0.19, 0.85, true, false),
    (Control::Attack, [0.815, 0.70], 0.17, 0.85, true, false),
    (Control::Use, [0.895, 0.545], 0.15, 0.85, true, false),
    (Control::Sneak, [0.835, 0.885], 0.125, 0.85, true, true),
    (Control::Sprint, [0.735, 0.80], 0.105, 0.85, false, false),
    (Control::Shield, [0.955, 0.36], 0.12, 0.85, true, false),
];

/// The looks of the built-in buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Doge Client's round buttons, the default.
    Doge,
    /// Doge Client's wheel for the right thumb (`arc`).
    Arc,
    /// Bedrock's squares.
    Bedrock,
}

impl Settings {
    /// Gives the factory layout Doge Client's places, once: only what still stands where the
    /// factory put it moves.
    pub(crate) fn take_doge_layout(&mut self) {
        if std::mem::replace(&mut self.doge_controls, true) {
            return;
        }
        let look = self.look();
        self.doge_look = false;
        self.take_look(look);
        if look != Look::Bedrock {
            // Pushing the stick past its ring runs, so no thumb leaves its place for it.
            self.sprint_with_joystick = true;
        }
    }

    pub fn look(&self) -> Look {
        match (self.doge_look, self.arc_look) {
            (false, _) => Look::Bedrock,
            (true, false) => Look::Doge,
            (true, true) => Look::Arc,
        }
    }

    /// Gives the built-in buttons a look and its places. One the player moved, resized or made
    /// fainter stays as they left it.
    pub fn take_look(&mut self, look: Look) {
        let old = self.look();
        if old == look {
            return;
        }
        (self.doge_look, self.arc_look) = (look != Look::Bedrock, look == Look::Arc);
        // The Arc wheel aims at the middle of the screen; the D-pad has no stick for it.
        if look == Look::Arc && self.mode == Mode::Dpad {
            self.mode = Mode::Crosshair;
        }
        let factory = Self::default();
        for (mode, row) in self.layouts.iter_mut().enumerate() {
            for control in Control::ALL {
                let i = control as usize;
                let bedrock = factory.layouts[mode][i];
                let from = placed(old, mode, control, bedrock);
                let to = placed(look, mode, control, bedrock);
                let p = &mut row[i];
                if from == to
                    || (p.center, p.size, p.opacity) != (from.center, from.size, from.opacity)
                {
                    continue;
                }
                (p.center, p.size, p.opacity) = (to.center, to.size, to.opacity);
                if look == Look::Bedrock {
                    p.passthrough = to.passthrough;
                    p.toggleable = to.toggleable;
                } else {
                    p.passthrough |= to.passthrough;
                    p.toggleable |= to.toggleable;
                }
            }
        }
        let area = |look| match look {
            Look::Bedrock => factory.dynamic_area_x,
            _ => 0.42,
        };
        if self.dynamic_area_x == area(old) {
            self.dynamic_area_x = area(look);
        }
    }
}

/// Where `look` puts `control`, whose Bedrock place is `bedrock`.
fn placed(
    look: Look,
    mode: usize,
    control: Control,
    bedrock: super::Placement,
) -> super::Placement {
    if look == Look::Bedrock {
        return bedrock;
    }
    // The D-pad has its own middle button and jump.
    let own = mode == Mode::Dpad.index() && matches!(control, Control::Jump | Control::Sneak);
    let ours = PLACES.iter().find(|(c, ..)| *c == control && !own).map_or(
        bedrock,
        |&(_, center, size, opacity, turns, stays)| super::Placement {
            center,
            size,
            opacity,
            passthrough: bedrock.passthrough || turns,
            toggleable: bedrock.toggleable || stays,
            ..bedrock
        },
    );
    if look == Look::Arc && mode != Mode::Dpad.index() {
        super::arc::placed(control, ours)
    } else {
        ours
    }
}

/// The stick with a rest in the middle, and all of its way still there past it.
pub(super) fn rested([x, y]: [f32; 2]) -> [f32; 2] {
    let length = x.hypot(y);
    if length <= REST {
        return [0.0; 2];
    }
    let scale = (length.min(1.0) - REST) / (1.0 - REST) / length;
    [x * scale, y * scale]
}

/// Where the ring's middle goes when the finger is at `point`: after it, `FOLLOW` rings behind.
pub(super) fn followed(anchor: [f32; 2], point: [f32; 2], radius: f32, aspect: f32) -> [f32; 2] {
    let d = [(point[0] - anchor[0]) * aspect, point[1] - anchor[1]];
    let far = d[0].hypot(d[1]);
    let most = FOLLOW * radius;
    if far <= most || far <= 0.0 {
        return anchor;
    }
    let by = (far - most) / far;
    [anchor[0] + d[0] * by / aspect, anchor[1] + d[1] * by]
}

/// Straight enough up and far enough out to lock the run.
pub(super) fn locks([x, y]: [f32; 2]) -> bool {
    y >= LOCK && x.abs() <= y * 0.6
}

fn has(a: &HudAtlas) -> bool {
    a.gui_rect("doge/touch/plate").is_some()
}

fn icon(tc: &TouchControls, control: Control) -> &'static str {
    let lifted = tc.swimming || tc.vertical_movement;
    match control {
        Control::Jump if lifted => "doge/touch/rise",
        Control::Sneak if lifted => "doge/touch/sink",
        Control::Sneak if tc.mounted => "doge/touch/leave",
        Control::Jump => "doge/touch/jump",
        Control::Sneak => "doge/touch/sneak",
        Control::Sprint => "doge/touch/sprint",
        Control::Attack => "doge/touch/attack",
        Control::Use => "doge/touch/use",
        Control::Shield => "doge/touch/shield",
        Control::Offhand => "doge/touch/swap",
        Control::Inventory => "doge/touch/inventory",
        Control::Chat => "doge/icon/chat",
        Control::Pause => "doge/touch/pause",
        Control::Settings => "doge/icon/more",
        Control::Debug => "doge/touch/debug",
        Control::Perspective => "doge/touch/camera",
        Control::Move => "doge/touch/knob",
    }
}

/// A round button: dark glass at rest, gold under the finger, a gold rim while what it does goes
/// on. False without the pack.
pub(super) fn draw_button(
    tc: &TouchControls,
    b: &mut HudBatch,
    a: &HudAtlas,
    control: Control,
    [x, y, size]: [f32; 3],
    alpha: f32,
    [touched, on]: [bool; 2],
) -> bool {
    if !has(a) {
        return false;
    }
    let plate = if touched {
        "doge/touch/plate_pressed"
    } else if on {
        "doge/touch/plate_on"
    } else {
        "doge/touch/plate"
    };
    // It gives a little under the finger.
    let inset = if touched { size * 0.04 } else { 0.0 };
    let (x, y, size) = (x + inset, y + inset, size - 2.0 * inset);
    let ink = rgba(255, 255, 255, (alpha * 255.0).round() as u8);
    b.sprite_scaled(a, plate, x, y, size, size, ink);
    // The icon's own gold goes dark on the lit plate, and pale on the dark one.
    let tint = if touched {
        rgba(48, 30, 10, (alpha * 255.0).round() as u8)
    } else {
        ink
    };
    let side = size * 0.52;
    let at = (size - side) / 2.0;
    b.sprite_scaled(a, icon(tc, control), x + at, y + at, side, side, tint);
    true
}

/// A button of the player's own: the same plate, with what it presses written on it. False without
/// the pack.
pub(super) fn draw_custom(
    b: &mut HudBatch,
    a: &HudAtlas,
    [x, y, w, h]: [f32; 4],
    label: &str,
    alpha: f32,
    [held, on]: [bool; 2],
) -> bool {
    if !has(a) {
        return false;
    }
    let plate = if held {
        "doge/touch/plate_pressed"
    } else if on {
        "doge/touch/plate_on"
    } else {
        "doge/touch/plate"
    };
    let light = |r, g, blue| rgba(r, g, blue, (alpha * 255.0).round() as u8);
    b.sprite_scaled(a, plate, x, y, w, h, light(255, 255, 255));
    let ink = if held {
        light(48, 30, 10)
    } else {
        light(255, 244, 222)
    };
    // One key to a line: "Ctrl+Q" in a row would be too small to read.
    let lines: Vec<&str> = label.split_inclusive(['+', ' ']).map(str::trim).collect();
    let lines: Vec<&str> = if label.chars().count() > 6 && lines.len() <= 3 {
        lines
    } else {
        vec![label]
    };
    let wide = |line: &&str| HudBatch::text_width(a, line);
    let width = lines.iter().map(wide).fold(1.0, f32::max);
    let tall = lines.len() as f32 * 9.0;
    let start = b.vertices.len();
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    for (i, line) in lines.iter().enumerate() {
        let (lx, ly) = (cx - wide(line) / 2.0, cy - tall / 2.0 + i as f32 * 9.0);
        b.text(a, line, lx, ly, ink, false);
    }
    let scale = (w * 0.80 / width).min(h * 0.62 / tall).min(h * 0.40 / 8.0);
    b.scale_since(start, cx, cy, scale, scale);
    true
}

/// A built-in control at rest in `rect`, for the layout editor. False without the pack.
pub(super) fn draw_still(
    tc: &TouchControls,
    b: &mut HudBatch,
    a: &HudAtlas,
    control: Control,
    [x, y, w, h]: [f32; 4],
    alpha: f32,
) -> bool {
    let size = w.min(h);
    let at = [x + (w - size) / 2.0, y + (h - size) / 2.0, size];
    if control != Control::Move {
        return draw_button(tc, b, a, control, at, alpha, [false; 2]);
    }
    if !has(a) {
        return false;
    }
    let ink = rgba(255, 255, 255, (alpha * 255.0).round() as u8);
    let knob = size * 0.42;
    let inset = (size - knob) / 2.0;
    b.sprite_scaled(a, "doge/touch/base", at[0], at[1], size, size, ink);
    let (kx, ky) = (at[0] + inset, at[1] + inset);
    b.sprite_scaled(a, "doge/touch/knob", kx, ky, knob, knob, ink);
    true
}

/// The stick: its ring, the arc that lights once the player runs, the lock above it, and the paw
/// under the thumb. False without the pack.
pub(super) fn draw_stick(
    tc: &TouchControls,
    b: &mut HudBatch,
    a: &HudAtlas,
    [x, y, size]: [f32; 3],
    alpha: f32,
) -> bool {
    if !has(a) {
        return false;
    }
    let ink = |k: f32| rgba(255, 255, 255, (alpha * k * 255.0).round() as u8);
    let raw = tc.raw_stick();
    let held = raw.is_some();
    // Quiet until a thumb is on it.
    let rest = if held || tc.run_locked { 1.0 } else { 0.7 };
    b.sprite_scaled(a, "doge/touch/base", x, y, size, size, ink(rest));
    let raw = raw.unwrap_or(if tc.run_locked { [0.0, 1.0] } else { [0.0; 2] });
    let running = tc.run_locked || held && raw[1] > 1.0 && tc.settings.sprint_with_joystick;
    if running {
        b.sprite_scaled(a, "doge/touch/run", x, y, size, size, ink(1.0));
        let lock = size * 0.24;
        let sprite = if tc.run_locked || locks(raw) {
            "doge/touch/lock_on"
        } else {
            "doge/touch/lock"
        };
        let (lx, ly) = (
            x + (size - lock) / 2.0,
            y - size * (LOCK - 1.0) / 2.0 - lock,
        );
        b.sprite_scaled(a, sprite, lx, ly.max(0.0), lock, lock, ink(1.0));
    }
    let length = raw[0].hypot(raw[1]).max(1.0);
    let knob = size * 0.42;
    let at = |v: f32| (size - knob) / 2.0 + v / length * size * 0.30;
    let (kx, ky) = (x + at(raw[0]), y + at(-raw[1]));
    let sprite = if held || tc.run_locked {
        "doge/touch/knob_held"
    } else {
        "doge/touch/knob"
    };
    b.sprite_scaled(a, sprite, kx, ky, knob, knob, ink(rest));
    true
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::{FOLLOW, LOCK, Look};

    fn controls() -> TouchControls {
        let mut settings = Settings::default();
        settings.take_doge_layout();
        let mut tc = TouchControls {
            settings,
            ..TouchControls::default()
        };
        tc.viewport(2412, 1084);
        tc
    }

    #[test]
    fn no_button_touches_another_on_any_phone_or_tablet() {
        let mut tc = controls();
        tc.settings.offhand_button = true;
        tc.shield_available = true;
        for (w, h) in [(2412, 1084), (1920, 1080), (2400, 1080), (2560, 1600)] {
            tc.viewport(w, h);
            for left in [false, true] {
                tc.settings.left_handed = left;
                let shown: Vec<_> = Control::ALL
                    .into_iter()
                    .filter(|&c| tc.visible(c))
                    .map(|c| {
                        let p = tc.placement(c);
                        let px = [p.center[0] * tc.aspect(), p.center[1]];
                        (c, px, p.size / 2.0)
                    })
                    .collect();
                for (i, (c, at, r)) in shown.iter().enumerate() {
                    for (d, bt, s) in &shown[i + 1..] {
                        let apart = (at[0] - bt[0]).hypot(at[1] - bt[1]);
                        assert!(apart >= r + s, "{w}x{h}: {c:?} on {d:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_moved_button_stays_and_the_layout_is_taken_once() {
        let mut settings = Settings::default();
        settings.layouts[0][Control::Jump as usize].center = [0.5, 0.5];
        settings.take_doge_layout();
        assert_eq!(
            settings.layouts[0][Control::Jump as usize].center,
            [0.5, 0.5]
        );
        assert_ne!(
            settings.layouts[0][Control::Attack as usize].center,
            Settings::default().layouts[0][Control::Attack as usize].center
        );
        settings.sprint_with_joystick = false;
        settings.take_doge_layout();
        assert!(!settings.sprint_with_joystick, "the player's choice stays");
    }

    #[test]
    fn the_look_goes_to_bedrock_and_back_and_leaves_what_the_player_moved() {
        let factory = Settings::default();
        let mut settings = Settings::default();
        settings.take_doge_layout();
        let ours = settings.clone();
        let moved = Control::Use as usize;
        settings.layouts[0][moved].center = [0.5, 0.5];
        settings.take_look(Look::Bedrock);
        for (mode, row) in settings.layouts.iter().enumerate() {
            for control in Control::ALL {
                let i = control as usize;
                if (mode, i) != (0, moved) {
                    assert_eq!(row[i], factory.layouts[mode][i], "{control:?}");
                }
            }
        }
        assert_eq!(settings.layouts[0][moved].center, [0.5, 0.5]);
        assert_eq!(settings.dynamic_area_x, factory.dynamic_area_x);
        // A file saved so reads back so.
        let json = serde_json::to_string(&settings).unwrap();
        let read: Settings = serde_json::from_str(&json).unwrap();
        assert!(!read.doge_look && read.doge_controls);
        settings.take_look(Look::Doge);
        settings.layouts[0][moved] = ours.layouts[0][moved];
        assert_eq!(settings.layouts, ours.layouts);
    }

    #[test]
    fn the_moving_stick_gives_way_to_the_hotbar_and_a_button_does_not() {
        for look in [Look::Doge, Look::Arc, Look::Bedrock] {
            let mut tc = controls();
            tc.settings.take_look(look);
            // Arc's stick comes to a finger only so.
            tc.settings.arc.whole_screen = true;
            // The hotbar's first slot, at the bottom inside the area the stick comes to.
            let slot = [0.24, 0.98];
            assert_eq!(tc.control_at(slot), Some(Control::Move), "{look:?}");
            assert!(tc.stick_gives_way(slot), "{look:?}");
            assert!(!tc.stick_gives_way(tc.placement(Control::Attack).center));
            tc.settings.dynamic_joystick = false;
            assert!(!tc.stick_gives_way(tc.placement(Control::Move).center));
        }
    }

    #[test]
    fn the_run_locks_past_the_ring_and_ends_at_the_next_touch() {
        let mut tc = controls();
        let start = [0.15, 0.80];
        let radius = tc.placement(Control::Move).size / 2.0;
        let up = |rings: f32| [start[0], start[1] - rings * radius];
        tc.update(1, start, true, false);
        tc.update(1, up(1.2), false, false);
        assert!(tc.state().held(Button::LeftStick), "past the ring it runs");
        tc.update(1, up(1.2), false, true);
        assert_eq!(
            tc.state().left,
            [0.0; 2],
            "let go short of the lock it stops"
        );
        tc.update(1, start, true, false);
        tc.update(1, up(LOCK + 0.1), false, false);
        tc.update(1, up(LOCK + 0.1), false, true);
        let state = tc.state();
        assert!(state.left[1] > 0.99 && state.held(Button::LeftStick));
        tc.update(2, start, true, false);
        assert_eq!(tc.state().left, [0.0; 2], "the stick again ends it");
        tc.update(2, start, false, true);
        tc.update(1, start, true, false);
        tc.update(1, up(LOCK + 0.1), false, false);
        tc.update(1, up(LOCK + 0.1), false, true);
        tc.clear();
        assert_eq!(tc.state().left, [0.0; 2], "so does a menu");
    }

    #[test]
    fn the_ring_follows_and_turning_back_answers_at_once() {
        let mut tc = controls();
        let radius = tc.placement(Control::Move).size / 2.0;
        let start = [0.10, 0.70];
        let aspect = tc.aspect();
        let right = |rings: f32| [start[0] + rings * radius / aspect, start[1]];
        tc.update(1, start, true, false);
        tc.update(1, right(FOLLOW + 1.0), false, false);
        assert!(tc.state().left[0] > 0.99);
        // One ring back from there and the other way already.
        tc.update(1, right(0.4), false, false);
        assert!(tc.state().left[0] < 0.0);
    }

    #[test]
    fn a_resting_thumb_does_not_move_the_player() {
        let mut tc = controls();
        let radius = tc.placement(Control::Move).size / 2.0;
        tc.update(1, [0.15, 0.75], true, false);
        tc.update(1, [0.15, 0.75 - radius * 0.1], false, false);
        assert_eq!(tc.state().left, [0.0; 2]);
        tc.update(1, [0.15, 0.75 - radius], false, false);
        assert!(tc.state().left[1] > 0.99);
    }
}
