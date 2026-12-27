//! The official mods compiled into a computer's test game (`--features
//! sunrise-client-gameplay/official-mods`), which opens no mod libraries: they are not in this
//! repository, and `official-mods/` is where theirs is put or linked. The game players have is
//! built without the feature.
include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../official-mods/pc.rs"
));
