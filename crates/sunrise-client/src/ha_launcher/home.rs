//! What a player meets first: the page of a first start, which asks for a name and does the rest,
//! the Play page, and the way to everything that can be added to the game.
use super::Launcher;
use super::pages::{
    Action, CORNER, INK, button, icon_tile, my3_accent, my3_border, my3_card_bg, my3_muted,
    my3_surface, my3_text, my3_track, page_color, page_icon, plate, wrap_text_lines,
};
use crate::ha_launcher::catalog::{OnboardingState, Page};
use crate::ha_launcher::client::Result;
use crate::ha_launcher::client::ui_theme::{
    Face, Icon, Ui, WORDMARK_SHAPE, active_theme, color, motion,
};
use winit::event_loop::ActiveEventLoop;

/// The name a player gets who gives none.
const NOBODY: &str = "Player";
const ADDONS: [(Page, &str); 5] = [
    (Page::Official, "Made by Doge Client's developers"),
    (Page::Mods, "New blocks, items and features"),
    (Page::Packs, "Change how the game looks"),
    (Page::Shaders, "Better light and water. Heavy on a phone"),
    (Page::Installed, "What you have, and your worlds' files"),
];

/// How sharp the picture is: a name, percents of the screen's resolution, and what it is for.
/// Fewer pixels are what gives a phone the most FPS.
const SHARPNESS: [(&str, i32, &str); 3] = [
    ("Fast", 60, "Most FPS, softer picture"),
    ("Balanced", 80, "More FPS, still clear"),
    ("Sharp", 100, "Clearest picture"),
];

/// `name` as Minecraft takes one: 1 to 16 letters, digits and underscores.
fn player_name(name: &str) -> String {
    let kept: String = (name.trim().chars())
        .map(|c| if c == ' ' { '_' } else { c })
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(16)
        .collect();
    if starling_account::valid_offline_name(&kept) {
        kept
    } else {
        NOBODY.into()
    }
}

impl Launcher {
    fn installed(&self) -> bool {
        crate::ha_launcher::client::official_install::ready(&self.home)
    }

    /// Whether the first start's page is up: nothing is installed, and the player has not asked
    /// for the whole launcher.
    pub(super) fn welcome(&self) -> bool {
        self.catalog.page == Page::Play && !self.welcome_closed && !self.installed()
    }

    /// One button from here to the game: the name becomes the profile that plays, unless an account
    /// is signed in, and the setup finds everything answered.
    pub(super) fn install_and_play(&mut self, events: &ActiveEventLoop) -> Result<()> {
        if self.login.profile.is_none() {
            let name = player_name(&self.catalog.config.name);
            crate::ha_launcher::appearance::play_offline(&name);
            self.catalog.config.name = name;
        }
        self.catalog.editing = None;
        self.catalog.config.onboarding = OnboardingState::Chosen;
        self.catalog.config.save(&self.home)?;
        std::fs::write(
            crate::ha_launcher::client::logging::private_home()
                .join(crate::ha_launcher::QUICK_SETUP),
            b"",
        )?;
        self.action(events)
    }

    /// The button that starts the game, or what it says while it does.
    fn draw_start(&mut self, ui: &mut Ui, rect: [f32; 4], label: &str, action: Action) {
        let [x, y, w, h] = rect;
        if self.launching {
            ui.rounded(x, y, w, h, CORNER, my3_surface());
            ui.stroke_rounded(x, y, w, h, CORNER, 1.6, my3_accent());
            let bar = (w - 28.0).max(40.0);
            ui.rounded(x + 14.0, y + h - 14.0, bar, 5.0, 2.5, my3_track());
            let part = (bar * 0.36).clamp(24.0, bar);
            let at = x + 14.0 + (bar - part) * self.anim.shimmer_phase.clamp(0.0, 1.0);
            ui.rounded(at, y + h - 14.0, part, 5.0, 2.5, my3_accent());
            let says = if self.installed() {
                "Starting Doge Client…"
            } else {
                "Opening setup…"
            };
            let words = [x + 12.0, y + 4.0, w - 24.0, h - 20.0];
            ui.centered_fit(Face::SemiBold, 16.0, words, my3_text(), says);
            return;
        }
        // It breathes: a glow that comes and goes around it.
        let t = self.anim.clock;
        let still = motion::reduced_motion();
        let glow = if still {
            0.5
        } else {
            0.5 + 0.5 * (t * 2.1).sin()
        };
        for (i, out) in [7.0f32, 4.0, 2.0].into_iter().enumerate() {
            let light = color::with_alpha(my3_accent(), (0.06 + 0.05 * i as f32) * glow);
            let around = [x - out, y - out, w + 2.0 * out, h + 2.0 * out];
            ui.rounded(
                around[0],
                around[1],
                around[2],
                around[3],
                14.0 + out,
                light,
            );
        }
        // Lifted a step above the other buttons.
        let foot = color::hex(0x6E4308, 255);
        ui.rounded(x, y, w, h, 14.0, foot);
        let face = plate(ui, [x, y, w, h - 3.0], my3_accent(), 14.0);
        // A light runs over it every few seconds.
        let run = (t % 4.2) / 0.9;
        if run < 1.0 && !still {
            let band = w * 0.22;
            let at = x - band + (w + 2.0 * band) * run;
            let (none, white) = (color::hex(0xFFFFFF, 0), color::hex(0xFFFFFF, 90));
            ui.clipped([x + 6.0, y + 1.0, w - 12.0, face - 2.0], |ui| {
                ui.shade([at - band, y, band, face], [none, white, white, none]);
                ui.shade([at, y, band, face], [white, none, none, white]);
            });
        }
        let size = (h * 0.38).clamp(18.0, 28.0);
        let icon = size * 0.92;
        let words = ui.fit_text(Face::SemiBold, size, label, w - icon - 44.0);
        let wide = ui.measure(Face::SemiBold, size, &words) + icon + 10.0;
        let from = x + (w - wide) * 0.5;
        ui.icon(Icon::Play, from, y + (face - icon) * 0.5, icon, INK);
        let line = y + (face - size * 1.42) * 0.5;
        let after = from + icon + 10.0;
        ui.text(Face::SemiBold, size, after, line, INK, &words);
        self.targets.push((rect, action));
    }

    /// The whole screen of a first start.
    pub(super) fn draw_welcome(&mut self, ui: &mut Ui, w: f32, h: f32, ime_top: Option<f32>) {
        self.targets.clear();
        self.list_targets.clear();
        self.list_view = None;
        // `draw_behind` drew the world; the page that would lie under this one is not drawn over it.
        let typing = self.catalog.editing == Some("name");

        ui.wordmark(18.0, 10.0, 40.0, 1.0);
        let language = crate::doge_language::LANGUAGES[crate::doge_language::chosen()].1;
        let corner = [w - 18.0 - 104.0, 11.0, 104.0, 36.0];
        let label = format!("{language} v");
        let choose = Action::DogeLanguage;
        button(ui, &mut self.targets, corner, &label, choose, false);

        let discord = [corner[0] - 104.0, 11.0, 94.0, 36.0];
        let join = Action::Discord;
        button(ui, &mut self.targets, discord, "Discord", join, false);

        let upright = h > w;
        let cw = (w - 48.0).min(430.0);
        let x = if upright { (w - cw) * 0.5 } else { 34.0 };
        // From the title to the last line under the button.
        let tall = 268.0;
        let mut y = if upright {
            h - tall - 96.0
        } else {
            ((h - tall) * 0.5 + 14.0).max(58.0)
        };
        if let Some(top) = ime_top.filter(|_| typing) {
            // The name stays over the keyboard.
            y = y.min(top - 154.0);
        }
        // A phone held upright has the width for a smaller one.
        let big = if cw < 380.0 { 21.0 } else { 26.0 };
        let title = ui.fit_text(Face::SemiBold, big, "Minecraft Java, on your phone", cw);
        ui.text(Face::SemiBold, big, x, y, my3_text(), &title);
        y += big + 12.0;
        let about = "Pick a name and press the button. Doge Client does the rest.";
        for line in wrap_text_lines(ui, Face::Regular, 14.0, about, cw) {
            ui.text(Face::Regular, 14.0, x, y, my3_muted(), &line);
            y += 20.0;
        }
        y += 10.0;
        if let Some(account) = self.login.profile.clone() {
            ui.rounded(x, y, cw, 52.0, CORNER, my3_surface());
            ui.border(x, y, cw, 52.0, CORNER, my3_border());
            let line = format!("Playing as {account}");
            let line = ui.fit_text(Face::Medium, 15.0, &line, cw - 32.0);
            ui.text(Face::Medium, 15.0, x + 16.0, y + 15.0, my3_text(), &line);
        } else {
            let field = [x, y, cw, 52.0];
            let name = &self.catalog.config.name;
            ui.text_field(
                x,
                y,
                cw,
                52.0,
                "Your name in the game",
                name,
                NOBODY,
                typing,
            );
            self.targets.push((field, Action::Field("name")));
        }
        y += 62.0;
        self.draw_start(
            ui,
            [x, y, cw, 54.0],
            "Install and play",
            Action::InstallAndPlay,
        );
        y += 62.0;
        let note = "Downloads about 700 MB, only this time. Use Wi-Fi if you can.";
        for line in wrap_text_lines(ui, Face::Regular, 13.0, note, cw - 24.0) {
            ui.centered_fit(Face::Regular, 13.0, [x, y, cw, 20.0], my3_muted(), &line);
            y += 18.0;
        }
        y += 10.0;
        if !self.launching {
            let stacked = cw < 400.0;
            let half = if stacked { cw } else { (cw - 10.0) * 0.5 };
            let microsoft = [x, y, half, 38.0];
            let account = Action::MicrosoftAccount;
            let label = "Microsoft account";
            button(ui, &mut self.targets, microsoft, label, account, false);
            let more = if stacked {
                [x, y + 46.0, half, 38.0]
            } else {
                [x + half + 10.0, y, half, 38.0]
            };
            let all = Action::Welcome(false);
            button(ui, &mut self.targets, more, "More options", all, false);
        }
        if let Some(error) = &self.error {
            let line = ui.fit_text(Face::Regular, 12.5, error, w - 36.0);
            let across = [18.0, h - 26.0, w - 36.0, 18.0];
            ui.centered_fit(Face::Regular, 12.5, across, active_theme().danger, &line);
        }
    }

    /// The sharpness the game draws at, read again every second.
    fn sharpness(&mut self) -> i32 {
        let now = self.anim.clock;
        if self.sharp.is_none_or(|(at, _)| now - at > 1.0) {
            let settings = self.catalog.config.game_settings(&self.home);
            self.sharp = Some((now, settings.sunrise.resolution_scale as i32));
        }
        self.sharp.map_or(100, |(_, percent)| percent)
    }

    pub(super) fn draw_play(&mut self, ui: &mut Ui, x: f32, w: f32, h: f32, slide: f32) {
        let installed = self.installed();
        let upright = h > w + x;
        let wide = if upright {
            w
        } else {
            (w * 0.47).clamp(250.0, 360.0)
        };
        let mark = (h * 0.19)
            .min(wide * 0.92 / WORDMARK_SHAPE)
            .clamp(40.0, 92.0);
        // From the wordmark to the last row.
        let tall = mark + 34.0 + 68.0 + 76.0 + 48.0;
        let mut y = if upright {
            // Over the links in the corner.
            h - tall - 52.0
        } else {
            ((h - tall) * 0.5).max(10.0)
        } + slide;
        ui.wordmark(x, y, mark, 1.0);
        y += mark + 8.0;
        let name = (self.login.profile.clone()).unwrap_or_else(|| self.catalog.config.name.clone());
        let about = if !installed {
            "One download, then you play".to_owned()
        } else if name.trim().is_empty() {
            "Minecraft 26.3".to_owned()
        } else {
            format!("Minecraft 26.3, as {name}")
        };
        let about = ui.fit_text(Face::Medium, 14.5, &about, wide);
        ui.text(Face::Medium, 14.5, x, y, my3_text(), &about);
        y += 26.0;
        let (label, action) = match (self.error.is_some(), installed) {
            (true, true) => ("Try again", Action::Play),
            (false, true) => ("Play", Action::Play),
            _ => ("Install and play", Action::InstallAndPlay),
        };
        self.draw_start(ui, [x, y, wide, 62.0], label, action);
        if self.launching {
            return;
        }
        y += 72.0;

        // The one setting that decides most of the FPS, in three words.
        let percent = self.sharpness();
        let on = SHARPNESS.iter().position(|(_, p, _)| *p == percent);
        let hint = on.map_or_else(
            || format!("Resolution {percent}%"),
            |i| SHARPNESS[i].2.to_owned(),
        );
        ui.text(Face::SemiBold, 13.0, x, y, my3_text(), "Picture");
        let hint = ui.fit_text(Face::Regular, 12.5, &hint, wide - 72.0);
        let across = ui.measure(Face::Regular, 12.5, &hint);
        ui.text(
            Face::Regular,
            12.5,
            x + wide - across,
            y + 0.5,
            my3_muted(),
            &hint,
        );
        y += 21.0;
        let quiet = color::with_alpha(active_theme().surface, 0.88);
        ui.rounded(x, y, wide, 42.0, 11.0, quiet);
        ui.border(x, y, wide, 42.0, 11.0, my3_border());
        let each = (wide - 8.0) / SHARPNESS.len() as f32;
        for (i, (name, percent, _)) in SHARPNESS.into_iter().enumerate() {
            let rect = [x + 4.0 + i as f32 * each, y + 4.0, each, 34.0];
            let picked = on == Some(i);
            let ink = if picked {
                plate(ui, rect, my3_accent(), 8.0);
                INK
            } else {
                my3_text()
            };
            let words = [rect[0] + 4.0, rect[1], rect[2] - 8.0, 30.0];
            ui.centered_fit(Face::SemiBold, 14.0, words, ink, name);
            let hit = [rect[0], y - 2.0, each, 46.0];
            self.targets.push((hit, Action::Sharpness(percent)));
        }
        y += 54.0;

        let profile = format!("Profile {}", self.catalog.config.profile + 1);
        let tiles = [
            (
                Icon::Gamepad,
                0x7ADB92,
                "Buttons",
                Action::OpenControlEditor,
            ),
            (Icon::Person, 0x7FA2FF, "Discord", Action::Discord),
            (Icon::Folder, 0xFFA45C, profile.as_str(), Action::Profile),
        ];
        let gap = 8.0;
        let each = (wide - gap * 2.0) / 3.0;
        for (i, (icon, tint, label, action)) in tiles.into_iter().enumerate() {
            let rect = [x + i as f32 * (each + gap), y, each, 44.0];
            let face = plate(ui, rect, active_theme().surface_bright, CORNER);
            let glyph = 17.0;
            let words = ui.fit_text(Face::SemiBold, 13.0, label, each - glyph - 20.0);
            let long = ui.measure(Face::SemiBold, 13.0, &words) + glyph + 6.0;
            let from = rect[0] + (each - long) * 0.5;
            let tint = color::hex(tint, 255);
            ui.icon(icon, from, y + (face - glyph) * 0.5, glyph, tint);
            let line = y + (face - 18.5) * 0.5;
            ui.text(
                Face::SemiBold,
                13.0,
                from + glyph + 6.0,
                line,
                my3_text(),
                &words,
            );
            self.targets.push((rect, action));
        }
    }

    /// The card of a newer Doge Client, over whatever page is open.
    pub(super) fn draw_update(&mut self, ui: &mut Ui, w: f32, h: f32) {
        let Some(card) = self.update.card() else {
            return;
        };
        // It waits for what the player is in the middle of.
        if self.launching || self.catalog.busy() || self.login.visible {
            return;
        }
        self.targets.clear();
        self.list_targets.clear();
        self.list_view = None;
        let dim = crate::ha_launcher::client::hud::rgba(0, 0, 0, 180);
        ui.fill(0.0, 0.0, w, h, dim);
        let cw = (w - 32.0).min(460.0);
        let room = cw - 44.0;
        let body = wrap_text_lines(ui, Face::Regular, 14.0, &card.body, room);
        let news: Vec<String> = (card.news.iter())
            .flat_map(|line| {
                let line = format!("\u{2022} {line}");
                wrap_text_lines(ui, Face::Regular, 13.5, &line, room)
            })
            .collect();
        let bar = card.progress.is_some();
        let ch = 126.0
            + body.len() as f32 * 20.0
            + news.len() as f32 * 19.0
            + if bar { 24.0 } else { 0.0 };
        let (x, mut y) = ((w - cw) * 0.5, ((h - ch) * 0.5).max(8.0));
        ui.rounded(x, y, cw, ch, CORNER, my3_surface());
        ui.border(x, y, cw, ch, CORNER, my3_border());
        let foot = y + ch - 60.0;
        y += 20.0;
        ui.text(Face::SemiBold, 20.0, x + 22.0, y, my3_text(), &card.title);
        y += 34.0;
        for line in &body {
            ui.text(Face::Regular, 14.0, x + 22.0, y, my3_muted(), line);
            y += 20.0;
        }
        for line in &news {
            ui.text(Face::Regular, 13.5, x + 22.0, y, my3_text(), line);
            y += 19.0;
        }
        if let Some(done) = card.progress {
            ui.rounded(x + 22.0, y + 8.0, room, 8.0, 4.0, my3_track());
            ui.rounded(
                x + 22.0,
                y + 8.0,
                (room * done).max(8.0),
                8.0,
                4.0,
                my3_accent(),
            );
        }
        let n = card.buttons.len() as f32;
        let bw = (room - 10.0 * (n - 1.0)) / n;
        for (i, label) in card.buttons.iter().enumerate() {
            // The main one on the right, under the thumb.
            let bx = x + cw - 22.0 - bw - i as f32 * (bw + 10.0);
            let main = i == 0 && card.buttons.len() > 1;
            let at = [bx, foot, bw, 42.0];
            button(ui, &mut self.targets, at, label, Action::Update(i), main);
        }
    }

    pub(super) fn draw_addons(&mut self, ui: &mut Ui, x: f32, w: f32, h: f32, top: f32) {
        ui.text(Face::SemiBold, 22.0, x, top, my3_text(), "Add-ons");
        let columns = if w < 430.0 { 1 } else { 2 };
        let rows = ADDONS.len().div_ceil(columns);
        let gap = 10.0;
        let first = top + 38.0;
        let tall = ((h - 40.0 - first) / rows as f32 - gap).clamp(44.0, 84.0);
        let wide = (w - gap * (columns - 1) as f32) / columns as f32;
        for (i, (page, about)) in ADDONS.into_iter().enumerate() {
            let cx = x + (i % columns) as f32 * (wide + gap);
            let cy = first + (i / columns) as f32 * (tall + gap);
            ui.rounded(cx, cy, wide, tall, CORNER, my3_card_bg());
            ui.border(cx, cy, wide, tall, CORNER, my3_border());
            let size = (tall - 22.0).clamp(30.0, 44.0);
            let at = [cx + 14.0, cy + (tall - size) * 0.5];
            icon_tile(ui, page_icon(page), at[0], at[1], size, page_color(page));
            let text = at[0] + size + 14.0;
            let room = (cx + wide - 36.0 - text).max(60.0);
            let middle = cy + (tall - 40.0) * 0.5;
            ui.text(Face::SemiBold, 15.5, text, middle, my3_text(), page.name());
            let about = ui.fit_text(Face::Regular, 12.5, about, room);
            ui.text(
                Face::Regular,
                12.5,
                text,
                middle + 22.0,
                my3_muted(),
                &about,
            );
            let mark = [cx + wide - 28.0, cy + (tall - 12.0) * 0.5];
            ui.icon(Icon::ArrowRight, mark[0], mark[1], 12.0, my3_muted());
            let rect = [cx, cy, wide, tall];
            self.list_targets.push((rect, Action::Page(page)));
            self.targets.push((rect, Action::Page(page)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::player_name;

    #[test]
    fn any_name_becomes_one_the_game_takes() {
        assert_eq!(player_name("Steve"), "Steve");
        assert_eq!(
            player_name(" Il mio nome è lungo assai "),
            "Il_mio_nome__lun"
        );
        assert_eq!(player_name("アジミ"), "Player");
        assert_eq!(player_name(""), "Player");
    }
}
