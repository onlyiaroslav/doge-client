//! Doge Client's interface, a resource pack the game carries (`assets/doge-ui`, drawn by
//! packaging/doge-ui/make.py): on from the first start, under the player's own packs, and turned
//! off in Resource Packs like any other. The title screen takes Doge's layout while it is on
//! (`crates/sunrise-client/src/title/doge.rs`).
use super::{Pack, RESOURCE_FORMAT, Source, pack_for};
use crate::{
    gfx::panorama::Faces,
    resource_source::{Resource, ResourceSource},
    settings::Settings,
    text::Text,
};
use std::path::Path;

pub const ID: &str = "doge_ui";
/// The sprite that tells the pack is on.
pub const LOGO: &str = "doge/logo";
/// Where the touch controls' icons are.
pub(crate) const TOUCH: &str = "doge/touch/";
/// In the game folder once the pack was turned on by itself: later it stays as the player left it.
const MARKER: &str = ".doge-ui";

macro_rules! files {
    ($($name:literal,)*) => {
        &[$(($name, include_bytes!(concat!("../../assets/doge-ui/", $name)))),*]
    };
}

const FILES: &[(&str, &[u8])] = files![
    "assets/minecraft/textures/gui/footer_separator.png",
    "assets/minecraft/textures/gui/header_separator.png",
    "assets/minecraft/textures/gui/inworld_footer_separator.png",
    "assets/minecraft/textures/gui/inworld_header_separator.png",
    "assets/minecraft/textures/gui/inworld_menu_background.png",
    "assets/minecraft/textures/gui/inworld_menu_list_background.png",
    "assets/minecraft/textures/gui/menu_background.png",
    "assets/minecraft/textures/gui/menu_list_background.png",
    "assets/minecraft/textures/gui/sprites/doge/bubble.png",
    "assets/minecraft/textures/gui/sprites/doge/bubble.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/doge/bubble_tail.png",
    "assets/minecraft/textures/gui/sprites/doge/icon/about.png",
    "assets/minecraft/textures/gui/sprites/doge/icon/accessibility.png",
    "assets/minecraft/textures/gui/sprites/doge/icon/chat.png",
    "assets/minecraft/textures/gui/sprites/doge/icon/controls.png",
    "assets/minecraft/textures/gui/sprites/doge/icon/language.png",
    "assets/minecraft/textures/gui/sprites/doge/icon/mods.png",
    "assets/minecraft/textures/gui/sprites/doge/icon/more.png",
    "assets/minecraft/textures/gui/sprites/doge/icon/packs.png",
    "assets/minecraft/textures/gui/sprites/doge/icon/skin.png",
    "assets/minecraft/textures/gui/sprites/doge/icon/sound.png",
    "assets/minecraft/textures/gui/sprites/doge/icon/video.png",
    "assets/minecraft/textures/gui/sprites/doge/logo.png",
    "assets/minecraft/textures/gui/sprites/doge/sitting.png",
    "assets/minecraft/textures/gui/sprites/doge/slider_fill.png",
    "assets/minecraft/textures/gui/sprites/doge/slider_fill.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/doge/title_shade.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/attack.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/base.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/camera.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/debug.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/drop.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/inventory.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/jump.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/knob.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/knob_held.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/leave.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/lock.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/lock_on.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/pause.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/plate.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/plate_on.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/plate_pressed.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/rise.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/run.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/run_man.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/shield.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/sink.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/sneak.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/sprint.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/swap.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/up.png",
    "assets/minecraft/textures/gui/sprites/doge/touch/use.png",
    "assets/minecraft/textures/gui/sprites/tooltip/background.png",
    "assets/minecraft/textures/gui/sprites/tooltip/background.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/tooltip/frame.png",
    "assets/minecraft/textures/gui/sprites/tooltip/frame.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/button.png",
    "assets/minecraft/textures/gui/sprites/widget/button.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/button_disabled.png",
    "assets/minecraft/textures/gui/sprites/widget/button_disabled.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/button_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/button_highlighted.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/checkbox.png",
    "assets/minecraft/textures/gui/sprites/widget/checkbox_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/checkbox_selected.png",
    "assets/minecraft/textures/gui/sprites/widget/checkbox_selected_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/realms_button.png",
    "assets/minecraft/textures/gui/sprites/widget/realms_button.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/realms_button_disabled.png",
    "assets/minecraft/textures/gui/sprites/widget/realms_button_disabled.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/realms_button_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/realms_button_highlighted.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/scroller.png",
    "assets/minecraft/textures/gui/sprites/widget/scroller.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/scroller_background.png",
    "assets/minecraft/textures/gui/sprites/widget/scroller_background.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/slider.png",
    "assets/minecraft/textures/gui/sprites/widget/slider.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/slider_handle.png",
    "assets/minecraft/textures/gui/sprites/widget/slider_handle.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/slider_handle_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/slider_handle_highlighted.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/slider_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/slider_highlighted.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/tab.png",
    "assets/minecraft/textures/gui/sprites/widget/tab.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/tab_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/tab_highlighted.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/tab_selected.png",
    "assets/minecraft/textures/gui/sprites/widget/tab_selected.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/tab_selected_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/tab_selected_highlighted.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/text_field.png",
    "assets/minecraft/textures/gui/sprites/widget/text_field.png.mcmeta",
    "assets/minecraft/textures/gui/sprites/widget/text_field_highlighted.png",
    "assets/minecraft/textures/gui/sprites/widget/text_field_highlighted.png.mcmeta",
    "assets/minecraft/textures/gui/tab_header_background.png",
    "assets/minecraft/textures/gui/title/background/panorama_0.png",
    "assets/minecraft/textures/gui/title/background/panorama_1.png",
    "assets/minecraft/textures/gui/title/background/panorama_2.png",
    "assets/minecraft/textures/gui/title/background/panorama_3.png",
    "assets/minecraft/textures/gui/title/background/panorama_4.png",
    "assets/minecraft/textures/gui/title/background/panorama_5.png",
    "pack.mcmeta",
    "pack.png",
];

/// How many texels a side of the world's cube has.
const WORLD: u32 = 1536;

/// The doge's world, which the launcher stands in and the title screen turns around with the pack
/// on: six faces, path traced by packaging/doge-ui/world.cpp. `now` as in [`Faces::carried`].
pub fn world(now: bool) -> Faces {
    let face = |i: usize| {
        let name = format!("assets/minecraft/textures/gui/title/background/panorama_{i}.png");
        let file = FILES.iter().find(|(file, _)| *file == name);
        file.map_or(&[][..], |(_, bytes)| *bytes)
    };
    Faces::carried(WORLD, std::array::from_fn(face), now)
}

pub fn pack() -> Option<Pack> {
    let files = FILES
        .iter()
        .map(|(name, bytes)| ((*name).to_owned(), Resource::bytes(bytes.to_vec())))
        .collect();
    let source = Source::Opened(ResourceSource::indexed(files));
    let title = Text::translate("starling.pack.doge_ui", &[]);
    pack_for(ID.into(), title, source, RESOURCE_FORMAT)
}

/// The touch controls' icons, as atlas images named by the id they draw by, without those `listed`
/// (the pack on, or another drawing its own). The controls need them whatever packs are on: Arc
/// hides Bedrock's buttons and draws its own from these, and with the pack left out of a player's
/// list only the attack button showed.
pub(crate) fn touch_icons(listed: impl Fn(&str) -> bool) -> Vec<(String, u32, u32, Vec<u8>)> {
    FILES
        .iter()
        .filter_map(|(name, bytes)| {
            let id = name
                .strip_prefix("assets/minecraft/textures/gui/sprites/")?
                .strip_suffix(".png")?;
            if !id.starts_with(TOUCH) || listed(id) {
                return None;
            }
            let (w, h, pixels) = crate::hud::decode_image_bytes(bytes).ok()?;
            Some((id.to_owned(), w, h, pixels))
        })
        .collect()
}

/// Turns the pack on in `settings` the first time the game starts from `game`, below every pack
/// the player chose; true when it did.
pub fn turn_on_once(game: &Path, settings: &mut Settings) -> bool {
    let marker = game.join(MARKER);
    if marker.exists() {
        return false;
    }
    if let Err(e) = std::fs::write(&marker, b"") {
        // Without its mark it would come back on every start.
        log::warn!("Doge UI: {}: {e}", marker.display());
        return false;
    }
    let packs = &mut settings.resource_packs;
    if packs.iter().any(|id| id == ID) {
        return false;
    }
    let at = packs
        .iter()
        .position(|id| id == "vanilla")
        .map_or(0, |i| i + 1);
    packs.insert(at, ID.to_owned());
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_touch_controls_have_their_icons_with_the_pack_off() {
        let all = touch_icons(|_| false);
        // What Arc draws, and one that only the Doge buttons do.
        for icon in [
            "drop",
            "run_man",
            "up",
            "sneak",
            "use",
            "shield",
            "inventory",
            "plate",
        ] {
            let id = format!("doge/touch/{icon}");
            assert!(all.iter().any(|(name, ..)| *name == id), "{id}");
        }
        assert!(all.iter().all(|(_, w, h, px)| px.len() as u32 == w * h * 4));
        // Another pack's own stays.
        let rest = touch_icons(|id| id == "doge/touch/drop");
        assert_eq!(rest.len() + 1, all.len());
    }

    #[test]
    fn the_pack_carries_every_file_drawn_for_it() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/doge-ui");
        let drawn = ResourceSource::directory(folder).list("");
        let carried: Vec<String> = FILES.iter().map(|(name, _)| (*name).to_owned()).collect();
        let sorted = |mut names: Vec<String>| {
            names.sort();
            names
        };
        assert_eq!(sorted(drawn), sorted(carried));
        let pack = pack().expect("its pack.mcmeta reads");
        assert!(pack.compatible, "made for this version");
        assert!(pack.icon_png().is_some());
        // `Graphics::vanilla_models_with_server_packs` counts on it: no block, no model, no mob.
        for (name, _) in FILES {
            assert!(
                name.starts_with("assets/minecraft/textures/gui/") || !name.contains('/'),
                "{name}"
            );
        }
    }

    #[test]
    fn it_turns_on_once_and_below_the_players_packs() {
        let game = tempfile::tempdir().unwrap();
        let mut settings = Settings {
            resource_packs: vec!["vanilla".into(), "file/mine.zip".into()],
            ..Settings::default()
        };
        assert!(turn_on_once(game.path(), &mut settings));
        assert_eq!(settings.resource_packs, ["vanilla", ID, "file/mine.zip"]);
        settings.resource_packs.retain(|id| id != ID);
        assert!(
            !turn_on_once(game.path(), &mut settings),
            "turned off for good"
        );
        assert_eq!(settings.resource_packs, ["vanilla", "file/mine.zip"]);
    }
}
