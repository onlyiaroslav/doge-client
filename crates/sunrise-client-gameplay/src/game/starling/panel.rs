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

#[cfg(test)]
mod tests {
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
