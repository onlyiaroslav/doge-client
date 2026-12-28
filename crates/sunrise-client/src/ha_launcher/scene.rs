//! Where the launcher stands: the doge's world behind every page, which the view turns around in
//! when another page opens, and the plate at the left with the four places to go.
use super::Launcher;
use super::pages::{Action, INK, my3_muted, my3_text, page_color, page_icon, plate};
use crate::ha_launcher::catalog::Page;
use crate::ha_launcher::client::gfx::panorama::View;
use crate::ha_launcher::client::ui_theme::{
    Face, Ui, active_theme,
    color::{hex, with_alpha},
    motion,
};

/// The doge's head and its feet in the world, from the eye: right, up and ahead.
const HEAD: [f32; 3] = [-6.0, 8.0, 33.0];
const FEET: [f32; 3] = [11.0, -16.0, 33.0];
/// What it says, in turn.
const SAYS: [&str; 9] = [
    "wow",
    "such blocks",
    "very FPS",
    "much world",
    "so phone",
    "many mods",
    "very free",
    "such touch",
    "amaze",
];
/// Seconds to a line.
const LINE: f32 = 6.0;
/// The petals' and the sparks' colours.
const PETALS: [u32; 4] = [0xFF8FB4, 0xFFC94A, 0xFFB8CF, 0xE9682F];

/// A number from 0 to 1 that `seed` always gives.
fn chance(seed: u32) -> f32 {
    let mut n = seed.wrapping_mul(0x9E37_79B1) ^ 0x5bd1_e995;
    n = (n ^ (n >> 15)).wrapping_mul(0x85EB_CA77);
    (n ^ (n >> 13)) as f32 / u32::MAX as f32
}

/// Where the view looks with `page` open, right, up and from top to bottom in degrees; `upright`
/// for a phone held so, `in_the_way` once the game is starting.
fn aim(page: Page, upright: bool, starting: bool) -> [f32; 3] {
    match page {
        Page::Play if starting => [if upright { 0.0 } else { -8.0 }, 1.0, 40.0],
        Page::Play if upright => [0.0, -17.0, 84.0],
        Page::Play => [-17.0, 1.0, 58.0],
        Page::Skins => [38.0, 6.0, 62.0],
        Page::Settings => [172.0, 8.0, 62.0],
        _ => [-88.0, 5.0, 62.0],
    }
}

impl Launcher {
    /// What is behind the page; the world's view for the renderer when that is it.
    pub(super) fn draw_behind(&mut self, ui: &mut Ui, w: f32, h: f32) -> Option<View> {
        let theme = active_theme();
        if !theme.world {
            ui.draw_theme_background(0.0, 0.0, w, h, &theme);
            return None;
        }
        let upright = h > w;
        let play = self.catalog.page == Page::Play;
        self.anim.look_at = aim(self.catalog.page, upright, self.launching);
        let t = self.anim.clock;
        let [mut right, mut up, fov] = self.anim.look;
        if !motion::reduced_motion() {
            right += (t * 0.23).sin() * 2.4;
            up += (t * 0.17 + 1.0).sin() * 0.9;
        }
        let view = View {
            yaw: -right,
            pitch: -up,
            fov,
        };
        self.draw_petals(ui, w, h);
        let night = if theme.is_light { 0xF4F1EA } else { 0x0C0C18 };
        let shade = |a: f32| hex(night, (a * 255.0) as u8);
        if !play {
            // Behind lists and settings the world steps back.
            ui.fill(0.0, 0.0, w, h, shade(0.72));
        } else if upright {
            let (thick, none) = (shade(0.88), shade(0.0));
            ui.shade([0.0, h * 0.34, w, h * 0.22], [none, none, thick, thick]);
            ui.fill(0.0, h * 0.56, w, h * 0.44, thick);
        } else {
            let (thick, half, none) = (shade(0.84), shade(0.70), shade(0.0));
            ui.shade([0.0, 0.0, w * 0.34, h], [thick, half, half, thick]);
            ui.shade([w * 0.34, 0.0, w * 0.32, h], [half, none, none, half]);
        }
        Some(view)
    }

    /// Petals drifting over the lake.
    fn draw_petals(&self, ui: &mut Ui, w: f32, h: f32) {
        if motion::reduced_motion() {
            return;
        }
        let t = self.anim.clock;
        for i in 0..26u32 {
            let far = 0.5 + 0.5 * chance(i * 7 + 1);
            let size = 2.0 + 3.6 * far;
            let across = (chance(i * 7 + 2) * w - t * (9.0 + 16.0 * far)).rem_euclid(w + 20.0);
            let sway = (t * (0.6 + far) + i as f32).sin() * 9.0;
            let down = (chance(i * 7 + 3) * h + t * (6.0 + 13.0 * far)).rem_euclid(h + 20.0);
            let color = PETALS[i as usize % PETALS.len()];
            let (x, y) = (across - 10.0 + sway, down - 10.0);
            ui.fill(x, y, size, size, hex(color, (110.0 + 120.0 * far) as u8));
        }
    }

    /// The doge's words, the way to pat it, and the sparks of a pat.
    pub(super) fn draw_doge_says(&mut self, ui: &mut Ui, view: View, w: f32, h: f32) {
        let head = view.place(w, h, HEAD);
        let feet = view.place(w, h, FEET);
        let (Some([hx, hy]), Some([fx, fy])) = (head, feet) else {
            return;
        };
        let t = self.anim.clock;
        // Under the buttons, which are pressed first where the two meet.
        let body = [hx, hy, (fx - hx).max(40.0), (fy - hy).max(40.0)];
        self.targets.insert(0, (body, Action::PatDoge));
        if let Some(pat) = self.pat.filter(|at| t - at < 0.9) {
            let part = ((t - pat) / 0.9).clamp(0.0, 1.0);
            let gone = motion::ease_out_cubic(part);
            for i in 0..18u32 {
                let turn = chance(i * 5 + 11) * std::f32::consts::TAU;
                let reach = body[2] * (0.35 + 0.55 * chance(i * 5 + 12)) * gone;
                let x = hx + body[2] * 0.5 + turn.cos() * reach;
                let y = hy + body[3] * 0.25 + turn.sin() * reach + 40.0 * part * part;
                let size = 7.0 * (1.0 - part) + 2.0;
                let color = PETALS[i as usize % PETALS.len()];
                ui.fill(x, y, size, size, with_alpha(hex(color, 255), 1.0 - part));
            }
        }
        let turn = (t / LINE) as usize + self.pats;
        let says = SAYS[turn % SAYS.len()];
        let font = 17.0;
        let wide = ui.measure(Face::SemiBold, font, says) + 26.0;
        // It pops up with every line.
        let since = self.pat.map_or(t % LINE, |at| (t - at).min(t % LINE));
        let up = motion::ease_out_cubic((since / 0.22).clamp(0.0, 1.0));
        let (bw, bh) = (wide, 36.0 * (0.7 + 0.3 * up));
        let (x, y) = (
            (hx - bw + 6.0).max(96.0),
            (hy - 34.0).max(56.0) + 6.0 * (1.0 - up),
        );
        let cream = hex(0xFFF6E0, (240.0 * up) as u8);
        ui.rounded(x, y, bw, bh, 9.0, cream);
        // Its tail, in steps like everything here.
        for (i, side) in [10.0f32, 7.0, 4.0].into_iter().enumerate() {
            let at = i as f32 * 4.0;
            ui.fill(x + bw - 26.0 + at * 1.5, y + bh + at, side, 4.0, cream);
        }
        let ink = with_alpha(INK, up);
        ui.centered_fit(Face::SemiBold, font, [x, y, bw, bh], ink, says);
    }

    /// The plate at the left; its right edge.
    pub(super) fn draw_rail(&mut self, ui: &mut Ui, w: f32, h: f32, modal: bool) -> f32 {
        let theme = active_theme();
        let wide = if w < 560.0 { 70.0 } else { 84.0 };
        ui.fill(0.0, 0.0, wide, h, with_alpha(theme.sidebar_bg, 0.80));
        ui.fill(wide - 1.0, 0.0, 1.0, h, with_alpha(theme.border, 0.7));
        let logo = (wide - 38.0).min(44.0);
        ui.sunrise_logo((wide - logo) * 0.5, 10.0, logo);
        let version = ui.fit_text(Face::Regular, 10.5, &self.app_version, wide - 10.0);
        let under = [0.0, 12.0 + logo, wide, 14.0];
        ui.centered_fit(Face::Regular, 10.5, under, my3_muted(), &version);

        let top = 34.0 + logo;
        let step = ((h - top - 8.0) / Page::MAIN.len() as f32).clamp(50.0, 78.0);
        let tall = step - 8.0;
        let open = self.catalog.page.place();
        let at = Page::MAIN.iter().position(|p| *p == open).unwrap_or(0);
        self.anim.step(
            self.catalog.page,
            self.catalog.settings_category,
            top + at as f32 * step,
            modal,
            self.catalog.sections,
        );
        let side = 7.0;
        let here = [side, self.anim.nav_pill_y, wide - 2.0 * side, tall];
        plate(ui, here, page_color(open), 12.0);
        for (i, page) in Page::MAIN.into_iter().enumerate() {
            let y = top + i as f32 * step;
            // The ink comes as the plate arrives.
            let on = (y - self.anim.nav_pill_y).abs() < step * 0.5;
            let (icon, label) = if on {
                (INK, INK)
            } else {
                (page_color(page), my3_text())
            };
            let size = (tall * 0.40).clamp(18.0, 26.0);
            let from = y + (tall - 4.0 - size - 16.0) * 0.5;
            ui.icon(page_icon(page), (wide - size) * 0.5, from, size, icon);
            let line = [side + 2.0, from + size + 1.0, wide - 2.0 * side - 4.0, 16.0];
            // A long name is written smaller, not cut.
            let long = ui.measure(Face::SemiBold, 11.5, page.name());
            let font = (11.5 * line[2] / long.max(1.0)).clamp(9.0, 11.5);
            ui.centered_fit(Face::SemiBold, font, line, label, page.name());
            let rect = [0.0, y - 4.0, wide, step];
            self.targets.push((rect, Action::Page(page)));
        }
        wide
    }

    /// The top of the screen from `x` to `end`: the five kinds of add-on beside one another while
    /// one of them is open, the name of the app otherwise.
    pub(super) fn draw_header(&mut self, ui: &mut Ui, x: f32, end: f32) {
        let page = self.catalog.page;
        let tall = 36.0;
        if !Page::ADDONS.contains(&page) {
            if page != Page::Play && end - x > 120.0 {
                ui.wordmark(x, 11.0, 34.0, 1.0);
            }
            return;
        }
        let gap = 6.0;
        let count = Page::ADDONS.len() as f32;
        let each = ((end - x - gap * (count - 1.0)) / count).min(150.0);
        for (i, tab) in Page::ADDONS.into_iter().enumerate() {
            let rect = [x + i as f32 * (each + gap), 11.0, each, tall];
            let on = tab == page;
            let color = page_color(tab);
            let face = if on {
                plate(ui, rect, color, 9.0)
            } else {
                let quiet = with_alpha(active_theme().surface, 0.86);
                plate(ui, rect, quiet, 9.0)
            };
            let ink = if on { INK } else { my3_text() };
            let icon = 15.0;
            let named = each >= 74.0;
            let ix = if named {
                rect[0] + 8.0
            } else {
                rect[0] + (each - icon) * 0.5
            };
            let tint = if on { INK } else { color };
            ui.icon(page_icon(tab), ix, 11.0 + (face - icon) * 0.5, icon, tint);
            if named {
                let words = [ix + icon + 4.0, 11.0, each - icon - 18.0, face];
                ui.centered_fit(Face::SemiBold, 12.5, words, ink, tab.name());
            }
            self.targets.push((rect, Action::Page(tab)));
        }
    }
}
