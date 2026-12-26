//! Fetch, to pass the time while the game is set up (mod.rs), seen from above: a meadow over the
//! whole screen and a doge sitting at its near edge. Tap the grass and a bone flies there; the doge
//! runs for it, picks it up and brings it back, now and then with something else it dug up. A tap
//! on the doge pets it. What to do is written until the first bone is back. Its sounds are made
//! here, soft: the game's own are part of what is being set up.
use std::cell::Cell;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use sunrise_client::ui_theme::{Face, Ui, color};

/// The meadow's pixel art: one cell, in dp, and its shades, darkest first.
const CELL: f32 = 12.0;
const GRASS: [u32; 4] = [
    color::hex(0x4d7f2e, 255),
    color::hex(0x5a9236, 255),
    color::hex(0x67a33e, 255),
    color::hex(0x7ab64b, 255),
];
const PETALS: [u32; 3] = [
    color::hex(0xffd84a, 255),
    color::hex(0xfff1d6, 255),
    color::hex(0xf28f3b, 255),
];
const SHADOW: u32 = color::hex(0x16260c, 80);
const DUST: u32 = color::hex(0xd9c48f, 255);
/// The words the doge thinks, in the client's own colours.
const WORDS: [u32; 4] = [
    color::hex(0xffd84a, 255),
    color::hex(0xfff1d6, 255),
    color::hex(0x8fe3ff, 255),
    color::hex(0xffa3c4, 255),
];

/// How long the bone flies, how long after the throw the doge is off, and how long it takes to
/// pick the bone up and to be thanked for it.
const FLIGHT: f32 = 0.7;
const START: f32 = 0.35;
const SNIFF: f32 = 0.4;
const THANKS: f32 = 1.3;
/// How fast it runs, in dp a second: out, and back with its mouth full.
const RUN: f32 = 380.0;
const TROT: f32 = 300.0;
/// How long a line stays written, and a thought in the air.
const SAID: Duration = Duration::from_millis(2000);
const THOUGHT: f32 = 1.4;

/// What it may dig up beside the bone, and how often in a hundred throws; mostly nothing.
const FINDS: [&str; 6] = ["stick", "old_boot", "name_tag", "gold", "diamond", "book"];
const FIND_CHANCE: f32 = 0.22;
const THOUGHTS: [&str; 6] = [
    "wow",
    "much bone",
    "such throw",
    "very fetch",
    "so speed",
    "many grass",
];

/// Our own doge (the icon's), pixel art. Sitting, from the front; running, from the side, facing
/// right: the body once and the legs' two beats under it.
const SITTING: [&str; 18] = [
    "..oo........oo..",
    ".oDDo......oDDo.",
    ".oDPDo....oDPDo.",
    ".oDDDDooooDDDDo.",
    ".oDDDDDDDDDDDDo.",
    "oDDLLDDDDDDLLDDo",
    "oDDWKLDDDDLWKDDo",
    "oDDKKLLLLLLKKDDo",
    "oDLLLLKKKKLLLLDo",
    "oLLLLLLKKLLLLLLo",
    ".oLLLKLKKLKLLLo.",
    ".oLLLLKLLKLLLLo.",
    "..oCCCCCCCCCCo..",
    "..oDDLLGGLLDDo..",
    ".oDDLLLGGLLLDDo.",
    ".oDDLLLLLLLLDDo.",
    ".oDLLoLLLLoLLDo.",
    ".oooooooooooooo.",
];
const BODY: [&str; 12] = [
    "..oooo........o...o...",
    ".oDDDDo......oDo.oDo..",
    ".oDLLDo......oDDoDDo..",
    ".oDLDo......oDDDDDDDo.",
    "..oDDo......oDDDKWDDo.",
    "..oDDoooooooDDDLKKLDDo",
    "..oDDDDDDDDDDDDLLLLKKo",
    "..oDDDDDDDDDDDDLLLLLLo",
    "..oDDDDDDDDDDCCCLLLLo.",
    "..oDDDDDDDDDDDCGCooo..",
    "..oDDDLLLLLLDDDLLo....",
    "..oDDoLLLLLLoDDLo.....",
];
const LEGS: [[&str; 4]; 2] = [
    [
        "..oDDoooooooooDDo.....",
        "..oDo.oDo.oDo.oDo.....",
        "..oLo.oLo.oLo.oLo.....",
        "..ooo.ooo.ooo.ooo.....",
    ],
    [
        ".oDDoo.ooooo.ooDDo....",
        "oDDooDo.....oDooDDo...",
        "oLo..oLo...oLo..oLo...",
        "oo....oo...oo....oo...",
    ],
];
const BONE: [&str; 7] = [
    ".oo.......oo.",
    "oBBo.....oBBo",
    "oBBBoooooBBBo",
    ".oBBBBBBBBBo.",
    "oBBBoooooBBBo",
    "oSSo.....oSSo",
    ".oo.......oo.",
];
const HOUSE: [&str; 15] = [
    ".........oo.........",
    ".......ooYYoo.......",
    ".....ooYYYYYYoo.....",
    "...ooYYYYYYYYYYoo...",
    ".ooYYYYYYYYYYYYYYoo.",
    "oYYYYYYYYYYYYYYYYYYo",
    "oooooooooooooooooooo",
    ".oRRRRRooooooRRRRRo.",
    ".oRRRRoKKKKKKoRRRRo.",
    ".oRrrroKKKKKKorrrRo.",
    ".oRRRRoKKKKKKoRRRRo.",
    ".oRrrroKKKKKKorrrRo.",
    ".oRRRRoKKKKKKoRRRRo.",
    ".oRRRRoKKKKKKoRRRRo.",
    ".oooooooooooooooooo.",
];
const HEART: [&str; 6] = [
    ".HH.HH.", "HHHHHHH", "HHHHHHH", ".HHHHH.", "..HHH..", "...H...",
];
/// The doge's cell, in dp.
const DOGE: f32 = 4.0;

/// What the game of fetch sounds like; the build screen's mining (build_mining.rs) borrows some.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::game) enum Sound {
    /// The bone thrown.
    Cast,
    /// The bone on the grass.
    Plop,
    /// A paw on the ground.
    Blip,
    /// The doge says so.
    Bark,
    /// Brought back.
    Catch,
}

/// The samples' rate.
pub(in crate::game) const RATE: u32 = 22_050;

impl Sound {
    /// Mono samples at `RATE`, made once.
    pub(in crate::game) fn samples(self) -> Arc<Vec<f32>> {
        static MADE: [OnceLock<Arc<Vec<f32>>>; 5] = [const { OnceLock::new() }; 5];
        MADE[self as usize]
            .get_or_init(|| Arc::new(self.make()))
            .clone()
    }

    fn make(self) -> Vec<f32> {
        let rate = RATE as f32;
        let mut seed = 0x2f6b_4e1du32;
        let mut noise = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f32 / u32::MAX as f32 * 2.0 - 1.0
        };
        let (seconds, mut low, mut phase) = (
            match self {
                Sound::Cast => 0.28,
                Sound::Plop => 0.14,
                Sound::Blip => 0.07,
                Sound::Bark => 0.2,
                Sound::Catch => 0.3,
            },
            0.0f32,
            0.0f32,
        );
        let n = (seconds * rate) as usize;
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let t = i as f32 / rate;
            let k = t / seconds;
            let sample = match self {
                // Air rushing past: softened noise, up and down.
                Sound::Cast => {
                    low += (noise() - low) * (0.08 + 0.25 * k);
                    low * (std::f32::consts::PI * k).sin() * 0.9
                }
                // A drop into water: a tone falling fast.
                Sound::Plop => {
                    phase += (520.0 - 340.0 * k) / rate;
                    (phase * std::f32::consts::TAU).sin() * (-t * 32.0).exp() * 0.7
                }
                Sound::Blip => {
                    phase += (700.0 + 700.0 * k) / rate;
                    (phase * std::f32::consts::TAU).sin()
                        * (std::f32::consts::PI * k).sin().powi(2)
                        * 0.35
                }
                // A small dog's "arf": a voice of a few harmonics, up a little and then down, with
                // breath in it.
                Sound::Bark => {
                    let f = 430.0 + 260.0 * (std::f32::consts::PI * (k * 1.25).min(1.0)).sin();
                    phase += f / rate;
                    low += (noise() - low) * 0.35;
                    let voice = (1..=4)
                        .map(|n| (phase * n as f32 * std::f32::consts::TAU).sin() / n as f32)
                        .sum::<f32>();
                    (voice * 0.36 + low * 0.3) * (t / 0.008).min(1.0) * (-t * 17.0).exp()
                }
                // A pop, then a short bright ring.
                Sound::Catch => {
                    let f = if t < 0.08 { 600.0 + 7500.0 * t } else { 980.0 };
                    phase += f / rate;
                    (phase * std::f32::consts::TAU).sin()
                        * (t / 0.01).min(1.0)
                        * (-t * 9.0).exp()
                        * 0.5
                }
            };
            out.push(sample);
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Waiting for a throw.
    Sitting,
    /// The bone flies to `to` (dp) and the doge goes after it.
    Fetching { to: [f32; 2] },
    /// Over the bone, picking it up.
    Sniffing { to: [f32; 2] },
    /// On its way back with it.
    Bringing { from: [f32; 2] },
    /// Back: the bone is in your hand.
    Thanked,
}

/// A word in the air, where and when it came.
struct Thought {
    text: &'static str,
    at: [f32; 2],
    ink: u32,
    since: Instant,
}

pub(in crate::game) struct Fetch {
    phase: Phase,
    /// When the phase began.
    since: Instant,
    /// The screen the last frame drew on (dp): the doge sits by its lower edge.
    screen: Cell<[f32; 2]>,
    brought: u32,
    said: Option<(String, Instant)>,
    thoughts: Vec<Thought>,
    petted: Option<Instant>,
    seed: u64,
    /// When it began, for the wind.
    started: Instant,
    /// Sounds to play, and when a paw last touched the ground.
    sounds: Vec<Sound>,
    step: Instant,
}

impl Default for Fetch {
    fn default() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64)
            | 1;
        Self {
            phase: Phase::Sitting,
            since: Instant::now(),
            screen: Cell::new([800.0, 360.0]),
            brought: 0,
            said: None,
            thoughts: Vec::new(),
            petted: None,
            seed,
            started: Instant::now(),
            sounds: Vec::new(),
            step: Instant::now(),
        }
    }
}

/// 0..1 for a cell, the same every frame.
fn grain(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    (h & 0xffff) as f32 / 65535.0
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn between(a: [f32; 2], b: [f32; 2], k: f32) -> [f32; 2] {
    let k = k.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

fn tr(key: &str) -> String {
    sunrise_client::lang::get(&format!("starling.account.setup.fetch.{key}"))
}

impl Fetch {
    /// 0..1, xorshift.
    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 40) as f32 / (1u64 << 24) as f32
    }

    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[((self.random() * of.len() as f32) as usize).min(of.len() - 1)]
    }

    fn set(&mut self, phase: Phase, now: Instant) {
        self.phase = phase;
        self.since = now;
    }

    /// Where the doge sits (dp), its middle: by the lower edge, over what is written there.
    fn home(&self) -> [f32; 2] {
        let [w, h] = self.screen.get();
        [w * 0.5, h - 112.0]
    }

    /// How long it runs to a bone at `to`: never there before the bone.
    fn run(&self, to: [f32; 2]) -> f32 {
        (distance(self.home(), to) / RUN).max(FLIGHT - START + 0.1)
    }

    fn trot(&self, from: [f32; 2]) -> f32 {
        (distance(self.home(), from) / TROT).max(0.4)
    }

    /// Where the doge is now.
    fn doge(&self, t: f32) -> [f32; 2] {
        match self.phase {
            Phase::Sitting | Phase::Thanked => self.home(),
            Phase::Fetching { to } => between(self.home(), to, (t - START) / self.run(to)),
            Phase::Sniffing { to } => to,
            Phase::Bringing { from } => between(from, self.home(), t / self.trot(from)),
        }
    }

    fn think(&mut self, now: Instant, at: [f32; 2]) {
        let text = self.pick(&THOUGHTS);
        let ink = self.pick(&WORDS);
        let side = if self.random() < 0.5 { -1.0 } else { 1.0 };
        let out = 62.0 + self.random() * 40.0;
        let up = 10.0 + self.random() * 40.0;
        self.thoughts.push(Thought {
            text,
            at: [at[0] + side * out, at[1] - up],
            ink,
            since: now,
        });
    }

    /// A finger down at `at` (dp): on the doge it is petted, on the grass a bone goes there.
    pub(in crate::game) fn press(&mut self, now: Instant, at: [f32; 2]) {
        if !matches!(self.phase, Phase::Sitting | Phase::Thanked) {
            return;
        }
        let home = self.home();
        if distance(home, at) < 44.0 {
            self.petted = Some(now);
            self.sounds.push(Sound::Bark);
            self.think(now, home);
            return;
        }
        let [w, _] = self.screen.get();
        // On the grass in front of it: not off the edge, nor behind its back.
        let to = [
            at[0].clamp(48.0, (w - 48.0).max(48.0)),
            at[1].min(home[1] - 24.0),
        ];
        self.said = None;
        self.sounds.push(Sound::Cast);
        self.set(Phase::Fetching { to }, now);
    }

    /// The sounds since the last call.
    pub(in crate::game) fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// The doge's moves, every frame.
    pub(in crate::game) fn update(&mut self, now: Instant) {
        if self
            .said
            .as_ref()
            .is_some_and(|(_, at)| now.duration_since(*at) > SAID)
        {
            self.said = None;
        }
        self.thoughts
            .retain(|t| now.duration_since(t.since).as_secs_f32() < THOUGHT);
        let t = now.duration_since(self.since).as_secs_f32();
        let running = match self.phase {
            Phase::Fetching { .. } => t > START,
            Phase::Bringing { .. } => true,
            _ => false,
        };
        if running && now.duration_since(self.step).as_secs_f32() > 0.19 {
            self.step = now;
            self.sounds.push(Sound::Blip);
        }
        match self.phase {
            Phase::Fetching { to } if t >= START + self.run(to) => {
                self.sounds.push(Sound::Plop);
                self.set(Phase::Sniffing { to }, now);
            }
            Phase::Sniffing { to } if t >= SNIFF => self.set(Phase::Bringing { from: to }, now),
            Phase::Bringing { from } if t >= self.trot(from) => {
                self.brought += 1;
                self.sounds.push(Sound::Bark);
                self.sounds.push(Sound::Catch);
                let text = if self.random() < FIND_CHANCE {
                    let find = self.pick(&FINDS);
                    tr("found").replace("%s", &tr(find))
                } else {
                    tr("back")
                };
                self.said = Some((text, now));
                let home = self.home();
                self.think(now, home);
                self.set(Phase::Thanked, now);
            }
            Phase::Thanked if t >= THANKS => self.set(Phase::Sitting, now),
            _ => {}
        }
    }

    /// The meadow under everything, `w` x `h` dp, its grass moving in the wind.
    pub(in crate::game) fn draw_ground(&self, ui: &mut Ui<'_>, w: f32, h: f32, now: Instant) {
        self.screen.set([w, h]);
        let t = now.duration_since(self.started).as_secs_f32();
        ui.fill(0.0, 0.0, w, h, GRASS[1]);
        let (cols, rows) = ((w / CELL).ceil() as i32, (h / CELL).ceil() as i32);
        for gy in 0..rows {
            for gx in 0..cols {
                let (x, y) = (gx as f32, gy as f32);
                let g = grain(gx, gy);
                // Patches that stay, and a gust passing over them.
                let gust = (x * 0.16 + y * 0.1 - t * 1.1 + (y * 0.21).sin() * 1.3).sin();
                let v = (x * 0.13 + (y * 0.19).sin() * 1.7).sin() * 0.4
                    + (gust - 0.6).max(0.0) * 0.9
                    + (g - 0.5) * 0.9;
                let shade = match v {
                    v if v < -0.4 => 0,
                    v if v < 0.25 => 1,
                    v if v < 0.62 => 2,
                    _ => 3,
                };
                if shade != 1 {
                    ui.fill(x * CELL, y * CELL, CELL, CELL, GRASS[shade]);
                }
                // A flower here and there, on a cell of its own.
                if g > 0.982 {
                    let petal = PETALS[(grain(gy, gx) * 2.99) as usize];
                    let (fx, fy) = (x * CELL + (gust * 1.5).round(), y * CELL);
                    ui.fill(fx + 4.0, fy, 4.0, 12.0, petal);
                    ui.fill(fx, fy + 4.0, 12.0, 4.0, petal);
                    ui.fill(fx + 4.0, fy + 4.0, 4.0, 4.0, PETALS[2]);
                }
            }
        }
    }

    /// The doge, its house and the bone over the meadow, and what to do, written at `hint_y` (dp);
    /// the bones brought back counted at the top right.
    pub(in crate::game) fn draw(
        &self,
        ui: &mut Ui<'_>,
        w: f32,
        _h: f32,
        hint_y: f32,
        now: Instant,
    ) {
        let t = now.duration_since(self.since).as_secs_f32();
        let clock = now.duration_since(self.started).as_secs_f32();
        let home = self.home();
        let house = [home[0] - 150.0, home[1] - 6.0];
        shadow(ui, [house[0], house[1] + 36.0], 92.0);
        sprite(ui, &HOUSE, house, 5.0, false);
        let at = self.doge(t);
        match self.phase {
            Phase::Sitting | Phase::Thanked => {
                // It hops when petted or thanked, and breathes otherwise.
                let joy = match (self.phase, self.petted) {
                    (Phase::Thanked, _) => Some(t),
                    (_, Some(when)) => Some(now.duration_since(when).as_secs_f32()),
                    _ => None,
                }
                .filter(|t| *t < 0.7);
                let hop = joy.map_or(0.0, |t| {
                    (t / 0.35 * std::f32::consts::PI).sin().abs() * 12.0
                });
                let breath = if (clock * 1.6).sin() > 0.4 { 1.0 } else { 0.0 };
                shadow(ui, [at[0], at[1] + 36.0], 60.0);
                sprite(ui, &SITTING, [at[0], at[1] - hop - breath], DOGE, false);
                if let Some(t) = joy {
                    let ink = [at[0] + 44.0, at[1] - 34.0 - t * 30.0];
                    sprite(ui, &HEART, ink, 3.0, false);
                }
                if self.phase == Phase::Thanked {
                    // The bone at its feet.
                    sprite(ui, &BONE, [at[0], at[1] + 42.0], 3.0, false);
                }
            }
            Phase::Fetching { to } => {
                if t < START {
                    shadow(ui, [at[0], at[1] + 36.0], 60.0);
                    sprite(ui, &SITTING, at, DOGE, false);
                } else {
                    dust(ui, at, home, to, t);
                    running(ui, at, to[0] < home[0], t, false);
                }
                // From your hand, under the screen's edge, up and down again.
                let k = (t / FLIGHT).min(1.0);
                let hand = [w * 0.42, self.screen.get()[1] + 12.0];
                let ground = between(hand, to, k);
                let up = 1.0 - (2.0 * k - 1.0).powi(2);
                shadow(ui, [ground[0], ground[1] + 26.0], 34.0);
                let spin = k < 1.0 && ((t * 14.0) as i32) % 2 == 0;
                let bone = [ground[0], ground[1] + 20.0 - up * 90.0];
                bone_at(ui, bone, 3.0 + up, spin);
            }
            Phase::Sniffing { to } => {
                running(ui, [at[0], at[1] + 3.0], to[0] < home[0], 0.0, false);
                bone_at(ui, [at[0], at[1] + 26.0], 3.0, false);
            }
            Phase::Bringing { from } => {
                dust(ui, at, from, home, t);
                running(ui, at, home[0] < from[0], t, true);
            }
        }
        for thought in &self.thoughts {
            let k = now.duration_since(thought.since).as_secs_f32() / THOUGHT;
            let fade = ((1.0 - k) * 2.5).min(1.0);
            let y = thought.at[1] - k * 26.0;
            let edge = color::with_alpha(color::hex(0x2a1c08, 255), fade * 0.8);
            for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5)] {
                ui.text_centered(
                    Face::Semibold,
                    18.0,
                    thought.at[0] + dx,
                    y + dy,
                    edge,
                    thought.text,
                );
            }
            ui.text_centered(
                Face::Semibold,
                18.0,
                thought.at[0],
                y,
                color::with_alpha(thought.ink, fade),
                thought.text,
            );
        }
        // What to do, until the first bone is back; then only what came with it.
        let hint = match (&self.said, self.phase) {
            (Some((text, _)), _) => Some(text.clone()),
            _ if self.brought > 0 => None,
            (None, Phase::Fetching { .. } | Phase::Sniffing { .. }) => Some(tr("go")),
            (None, Phase::Bringing { .. }) => Some(tr("coming")),
            (None, _) => Some(tr("hint")),
        };
        if let Some(hint) = hint {
            pill(ui, w / 2.0, hint_y, &hint, false);
        }
        if self.brought > 0 {
            // Under the Diagnostics button the setup keeps in the top right corner (16 down, 36
            // tall), its right edge on the button's.
            let count = tr("count").replace("%s", &self.brought.to_string());
            let cw = ui.measure(Face::Semibold, 15.0, &count);
            pill(
                ui,
                w - 16.0 - cw / 2.0 - 16.0,
                16.0 + 36.0 + 8.0,
                &count,
                true,
            );
        }
    }
}

/// Pixel art's colours.
fn ink(c: u8) -> Option<u32> {
    Some(match c {
        b'o' => color::hex(0x3a2410, 255),
        b'D' => color::hex(0xe0933c, 255),
        b'L' => color::hex(0xfff1d6, 255),
        b'P' => color::hex(0xb9652b, 255),
        b'K' => color::hex(0x1b1208, 255),
        b'W' => color::hex(0xffffff, 255),
        b'C' => color::hex(0xc8342c, 255),
        b'G' | b'Y' => color::hex(0xf2b63a, 255),
        b'R' => color::hex(0x9a6234, 255),
        b'r' => color::hex(0x7d4c26, 255),
        b'B' => color::hex(0xfffaf0, 255),
        b'S' => color::hex(0xd8cdb8, 255),
        b'H' => color::hex(0xff5d73, 255),
        _ => return None,
    })
}

/// Pixel art centred on `at`, `cell` dp a pixel, mirrored when `flip`; each run of one colour is
/// one rectangle.
fn sprite(ui: &mut Ui<'_>, rows: &[&str], at: [f32; 2], cell: f32, flip: bool) {
    let cols = rows[0].len();
    let left = at[0] - cols as f32 * cell / 2.0;
    let top = at[1] - rows.len() as f32 * cell / 2.0;
    for (y, row) in rows.iter().enumerate() {
        let row = row.as_bytes();
        let mut x = 0;
        while x < cols {
            let start = x;
            while x < cols && row[x] == row[start] {
                x += 1;
            }
            if let Some(ink) = ink(row[start]) {
                let from = if flip { cols - x } else { start };
                ui.fill(
                    left + from as f32 * cell,
                    top + y as f32 * cell,
                    (x - start) as f32 * cell,
                    cell,
                    ink,
                );
            }
        }
    }
}

/// The bone centred on `at`; upright on every other beat of its spin.
fn bone_at(ui: &mut Ui<'_>, at: [f32; 2], cell: f32, upright: bool) {
    if !upright {
        return sprite(ui, &BONE, at, cell, false);
    }
    let (cols, rows) = (BONE[0].len(), BONE.len());
    for (y, row) in BONE.iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            if let Some(ink) = ink(c) {
                ui.fill(
                    at[0] + (y as f32 - rows as f32 / 2.0) * cell,
                    at[1] + (x as f32 - cols as f32 / 2.0) * cell,
                    cell,
                    cell,
                    ink,
                );
            }
        }
    }
}

/// The doge from the side, centred on `at`, its legs on the beat of `t`; with the bone in its
/// mouth when `bone`.
fn running(ui: &mut Ui<'_>, at: [f32; 2], left: bool, t: f32, bone: bool) {
    let beat = (t * 9.0) as usize % 2;
    let top = at[1] - if beat == 1 { 4.0 } else { 0.0 };
    shadow(ui, [at[0], at[1] + 32.0], 76.0);
    // Body and legs stacked: 12 and 4 rows of `DOGE`.
    sprite(ui, &BODY, [at[0], top - 2.0 * DOGE], DOGE, left);
    sprite(ui, &LEGS[beat], [at[0], top + 6.0 * DOGE], DOGE, left);
    if bone {
        let side = if left { -1.0 } else { 1.0 };
        sprite(ui, &BONE, [at[0] + side * 34.0, top + 4.0], 2.5, left);
    }
}

/// Dust behind it on its way from `from` to `to`.
fn dust(ui: &mut Ui<'_>, at: [f32; 2], from: [f32; 2], to: [f32; 2], t: f32) {
    let long = distance(from, to).max(1.0);
    let back = [(from[0] - to[0]) / long, (from[1] - to[1]) / long];
    for i in 0..5 {
        let k = (t * 2.2 + i as f32 * 0.2) % 1.0;
        let out = 26.0 + k * 46.0;
        if out > distance(at, from) + 26.0 {
            continue;
        }
        let s = 4.0 + 4.0 * (i % 3) as f32;
        ui.fill(
            at[0] + back[0] * out + (i as f32 - 2.0) * 4.0,
            at[1] + 28.0 + back[1] * out - k * 12.0,
            s,
            s,
            color::with_alpha(DUST, (1.0 - k) * 0.75),
        );
    }
}

/// A shadow on the grass, `w` dp wide, in two steps.
fn shadow(ui: &mut Ui<'_>, at: [f32; 2], w: f32) {
    ui.fill(at[0] - w / 2.0, at[1] - 4.0, w, 8.0, SHADOW);
    ui.fill(at[0] - w / 2.0 + 8.0, at[1] - 8.0, w - 16.0, 16.0, SHADOW);
}

/// Text on a dark pill centred on `cx`, its top at `y`.
fn pill(ui: &mut Ui<'_>, cx: f32, y: f32, text: &str, bold: bool) {
    let face = if bold { Face::Semibold } else { Face::Regular };
    let tw = ui.measure(face, 15.0, text);
    ui.rounded(
        cx - tw / 2.0 - 16.0,
        y,
        tw + 32.0,
        34.0,
        17.0,
        color::with_alpha(color::bg(), 0.82),
    );
    ui.text_centered(face, 15.0, cx, y + 8.0, color::text(), text);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frame by frame until `done`, for at most `seconds`.
    fn play(f: &mut Fetch, now: &mut Instant, seconds: f32, done: impl Fn(&Fetch) -> bool) -> bool {
        for _ in 0..(seconds / 0.016) as i32 {
            *now += Duration::from_millis(16);
            f.update(*now);
            if done(f) {
                return true;
            }
        }
        false
    }

    #[test]
    fn a_thrown_bone_comes_back() {
        let mut f = Fetch::default();
        let mut now = Instant::now();
        let spot = [600.0, 120.0];
        f.press(now, spot);
        assert!(play(&mut f, &mut now, 4.0, |f| matches!(
            f.phase,
            Phase::Sniffing { to } if to == spot
        )));
        assert_eq!(f.brought, 0, "not yet back");
        // One bone at a time: a throw while it runs changes nothing.
        f.press(now, [100.0, 100.0]);
        assert_eq!(f.phase, Phase::Sniffing { to: spot });
        assert!(play(&mut f, &mut now, 4.0, |f| f.brought == 1));
        assert!(f.said.is_some());
        assert!(f.take_sounds().contains(&Sound::Bark));
        assert!(play(&mut f, &mut now, 4.0, |f| f.phase == Phase::Sitting));
    }

    #[test]
    fn a_tap_on_the_doge_pets_it() {
        let mut f = Fetch::default();
        let now = Instant::now();
        let home = f.home();
        f.press(now, home);
        assert_eq!(f.phase, Phase::Sitting);
        assert!(f.petted.is_some() && f.brought == 0);
    }

    #[test]
    fn the_doge_never_beats_the_bone() {
        let f = Fetch::default();
        for x in [48.0, 400.0, 752.0] {
            for y in [0.0, 120.0, 224.0] {
                assert!(START + f.run([x, y]) >= FLIGHT);
            }
        }
    }

    #[test]
    fn its_pixel_art_is_whole() {
        let art: [&[&str]; 7] = [&SITTING, &BODY, &LEGS[0], &LEGS[1], &BONE, &HOUSE, &HEART];
        for rows in art {
            for row in rows {
                assert_eq!(row.len(), rows[0].len(), "{row}");
                assert!(row.bytes().all(|c| c == b'.' || ink(c).is_some()), "{row}");
            }
        }
        assert_eq!(BODY[0].len(), LEGS[0][0].len());
    }

    #[test]
    fn its_sounds_are_short_and_soft() {
        for sound in [
            Sound::Cast,
            Sound::Plop,
            Sound::Blip,
            Sound::Bark,
            Sound::Catch,
        ] {
            let samples = sound.samples();
            assert!(
                !samples.is_empty() && samples.len() < RATE as usize / 2,
                "{sound:?}"
            );
            assert!(samples.iter().all(|s| s.abs() <= 1.0), "{sound:?} clips");
        }
    }
}
