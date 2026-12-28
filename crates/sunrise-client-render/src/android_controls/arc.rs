//! Doge Client's Arc touch style: a stick with Sprint and Jump in an arc over it, and for the
//! right thumb a wheel round the attack button (turn left, aim, turn right) and a small menu of
//! actions that opens round its button. Three groups, each standing where the layout has the
//! stick, the attack button and the inventory button, so moving one of those moves its group.
//!
//! Shapes are drawn as geometry, with an edge that fades over a pixel, so they stay clean at any
//! size; the icons are the Doge UI pack's, and without it the style draws nothing (Doge Client's
//! own look and Bedrock's are for that).
mod lean;
pub(super) mod motion;
pub(super) use lean::Lesson;

use super::{Control, ControlStyle, Mode, Placement, Role, TouchControls};
use crate::hud::{HudAtlas, HudBatch, HudVertex, rgba};
use std::f32::consts::{PI, TAU};
use std::time::Instant;

/// Where the groups stand, and the row the tab opens: control, centre, size.
pub(super) const PLACES: [(Control, [f32; 2], f32); 8] = [
    (Control::Move, [0.115, 0.765], 0.300),
    (Control::Attack, [0.92, 0.868], 0.166),
    (Control::Inventory, [0.955, 0.345], 0.08),
    (Control::Debug, [0.63, 0.055], 0.075),
    (Control::Chat, [0.67, 0.055], 0.075),
    (Control::Pause, [0.71, 0.055], 0.075),
    (Control::Settings, [0.75, 0.055], 0.075),
    (Control::Perspective, [0.79, 0.055], 0.075),
];

/// How fast a turn wedge turns the camera, in degrees a second, and how long it takes to get there.
const TURN: f32 = 150.0;
const EASE: f32 = 0.18;
/// How far round the stick a finger still takes it, against its radius.
const STICK_REACH: f32 = 1.14;
/// Narrower screens than this keep Doge Client's round buttons: the wheel would lie on the hotbar.
const NARROWEST: f32 = 1.25;

/// How the style feels: the player sets it in the H menu.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Feel {
    /// The stick's thumb jumps and runs as it slides onto Jump and Sprint, and moves as it slides
    /// from them onto the stick.
    pub slide: bool,
    /// The aim wedge places, hits and breaks: a tap uses or hits, a hold breaks. Off, a tap uses.
    pub one_thumb: bool,
    /// A finger outside the wheel looks around too, and the stick comes to a finger beside it.
    pub whole_screen: bool,
    /// A rectangle to aim on in the place of the wheel.
    pub pad: bool,
    /// How far a brisk drag across the aim turns the view: 1 is half a turn.
    pub reach: f32,
    /// How softly the view follows the finger, 0 to 1.
    pub smooth: f32,
    /// A slow finger aims finer while the crosshair is on a block in reach. Never on a mob.
    pub brake: bool,
    /// A finger that leaves the aim fast lets the view turn on for a moment.
    pub flick: bool,
    /// A double tap on a turn wedge faces the other way.
    pub round: bool,
    /// Buttons also answer where the player's thumbs keep missing them (`lean`).
    pub learn: bool,
    /// What was learned, for the right hand.
    leans: lean::Leans,
    /// How fast the turn wedges turn.
    pub turn: f32,
    pub size: f32,
    pub opacity: f32,
}
impl Default for Feel {
    fn default() -> Self {
        Self {
            slide: true,
            one_thumb: true,
            whole_screen: false,
            pad: false,
            reach: 1.0,
            smooth: 0.2,
            brake: true,
            flick: true,
            round: true,
            learn: true,
            leans: [[0.0; 2]; Part::COUNT],
            turn: 1.0,
            size: 1.0,
            opacity: 1.0,
        }
    }
}
/// What of [`Feel`] a row of the H menu changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeelRow {
    Pad,
    Aim,
    Smooth,
    Brake,
    Flick,
    Turn,
    Round,
    Slide,
    OneThumb,
    WholeScreen,
    Learn,
    Size,
    Opacity,
}
impl FeelRow {
    pub const ALL: [Self; 13] = [
        Self::Pad,
        Self::Aim,
        Self::Smooth,
        Self::Brake,
        Self::Flick,
        Self::Turn,
        Self::Round,
        Self::Slide,
        Self::OneThumb,
        Self::WholeScreen,
        Self::Learn,
        Self::Size,
        Self::Opacity,
    ];
}
impl Feel {
    /// Flips a switch, or steps a value up or down.
    pub fn change(&mut self, row: FeelRow, up: bool) {
        let step = |v: f32, by: f32, low: f32, high: f32| {
            let v = v + if up { by } else { -by };
            ((v / by).round() * by).clamp(low, high)
        };
        match row {
            FeelRow::Slide => self.slide ^= true,
            FeelRow::OneThumb => self.one_thumb ^= true,
            FeelRow::WholeScreen => self.whole_screen ^= true,
            FeelRow::Pad => self.pad ^= true,
            FeelRow::Aim => self.reach = step(self.reach, 0.1, 0.2, 3.0),
            FeelRow::Smooth => self.smooth = step(self.smooth, 0.1, 0.0, 1.0),
            FeelRow::Brake => self.brake ^= true,
            FeelRow::Flick => self.flick ^= true,
            FeelRow::Round => self.round ^= true,
            FeelRow::Learn => {
                self.learn ^= true;
                if !self.learn {
                    self.forget();
                }
            }
            FeelRow::Turn => self.turn = step(self.turn, 0.25, 0.25, 3.0),
            FeelRow::Size => self.size = step(self.size, 0.05, 0.7, 1.25),
            FeelRow::Opacity => self.opacity = step(self.opacity, 0.1, 0.3, 1.0),
        }
    }
    /// Forgets where the player's thumbs land.
    pub fn forget(&mut self) {
        self.leans = Self::default().leans;
    }
    /// As it may be used, whatever the file it came from says.
    pub fn sane(self) -> Self {
        let whole = Self::default();
        let kept = |v: f32, or: f32, low: f32, high: f32| {
            if v.is_finite() {
                v.clamp(low, high)
            } else {
                or
            }
        };
        Self {
            reach: kept(self.reach, whole.reach, 0.2, 3.0),
            smooth: kept(self.smooth, whole.smooth, 0.0, 1.0),
            turn: kept(self.turn, whole.turn, 0.25, 3.0),
            size: kept(self.size, whole.size, 0.7, 1.25),
            opacity: kept(self.opacity, whole.opacity, 0.3, 1.0),
            leans: lean::sane(self.leans),
            ..self
        }
    }
    /// A switch's state; none for a value.
    pub fn switch(&self, row: FeelRow) -> Option<bool> {
        match row {
            FeelRow::Slide => Some(self.slide),
            FeelRow::OneThumb => Some(self.one_thumb),
            FeelRow::WholeScreen => Some(self.whole_screen),
            FeelRow::Pad => Some(self.pad),
            FeelRow::Brake => Some(self.brake),
            FeelRow::Flick => Some(self.flick),
            FeelRow::Round => Some(self.round),
            FeelRow::Learn => Some(self.learn),
            _ => None,
        }
    }
    /// A value in hundredths.
    pub fn percent(&self, row: FeelRow) -> Option<i32> {
        let v = match row {
            FeelRow::Aim => self.reach,
            FeelRow::Smooth => self.smooth,
            FeelRow::Turn => self.turn,
            FeelRow::Size => self.size,
            FeelRow::Opacity => self.opacity,
            _ => return None,
        };
        Some((v * 100.0).round() as i32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Sprint,
    Jump,
    TurnLeft,
    Aim,
    TurnRight,
    Attack,
    /// The button that opens the small menu.
    Menu,
    Use,
    Shield,
    Sneak,
    Drop,
    Inventory,
    /// The stick, which is no wedge: only its learned place needs a name.
    Stick,
    /// The tab at the top that opens the row of pause, chat and the others.
    Tab,
}
impl Part {
    pub(super) const COUNT: usize = Self::Tab as usize + 1;
    /// The parts whose place can grow towards the thumb.
    const LEARNS: [Self; Self::COUNT - 1] = [
        Self::Sprint,
        Self::Jump,
        Self::TurnLeft,
        Self::Aim,
        Self::TurnRight,
        Self::Attack,
        Self::Menu,
        Self::Use,
        Self::Shield,
        Self::Sneak,
        Self::Drop,
        Self::Inventory,
        Self::Stick,
    ];
    /// The control it presses, if it is one of the layout's.
    pub(super) fn control(self) -> Option<Control> {
        Some(match self {
            Part::Sprint => Control::Sprint,
            Part::Jump => Control::Jump,
            Part::Attack => Control::Attack,
            Part::Use => Control::Use,
            Part::Shield => Control::Shield,
            Part::Sneak => Control::Sneak,
            Part::Inventory => Control::Inventory,
            Part::Stick => Control::Move,
            _ => return None,
        })
    }
}

/// A piece of a ring: middle, inner and outer radius, from one angle to another (clockwise from
/// the right, as the screen's y goes down), in fractions of the surface's height.
#[derive(Clone, Copy)]
struct Wedge {
    at: [f32; 2],
    r: [f32; 2],
    a: [f32; 2],
}
impl Wedge {
    fn has(&self, p: [f32; 2]) -> bool {
        let d = [p[0] - self.at[0], p[1] - self.at[1]];
        let r = d[0].hypot(d[1]);
        let turned = (d[1].atan2(d[0]) - self.a[0]).rem_euclid(TAU);
        (self.r[0]..=self.r[1]).contains(&r) && turned <= self.a[1] - self.a[0]
    }
    /// From the piece to `p`, nothing inside it.
    fn gap(&self, p: [f32; 2]) -> [f32; 2] {
        let d = [p[0] - self.at[0], p[1] - self.at[1]];
        let wide = self.a[1] - self.a[0];
        let turned = (d[1].atan2(d[0]) - self.a[0]).rem_euclid(TAU);
        // Past the end, or before the start: the nearer of the two sides.
        let to = if turned <= wide {
            turned
        } else if turned - wide < TAU - turned {
            wide
        } else {
            0.0
        };
        let (sin, cos) = (self.a[0] + to).sin_cos();
        let along = (d[0] * cos + d[1] * sin).clamp(self.r[0], self.r[1]);
        [d[0] - cos * along, d[1] - sin * along]
    }
    /// The middle of the piece, `along` of the way out.
    fn middle(&self, along: f32) -> [f32; 2] {
        let a = (self.a[0] + self.a[1]) / 2.0;
        let r = self.r[0] + (self.r[1] - self.r[0]) * along;
        [self.at[0] + a.cos() * r, self.at[1] + a.sin() * r]
    }
}

/// Everything the style puts on the screen, in fractions of the height on both axes.
struct Layout {
    stick: [f32; 2],
    stick_r: f32,
    attack: [f32; 2],
    attack_r: f32,
    menu: [f32; 2],
    menu_r: f32,
    tab: [f32; 4],
    /// The rectangle to aim on, in the wheel's place (`Feel::pad`).
    pad: Option<[f32; 4]>,
    /// The rectangle's two turns, a strip along each of its sides.
    strips: Option<[(Part, [f32; 4]); 2]>,
    wedges: Vec<(Part, Wedge)>,
}
impl Layout {
    /// The rectangle `part` is, with the straight touchpad.
    fn rect(&self, part: Part) -> Option<[f32; 4]> {
        if part == Part::Aim {
            return self.pad;
        }
        let strips = self.strips.as_ref()?;
        strips.iter().find(|(p, _)| *p == part).map(|(_, r)| *r)
    }
    /// From where `part` answers to `p`, nothing inside it; none while it doesn't show.
    fn gap(&self, part: Part, p: [f32; 2]) -> Option<[f32; 2]> {
        let round = |c: [f32; 2], r: f32| {
            let d = [p[0] - c[0], p[1] - c[1]];
            let far = d[0].hypot(d[1]);
            d.map(|v| v * (1.0 - r / far.max(r)))
        };
        Some(match part {
            Part::Attack => round(self.attack, self.attack_r * 1.15),
            Part::Menu => round(self.menu, self.menu_r * 1.2),
            Part::Stick => round(self.stick, self.stick_r * STICK_REACH),
            _ if self.rect(part).is_some() => {
                let [x, y, w, h] = self.rect(part)?;
                [p[0] - p[0].clamp(x, x + w), p[1] - p[1].clamp(y, y + h)]
            }
            _ => self.wedges.iter().find(|(p, _)| *p == part)?.1.gap(p),
        })
    }
    /// The aim from edge to edge, in heights.
    fn aim_extent(&self) -> f32 {
        if let Some([_, _, _, h]) = self.pad {
            return h;
        }
        let Some((_, w)) = self.wedges.iter().find(|(p, _)| *p == Part::Aim) else {
            return 0.27;
        };
        let up = |r: f32, a: f32| -a.sin() * r;
        let (a, b) = (up(1.0, w.a[0]), up(1.0, w.a[1]));
        a.max(b) * w.r[1] - a.min(b) * w.r[0]
    }
}

impl TouchControls {
    /// Whether the Arc style draws and answers now: in the world, with a stick, on a screen wide
    /// enough for it.
    pub(super) fn arc(&self) -> bool {
        self.settings.arc_look
            && self.settings.control_style == ControlStyle::Mcpe
            && self.settings.mode != Mode::Dpad
            && self.editor.is_none()
            && !self.inventory_mode
            && !self.in_menu
            && !self.auxiliary_only
            && self.aspect() >= NARROWEST
    }

    /// Whether `control` shows in the Arc style as itself; the others are its wedges.
    pub(super) fn arc_shows(&self, control: Control) -> bool {
        match control {
            Control::Move | Control::Attack | Control::Offhand => true,
            c => Self::auxiliary_control(c) && self.arc_row,
        }
    }

    /// How fast the turn wedges under a finger turn the camera now: degrees a second, right
    /// positive. The caller turns the player by it each frame.
    pub fn turn_rate(&self) -> f32 {
        if !self.arc() {
            return 0.0;
        }
        let rate = |(role, _): &(Role, [f32; 2])| match role {
            Role::Turn { way, since, .. } => {
                way * TURN * (since.elapsed().as_secs_f32() / EASE).min(1.0)
            }
            _ => 0.0,
        };
        self.fingers
            .values()
            .map(rate)
            .sum::<f32>()
            .clamp(-TURN, TURN)
            * self.settings.arc.turn
            * self.settings.sensitivity
            * self.settings.sensitivity_horizontal
    }

    /// What the finger on the aim turns the camera by in a frame that took `dt` seconds, in
    /// degrees with every sensitivity in its middle: right and down positive. `on_block` says that
    /// the crosshair is on a block in reach, and on no mob.
    pub fn aim_turn(&mut self, dt: f32, on_block: bool) -> [f32; 2] {
        if !self.arc() {
            self.motion = motion::Motion::default();
            return [0.0; 2];
        }
        let feel = self.settings.arc;
        let pad = motion::Pad {
            extent: self.arc_layout().aim_extent(),
            reach: feel.reach,
            smooth: feel.smooth,
            on_block: on_block && feel.brake,
        };
        self.motion.step(dt, pad)
    }
    /// Whether a slow finger is aiming, so that what the crosshair is on matters.
    pub fn aims_finer(&self) -> bool {
        self.settings.arc.brake
            && self.arc()
            && self
                .fingers
                .values()
                .any(|(role, _)| matches!(role, Role::Aim { dragged: true, .. }))
    }
    /// Turning round after a double tap on a turn wedge: this frame's degrees, right positive.
    pub fn round_turn(&mut self, dt: f32) -> f32 {
        self.motion.round(dt)
    }
    /// A finger left the aim or a turn wedge.
    pub(super) fn arc_left(&mut self, id: u64) {
        let feel = self.settings.arc;
        match self.fingers.get(&id) {
            Some((
                Role::Aim {
                    dragged: true,
                    committed: false,
                    ..
                },
                _,
            )) if feel.flick => self.motion.flicked(),
            Some(&(
                Role::Turn {
                    way,
                    since,
                    landed: true,
                },
                _,
            )) if feel.round => {
                let held = since.elapsed().as_secs_f32();
                // What `turn_rate` gave in that time.
                let eased = held.min(EASE);
                let turned = TURN
                    * (eased * eased / (2.0 * EASE) + (held - eased))
                    * feel.turn
                    * self.settings.sensitivity
                    * self.settings.sensitivity_horizontal;
                self.motion.tap(way, held, turned);
            }
            _ => {}
        }
    }
    /// Where a finger that landed at `point` presses: there, or in the middle of the part whose
    /// learned place it is in. Learns from it, too.
    pub(super) fn arc_landed(&mut self, point: [f32; 2]) -> [f32; 2] {
        // With the whole screen answering, a finger beside a button already means something.
        let feel = self.settings.arc;
        if !self.arc() || !feel.learn || feel.whole_screen {
            return point;
        }
        let l = self.arc_layout();
        let aspect = self.aspect();
        // Learned for the right hand, and mirrored for the left.
        let hand = if self.settings.left_handed { -1.0 } else { 1.0 };
        let turned = |leans: lean::Leans| leans.map(|[x, y]| [x * hand, y]);
        let p = [point[0] * aspect, point[1]];
        let drawn = self
            .arc_at(point)
            .or_else(|| self.arc_stick(point).map(|_| Part::Stick));
        if drawn.is_none() && self.control_at_point(point) {
            return point;
        }
        let mut leans = turned(feel.leans);
        let learned = drawn
            .is_none()
            .then(|| lean::part_at(&l, &leans, p))
            .flatten();
        self.lesson.landed(&l, &mut leans, p, drawn.or(learned));
        self.settings.arc.leans = turned(leans);
        let Some(part) = learned else {
            return point;
        };
        let middle = match part {
            Part::Stick => l.stick,
            Part::Attack => l.attack,
            Part::Menu => l.menu,
            _ if l.rect(part).is_some() => l
                .rect(part)
                .map_or(p, |[x, y, w, h]| [x + w / 2.0, y + h / 2.0]),
            _ => l
                .wedges
                .iter()
                .find(|(p, _)| *p == part)
                .map_or(p, |(_, w)| w.middle(0.5)),
        };
        [middle[0] / aspect, middle[1]]
    }
    /// Whether the buttons learned something since this was last asked: the caller saves it.
    pub fn take_learned(&mut self) -> bool {
        std::mem::take(&mut self.lesson.fresh)
    }

    fn arc_layout(&self) -> Layout {
        let aspect = self.aspect();
        let place = |c: Control| {
            let p = self.placement(c);
            let size = p.size * self.settings.arc.size.clamp(0.5, 1.5);
            ([p.center[0] * aspect, p.center[1]], size / 2.0)
        };
        let mirrored = self.settings.left_handed;
        // The surface the player keeps clear of the camera, in heights.
        let safe = if self.settings.avoid_cutout {
            self.safe
        } else {
            [0.0; 4]
        };
        let [left, right] = [safe[0] * aspect, aspect - safe[2] * aspect];
        // A group whose drawing reaches `near` towards the edge it stands at, kept on the screen.
        let kept = |[x, y]: [f32; 2], near: f32| {
            let near = near.min((right - left) / 2.0);
            [x.clamp(left + near, right - near), y]
        };
        let (stick, stick_r) = place(Control::Move);
        let mut stick = kept(stick, stick_r * 1.68);
        stick[1] = stick[1].min(1.0 - stick_r);
        let (attack, attack_r) = place(Control::Attack);
        let k = attack_r / 0.083;
        let mut attack = kept(attack, 0.115 * k);
        attack[1] = attack[1].min(1.0 - attack_r);
        let (menu, menu_r) = place(Control::Inventory);
        let m = menu_r / 0.04;
        let menu = kept(menu, 0.075 * m);

        let deg = PI / 180.0;
        let wedge = |at: [f32; 2], r: [f32; 2], a: [f32; 2]| {
            let a = if mirrored {
                [180.0 - a[1], 180.0 - a[0]]
            } else {
                a
            };
            Wedge {
                at,
                r,
                a: a.map(|v| v * deg),
            }
        };
        // Clear of the ring, so the stick's thumb doesn't graze them.
        let over = [stick_r * 1.24, stick_r * 1.92];
        let round = [0.112 * k, 0.325 * k];
        let mut wedges = vec![
            // Sprint is the outer one on both hands.
            (Part::Sprint, wedge(stick, over, [212.0, 268.0])),
            (Part::Jump, wedge(stick, over, [272.0, 328.0])),
        ];
        // The rectangle stands beside the attack button, towards the middle, over the hotbar,
        // with a narrow turn along each side: a finger slides from one to the other.
        let [strip, between] = [0.07 * k, 0.008 * k];
        let pad = self.settings.arc.pad.then(|| {
            let beside = attack_r * 1.3;
            let sides = 2.0 * (strip + between);
            // On a narrow screen it gives way to Jump, over the stick.
            let room = (attack[0] - stick[0]).abs() - beside - over[1] - sides;
            let [w, h] = [(0.42 * k).min(room).max(0.2 * k), 0.36 * k];
            let all = w + sides;
            let x = if attack[0] > aspect / 2.0 {
                attack[0] - beside - all
            } else {
                attack[0] + beside
            };
            let x = x.clamp(left, (right - all).max(left));
            let y = (attack[1] + 0.022).min(0.9) - h;
            [x + sides / 2.0, y.max(0.02), w, h]
        });
        let strips = pad.map(|[x, y, w, h]| {
            [
                (Part::TurnLeft, [x - between - strip, y, strip, h]),
                (Part::TurnRight, [x + w + between, y, strip, h]),
            ]
        });
        if pad.is_none() {
            wedges.extend([
                (Part::TurnLeft, wedge(attack, round, [165.0, 201.5])),
                (Part::Aim, wedge(attack, round, [203.5, 254.0])),
                (Part::TurnRight, wedge(attack, round, [256.0, 288.0])),
            ]);
        }
        if mirrored && pad.is_none() {
            // The stick is at the right, so its wedges and the turns change sides, not meaning.
            wedges[2].0 = Part::TurnRight;
            wedges[4].0 = Part::TurnLeft;
        }
        if self.arc_menu {
            let mut parts = vec![Part::Use];
            if self.shield_available && self.settings.shield_button {
                parts.push(Part::Shield);
            }
            parts.extend([Part::Sneak, Part::Drop, Part::Inventory]);
            // From straight up, a little past it, round the side of the screen's middle.
            let step = 184.0 / parts.len() as f32;
            for (i, part) in parts.into_iter().enumerate() {
                let to = 294.0 - i as f32 * step;
                let r = [0.056 * m, 0.17 * m];
                wedges.push((part, wedge(menu, r, [to - step + 1.0, to - 1.0])));
            }
        }
        let tab_x = if mirrored { 0.105 } else { 0.895 } * aspect;
        let tab_x = tab_x.clamp(left + 0.14, right - 0.14);
        Layout {
            stick,
            stick_r,
            attack,
            attack_r,
            menu,
            menu_r,
            tab: [tab_x - 0.13, 0.0, 0.26, 0.075],
            pad,
            strips,
            wedges,
        }
    }

    /// The stick's middle, for a finger that lands on it.
    pub(super) fn arc_stick(&self, point: [f32; 2]) -> Option<[f32; 2]> {
        let l = self.arc_layout();
        let p = [point[0] * self.aspect() - l.stick[0], point[1] - l.stick[1]];
        (p[0].hypot(p[1]) <= l.stick_r * STICK_REACH)
            .then(|| [l.stick[0] / self.aspect(), l.stick[1]])
    }

    /// What of the style is at `point`, the stick aside.
    pub(super) fn arc_at(&self, point: [f32; 2]) -> Option<Part> {
        if !self.arc() {
            return None;
        }
        let l = self.arc_layout();
        let p = [point[0] * self.aspect(), point[1]];
        let within = |c: [f32; 2], r: f32| (p[0] - c[0]).hypot(p[1] - c[1]) <= r;
        // The round buttons first, a little larger than they look: a wedge begins past them.
        if within(l.attack, l.attack_r * 1.15) {
            return Some(Part::Attack);
        }
        if within(l.menu, l.menu_r * 1.2) {
            return Some(Part::Menu);
        }
        if super::layout::contains(l.tab, p) {
            return Some(Part::Tab);
        }
        for part in [Part::Aim, Part::TurnLeft, Part::TurnRight] {
            if l.rect(part).is_some_and(|r| super::layout::contains(r, p)) {
                return Some(part);
            }
        }
        l.wedges
            .iter()
            .find(|(_, w)| w.has(p))
            .map(|(part, _)| *part)
    }

    /// What the stick's finger slid onto: Sprint or Jump.
    pub(super) fn arc_slid(&self, point: [f32; 2]) -> Option<Part> {
        (self.arc() && self.settings.arc.slide)
            .then(|| self.arc_at(point))
            .flatten()
            .filter(|p| matches!(p, Part::Sprint | Part::Jump))
    }

    /// A finger landed on `part`, which is none of the layout's own controls.
    pub(super) fn arc_press(&mut self, part: Part) -> Role {
        match part {
            Part::TurnLeft | Part::TurnRight => {
                let way = if part == Part::TurnLeft { -1.0 } else { 1.0 };
                if self.settings.arc.round && self.motion.again(way) {
                    return Role::Ignore;
                }
                Role::Turn {
                    way,
                    since: Instant::now(),
                    landed: true,
                }
            }
            Part::Aim => Role::Aim {
                start: [0.0; 2],
                since: Instant::now(),
                dragged: false,
                committed: false,
                held_use: self.hold_uses_item,
            },
            Part::Menu => {
                self.clicked = true;
                self.arc_menu ^= true;
                Role::Ignore
            }
            Part::Tab => {
                self.clicked = true;
                self.arc_row ^= true;
                Role::Ignore
            }
            Part::Drop => {
                self.clicked = true;
                for down in [true, false] {
                    self.custom_events.push(("action:key.drop".into(), down));
                }
                Role::Ignore
            }
            _ => Role::Ignore,
        }
    }

    /// Draws the style; false without the Doge UI pack, whose icons it uses.
    pub(super) fn draw_arc(&self, b: &mut HudBatch, a: &HudAtlas, opacity: f32) -> bool {
        if a.gui_rect("doge/touch/drop").is_none() {
            return false;
        }
        let l = self.arc_layout();
        let h = b.height;
        let opacity = opacity * self.settings.arc.opacity.clamp(0.1, 1.0);
        let Some(white) = a.sprites.get("sunrise/white") else {
            return false;
        };
        let white = [(white.u0 + white.u1) / 2.0, (white.v0 + white.v1) / 2.0];
        let mut pen = Pen {
            b,
            a,
            h,
            opacity,
            white,
        };
        let touched = |part: Part| {
            self.fingers.values().any(|(role, point)| match role {
                Role::Turn { way, .. } => {
                    part == if *way < 0.0 {
                        Part::TurnLeft
                    } else {
                        Part::TurnRight
                    }
                }
                Role::Aim { .. } => part == Part::Aim,
                Role::Move(_) => self.arc_slid(*point) == Some(part),
                Role::Shield => part == Part::Shield,
                Role::Button(button) => part
                    .control()
                    .is_some_and(|c| c != Control::Shield && Self::button(c) == Some(*button)),
                Role::Ignore => self.arc_at(*point) == Some(part),
                _ => false,
            })
        };
        let state = self.state();
        for (part, w) in &l.wedges {
            let on = match part {
                Part::Sprint => self.sprinting || self.sprint_latched || self.run_locked,
                Part::Sneak => self.sneaking,
                Part::Use => state.triggers[0] > 0.0,
                // The wedge the right thumb rests on stands out from its neighbours.
                Part::Aim => true,
                _ => false,
            };
            pen.wedge(w, touched(*part), on);
            let ink = if touched(*part) { DARK } else { ICE };
            match part {
                Part::TurnLeft | Part::TurnRight => {
                    let way = if *part == Part::TurnLeft { -1.0 } else { 1.0 };
                    let at = w.middle(0.5);
                    for i in 0..3 {
                        let x = at[0] + way * (i as f32 - 1.0) * 0.022;
                        let faint = 0.45 + 0.275 * i as f32;
                        pen.chevron([x, at[1] - 0.012], [way, 0.0], 0.013, fade(ink, faint));
                    }
                    pen.label("starling.touch.turn", [at[0], at[1] + 0.03], ink);
                }
                Part::Aim => {
                    let at = w.middle(0.52);
                    let r = 0.034 * l.attack_r / 0.083;
                    pen.circle(at, r, fade(ink, 0.30), fade(ink, 1.0));
                    pen.cross(at, [r * 0.25, r * 0.75], ink);
                    pen.label("starling.touch.aim", w.middle(0.87), ink);
                }
                _ => {
                    let size = match part {
                        Part::Sprint | Part::Jump => 0.056 * l.stick_r / 0.126,
                        _ => 0.040 * l.menu_r / 0.04,
                    };
                    pen.icon(self.arc_icon(*part), w.middle(0.52), size, ink);
                }
            }
        }
        if let Some(pad) = l.pad {
            let held = touched(Part::Aim);
            pen.pad(pad, held, true);
            let ink = if held { DARK } else { ICE };
            let [x, y, w, h] = pad;
            let at = [x + w / 2.0, y + h / 2.0];
            let r = 0.034 * h / 0.36;
            pen.circle(at, r, fade(ink, 0.30), fade(ink, 1.0));
            pen.cross(at, [r * 0.25, r * 0.75], ink);
            pen.label("starling.touch.aim", [at[0], y + 0.03], ink);
        }
        for (part, strip) in l.strips.iter().flatten() {
            let held = touched(*part);
            pen.pad(*strip, held, false);
            let ink = if held { DARK } else { ICE };
            let way = if *part == Part::TurnLeft { -1.0 } else { 1.0 };
            let [x, y, w, h] = *strip;
            for i in 0..2 {
                let at = x + w / 2.0 + way * (i as f32 * 0.018 - 0.002);
                let faint = 0.6 + 0.4 * i as f32;
                pen.chevron([at, y + h / 2.0], [way, 0.0], 0.013, fade(ink, faint));
            }
        }
        // Attack: the crosshair in its ring.
        let held = touched(Part::Attack);
        let ink = if held { DARK } else { ICE };
        let fill = if held { LIT } else { GLASS };
        pen.circle(l.attack, l.attack_r, fill, MINT);
        pen.ring(l.attack, l.attack_r * 0.42, ink);
        pen.cross(l.attack, [0.0, l.attack_r * 0.14], ink);
        pen.cross(l.attack, [l.attack_r * 0.30, l.attack_r * 0.62], ink);
        // The small menu's button: plus while closed, minus while open.
        let held = touched(Part::Menu);
        let ink = if held { DARK } else { ICE };
        pen.circle(l.menu, l.menu_r, if held { LIT } else { GLASS }, EDGE);
        let arm = l.menu_r * 0.42;
        pen.line(
            [l.menu[0] - arm, l.menu[1]],
            [l.menu[0] + arm, l.menu[1]],
            ink,
        );
        if !self.arc_menu {
            pen.line(
                [l.menu[0], l.menu[1] - arm],
                [l.menu[0], l.menu[1] + arm],
                ink,
            );
        }
        // The tab: an arrow down to open its row, up to close it.
        let [x, y, w, th] = l.tab;
        let slant = 0.03;
        let corners = [
            [x, y - 0.01],
            [x + w, y - 0.01],
            [x + w - slant, y + th * 0.78],
            [x + slant, y + th * 0.78],
        ];
        pen.shape(&corners, if touched(Part::Tab) { LIT } else { GLASS }, EDGE);
        let way = if self.arc_row { -1.0 } else { 1.0 };
        let ink = if touched(Part::Tab) { DARK } else { ICE };
        pen.chevron([x + w / 2.0, y + th * 0.37], [0.0, way], 0.016, ink);
        self.draw_arc_stick(&mut pen, &l);
        true
    }

    fn draw_arc_stick(&self, pen: &mut Pen, l: &Layout) {
        let raw = self.raw_stick();
        let at = self
            .move_anchor()
            .map_or(l.stick, |p| [p[0] * self.aspect(), p[1]]);
        let running = self.run_locked || self.sprinting && raw.is_some();
        pen.circle(at, l.stick_r, GLASS, if running { MINT } else { EDGE });
        for way in [[0.0, -1.0], [0.0, 1.0], [-1.0, 0.0], [1.0, 0.0]] {
            let far = l.stick_r * 0.76;
            let tip = [at[0] + way[0] * far, at[1] + way[1] * far];
            pen.chevron(tip, way, 0.013, fade(ICE, 0.75));
        }
        let v = raw.unwrap_or(if self.run_locked {
            [0.0, 1.0]
        } else {
            [0.0; 2]
        });
        let length = v[0].hypot(v[1]).max(1.0);
        let reach = l.stick_r * 0.58;
        let knob = [at[0] + v[0] / length * reach, at[1] - v[1] / length * reach];
        let fill = if raw.is_some() { LIT } else { KNOB };
        pen.circle(knob, l.stick_r * 0.40, fill, ICE);
    }

    fn arc_icon(&self, part: Part) -> &'static str {
        let lifted = self.swimming || self.vertical_movement;
        match part {
            Part::Sprint => "doge/touch/run_man",
            Part::Jump if lifted => "doge/touch/rise",
            Part::Jump => "doge/touch/up",
            Part::Sneak if lifted => "doge/touch/sink",
            Part::Sneak if self.mounted => "doge/touch/leave",
            Part::Sneak => "doge/touch/sneak",
            Part::Use => "doge/touch/use",
            Part::Shield => "doge/touch/shield",
            Part::Drop => "doge/touch/drop",
            _ => "doge/touch/inventory",
        }
    }
}

type Ink = [u8; 4];
const GLASS: Ink = [12, 24, 32, 150];
const PICKED: Ink = [24, 92, 112, 150];
const LIT: Ink = [150, 232, 245, 225];
const KNOB: Ink = [150, 205, 218, 150];
const EDGE: Ink = [128, 214, 232, 150];
const ICE: Ink = [214, 244, 250, 255];
const MINT: Ink = [92, 232, 190, 255];
const DARK: Ink = [8, 34, 44, 255];

fn fade([r, g, b, a]: Ink, by: f32) -> Ink {
    [r, g, b, (f32::from(a) * by).round() as u8]
}

/// Draws in fractions of the surface's height.
struct Pen<'a> {
    b: &'a mut HudBatch,
    a: &'a HudAtlas,
    h: f32,
    opacity: f32,
    /// The plain white texel every shape samples.
    white: [f32; 2],
}

/// Everything a drawn shape depends on: which one, the pen, then its own numbers.
type ShapeKey = [u32; 16];
/// The shapes held at once: the whole style is about 25, and a moving thumb adds one a frame.
const KEPT_SHAPES: usize = 160;
thread_local! {
    /// The vertices of the shapes drawn lately. Nearly all stay as they are from frame to frame.
    static SHAPES: std::cell::RefCell<std::collections::HashMap<ShapeKey, Box<[HudVertex]>>> =
        std::cell::RefCell::default();
}
impl Pen<'_> {
    fn color(&self, [r, g, b, a]: Ink, by: f32) -> u32 {
        rgba(r, g, b, (f32::from(a) * self.opacity * by).round() as u8)
    }
    /// One pixel of the screen.
    fn pixel(&self) -> f32 {
        1.0 / (self.b.scale * self.h)
    }
    /// Draws what `draw` does, or what it did the last time with the same `kind` and `numbers`,
    /// which must be all that it depends on besides the pen.
    fn kept(&mut self, kind: u32, numbers: &[f32], inks: [Ink; 2], draw: impl FnOnce(&mut Self)) {
        let pen = [
            self.h,
            self.b.scale,
            self.opacity,
            self.white[0],
            self.white[1],
        ];
        let mut key: ShapeKey = [0; 16];
        key[0] = kind;
        key[1..6].copy_from_slice(&pen.map(f32::to_bits));
        key[6..8].copy_from_slice(&inks.map(u32::from_le_bytes));
        for (to, v) in key[8..].iter_mut().zip(numbers) {
            *to = v.to_bits();
        }
        debug_assert!(numbers.len() <= 8);
        let start = self.b.vertices.len();
        let found = SHAPES.with_borrow(|shapes| {
            shapes
                .get(&key)
                .map(|kept| self.b.vertices.extend_from_slice(kept))
                .is_some()
        });
        if found {
            return;
        }
        draw(self);
        let drawn = self.b.vertices[start..].into();
        SHAPES.with_borrow_mut(|shapes| {
            if shapes.len() >= KEPT_SHAPES {
                shapes.clear();
            }
            shapes.insert(key, drawn);
        });
    }
    /// The angle a straight piece may span on a circle of radius `r` and stay within a quarter
    /// of a pixel of it.
    fn span(&self, r: f32) -> f32 {
        2.0 * (1.0 - 0.25 / (r / self.pixel()).max(1.0)).acos()
    }
    /// A quad whose corners are as opaque as `by` says.
    fn quad(&mut self, p: [[f32; 2]; 4], by: [f32; 4], ink: Ink) {
        let start = self.b.vertices.len();
        let h = self.h;
        self.b
            .quad(p.map(|p| p.map(|v| v * h)), [self.white; 4], u32::MAX);
        for (vertex, corner) in self.b.vertices[start..].iter_mut().zip([0, 1, 2, 0, 2, 3]) {
            let [r, g, b, a] = ink;
            let a = f32::from(a) * self.opacity * by[corner];
            vertex.color = rgba(r, g, b, a.round() as u8);
        }
    }
    /// A line along `points`, `wide` pixels thick, fading over a pixel at both sides.
    fn stroke(&mut self, points: &[[f32; 2]], closed: bool, wide: f32, ink: Ink) {
        let n = points.len();
        if n < 2 {
            return;
        }
        let px = self.pixel();
        let half = wide * px / 2.0;
        let rows = [-half - px, -half, half, half + px];
        let across = |i: usize| {
            let (before, after) = if closed {
                (points[(i + n - 1) % n], points[(i + 1) % n])
            } else {
                (points[i.saturating_sub(1)], points[(i + 1).min(n - 1)])
            };
            let unit = |p: [f32; 2], q: [f32; 2]| {
                let d = [q[0] - p[0], q[1] - p[1]];
                let l = d[0].hypot(d[1]).max(1e-6);
                [d[0] / l, d[1] / l]
            };
            let (u, v) = (unit(before, points[i]), unit(points[i], after));
            let normal = |d: [f32; 2]| [-d[1], d[0]];
            let (u, v) = if before == points[i] {
                (v, v)
            } else if after == points[i] {
                (u, u)
            } else {
                (u, v)
            };
            let m = [u[0] + v[0], u[1] + v[1]];
            let l = m[0].hypot(m[1]).max(1e-6);
            let m = normal([m[0] / l, m[1] / l]);
            // As thick at a corner as along the line, up to a sharp one.
            let long = 1.0 / (m[0] * normal(u)[0] + m[1] * normal(u)[1]).max(0.5);
            rows.map(|r| {
                let r = r * long;
                [points[i][0] + m[0] * r, points[i][1] + m[1] * r]
            })
        };
        let columns: Vec<_> = (0..n).map(across).collect();
        for i in 0..if closed { n } else { n - 1 } {
            let (p, q) = (columns[i], columns[(i + 1) % n]);
            for (row, by) in [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0]].into_iter().enumerate() {
                self.quad(
                    [p[row], q[row], q[row + 1], p[row + 1]],
                    [by[0], by[0], by[1], by[1]],
                    ink,
                );
            }
        }
    }
    fn line(&mut self, p: [f32; 2], q: [f32; 2], ink: Ink) {
        let wide = (self.h * self.b.scale * 0.0042).max(2.0);
        self.stroke(&[p, q], false, wide, ink);
    }
    /// The edge's thickness in pixels.
    fn edge(&self) -> f32 {
        (self.h * self.b.scale * 0.0026).max(1.5)
    }
    fn round(&self, c: [f32; 2], r: f32) -> Vec<[f32; 2]> {
        // Even: `shape` takes the points two by two.
        let n = 2 * (TAU / self.span(r) / 2.0).ceil().clamp(6.0, 40.0) as usize;
        (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * TAU;
                [c[0] + a.cos() * r, c[1] + a.sin() * r]
            })
            .collect()
    }
    fn ring(&mut self, c: [f32; 2], r: f32, ink: Ink) {
        self.kept(1, &[c[0], c[1], r], [ink; 2], |pen| {
            let edge = pen.edge();
            pen.stroke(&pen.round(c, r), true, edge, ink);
        });
    }
    fn circle(&mut self, c: [f32; 2], r: f32, fill: Ink, edge: Ink) {
        self.kept(2, &[c[0], c[1], r], [fill, edge], |pen| {
            let points = pen.round(c, r);
            pen.shape(&points, fill, edge);
        });
    }
    /// A filled shape without hollows, and its edge.
    fn shape(&mut self, points: &[[f32; 2]], fill: Ink, edge: Ink) {
        let n = points.len();
        for i in (1..n - 1).step_by(2) {
            let last = points[(i + 2).min(n - 1)];
            self.quad([points[0], points[i], points[i + 1], last], [1.0; 4], fill);
        }
        let wide = self.edge();
        self.stroke(points, true, wide, edge);
    }
    /// A rectangle of the straight touchpad; the one to aim on stands out.
    fn pad(&mut self, [x, y, w, h]: [f32; 4], touched: bool, aim: bool) {
        let (fill, edge) = if touched {
            (LIT, ICE)
        } else if aim {
            (PICKED, fade(EDGE, 1.6))
        } else {
            (GLASS, EDGE)
        };
        self.kept(4, &[x, y, w, h], [fill, edge], |pen| {
            let r = 0.018_f32.min(w / 2.0).min(h / 2.0);
            let corners = [
                [x + w - r, y + r],
                [x + w - r, y + h - r],
                [x + r, y + h - r],
                [x + r, y + r],
            ];
            let mut points = Vec::with_capacity(24);
            for (i, c) in corners.into_iter().enumerate() {
                for j in 0..6 {
                    let a = (i as f32 - 1.0 + j as f32 / 5.0) * PI / 2.0;
                    points.push([c[0] + a.cos() * r, c[1] + a.sin() * r]);
                }
            }
            pen.shape(&points, fill, edge);
        });
    }
    /// A piece of a ring with rounded corners.
    fn wedge(&mut self, w: &Wedge, touched: bool, on: bool) {
        let (fill, edge) = if touched {
            (LIT, ICE)
        } else if on {
            (PICKED, fade(EDGE, 1.6))
        } else {
            (GLASS, EDGE)
        };
        let wide = if on || touched { 1.4 } else { 1.0 };
        let numbers = [w.at[0], w.at[1], w.r[0], w.r[1], w.a[0], w.a[1], wide];
        self.kept(3, &numbers, [fill, edge], |pen| {
            pen.wedge_shape(w, fill, edge, wide);
        });
    }
    fn wedge_shape(&mut self, w: &Wedge, fill: Ink, edge: Ink, wide: f32) {
        let [inner, outer] = w.r;
        let corner = ((outer - inner) * 0.16).min(0.018);
        let mut angles = Vec::new();
        // Close together where the corners turn.
        let bend = corner / inner * 1.02;
        let steps = [0.0, 0.03, 0.10, 0.22, 0.40, 0.65, 1.0];
        angles.extend(steps.iter().map(|s| w.a[0] + s * bend));
        let [from, to] = [w.a[0] + bend, w.a[1] - bend];
        let n = ((to - from) / self.span(outer)).ceil().clamp(2.0, 24.0) as usize;
        angles.extend((1..n).map(|i| from + (to - from) * i as f32 / n as f32));
        angles.extend(steps.iter().rev().map(|s| w.a[1] - s * bend));
        let rows: Vec<[[f32; 2]; 2]> = angles
            .iter()
            .map(|&t| {
                let side = (t - w.a[0]).min(w.a[1] - t).max(0.0);
                let cut = |r: f32| {
                    let d = (corner - side * r).max(0.0);
                    corner - (corner * corner - d * d).max(0.0).sqrt()
                };
                let at = |r: f32| [w.at[0] + t.cos() * r, w.at[1] + t.sin() * r];
                [at(inner + cut(inner)), at(outer - cut(outer))]
            })
            .collect();
        for pair in rows.windows(2) {
            let ([p, q], [r, s]) = (pair[0], pair[1]);
            self.quad([p, q, s, r], [1.0; 4], fill);
        }
        let path: Vec<_> = rows
            .iter()
            .map(|r| r[1])
            .chain(rows.iter().rev().map(|r| r[0]))
            .collect();
        self.stroke(&path, true, self.edge() * wide, edge);
    }
    /// An arrow head pointing `way`, its tip at `at`.
    fn chevron(&mut self, at: [f32; 2], way: [f32; 2], size: f32, ink: Ink) {
        let end = |side: f32| {
            [
                at[0] - way[0] * size * 0.7 + way[1] * side * size,
                at[1] - way[1] * size * 0.7 + way[0] * side * size,
            ]
        };
        let wide = (self.h * self.b.scale * 0.0042).max(2.0);
        self.stroke(&[end(-1.0), at, end(1.0)], false, wide, ink);
    }
    /// Four arms from `from` to `to` away from `c`.
    fn cross(&mut self, c: [f32; 2], [from, to]: [f32; 2], ink: Ink) {
        for d in [[0.0, -1.0], [0.0, 1.0], [-1.0, 0.0], [1.0, 0.0]] {
            let at = |r: f32| [c[0] + d[0] * r, c[1] + d[1] * r];
            self.line(at(from), at(to), ink);
        }
    }
    fn icon(&mut self, name: &str, c: [f32; 2], size: f32, ink: Ink) {
        let color = self.color(ink, 1.0);
        let [x, y] = [(c[0] - size / 2.0) * self.h, (c[1] - size / 2.0) * self.h];
        let size = size * self.h;
        self.b.sprite_scaled(self.a, name, x, y, size, size, color);
    }
    fn label(&mut self, key: &str, c: [f32; 2], ink: Ink) {
        let text = crate::lang::get(key);
        // Whole pixels to a letter's: blurred otherwise.
        let scale = (self.h * self.b.scale * 0.0026).round().max(1.0) / self.b.scale;
        let start = self.b.vertices.len();
        let [x, y] = c.map(|v| v * self.h);
        let width = HudBatch::text_width(self.a, &text);
        let color = self.color(ink, 1.0);
        self.b
            .text(self.a, &text, x - width / 2.0, y - 4.0, color, false);
        self.b.scale_since(start, x, y, scale, scale);
    }
}

/// A placement of the style's, on top of Doge Client's own.
pub(super) fn placed(control: Control, doge: Placement) -> Placement {
    PLACES
        .iter()
        .find(|(c, ..)| *c == control)
        .map_or(doge, |&(_, center, size)| Placement {
            center,
            size,
            ..doge
        })
}

#[cfg(test)]
mod tests;
