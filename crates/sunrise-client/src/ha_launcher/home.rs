//! What a player meets first: the page of a first start, which asks for a name and does the rest,
//! the Play page, and the way to everything that can be added to the game.
use super::Launcher;
use super::pages::{
    Action, CORNER, button, my3_accent, my3_accent_soft, my3_border, my3_card_bg, my3_muted,
    my3_surface, my3_text, my3_track, page_icon, wrap_text_lines,
};
use crate::ha_launcher::catalog::{OnboardingState, Page};
use crate::ha_launcher::client::Result;
use crate::ha_launcher::client::ui_theme::{Face, Icon, Ui, active_theme};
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
    fn draw_start(&mut self, ui: &mut Ui, [x, y, w, h]: [f32; 4], label: &str, action: Action) {
        if !self.launching {
            button(ui, &mut self.targets, [x, y, w, h], label, action, true);
            return;
        }
        ui.rounded(x, y, w, h, CORNER, my3_accent_soft());
        ui.stroke_rounded(x, y, w, h, CORNER, 1.6, my3_accent());
        let bar = (w - 28.0).max(40.0);
        ui.rounded(x + 14.0, y + h - 12.0, bar, 5.0, 2.5, my3_track());
        let part = (bar * 0.36).clamp(24.0, bar);
        let at = x + 14.0 + (bar - part) * self.anim.shimmer_phase.clamp(0.0, 1.0);
        ui.rounded(at, y + h - 12.0, part, 5.0, 2.5, my3_accent());
        let says = if self.installed() {
            "Starting Doge Client…"
        } else {
            "Opening setup…"
        };
        let words = [x + 12.0, y + 4.0, w - 24.0, h - 20.0];
        ui.centered_fit(Face::SemiBold, 15.0, words, my3_text(), says);
    }

    /// The whole screen of a first start.
    pub(super) fn draw_welcome(&mut self, ui: &mut Ui, w: f32, h: f32, ime_top: Option<f32>) {
        self.targets.clear();
        self.list_targets.clear();
        self.list_view = None;
        ui.draw_theme_background(0.0, 0.0, w, h, &active_theme());
        let typing = self.catalog.editing == Some("name");

        ui.sunrise_logo(18.0, 12.0, 28.0);
        ui.text(Face::SemiBold, 16.0, 54.0, 17.0, my3_text(), "Doge Client");
        let language = crate::doge_language::LANGUAGES[crate::doge_language::chosen()].1;
        let corner = [w - 18.0 - 104.0, 11.0, 104.0, 36.0];
        let label = format!("{language} v");
        let choose = Action::DogeLanguage;
        button(ui, &mut self.targets, corner, &label, choose, false);

        let discord = [corner[0] - 104.0, 11.0, 94.0, 36.0];
        let join = Action::Discord;
        button(ui, &mut self.targets, discord, "Discord", join, false);

        let cw = (w - 48.0).min(460.0);
        // The doge beside it where a phone held sideways has the room.
        let doge = if w >= cw + 260.0 { 200.0 } else { 0.0 };
        let x = (w - cw - doge) * 0.5 + doge;
        if doge > 0.0 {
            ui.doge_head(x - doge - 20.0, (h - doge) * 0.5, doge, 1.0);
        }
        // From the title to the last line under the button.
        let tall = 268.0;
        let mut y = ((h - tall) * 0.5 + 14.0).max(54.0);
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
            let label = "Use a Microsoft account";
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

    pub(super) fn draw_play(&mut self, ui: &mut Ui, x: f32, w: f32, h: f32, slide: f32) {
        let installed = self.installed();
        let top = ((h - 250.0) * 0.5).max(62.0) + slide;
        let title = if installed {
            "Ready to play"
        } else {
            "One download, then you play"
        };
        let big = if w < 320.0 { 20.0 } else { 26.0 };
        let title = ui.fit_text(Face::SemiBold, big, title, w);
        ui.text(Face::SemiBold, big, x, top + 26.0 - big, my3_text(), &title);
        let name = (self.login.profile.clone()).unwrap_or_else(|| self.catalog.config.name.clone());
        let about = if name.trim().is_empty() {
            "Minecraft 26.3".to_owned()
        } else {
            format!("Minecraft 26.3, as {name}")
        };
        let about = ui.fit_text(Face::Regular, 14.0, &about, w);
        ui.text(Face::Regular, 14.0, x, top + 36.0, my3_muted(), &about);
        let wide = w.min(420.0);
        let beside = (w - wide - 40.0).min(230.0);
        if beside >= 120.0 {
            let at = x + wide + (w - wide - beside) * 0.5;
            ui.doge_head(at, top + (228.0 - beside) * 0.5, beside, 1.0);
        }
        let (label, action) = match (self.error.is_some(), installed) {
            (true, true) => ("Try again", Action::Play),
            (false, true) => ("Play", Action::Play),
            _ => ("Install and play", Action::InstallAndPlay),
        };
        self.draw_start(ui, [x, top + 68.0, wide, 56.0], label, action);
        if self.launching {
            return;
        }
        let profile = format!("Profile {}", self.catalog.config.profile + 1);
        let tiles = [
            ("Add-ons", Action::Page(Page::Addons)),
            ("Touch buttons", Action::OpenControlEditor),
            ("Join our Discord", Action::Discord),
            (profile.as_str(), Action::Profile),
        ];
        let columns = if wide < 320.0 { 1 } else { 2 };
        let half = (wide - 10.0 * (columns - 1) as f32) / columns as f32;
        for (i, (label, action)) in tiles.into_iter().enumerate() {
            let at = [
                x + (i % columns) as f32 * (half + 10.0),
                top + 136.0 + (i / columns) as f32 * 52.0,
                half,
                42.0,
            ];
            button(ui, &mut self.targets, at, label, action, false);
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
        ui.text(Face::SemiBold, 21.0, x, top, my3_text(), "Add-ons");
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
            ui.icon(
                page_icon(page),
                cx + 18.0,
                cy + (tall - 20.0) * 0.5,
                20.0,
                my3_accent(),
            );
            let room = (wide - 92.0).max(60.0);
            let middle = cy + (tall - 40.0) * 0.5;
            ui.text(
                Face::SemiBold,
                15.5,
                cx + 54.0,
                middle,
                my3_text(),
                page.name(),
            );
            let about = ui.fit_text(Face::Regular, 12.5, about, room);
            ui.text(
                Face::Regular,
                12.5,
                cx + 54.0,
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
