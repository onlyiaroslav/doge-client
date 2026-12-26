// Its page takes fingers, on the phone alone; what it switches works anywhere.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]
//! OpSec's page: what its guard (`guard.rs`) keeps from a server, an account's
//! own resource pack downloads, and whether chat is signed with the account's key. Kept in
//! `doge-privacy.json`; everything that hides is on at first, and chat is signed only for servers
//! that ask for it. What a server tried is told in a note and listed on the page.
use super::guard::{Choices, take_attempts};
use crate::game::ClientGame;
use crate::game::client_side::addons::Addon;
use crate::game::client_side::panel::{TALL, TOP, button, card, corner, fit, hit, lines, text};
use serde::{Deserialize, Serialize};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use sunrise_client::{
    hud::HudBatch,
    ui_theme::{Face, Ui, color},
};
use sunrise_game_data::privacy::Attempt;
use winit::event::{Touch, TouchPhase};

/// Whether chat carries the account's signature, which ties every message to it for good.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Signing {
    /// As Minecraft does.
    Always,
    /// On servers that take no message without one.
    #[default]
    Needed,
    /// Nowhere: a server that needs it turns the messages down.
    Never,
}

impl Signing {
    fn next(self) -> Self {
        match self {
            Self::Always => Self::Needed,
            Self::Needed => Self::Never,
            Self::Never => Self::Always,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Always => "signing.always",
            Self::Needed => "signing.needed",
            Self::Never => "signing.never",
        }
    }

    /// Whether to sign for a server that `enforces` it or not.
    fn signs(self, enforces: bool) -> bool {
        match self {
            Self::Always => true,
            Self::Needed => enforces,
            Self::Never => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    local_packs: bool,
    hidden_keys: bool,
    plain: bool,
    own_cache: bool,
    tell: bool,
    signing: Signing,
}

impl Default for Kept {
    fn default() -> Self {
        Self {
            local_packs: true,
            hidden_keys: true,
            plain: true,
            own_cache: true,
            tell: true,
            signing: Signing::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Switch {
    LocalPacks,
    HiddenKeys,
    Plain,
    OwnCache,
    Tell,
}

impl Switch {
    const ALL: [Self; 5] = [
        Self::LocalPacks,
        Self::HiddenKeys,
        Self::Plain,
        Self::OwnCache,
        Self::Tell,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::LocalPacks => "local_packs",
            Self::HiddenKeys => "hidden_keys",
            Self::Plain => "plain",
            Self::OwnCache => "own_cache",
            Self::Tell => "tell",
        }
    }
}

impl Kept {
    fn of(&mut self, switch: Switch) -> &mut bool {
        match switch {
            Switch::LocalPacks => &mut self.local_packs,
            Switch::HiddenKeys => &mut self.hidden_keys,
            Switch::Plain => &mut self.plain,
            Switch::OwnCache => &mut self.own_cache,
            Switch::Tell => &mut self.tell,
        }
    }

    fn apply(self) {
        Choices {
            local_packs: self.local_packs,
            hidden_keys: self.hidden_keys,
            plain: self.plain,
        }
        .apply();
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Open,
    Close,
    Turn(Switch),
    Signing,
}

/// The attempts the page lists.
const LISTED: usize = 4;

#[derive(Default)]
pub struct Privacy {
    kept: Option<Kept>,
    open: bool,
    /// What servers tried since the game started, the last one first.
    tried: Vec<String>,
    buttons: RefCell<Vec<([f32; 4], Act)>>,
    area: Cell<[f32; 4]>,
    density: Cell<f32>,
    finger: Option<u64>,
}

fn tr(key: &str) -> String {
    text(&format!("starling.privacy.{key}"))
}

fn file() -> PathBuf {
    crate::game::ClientGame::game_dir().join("doge-privacy.json")
}

fn told(attempt: &Attempt) -> String {
    let (key, what) = match attempt {
        Attempt::LocalPack(host) => ("tried.local_pack", host),
        Attempt::Key(key) => ("tried.key", key),
        Attempt::Channel(channel) => ("tried.channel", channel),
    };
    // A server chose it: only what reads as a name, and not much of it.
    let what: String = what
        .chars()
        .filter(char::is_ascii_graphic)
        .take(48)
        .collect();
    tr(key).replace("%s", &what)
}

impl Privacy {
    fn choices(&mut self) -> Kept {
        *self.kept.get_or_insert_with(|| {
            std::fs::read(file())
                .ok()
                .and_then(|json| serde_json::from_slice(&json).ok())
                .unwrap_or_default()
        })
    }

    fn act(&mut self, game: &mut ClientGame<'_>, act: Act) {
        let mut kept = self.choices();
        match act {
            Act::Open => self.open = true,
            Act::Close => self.open = false,
            Act::Turn(switch) => *kept.of(switch) ^= true,
            Act::Signing => kept.signing = kept.signing.next(),
        }
        if self.kept == Some(kept) {
            return;
        }
        kept.apply();
        game.client.server_packs.0.own_cache = kept.own_cache;
        self.kept = Some(kept);
        let saved = serde_json::to_vec_pretty(&kept)
            .map_err(std::io::Error::other)
            .and_then(|json| std::fs::write(file(), json));
        if let Err(e) = saved {
            log::warn!("Privacy: the choices were not saved: {e}");
        }
    }
}

impl Addon for Privacy {
    fn on_title(&self) -> bool {
        true
    }

    fn signs_chat(&mut self, game: &ClientGame<'_>) -> Option<bool> {
        let enforces = game
            .client
            .remote
            .as_ref()
            .is_some_and(|r| r.enforces_secure_chat);
        Some(self.choices().signing.signs(enforces))
    }

    /// Every frame: the choices before the first server is joined, and what one tried.
    fn frame(&mut self, game: &mut ClientGame<'_>) {
        if self.kept.is_none() {
            let kept = self.choices();
            kept.apply();
            game.client.server_packs.0.own_cache = kept.own_cache;
        }
        for attempt in take_attempts() {
            let text = told(&attempt);
            log::info!("Privacy: {text}");
            self.tried.insert(0, text.clone());
            self.tried.truncate(LISTED);
            if self.kept.is_some_and(|k| k.tell) {
                game.add_or_update_system_toast(
                    crate::game::toast_manager::SystemToastId::OfficialMod,
                    sunrise_client::toasts::SystemToast::new(
                        sunrise_game_data::text::Text::literal(tr("title")),
                        Some(sunrise_game_data::text::Text::literal(text)),
                    ),
                );
            }
        }
    }

    fn page_open(&self) -> bool {
        self.open
    }

    /// The page's touches: true when it took one.
    fn touch(&mut self, game: &mut ClientGame<'_>, touch: &Touch) -> bool {
        if self.finger == Some(touch.id) {
            if matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                self.finger = None;
            }
            return true;
        }
        if touch.phase != TouchPhase::Started {
            return false;
        }
        let d = self.density.get().max(0.1);
        let at = [touch.location.x as f32 / d, touch.location.y as f32 / d];
        let act = (self.buttons.borrow().iter())
            .find(|(r, _)| hit(*r, at))
            .map(|(_, act)| *act);
        if act.is_none() && !hit(self.area.get(), at) {
            return false;
        }
        self.finger = Some(touch.id);
        if let Some(act) = act {
            self.act(game, act);
        }
        true
    }

    /// The button on the pause menu, and its page.
    fn draw(&mut self, game: &mut ClientGame<'_>, batch: &mut HudBatch, at: Option<[f32; 4]>) {
        self.buttons.borrow_mut().clear();
        self.area.set([0.0; 4]);
        let Some(at) = at else {
            self.open = false;
            return;
        };
        let kept = self.choices();
        let privacy = &*self;
        let mut ui = Ui::new(&game.client.gui.atlas, batch, (-1.0, -1.0));
        privacy.density.set(ui.density);
        let mut drawn = Vec::new();
        let area = if privacy.open {
            privacy.draw_page(&mut ui, &mut drawn, kept)
        } else {
            corner(&mut ui, &mut drawn, at, &tr("title"), Act::Open)
        };
        ui.finish();
        privacy.area.set(area);
        *privacy.buttons.borrow_mut() = drawn;
    }
}

impl Privacy {
    fn draw_page(
        &self,
        ui: &mut Ui<'_>,
        drawn: &mut Vec<([f32; 4], Act)>,
        mut kept: Kept,
    ) -> [f32; 4] {
        let (x, w) = card(ui, drawn, &tr("title"), Act::Close);
        let mut y = TOP;
        let bw = 200.0;
        let each = ((ui.h - y - 110.0) / 6.0).clamp(TALL + 6.0, 82.0);
        let signing = kept.signing;
        let rows = Switch::ALL
            .into_iter()
            .map(|switch| {
                let on = *kept.of(switch);
                let state = text(if on { "starling.on" } else { "starling.off" });
                (switch.key(), state, Act::Turn(switch), on)
            })
            .chain([(
                "signing",
                tr(signing.key()),
                Act::Signing,
                signing != Signing::Always,
            )]);
        for (key, state, act, on) in rows {
            let name = fit(ui, Face::Semibold, 18.0, &tr(key), w - bw - 24.0);
            ui.text(Face::Semibold, 18.0, x, y, color::text(), &name);
            let about = lines(ui, 14.0, &tr(&format!("{key}.about")), w - bw - 24.0);
            for (i, line) in about.iter().take(2).enumerate() {
                let ly = y + 26.0 + i as f32 * 19.0;
                if ly + 19.0 <= y + each {
                    ui.text(Face::Regular, 14.0, x, ly, color::MUTED, line);
                }
            }
            let rect = [x + w - bw, y, bw, TALL];
            button(ui, drawn, rect, &state, act, on);
            y += each;
        }
        y += 4.0;
        if self.tried.is_empty() {
            ui.text(Face::Regular, 15.0, x, y, color::MUTED, &tr("quiet"));
        }
        for text in &self.tried {
            if y + 22.0 > ui.h {
                break;
            }
            let text = fit(ui, Face::Regular, 15.0, text, w);
            ui.text(Face::Regular, 15.0, x, y, color::accent(), &text);
            y += 22.0;
        }
        [0.0, 0.0, ui.w, ui.h]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_hides_at_first_and_chat_is_signed_where_it_must_be() {
        let mut kept: Kept = serde_json::from_str("{}").unwrap();
        assert!(Switch::ALL.into_iter().all(|s| *kept.of(s)));
        assert!(!kept.signing.signs(false) && kept.signing.signs(true));
        kept.signing = Signing::Never;
        *kept.of(Switch::Plain) = false;
        let json = serde_json::to_string(&kept).unwrap();
        assert_eq!(serde_json::from_str::<Kept>(&json).unwrap(), kept);
        assert!(!Signing::Never.signs(true) && Signing::Always.signs(false));
        let round = Signing::Always.next().next().next();
        assert_eq!(round, Signing::Always);
    }
}
