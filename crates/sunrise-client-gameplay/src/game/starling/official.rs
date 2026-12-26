//! The official mods compiled into a computer's test game (`--features
//! sunrise-client-gameplay/official-mods`), which opens no mod libraries. The game players have is
//! built without the feature: it holds none of this.
#[path = "../../../../../official-mods/doge_cheats/src/cheats.rs"]
mod cheats;
#[path = "../../../../../official-mods/doge_opsec/src/guard.rs"]
mod guard;
#[path = "../../../../../official-mods/doge_opsec/src/page.rs"]
mod page;

macro_rules! lang {
    ($id:literal) => {
        &[
            (
                "en_us",
                include_str!(concat!(
                    "../../../../../official-mods/",
                    $id,
                    "/src/lang/en_us.json"
                )),
            ),
            (
                "it_it",
                include_str!(concat!(
                    "../../../../../official-mods/",
                    $id,
                    "/src/lang/it_it.json"
                )),
            ),
        ]
    };
}

pub(super) fn install() {
    use super::addons::install;
    sunrise_game_data::privacy::stand_guard(&guard::OpSec);
    install(
        "doge_cheats",
        || Box::<cheats::Cheats>::default(),
        lang!("doge_cheats"),
    );
    install(
        "doge_opsec",
        || Box::<page::Privacy>::default(),
        lang!("doge_opsec"),
    );
}
