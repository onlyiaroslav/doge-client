//! The Official mods page: Doge Client's own mods. Free Look is in the game, with its switch here;
//! the others are not, and each is downloaded here and plays from the next Play (`doge_mods`).
use super::Launcher;
use super::pages::{Action, button, my3_border, my3_muted, my3_text, toggle, wrap_text_lines};
use crate::ha_launcher::client::ui_theme::{Face, Ui};
use sunrise_client::doge_mods::{self, OfficialMod, State};

const INTRO: &str = "Mods made by Doge Client's own developers. Free Look comes with the game; the \
     others are on from the next Play once you download them.";
const FREE_LOOK: &str = "Hold Alt to look around yourself in third person while you keep facing the \
     same way. On touch, add a button for it: Customize Controls, Add, Free Look (Alt). Some servers \
     don't allow it.";
const NONE: &str =
    "Mods made by Doge Client's own developers. This build comes with Free Look alone.";

fn megabytes(one: &OfficialMod) -> String {
    let bytes = one.package.size + one.library.size;
    format!("Download, {:.1} MB", bytes as f64 / 1e6)
}

impl Launcher {
    pub(super) fn draw_official(&mut self, ui: &mut Ui, x: f32, w: f32, h: f32, top: f32) {
        ui.text(Face::SemiBold, 21.0, x, top, my3_text(), "Official mods");
        let mut y = top + 32.0;
        let mods = doge_mods::official();
        let intro = if mods.is_empty() { NONE } else { INTRO };
        for line in wrap_text_lines(ui, Face::Regular, 13.5, intro, w) {
            ui.text(Face::Regular, 13.5, x, y, my3_muted(), &line);
            y += 19.0;
        }
        y += 14.0;
        let game = self.catalog.config.game_home(&self.home);
        let private = sunrise_client::logging::private_home();
        // Beside the text where there is room for both, under it on a narrow screen.
        let beside = w >= 420.0;
        let bw = 148.0;
        let room = if beside { w - bw - 24.0 } else { w };
        ui.fill(x, y, w, 1.0, my3_border());
        y += 14.0;
        let switch = [x + w - 128.0, y - 6.0, 128.0, 38.0];
        let on = crate::ha_launcher::client::settings::Settings::load(&game.join("options.txt"))
            .sunrise
            .free_look;
        toggle(ui, &mut self.targets, switch, on, Action::ToggleFreeLook);
        ui.text(Face::SemiBold, 17.0, x, y, my3_text(), "Free Look");
        y += if beside { 25.0 } else { 38.0 };
        for line in wrap_text_lines(ui, Face::Regular, 13.5, FREE_LOOK, room) {
            ui.text(Face::Regular, 13.5, x, y, my3_muted(), &line);
            y += 19.0;
        }
        y += 14.0;
        for one in mods {
            if y > h {
                break;
            }
            ui.fill(x, y, w, 1.0, my3_border());
            y += 14.0;
            let start = y;
            let state = one.state(&game, &private);
            ui.text(Face::SemiBold, 17.0, x, y, my3_text(), &one.name);
            y += 25.0;
            for line in wrap_text_lines(ui, Face::Regular, 13.5, one.about(), room) {
                ui.text(Face::Regular, 13.5, x, y, my3_muted(), &line);
                y += 19.0;
            }
            let mut at = if beside {
                [x + w - bw, start, bw, 38.0]
            } else {
                y += 8.0;
                [x, y, bw, 38.0]
            };
            let install = Action::InstallOfficial(&one.id);
            let remove = Action::RemoveOfficial(&one.id);
            match state {
                State::Absent => {
                    button(ui, &mut self.targets, at, &megabytes(one), install, true);
                }
                State::Installed => button(ui, &mut self.targets, at, "Remove", remove, false),
                State::Outdated => {
                    button(ui, &mut self.targets, at, "Update", install, true);
                    if beside {
                        at[1] += 46.0;
                    } else {
                        at[0] += bw + 10.0;
                    }
                    button(ui, &mut self.targets, at, "Remove", remove, false);
                }
            }
            y = y.max(at[1] + at[3]) + 14.0;
        }
    }
}
