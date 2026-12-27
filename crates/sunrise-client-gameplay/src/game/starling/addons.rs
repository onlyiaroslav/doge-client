//! Doge Client's official mods (official-mods/), which are no part of the game: each is a library
//! of its own that the player installs from the launcher's Official mods page. This is all the game
//! knows of them: the moments they are called at. With none installed nothing here does anything.
use super::{Screen, panel};
use std::sync::Mutex;
use sunrise_client::{gizmos::Gizmos, hud::HudBatch, title::Mode};
use sunrise_sim::sprint::Keys;
use winit::event::Touch;

type Game<'a> = crate::game::ClientGame<'a>;

/// An official mod in a game. It is out of the game's hands while one of its `&mut` calls runs, so
/// what it does there never calls it again.
pub trait Addon: Send {
    /// The start of the local player's tick.
    fn tick(&mut self, _game: &mut Game<'_>) {}
    /// Every frame, before its page is drawn.
    fn frame(&mut self, _game: &mut Game<'_>) {}
    /// The local player just before it moves.
    fn before_move(&mut self, _game: &mut Game<'_>) {}
    /// The keys the tick moves with.
    fn keys(&self, keys: Keys) -> Keys {
        keys
    }
    /// Whether the server is told the player stands on something.
    fn on_ground(&self, _game: &Game<'_>, on_ground: bool) -> bool {
        on_ground
    }
    /// The player's click hit entity `id`.
    fn hit(&mut self, _id: i32) {}
    fn full_light(&self) -> bool {
        false
    }
    fn takes_knockback(&self) -> bool {
        true
    }
    fn world_shapes(&self, _game: &Game<'_>, _alpha: f32, _camera: [f64; 3], _g: &mut Gizmos) {}
    /// Whether the account's key signs chat on the server joined; the game's own answer is `None`.
    fn signs_chat(&mut self, _game: &Game<'_>) -> Option<bool> {
        None
    }
    /// Whether what the player wrote goes to the server; `false` keeps it here.
    fn chat_may_go(&mut self, _game: &mut Game<'_>, _message: &str) -> bool {
        true
    }
    /// Whether its button is on the title screen too, before any server is joined.
    fn on_title(&self) -> bool {
        false
    }
    /// Its button at `at`, in the menus' own pixels, or its page; `None` where it has no place.
    fn draw(&mut self, _game: &mut Game<'_>, _batch: &mut HudBatch, _at: Option<[f32; 4]>) {}
    /// Its page's touches: true when it took one.
    fn touch(&mut self, _game: &mut Game<'_>, _touch: &Touch) -> bool {
        false
    }
    /// Its page is over the pause menu: the other buttons give way.
    fn page_open(&self) -> bool {
        false
    }
}

/// How an official mod is made for a game, by its id: one mod is made once, whoever asks twice.
type Make = fn() -> Box<dyn Addon>;
static MADE: Mutex<Vec<(&'static str, Make)>> = Mutex::new(Vec::new());

/// The mod `id` plays, with its strings: a language's code and its JSON file. A mod's library says
/// so as the game opens it, before any game is made.
pub fn install(id: &'static str, make: Make, lang: &'static [(&'static str, &'static str)]) {
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if made.iter().all(|(known, _)| *known != id) {
        made.push((id, make));
        panel::add_strings(lang);
    }
}

/// The official mods of this game.
pub struct Addons(Vec<Box<dyn Addon>>);

impl Default for Addons {
    fn default() -> Self {
        #[cfg(feature = "official-mods")]
        super::official::install();
        let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner()).clone();
        // The same places on the pause menu, whichever was opened first.
        made.sort_unstable_by_key(|(id, _)| *id);
        Self(made.into_iter().map(|(_, make)| make()).collect())
    }
}

impl Game<'_> {
    /// `f` with each mod, which the game does without meanwhile.
    fn each_addon(&mut self, mut f: impl FnMut(&mut dyn Addon, &mut Self, usize)) {
        if self.client.addons.0.is_empty() {
            return;
        }
        let mut addons = std::mem::take(&mut self.client.addons.0);
        for (i, addon) in addons.iter_mut().enumerate() {
            f(&mut **addon, self, i);
        }
        self.client.addons.0 = addons;
    }

    pub(in crate::game) fn tick_addons(&mut self) {
        self.each_addon(|addon, game, _| addon.tick(game));
    }

    pub(in crate::game) fn move_addons(&mut self) {
        self.each_addon(|addon, game, _| addon.before_move(game));
    }

    pub(in crate::game) fn frame_addons(&mut self) {
        self.each_addon(|addon, game, _| addon.frame(game));
    }

    /// Their buttons after the game's own, and the page of the one that has it open.
    pub(in crate::game) fn draw_addons(&mut self, batch: &mut HudBatch) {
        let open = self.client.addons.0.iter().position(|a| a.page_open());
        let title = self.client.title.0.as_ref();
        let on_title = title.is_some_and(|t| matches!(t.mode, Mode::Main));
        let paused = title.is_none() && self.client.screen == Screen::Paused;
        let covered = self.schematics_open();
        let right = batch.width.ceil() - 130.0;
        let mut places = 0.0;
        self.each_addon(|addon, game, i| {
            let at = if paused {
                // Under Schematics.
                Some([8.0, 32.0 + places * 24.0, 98.0, 20.0])
            } else {
                // Under the title's own Language button.
                (on_title && addon.on_title()).then_some([right, 54.0 + places * 24.0, 124.0, 20.0])
            };
            if at.is_some() {
                places += 1.0;
            }
            if at.is_none() || !covered && open.is_none_or(|open| open == i) {
                addon.draw(game, batch, at);
            }
        });
    }

    pub(in crate::game) fn addons_touch(&mut self, touch: &Touch) -> bool {
        let open = self.client.addons.0.iter().position(|a| a.page_open());
        let mut taken = false;
        self.each_addon(|addon, game, i| {
            taken = taken || open.is_none_or(|open| open == i) && addon.touch(game, touch);
        });
        taken
    }

    pub(in crate::game) fn addon_page_open(&self) -> bool {
        self.client.addons.0.iter().any(|a| a.page_open())
    }

    pub(in crate::game) fn addon_hit(&mut self, id: i32) {
        for addon in &mut self.client.addons.0 {
            addon.hit(id);
        }
    }

    pub(in crate::game) fn addon_keys(&self, keys: Keys) -> Keys {
        (self.client.addons.0.iter()).fold(keys, |keys, addon| addon.keys(keys))
    }

    pub(in crate::game) fn addon_ground(&self, on_ground: bool) -> bool {
        (self.client.addons.0.iter()).fold(on_ground, |on, addon| addon.on_ground(self, on))
    }

    pub(in crate::game) fn addon_light(&self) -> bool {
        self.client.addons.0.iter().any(|a| a.full_light())
    }

    pub(in crate::game) fn takes_knockback(&self) -> bool {
        self.client.addons.0.iter().all(|a| a.takes_knockback())
    }

    pub(in crate::game) fn addon_shapes(&self, alpha: f32, camera: [f64; 3], g: &mut Gizmos) {
        for addon in &self.client.addons.0 {
            addon.world_shapes(self, alpha, camera, g);
        }
    }

    /// Whether `message` goes to the server joined; the game's own world hears everything.
    pub(in crate::game) fn chat_may_go(&mut self, message: &str) -> bool {
        let mut goes = true;
        if self.client.integrated.is_none() {
            self.each_addon(|addon, game, _| goes = goes && addon.chat_may_go(game, message));
        }
        goes
    }

    /// The other players near, by entity, as their name tags say them.
    pub fn players_near(&self) -> Vec<(u32, String)> {
        self.remote_player_names()
    }

    /// Where the player last died, in the dimension they are in.
    pub fn death_here(&self) -> Option<[i32; 3]> {
        let (dimension, at) = self.common.level.last_death.as_ref()?;
        (sunrise_gameplay_common::game::Dim::from_id(dimension) == self.common.dim).then_some(*at)
    }

    /// Whether the server joined checks accounts, and so encrypts what it is sent; `None` with
    /// none joined.
    pub fn server_encrypts(&self) -> Option<bool> {
        let remote = self.client.remote.as_ref()?;
        (self.client.integrated.is_none()).then_some(remote.online_mode)
    }

    /// Whether the player sees the world and the game's own overlay, with no menu over them.
    pub fn plays_in_view(&self) -> bool {
        self.client.title.0.is_none()
            && self.client.screen == Screen::Playing
            && !self.client.chat_ui.hide_gui
    }

    /// Whether the account's key signs chat on the server joined: as Minecraft does, unless a mod
    /// has its say.
    pub(in crate::game) fn signs_chat(&mut self) -> bool {
        let mut signs = None;
        self.each_addon(|addon, game, _| signs = signs.or(addon.signs_chat(game)));
        signs.unwrap_or(true)
    }
}
