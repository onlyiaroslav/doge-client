//! The Official mods page: Doge Client's own mods, which the game does not contain. Each is
//! downloaded here and plays from the next Play (`doge_mods`).
use super::Launcher;
use super::pages::{Action, button, my3_border, my3_muted, my3_text, wrap_text_lines};
use crate::ha_launcher::catalog::official_name;
use crate::ha_launcher::client::ui_theme::{Face, Ui};
use sunrise_client::doge_mods::{self, OfficialMod, State};

const INTRO: &str =
    "They are not part of the game. What you download here is on from the next Play.";
const NONE: &str = "This build of Doge Client comes without them.";

/// What a mod does, and what to know before it is downloaded.
fn about(id: &str) -> &'static str {
    match id {
        "doge_cheats" => {
            "Flight, player and chest finders, aura, totems. They work in single player and on \
             servers you say allow them; elsewhere they can get you banned."
        }
        "doge_opsec" => {
            "Refuses resource packs aimed at your home network, hides your mods and keys from \
             servers, and signs chat only where a server requires it."
        }
        _ => "",
    }
}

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
        for one in mods {
            if y > h {
                break;
            }
            ui.fill(x, y, w, 1.0, my3_border());
            y += 14.0;
            let start = y;
            let state = one.state(&game, &private);
            let name = official_name(&one.id);
            ui.text(Face::SemiBold, 17.0, x, y, my3_text(), name);
            y += 25.0;
            for line in wrap_text_lines(ui, Face::Regular, 13.5, about(&one.id), room) {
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
