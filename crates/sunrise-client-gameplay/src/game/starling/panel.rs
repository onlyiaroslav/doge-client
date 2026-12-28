// The panels take fingers, on the phone alone.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]
//! What Doge Client's panels over the pause menu (schematics.rs, the official mods') are drawn with: a page
//! with its title and Close, buttons, and text cut to its place. Every button is kept with what it
//! does (`A`), for the panel's touches.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use sunrise_client::{
    doge_language,
    ui_theme::{Face, Ui, color},
};

fn tr(key: &str) -> String {
    text(&format!("starling.schematics.{key}"))
}

/// The strings the official mods bring: a language's code and its JSON file (addons.rs).
static ADDED: Mutex<Vec<(&'static str, &'static str)>> = Mutex::new(Vec::new());

/// More strings for `text`, before the first is asked for.
pub(super) fn add_strings(lang: &[(&'static str, &'static str)]) {
    (ADDED.lock().unwrap_or_else(|e| e.into_inner())).extend_from_slice(lang);
}

/// One of Doge Client's strings, in the language of its pages; the key where it has none.
pub(super) fn text(key: &str) -> String {
    doge_language::use_folder(&crate::game::ClientGame::game_dir());
    type Table = HashMap<String, String>;
    static TABLES: OnceLock<Vec<Table>> = OnceLock::new();
    let tables = TABLES.get_or_init(|| {
        doge_language::LANGUAGES
            .iter()
            .map(|(code, _)| {
                let added = ADDED.lock().unwrap_or_else(|e| e.into_inner());
                (starling_platform::LANG.iter().chain(added.iter()))
                    .filter(|(c, _)| c == code)
                    .filter_map(|(_, json)| serde_json::from_str::<Table>(json).ok())
                    .flatten()
                    .collect()
            })
            .collect()
    });
    let found = tables[doge_language::chosen()]
        .get(key)
        .or_else(|| tables[0].get(key));
    found.map_or_else(|| key.to_owned(), Clone::clone)
}

pub(super) fn hit([x, y, w, h]: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= x && p[0] <= x + w && p[1] >= y && p[1] <= y + h
}

/// How far down a page's content starts, and the height of its buttons.
pub(super) const TOP: f32 = 82.0;
pub(super) const TALL: f32 = 48.0;
const HEAD: f32 = 46.0;
const HEAD_W: f32 = 124.0;

/// The page's veil, title and way out; its content's left edge and width.
pub(super) fn card<A>(
    ui: &mut Ui<'_>,
    drawn: &mut Vec<([f32; 4], A)>,
    title: &str,
    close: A,
) -> (f32, f32) {
    ui.fill(0.0, 0.0, ui.w, ui.h, color::bg());
    let w = (ui.w - 72.0).min(1240.0);
    let x = (ui.w - w) / 2.0;
    ui.text(Face::Semibold, 28.0, x, 18.0, color::text(), title);
    let rect = [x + w - HEAD_W, 16.0, HEAD_W, HEAD];
    button(ui, drawn, rect, &tr("close"), close, false);
    (x, w)
}

/// The next page, beside Close.
pub(super) fn more<A>(ui: &mut Ui<'_>, drawn: &mut Vec<([f32; 4], A)>, right: f32, page: A) {
    let rect = [right - 2.0 * HEAD_W - 10.0, 16.0, HEAD_W, HEAD];
    button(ui, drawn, rect, &tr("more"), page, false);
}

/// Buttons side by side across `w`, all as wide; the lit ones are the chosen ones.
pub(super) fn row<A>(
    ui: &mut Ui<'_>,
    drawn: &mut Vec<([f32; 4], A)>,
    [x, y, w, h]: [f32; 4],
    buttons: Vec<(String, A, bool)>,
) {
    let gap = 8.0;
    let bw = (w - gap * (buttons.len() as f32 - 1.0)) / buttons.len() as f32;
    for (i, (text, act, lit)) in buttons.into_iter().enumerate() {
        let rect = [x + i as f32 * (bw + gap), y, bw, h];
        button(ui, drawn, rect, &text, act, lit);
    }
}

/// A page's button on the game's menus, one of their own, at `at` in their pixels. On the pause
/// menu they are in the top left corner: the touch screen's way out of a menu is in the right one.
pub(super) fn corner<A>(
    ui: &mut Ui<'_>,
    drawn: &mut Vec<([f32; 4], A)>,
    at: [f32; 4],
    text: &str,
    act: A,
) -> [f32; 4] {
    let rect = ui.menu_button(at, text);
    drawn.push((rect, act));
    rect
}

/// A switch, its knob at the right and gold once on.
pub(super) fn switch(ui: &mut Ui<'_>, [x, y, w, h]: [f32; 4], on: bool) {
    let (ground, knob) = if on {
        (color::accent(), color::on_accent())
    } else {
        (color::hover(), color::muted())
    };
    ui.rounded(x, y, w, h, h / 2.0, ground);
    let d = h - 10.0;
    let kx = if on { x + w - d - 5.0 } else { x + 5.0 };
    ui.rounded(kx, y + 5.0, d, d, d / 2.0, knob);
}

/// A bar filled as far as `done` of `all`.
pub(super) fn progress(ui: &mut Ui<'_>, [x, y, w, h]: [f32; 4], done: u32, all: u32) {
    ui.rounded(x, y, w, h, h / 2.0, color::raised());
    let part = done as f32 / all.max(1) as f32;
    if part > 0.0 {
        let ink = if done >= all {
            color::SUCCESS
        } else {
            color::ACCENT
        };
        ui.rounded(x, y, (w * part.min(1.0)).max(h), h, h / 2.0, ink);
    }
}

pub(super) fn button<A>(
    ui: &mut Ui<'_>,
    drawn: &mut Vec<([f32; 4], A)>,
    rect: [f32; 4],
    text: &str,
    act: A,
    main: bool,
) {
    let (fill, ink) = if main {
        (color::ACCENT, color::ON_ACCENT)
    } else {
        (color::raised(), color::text())
    };
    ui.rounded(rect[0], rect[1], rect[2], rect[3], 12.0, fill);
    // Smaller rather than cut, down to what still reads.
    let mut size = 18.0;
    while size > 12.0 && ui.measure(Face::Semibold, size, text) > rect[2] - 14.0 {
        size -= 0.5;
    }
    let text = fit(ui, Face::Semibold, size, text, rect[2] - 8.0);
    ui.text_centered(
        Face::Semibold,
        size,
        rect[0] + rect[2] / 2.0,
        rect[1] + (rect[3] - size * 1.45) / 2.0,
        ink,
        &text,
    );
    drawn.push((rect, act));
}

/// `text` cut short with "…" when wider than `max`.
pub(super) fn fit(ui: &Ui<'_>, face: Face, size: f32, text: &str, max: f32) -> String {
    if ui.measure(face, size, text) <= max {
        return text.to_owned();
    }
    let mut cut = text.to_owned();
    while cut.pop().is_some() {
        let short = format!("{}…", cut.trim_end());
        if ui.measure(face, size, &short) <= max {
            return short;
        }
    }
    String::new()
}

pub(super) fn lines(ui: &Ui<'_>, size: f32, text: &str, max: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let last = lines.last_mut().expect("one line at least");
        let next = if last.is_empty() {
            word.to_owned()
        } else {
            format!("{last} {word}")
        };
        if last.is_empty() || ui.measure(Face::Regular, size, &next) <= max {
            *last = next;
        } else {
            lines.push(word.to_owned());
        }
    }
    lines
}

/// The official mods' own pages: a rail of shelves at the left, the shelf's rows at the right. One
/// ground, one gold for what is on, rules between rows; nothing that is there only to be looked at.
pub(super) mod kit {
    use super::{Face, Ui, color, fit, hit};
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::time::Instant;

    pub const NIGHT: u32 = color::hex(0x121214, 255);
    pub const RAIL: u32 = color::hex(0x0c0c0e, 255);
    pub const CARD: u32 = color::hex(0x202023, 255);
    pub const RULE: u32 = color::hex(0x35353a, 255);
    pub const INK: u32 = color::hex(0xf6f2e9, 255);
    pub const SOFT: u32 = color::hex(0xa8a39a, 255);
    pub const GOLD: u32 = color::hex(0xf2b63a, 255);
    pub const ON_GOLD: u32 = color::hex(0x1b1408, 255);
    pub const RED: u32 = color::hex(0xff6b5e, 255);
    pub const GREEN: u32 = color::hex(0x7fd069, 255);

    const ROUND: f32 = 8.0;

    pub type Drawn<A> = Vec<([f32; 4], A)>;

    /// `a` to `b`, `t` of the way.
    pub fn blend(a: u32, b: u32, t: f32) -> u32 {
        let part = |shift: u32| {
            let (a, b) = ((a >> shift & 255) as f32, (b >> shift & 255) as f32);
            ((a + (b - a) * t.clamp(0.0, 1.0)).round() as u32) << shift
        };
        part(0) | part(8) | part(16) | part(24)
    }

    /// What moves on a page: each thing goes to where it should be in a few frames.
    #[derive(Default)]
    pub struct Motion {
        at: RefCell<HashMap<&'static str, f32>>,
        last: Cell<Option<Instant>>,
        step: Cell<f32>,
    }

    impl Motion {
        /// Once a frame, before anything is drawn.
        pub fn frame(&self) {
            let now = Instant::now();
            let passed = (self.last.replace(Some(now)))
                .map_or(0.0, |last| now.duration_since(last).as_secs_f32());
            self.step.set(1.0 - (-passed.min(0.1) * 16.0).exp());
        }

        /// Where `id` is on its way to `to`; the first time it is there already.
        pub fn to(&self, id: &'static str, to: f32) -> f32 {
            let mut at = self.at.borrow_mut();
            let v = at.entry(id).or_insert(to);
            *v += (to - *v) * self.step.get();
            if (to - *v).abs() < 0.004 {
                *v = to;
            }
            *v
        }

        /// `id` starts from `v`.
        pub fn set(&self, id: &'static str, v: f32) {
            self.at.borrow_mut().insert(id, v);
        }
    }

    /// Pixel art in a square of `size`: `ink` says each letter's colour, and `.` is empty.
    pub fn pixels(ui: &mut Ui<'_>, [x, y, size]: [f32; 3], art: &[&str], ink: impl Fn(u8) -> u32) {
        let cells = art.len().max(art.first().map_or(1, |l| l.len())) as f32;
        let cell = size / cells;
        for (row, line) in art.iter().enumerate() {
            let line = line.as_bytes();
            let mut from = 0;
            while from < line.len() {
                let run = (line[from..].iter())
                    .take_while(|c| **c == line[from])
                    .count();
                if line[from] != b'.' {
                    let at = [x + from as f32 * cell, y + row as f32 * cell];
                    ui.fill(at[0], at[1], run as f32 * cell, cell, ink(line[from]));
                }
                from += run;
            }
        }
    }

    /// A switch whose knob is `t` of the way to on.
    pub fn flip(ui: &mut Ui<'_>, [x, y, w, h]: [f32; 4], t: f32) {
        ui.rounded(x, y, w, h, h / 2.0, blend(RULE, GOLD, t));
        let d = h - 8.0;
        let kx = x + 4.0 + (w - d - 8.0) * t;
        ui.rounded(kx, y + 4.0, d, d, d / 2.0, blend(SOFT, ON_GOLD, t));
    }

    /// A flat button; the lit one is gold.
    pub fn plate<A>(
        ui: &mut Ui<'_>,
        drawn: &mut Drawn<A>,
        rect: [f32; 4],
        text: &str,
        act: A,
        lit: bool,
    ) {
        let [x, y, w, h] = rect;
        let (ground, ink) = if lit { (GOLD, ON_GOLD) } else { (CARD, INK) };
        ui.rounded(x, y, w, h, ROUND, ground);
        let mut size = 16.0;
        while size > 12.0 && ui.measure(Face::Semibold, size, text) > w - 16.0 {
            size -= 0.5;
        }
        let text = fit(ui, Face::Semibold, size, text, w - 10.0);
        let ty = y + (h - size * 1.45) / 2.0;
        ui.text_centered(Face::Semibold, size, x + w / 2.0, ty, ink, &text);
        drawn.push((rect, act));
    }

    /// One choice of a few, side by side in one plate.
    pub fn segments<A>(
        ui: &mut Ui<'_>,
        drawn: &mut Drawn<A>,
        [x, y, w, h]: [f32; 4],
        choices: Vec<(String, A, bool)>,
    ) {
        ui.rounded(x, y, w, h, ROUND, CARD);
        let each = (w - 8.0) / choices.len().max(1) as f32;
        for (i, (text, act, lit)) in choices.into_iter().enumerate() {
            let rect = [x + 4.0 + i as f32 * each, y + 4.0, each, h - 8.0];
            if lit {
                ui.rounded(rect[0], rect[1], rect[2], rect[3], ROUND - 2.0, GOLD);
            }
            let mut size = 15.0;
            while size > 11.0 && ui.measure(Face::Semibold, size, &text) > each - 8.0 {
                size -= 0.5;
            }
            let text = fit(ui, Face::Semibold, size, &text, each - 4.0);
            let ink = if lit { ON_GOLD } else { SOFT };
            let ty = rect[1] + (rect[3] - size * 1.45) / 2.0;
            ui.text_centered(Face::Semibold, size, rect[0] + each / 2.0, ty, ink, &text);
            drawn.push((rect, act));
        }
    }

    /// A shelf in the rail: its name, and how many things are on in it.
    pub struct Entry<A> {
        pub name: String,
        pub count: usize,
        pub lit: bool,
        pub act: A,
    }

    pub const RAIL_W: f32 = 264.0;
    pub const PAD: f32 = 26.0;

    /// The page's ground and its rail: `name` of the mod, `place` where it plays (gold when all is
    /// well), its shelves, and what is at the foot. What is left at the right, for the shelf.
    pub fn rail<A>(
        ui: &mut Ui<'_>,
        drawn: &mut Drawn<A>,
        name: &str,
        (place, good): (&str, bool),
        entries: Vec<Entry<A>>,
        foot: Vec<(String, A)>,
    ) -> [f32; 4] {
        ui.fill(0.0, 0.0, ui.w, ui.h, NIGHT);
        ui.fill(0.0, 0.0, RAIL_W, ui.h, RAIL);
        ui.fill(RAIL_W, 0.0, 1.0, ui.h, RULE);
        ui.text(Face::Semibold, 23.0, PAD, 22.0, INK, name);
        let place = fit(ui, Face::Regular, 15.0, place, RAIL_W - 2.0 * PAD);
        let ink = if good { GOLD } else { SOFT };
        ui.text(Face::Regular, 15.0, PAD, 56.0, ink, &place);
        let mut y = 104.0;
        for entry in entries {
            let rect = [0.0, y, RAIL_W, 52.0];
            if entry.lit {
                ui.fill(0.0, y, RAIL_W, 52.0, CARD);
                ui.fill(0.0, y, 4.0, 52.0, GOLD);
            }
            let ink = if entry.lit { INK } else { SOFT };
            let name = fit(
                ui,
                Face::Semibold,
                17.0,
                &entry.name,
                RAIL_W - 2.0 * PAD - 30.0,
            );
            ui.text(Face::Semibold, 17.0, PAD, y + 13.5, ink, &name);
            if entry.count > 0 {
                let text = entry.count.to_string();
                let w = ui.measure(Face::Semibold, 15.0, &text);
                ui.text(
                    Face::Semibold,
                    15.0,
                    RAIL_W - PAD - w,
                    y + 15.0,
                    GOLD,
                    &text,
                );
            }
            drawn.push((rect, entry.act));
            y += 52.0;
        }
        let mut y = ui.h - 18.0 - foot.len() as f32 * 54.0;
        for (text, act) in foot {
            plate(ui, drawn, [16.0, y, RAIL_W - 32.0, 46.0], &text, act, false);
            y += 54.0;
        }
        let x = RAIL_W + PAD + 6.0;
        [x, 22.0, ui.w - x - PAD, ui.h - 44.0]
    }

    /// One thing to switch, on a row of a list with a rule under it: its name, what it does, and
    /// its switch at the right, the whole row switching it. `more` is the room kept before the
    /// switch, whose left edge is given back.
    pub fn switch_row<A>(
        ui: &mut Ui<'_>,
        drawn: &mut Drawn<A>,
        [x, y, w, h]: [f32; 4],
        (name, about): (&str, &str),
        act: A,
        knob: f32,
        more: f32,
    ) -> f32 {
        let left = x + w - 62.0;
        flip(ui, [left, y + (h - 34.0) / 2.0, 62.0, 34.0], knob);
        let room = w - 62.0 - more - 28.0;
        let top = y + (h - 47.0) / 2.0;
        let ink = blend(SOFT, INK, 0.55 + 0.45 * knob);
        let name = fit(ui, Face::Semibold, 18.0, name, room);
        ui.text(Face::Semibold, 18.0, x, top, ink, &name);
        let about = fit(ui, Face::Regular, 15.0, about, room);
        ui.text(Face::Regular, 15.0, x, top + 26.0, SOFT, &about);
        ui.fill(x, y + h - 1.0, w, 1.0, RULE);
        drawn.push(([x, y, w, h], act));
        left - more
    }

    /// One thing to switch, on a card of a grid: a touch anywhere on it switches it, but on its
    /// star or its choices.
    pub struct Card<'a, A> {
        pub name: &'a str,
        pub about: &'a str,
        pub act: A,
        /// How far its switch is on its way to on.
        pub knob: f32,
        /// Its star, lit once it is kept among the quick ones.
        pub star: Option<(A, bool)>,
        pub choices: Vec<(String, A, bool)>,
    }

    /// The star of a card, and how a card's height is made.
    const STAR: [&str; 9] = [
        "....#....",
        "....#....",
        "...###...",
        "#########",
        ".#######.",
        "..#####..",
        "..#####..",
        ".###.###.",
        ".#.....#.",
    ];
    pub const CARD_H: f32 = 100.0;
    pub const CHOICES_H: f32 = 54.0;
    pub const GAP: f32 = 12.0;

    pub fn card<A>(ui: &mut Ui<'_>, drawn: &mut Drawn<A>, rect: [f32; 4], card: Card<'_, A>) {
        let [x, y, w, h] = rect;
        let on = card.knob;
        ui.rounded(x, y, w, h, ROUND, blend(RAIL, CARD, 0.35 + 0.65 * on));
        ui.border(x, y, w, h, ROUND, blend(RULE, GOLD, on));
        flip(ui, [x + w - 78.0, y + 15.0, 62.0, 34.0], on);
        drawn.push((rect, card.act));
        let mut room = w - 16.0 - 94.0;
        let mut tx = x + 16.0;
        if let Some((act, lit)) = card.star {
            // A thumb wide, though the star is small.
            let ink = if lit { GOLD } else { blend(RULE, SOFT, 0.45) };
            pixels(ui, [x + 16.0, y + 21.0, 22.0], &STAR, |_| ink);
            drawn.push(([x, y, 52.0, 62.0], act));
            tx += 36.0;
            room -= 36.0;
        }
        let ink = blend(SOFT, INK, 0.6 + 0.4 * on);
        let name = fit(ui, Face::Semibold, 18.0, card.name, room);
        ui.text(Face::Semibold, 18.0, tx, y + 18.0, ink, &name);
        // Two lines at most, the last one cut.
        let mut about = super::lines(ui, 15.0, card.about, w - 32.0);
        if about.len() > 2 {
            let rest = about.split_off(1).join(" ");
            about.push(fit(ui, Face::Regular, 15.0, &rest, w - 32.0));
        }
        for (i, line) in about.iter().enumerate() {
            let ty = y + 52.0 + i as f32 * 20.0;
            ui.text(Face::Regular, 15.0, x + 16.0, ty, SOFT, line);
        }
        if !card.choices.is_empty() {
            let place = [x + 12.0, y + h - CHOICES_H - 2.0, w - 24.0, 44.0];
            segments(ui, drawn, place, card.choices);
            // Its ground is a lit card's own.
            ui.border(place[0], place[1], place[2], place[3], ROUND, RULE);
        }
    }

    /// Where the cards of a grid of two columns stand, `tall` saying which have choices; and how
    /// far down it ends. A row is as high as its higher card.
    pub fn grid([x, mut y, w]: [f32; 3], tall: &[bool]) -> (Vec<[f32; 4]>, f32) {
        let each = (w - GAP) / 2.0;
        let mut places = Vec::with_capacity(tall.len());
        for row in tall.chunks(2) {
            let more = if row.contains(&true) { CHOICES_H } else { 0.0 };
            let h = CARD_H + more;
            for i in 0..row.len() {
                places.push([x + i as f32 * (each + GAP), y, each, h]);
            }
            y += h + GAP;
        }
        (places, y)
    }

    /// A shelf's name, what it is for, and the page's way out; how far down its things start.
    pub fn title<A>(
        ui: &mut Ui<'_>,
        drawn: &mut Drawn<A>,
        [x, y, w, _]: [f32; 4],
        name: &str,
        about: &str,
        close: A,
    ) -> f32 {
        ui.text(Face::Semibold, 27.0, x, y - 4.0, INK, name);
        let about = fit(ui, Face::Regular, 15.0, about, w - 90.0);
        ui.text(Face::Regular, 15.0, x, y + 34.0, SOFT, &about);
        let rect = [x + w - 54.0, y, 54.0, 54.0];
        ui.rounded(rect[0], rect[1], rect[2], rect[3], ROUND, CARD);
        let (l, t) = (rect[0] + 19.0, rect[1] + 19.0);
        ui.stroke([l, t], [l + 16.0, t + 16.0], 2.6, INK);
        ui.stroke([l + 16.0, t], [l, t + 16.0], 2.6, INK);
        // The finger may miss it a little.
        let wide = [rect[0] - 10.0, 0.0, rect[2] + 40.0, rect[1] + rect[3] + 6.0];
        drawn.push((wide, close));
        y + 74.0
    }

    /// What a finger at `p` is on: the last drawn there, over the others.
    pub fn at<A: Copy>(drawn: &[([f32; 4], A)], p: [f32; 2]) -> Option<A> {
        (drawn.iter().rev())
            .find(|(r, _)| hit(*r, p))
            .map(|(_, act)| *act)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_grid_has_two_columns_and_no_card_over_another() {
        use super::kit::{CARD_H, CHOICES_H, GAP, grid};
        let (places, end) = grid([300.0, 90.0, 1000.0], &[true, false, false, false, false]);
        assert_eq!(places.len(), 5);
        assert_eq!(places[0][3], CARD_H + CHOICES_H);
        assert_eq!(places[1][3], places[0][3]);
        assert_eq!(places[2], [300.0, 90.0 + places[0][3] + GAP, 494.0, CARD_H]);
        assert!(
            places
                .iter()
                .all(|p| p[0] + p[2] <= 1300.0 && p[1] + p[3] < end)
        );
        for (i, a) in places.iter().enumerate() {
            for b in &places[i + 1..] {
                let apart = a[0] + a[2] <= b[0] || a[1] + a[3] <= b[1];
                assert!(apart, "{a:?} {b:?}");
            }
        }
    }

    /// Every string of these pages in both languages, with the same places to fill.
    #[test]
    fn both_languages_say_everything() {
        let table = |code: &str| {
            let (_, json) = starling_platform::LANG
                .iter()
                .find(|f| f.0 == code)
                .unwrap();
            serde_json::from_str::<std::collections::BTreeMap<String, String>>(json).unwrap()
        };
        let (en, it) = (table("en_us"), table("it_it"));
        let pages = ["starling.schematics."];
        let ours = |k: &&String| pages.iter().any(|p| k.starts_with(p));
        assert!(en.keys().filter(ours).count() > 40);
        for key in en.keys().chain(it.keys()).filter(ours) {
            let holes = |t: &str| {
                let mut holes: Vec<&str> = ["%s", "%1$s", "%2$s", "%3$s", "%4$s"].into();
                holes.retain(|h| t.contains(h));
                holes
            };
            let (a, b) = (en.get(key), it.get(key));
            let (Some(a), Some(b)) = (a, b) else {
                panic!("{key} is in one language alone");
            };
            assert_eq!(holes(a), holes(b), "{key}");
        }
    }
}
