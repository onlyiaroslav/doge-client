// Its panel takes fingers, on the phone alone; the overlay is drawn anywhere.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]
//! Doge Client's schematics: a building from a file (`sunrise_client::schematic`) shown in the
//! world as see-through blocks where they are still to be placed. A block in the wrong place is
//! boxed in red, one of the right kind turned the wrong way in yellow. Nothing is placed for the
//! player and nothing is sent: only what the client already sees is compared.
//!
//! The Schematics button on the pause menu opens the list of files (`schematics/`), which the
//! phone's file picker adds to from Downloads, and with a building loaded the pages about it: its
//! layers with a plan seen from above, its materials against what the player carries, and its
//! measures. Move closes the menu and leaves a row of buttons at the top, to walk around the
//! building while it is moved, turned and cut into layers. Where it stands is kept for its world
//! and dimension (`schematics/placement.json`).
use super::Screen;
use super::panel::{TALL, TOP, button, card, fit, hit, lines, more, progress, row, text};
use super::text_displays::{TranslucentDisplayCollector, has_special_model};
use serde::{Deserialize, Serialize};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use sunrise_client::{
    camera::joml::Mat4,
    gfx::TRANSLUCENT_ITEM_OVERLAY,
    gizmos::Gizmos,
    hud::HudBatch,
    lang,
    mesher::Vertex,
    schematic::{Block, DIR, Schematic, is_schematic},
    ui_theme::{Face, Ui, color},
};
use sunrise_items::items::ItemStack;
use sunrise_world::chunk::BlockState;
use sunrise_world::registry::BlockStateId;
use winit::event::{Touch, TouchPhase};

/// How far the overlay reaches from the player, in blocks, and how many blocks and boxes at most.
const REACH: [i32; 3] = [40, 28, 40];
const MOST_GHOSTS: usize = 2000;
const MOST_MARKS: usize = 250;
/// How many places are compared in one frame: a big building takes a few frames, not one long one.
const LOOKS: i32 = 32_000;
/// How often the world is compared again while nothing moves.
const COMPARE_EVERY: Duration = Duration::from_millis(500);
/// A ghost is a hair smaller than a block, so it never fights with a face beside it.
const GHOST_SCALE: f32 = 0.985;
const GHOST_ALPHA: u32 = 0xa8;
/// Full sky and block light: a ghost shows at night too.
const BRIGHT: u32 = 240 | 240 << 8;

const GOLD: u32 = 0xFFF2_B63A;
const RED: u32 = 0xFFFF_4040;
const YELLOW: u32 = 0xFFFF_E060;
/// The most cells a side of the plan has: a longer building is drawn a cell every few blocks.
const PLAN: i32 = 96;
/// What a shulker box and a player's own slots hold.
const BOX_SLOTS: u32 = 27;
const OWN_SLOTS: usize = 36;

/// What is shown of the building's height.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum Layers {
    #[default]
    All,
    One(i32),
    UpTo(i32),
    /// From a layer up.
    From(i32),
    /// The layer the player stands in.
    Player,
}

/// `Layers` without their number: what the buttons choose between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    All,
    One,
    UpTo,
    From,
    Player,
}

impl Mode {
    const ALL: [Self; 5] = [Self::All, Self::One, Self::UpTo, Self::From, Self::Player];

    fn key(self) -> &'static str {
        match self {
            Self::All => "mode.all",
            Self::One => "mode.one",
            Self::UpTo => "mode.up_to",
            Self::From => "mode.from",
            Self::Player => "mode.player",
        }
    }
}

impl Layers {
    /// `feet` is the layer the player stands in.
    fn shows(self, y: i32, feet: i32) -> bool {
        match self {
            Self::All => true,
            Self::One(layer) => y == layer,
            Self::UpTo(layer) => y <= layer,
            Self::From(layer) => y >= layer,
            Self::Player => y == feet,
        }
    }

    fn mode(self) -> Mode {
        match self {
            Self::All => Mode::All,
            Self::One(_) => Mode::One,
            Self::UpTo(_) => Mode::UpTo,
            Self::From(_) => Mode::From,
            Self::Player => Mode::Player,
        }
    }

    /// The same layer another way; the player's own when there was none.
    fn as_mode(self, mode: Mode, feet: i32, height: i32) -> Self {
        let layer = match self {
            Self::One(l) | Self::UpTo(l) | Self::From(l) => l,
            Self::All => 0,
            Self::Player => feet,
        }
        .clamp(0, (height - 1).max(0));
        match mode {
            Mode::All => Self::All,
            Mode::One => Self::One(layer),
            Mode::UpTo => Self::UpTo(layer),
            Mode::From => Self::From(layer),
            Mode::Player => Self::Player,
        }
    }

    fn next(self, feet: i32, height: i32) -> Self {
        let at = Mode::ALL
            .iter()
            .position(|m| *m == self.mode())
            .unwrap_or_default();
        self.as_mode(Mode::ALL[(at + 1) % Mode::ALL.len()], feet, height)
    }

    /// The layer above or below; from all of them, or from the player's, one alone.
    fn moved(self, by: i32, feet: i32, height: i32) -> Self {
        let to = |layer: i32| (layer + by).clamp(0, (height - 1).max(0));
        match self {
            Self::All => Self::One(if by > 0 { 0 } else { (height - 1).max(0) }),
            Self::One(layer) => Self::One(to(layer)),
            Self::UpTo(layer) => Self::UpTo(to(layer)),
            Self::From(layer) => Self::From(to(layer)),
            Self::Player => Self::One(to(feet)),
        }
    }
}

/// Where a building stands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Placement {
    file: String,
    /// The world (its name or the server's address) and dimension it stands in.
    world: String,
    dimension: String,
    /// The corner with the smallest coordinates.
    origin: [i32; 3],
    /// Quarter turns clockwise, seen from above.
    turns: u8,
    #[serde(default)]
    layers: Layers,
    shown: bool,
    /// The card with the next block to place is put away.
    #[serde(default)]
    guide_off: bool,
}

/// A place in the turned box, back in the file's.
fn unturned([sx, _, sz]: [i32; 3], [x, y, z]: [i32; 3], turns: u8) -> [i32; 3] {
    match turns % 4 {
        0 => [x, y, z],
        1 => [z, y, sz - 1 - x],
        2 => [sx - 1 - x, y, sz - 1 - z],
        _ => [sx - 1 - z, y, x],
    }
}

fn turned_size([sx, sy, sz]: [i32; 3], turns: u8) -> [i32; 3] {
    if turns.is_multiple_of(2) {
        [sx, sy, sz]
    } else {
        [sz, sy, sx]
    }
}

/// How what stands in the world compares with what should.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Right,
    Missing,
    /// The right block, facing another way.
    Turned,
    Wrong,
}

struct Building {
    schematic: Schematic,
    placement: Placement,
    /// The palette's states as turned now; none for air and for a block this version lacks.
    states: Vec<Option<BlockStateId>>,
    unknown: usize,
    blocks: u32,
}

/// The overlay around the player, made anew now and then: its vertices from `anchor`.
#[derive(Default)]
struct Overlay {
    anchor: [i32; 3],
    made: Option<Instant>,
    ghosts: Vec<Vertex>,
    marks: Vec<([i32; 3], u32)>,
    /// The nearest block still to place, its item and its name.
    next: Option<Next>,
    /// How many are still to place in reach.
    left: usize,
}

#[derive(Clone, Debug, PartialEq)]
struct Next {
    at: [i32; 3],
    item: String,
    name: String,
}

/// The world being compared around `anchor`, up to layer `y`.
#[derive(Default)]
struct Scan {
    anchor: [i32; 3],
    y: Option<i32>,
    missing: Vec<(i32, [i32; 3], BlockStateId)>,
    marks: Vec<([i32; 3], u32)>,
    left: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Panel {
    #[default]
    Closed,
    Files,
    Layers,
    Materials,
    Measures,
    /// The row of buttons over the game.
    Moving,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Open,
    Close,
    Go(Panel),
    Page,
    /// The phone's file picker, in Downloads.
    Import,
    Load(usize),
    Move,
    Here,
    Show,
    Remove,
    /// Ahead of the player and to their right, in blocks, and up.
    Shift([i32; 3]),
    Turn,
    /// The next way of showing layers, or this one.
    Layers,
    Mode(Mode),
    Layer(i32),
    /// The lowest layer with something still to place.
    Unfinished,
    /// Takes the next block to place in the hand, from the hotbar.
    Pick,
    /// The card about it, or none.
    Guide,
    /// Materials of the shown layers alone, or of them all.
    Shown,
}

/// What is needed of one item, in items.
#[derive(Clone, Debug, PartialEq)]
struct Material {
    item: String,
    name: String,
    placed: u32,
    wanted: u32,
    /// In the player's inventory now, and what a stack of it holds.
    carried: u32,
    stack: u32,
}

impl Material {
    fn left(&self) -> u32 {
        self.wanted - self.placed
    }
}

/// The building counted against the world: its materials and, for each layer, the blocks placed
/// and wanted.
#[derive(Default)]
struct Count {
    materials: Vec<Material>,
    layers: Vec<[u32; 2]>,
    /// Blocks where the world has not come yet, counted as still to place.
    unseen: u32,
}

/// The shown layers seen from above: runs of one ink, `step` blocks a cell.
#[derive(Default)]
struct Plan {
    step: i32,
    cells: [i32; 2],
    runs: Vec<([i32; 2], i32, u32)>,
}

type Read = (Placement, Result<Schematic, String>);

#[derive(Default)]
pub struct Schematics {
    panel: Panel,
    files: Vec<String>,
    page: usize,
    building: Option<Building>,
    reading: Option<(String, mpsc::Receiver<Read>)>,
    /// What is read was just chosen: it goes before the player once its size is known.
    fresh: bool,
    failed: Option<String>,
    count: Count,
    plan: Plan,
    /// The materials of the shown layers alone.
    only_shown: bool,
    /// How many rows the page drawn last had room for.
    rows: Cell<usize>,
    overlay: Overlay,
    scan: Option<Scan>,
    /// The world and dimension whose placement was looked for.
    looked: Option<[String; 2]>,
    buttons: RefCell<Vec<([f32; 4], Act)>>,
    /// The panel's own rectangle, and pixels to a dp, as last drawn.
    area: Cell<[f32; 4]>,
    density: Cell<f32>,
    /// The finger that came down on the panel: its until it lifts.
    finger: Option<u64>,
}

fn tr(key: &str) -> String {
    text(&format!("starling.schematics.{key}"))
}

/// `%1$s`, `%2$s`... and a lone `%s`, filled in.
fn trf(key: &str, args: &[&str]) -> String {
    let mut text = tr(key);
    for (i, arg) in args.iter().enumerate() {
        text = text.replace(&format!("%{}$s", i + 1), arg);
    }
    text.replace("%s", args.first().copied().unwrap_or_default())
}

fn dir() -> PathBuf {
    crate::game::ClientGame::game_dir().join(DIR)
}

fn saved() -> PathBuf {
    dir().join("placement.json")
}

fn list_files() -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(dir())
        .map(|d| {
            d.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| is_schematic(n))
                .collect()
        })
        .unwrap_or_default();
    files.sort_by_key(|n| n.to_lowercase());
    files
}

/// An item's name in the game's language.
fn item_name(item: &str) -> String {
    let key = item.replace(':', ".");
    let short = item.rsplit(':').next().unwrap_or(item).replace('_', " ");
    let name = lang::get_or(&format!("item.{key}"), "");
    if name.is_empty() {
        lang::get_or(&format!("block.{key}"), &short)
    } else {
        name
    }
}

/// The items `block` takes, when `item` is the one that places it: none for the half of a door, a
/// bed or a tall plant that comes with the other, two for a double slab, and so on.
fn items_of(block: &Block, item: &str) -> Option<(String, u32)> {
    let name = block.name.strip_prefix("minecraft:").unwrap_or(&block.name);
    let is = |key: &str, value: &str| block.properties.get(key).is_some_and(|v| v == value);
    // Comes with another block, or by itself.
    if matches!(
        name,
        "piston_head" | "moving_piston" | "fire" | "soul_fire" | "nether_portal" | "bubble_column"
    ) || is("part", "head")
        || is("half", "upper")
    {
        return None;
    }
    let count = |key: &str| {
        block
            .properties
            .get(key)
            .and_then(|v| v.parse().ok())
            .unwrap_or(1)
    };
    let many = if is("type", "double") {
        2
    } else if name.ends_with("candle") {
        count("candles")
    } else {
        match name {
            "snow" => count("layers"),
            "sea_pickle" => count("pickles"),
            "turtle_egg" => count("eggs"),
            "pink_petals" | "wildflowers" => count("flower_amount"),
            "leaf_litter" => count("segment_amount"),
            _ => 1,
        }
    };
    let item = match name {
        // A flowing one comes from its source.
        "water" | "lava" => {
            return is("level", "0").then(|| (format!("minecraft:{name}_bucket"), 1));
        }
        "farmland" | "dirt_path" => "minecraft:dirt",
        _ if item == "minecraft:air" => return Some((block.name.clone(), many)),
        _ => item,
    };
    Some((item.to_owned(), many))
}

/// `left` items as the player carries them: "3 x 64 + 5".
fn stacks(left: u32, stack: u32) -> String {
    let stack = stack.max(1);
    match (left / stack, left % stack) {
        (0, rest) => rest.to_string(),
        _ if stack == 1 => left.to_string(),
        (full, 0) => format!("{full} x {stack}"),
        (full, rest) => format!("{full} x {stack} + {rest}"),
    }
}

/// The horizontal way of `yaw`, as whole blocks: ahead, then to the right.
fn ways(yaw: f32) -> [[i32; 2]; 2] {
    match (yaw / 90.0).round().rem_euclid(4.0) as i32 {
        0 => [[0, 1], [-1, 0]],
        1 => [[-1, 0], [0, -1]],
        2 => [[0, -1], [1, 0]],
        _ => [[1, 0], [0, 1]],
    }
}

impl Building {
    fn size(&self) -> [i32; 3] {
        turned_size(self.schematic.size, self.placement.turns)
    }

    /// What should stand at `at` in the turned box.
    fn index(&self, at: [i32; 3]) -> usize {
        let [w, h, l] = self.size();
        if at[0] < 0 || at[1] < 0 || at[2] < 0 || at[0] >= w || at[1] >= h || at[2] >= l {
            return 0;
        }
        let at = unturned(self.schematic.size, at, self.placement.turns);
        usize::from(self.schematic.at(at))
    }

    fn wants(&self, at: [i32; 3]) -> Option<BlockStateId> {
        self.states[self.index(at)]
    }

    fn shows(&self, y: i32, feet: i32) -> bool {
        self.placement
            .layers
            .shows(y, feet - self.placement.origin[1])
    }
}

impl crate::game::ClientGame<'_> {
    fn schematic_states(&self, schematic: &Schematic, turns: u8) -> Vec<Option<BlockStateId>> {
        let registry = &self.common.pack.assets.registry;
        schematic
            .palette
            .iter()
            .enumerate()
            .map(|(i, block)| {
                if i == 0 {
                    return None;
                }
                let block = block.turned(turns);
                let state = BlockState {
                    name: block.name,
                    properties: block.properties.into_iter().collect(),
                };
                registry
                    .id(&state)
                    .or_else(|| registry.resolve(&state).ok())
                    .or_else(|| registry.default_state(&state.name))
            })
            .collect()
    }

    fn schematic_verdict(&self, found: BlockStateId, wanted: BlockStateId) -> Verdict {
        if found == wanted {
            return Verdict::Right;
        }
        let registry = &self.common.pack.assets.registry;
        let (Some(found), Some(wanted)) = (registry.state(found), registry.state(wanted)) else {
            return Verdict::Wrong;
        };
        if found.name != wanted.name {
            // What a block can simply be placed into is not in the way.
            return match found.name.as_str() {
                "minecraft:air"
                | "minecraft:cave_air"
                | "minecraft:void_air"
                | "minecraft:water"
                | "minecraft:lava"
                | "minecraft:short_grass"
                | "minecraft:tall_grass"
                | "minecraft:fern"
                | "minecraft:large_fern"
                | "minecraft:snow"
                | "minecraft:vine" => Verdict::Missing,
                _ => Verdict::Wrong,
            };
        }
        // Sides that join, water, growth and power come by themselves; how it was placed doesn't.
        let placed = [
            "facing", "axis", "half", "type", "rotation", "face", "hinge",
        ]
        .iter()
        .all(|&key| found.properties.get(key) == wanted.properties.get(key));
        if placed {
            Verdict::Right
        } else {
            Verdict::Turned
        }
    }

    /// The world and dimension the player is in.
    fn schematic_place(&self) -> [String; 2] {
        [self.social_server_name(), self.common.dim.id().to_owned()]
    }

    /// The building in this world and dimension, while it is shown.
    fn schematic_here(&self) -> Option<&Building> {
        if self.client.title.0.is_some() {
            return None;
        }
        let building = self.client.schematics.building.as_ref()?;
        let p = &building.placement;
        (p.shown && p.dimension == self.common.dim.id() && p.world == self.social_server_name())
            .then_some(building)
    }

    fn save_schematic(&self) {
        let placement = self
            .client
            .schematics
            .building
            .as_ref()
            .map(|b| &b.placement);
        let kept = match placement {
            Some(p) => serde_json::to_vec_pretty(p)
                .map_err(std::io::Error::other)
                .and_then(|json| std::fs::write(saved(), json)),
            None => match std::fs::remove_file(saved()) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            },
        };
        if let Err(e) = kept {
            log::warn!("Schematics: the placement was not saved: {e}");
        }
    }

    /// Reads a file on a thread of its own, to stand as `placement` says.
    fn read_schematic(&mut self, placement: Placement) {
        let (send, receive) = mpsc::channel();
        let file = placement.file.clone();
        let path = dir().join(&file);
        let started = std::thread::Builder::new()
            .name("schematic".into())
            .spawn(move || {
                let read = Schematic::read(&path);
                let _ = send.send((placement, read));
            });
        let schematics = &mut self.client.schematics;
        match started {
            Ok(_) => {
                schematics.failed = None;
                schematics.reading = Some((file, receive));
            }
            Err(e) => schematics.failed = Some(trf("failed", &[&file, &e.to_string()])),
        }
    }

    /// Every frame: a file that has been read, and the placement kept for a world just entered.
    fn poll_schematics(&mut self) {
        if self.client.title.0.is_some() || self.common.player.is_none() {
            self.client.schematics.looked = None;
            self.client.schematics.panel = Panel::Closed;
            return;
        }
        let place = self.schematic_place();
        if self.client.schematics.looked.as_ref() != Some(&place) {
            let kept = std::fs::read(saved())
                .ok()
                .and_then(|json| serde_json::from_slice::<Placement>(&json).ok())
                .filter(|p| [&p.world, &p.dimension] == [&place[0], &place[1]]);
            self.client.schematics.looked = Some(place);
            if self.client.schematics.building.is_none()
                && let Some(placement) = kept
            {
                self.read_schematic(placement);
            }
        }
        let read = match &self.client.schematics.reading {
            Some((file, receive)) => match receive.try_recv() {
                Ok(read) => Some(read),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    log::warn!("Schematics: reading {file} stopped");
                    self.client.schematics.reading = None;
                    None
                }
            },
            None => None,
        };
        let Some((placement, read)) = read else {
            return;
        };
        self.client.schematics.reading = None;
        match read {
            Ok(schematic) => {
                let states = self.schematic_states(&schematic, placement.turns);
                let counts = schematic.counts();
                let unknown = (1..states.len()).filter(|&i| states[i].is_none()).count();
                self.client.schematics.building = Some(Building {
                    blocks: counts.iter().sum(),
                    states,
                    unknown,
                    schematic,
                    placement,
                });
                if std::mem::take(&mut self.client.schematics.fresh) {
                    self.schematic_act(Act::Here);
                }
                self.client.schematics.overlay.made = None;
            }
            Err(e) => {
                self.client.schematics.fresh = false;
                self.client.schematics.failed = Some(trf("failed", &[&placement.file, &e]));
            }
        }
    }

    /// Compares some more of the world with the building, about `most` places of it; true once
    /// all in reach is compared.
    fn scan_schematic(&self, scan: &mut Scan, most: i32) -> bool {
        let Some(building) = self.schematic_here() else {
            return true;
        };
        let anchor = scan.anchor;
        let origin = building.placement.origin;
        let size = building.size();
        let feet = self.schematic_feet();
        let low: [i32; 3] = std::array::from_fn(|i| (anchor[i] - REACH[i] - origin[i]).max(0));
        let high: [i32; 3] =
            std::array::from_fn(|i| (anchor[i] + REACH[i] - origin[i]).min(size[i] - 1));
        if (0..3).any(|i| low[i] > high[i]) {
            return true;
        }
        let far = |at: [i32; 3]| {
            (0..3)
                .map(|i| (at[i] + origin[i] - anchor[i]).pow(2))
                .sum::<i32>()
        };
        let from = scan.y.unwrap_or(low[1]).max(low[1]);
        let slice = ((high[0] - low[0] + 1) * (high[2] - low[2] + 1)).max(1);
        let to = from.saturating_add((most / slice).max(1)).min(high[1] + 1);
        scan.y = Some(to);
        for y in (from..to).filter(|&y| building.shows(y, feet[1])) {
            for z in low[2]..=high[2] {
                for x in low[0]..=high[0] {
                    let at = [x, y, z];
                    let Some(wanted) = building.wants(at) else {
                        continue;
                    };
                    let [wx, wy, wz] = std::array::from_fn(|i| at[i] + origin[i]);
                    let chunk = self.common.world.chunk_at(wx >> 4, wz >> 4);
                    if chunk.is_none() {
                        continue;
                    }
                    let found = self.common.world.block_with_chunk(wx, wy, wz, chunk);
                    let mark = match self.schematic_verdict(found, wanted) {
                        Verdict::Right => continue,
                        Verdict::Wrong => RED,
                        Verdict::Turned => YELLOW,
                        Verdict::Missing => {
                            scan.left += 1;
                            // Nothing shows of one with ghosts on every side.
                            let buried = [
                                [1, 0, 0],
                                [-1, 0, 0],
                                [0, 1, 0],
                                [0, -1, 0],
                                [0, 0, 1],
                                [0, 0, -1],
                            ]
                            .iter()
                            .all(|d| {
                                let beside = std::array::from_fn(|i| at[i] + d[i]);
                                building.shows(beside[1], feet[1])
                                    && building.wants(beside).is_some_and(|s| {
                                        self.common.res.facts().get(s).solid_render
                                    })
                            });
                            if !buried {
                                scan.missing.push((far(at), at, wanted));
                            }
                            continue;
                        }
                    };
                    scan.marks.push(([wx, wy, wz], mark));
                }
            }
        }
        to > high[1]
    }

    /// What was compared, made ready to draw: what is missing, nearest first when there is too
    /// much, and the blocks in the way.
    fn make_schematic_overlay(&self, scan: Scan, slots: &mut Vec<u32>) -> Overlay {
        let Scan {
            anchor,
            mut missing,
            mut marks,
            left,
            ..
        } = scan;
        let mut overlay = Overlay {
            anchor,
            made: Some(Instant::now()),
            left,
            ..Overlay::default()
        };
        let Some(building) = self.schematic_here() else {
            return overlay;
        };
        let origin = building.placement.origin;
        if marks.len() > MOST_MARKS {
            marks.sort_by_key(|(at, _)| (0..3).map(|i| (at[i] - anchor[i]).pow(2)).sum::<i32>());
            marks.truncate(MOST_MARKS);
        }
        overlay.marks = marks;
        let next = missing
            .iter()
            .min_by_key(|m| m.0)
            .and_then(|&(_, at, state)| {
                let block = building.schematic.palette.get(building.index(at))?;
                let item = &self.common.res.behaviours().data(state).item;
                let item =
                    items_of(block, item).map_or_else(|| block.name.clone(), |(item, _)| item);
                Some(Next {
                    at: std::array::from_fn(|i| at[i] + origin[i]),
                    name: item_name(&item),
                    item,
                })
            });
        overlay.next = next;
        if missing.len() > MOST_GHOSTS {
            missing.select_nth_unstable_by_key(MOST_GHOSTS, |m| m.0);
            missing.truncate(MOST_GHOSTS);
        }
        // Far to near, as see-through things are drawn.
        missing.sort_unstable_by_key(|m| std::cmp::Reverse(m.0));
        let edge = (1.0 - GHOST_SCALE) / 2.0;
        for (_, at, state) in missing {
            let mut pose = Mat4::default();
            pose.translate(
                (at[0] + origin[0] - anchor[0]) as f32 + edge,
                (at[1] + origin[1] - anchor[1]) as f32 + edge,
                (at[2] + origin[2] - anchor[2]) as f32 + edge,
            );
            pose.scale(GHOST_SCALE, GHOST_SCALE, GHOST_SCALE);
            let start = overlay.ghosts.len();
            self.block_display_model_vertices(state, 42, pose, BRIGHT, slots, &mut overlay.ghosts);
            for v in &mut overlay.ghosts[start..] {
                v.layer = v.layer & !0xffff | TRANSLUCENT_ITEM_OVERLAY;
                v.color = v.color & 0x00ff_ffff | GHOST_ALPHA << 24;
            }
            let special = self
                .common
                .res
                .facts()
                .get(state)
                .name
                .strip_prefix("minecraft:")
                .is_some_and(has_special_model);
            if special {
                self.special_block_model(
                    state,
                    pose.to_glam(),
                    super::minecarts_client::special_light(BRIGHT),
                    &mut overlay.ghosts,
                );
            }
        }
        overlay
    }

    /// The see-through blocks, into the frame's see-through displays.
    pub(in crate::game::client_side) fn schematic_ghosts(
        &mut self,
        camera: glam::DVec3,
        slots: &mut Vec<u32>,
        out: &mut TranslucentDisplayCollector,
    ) {
        if self.client.schematics.building.is_none() {
            return;
        }
        let eye = camera.floor().as_ivec3().to_array();
        let old = &self.client.schematics.overlay;
        // The player changed something of the building: all of it now, not over some frames.
        let changed = old.made.is_none();
        let due = (0..3).any(|i| (eye[i] - old.anchor[i]).abs() > 3)
            || old.made.is_some_and(|t| t.elapsed() >= COMPARE_EVERY);
        let had = old.left;
        let mut scan = match self.client.schematics.scan.take() {
            Some(scan) if !changed => Some(scan),
            _ => (changed || due).then(|| Scan {
                anchor: eye,
                ..Scan::default()
            }),
        };
        let most = if changed { i32::MAX } else { LOOKS };
        if scan.as_mut().is_some_and(|s| self.scan_schematic(s, most)) {
            if let Some(scan) = scan.take() {
                self.client.schematics.overlay = self.make_schematic_overlay(scan, slots);
            }
            if had > 0 && !changed && self.client.schematics.overlay.left == 0 {
                self.finish_schematic_layer();
            }
        }
        self.client.schematics.scan = scan;
        let overlay = &self.client.schematics.overlay;
        if overlay.ghosts.is_empty() {
            return;
        }
        let by = (glam::IVec3::from_array(overlay.anchor).as_dvec3() - camera).as_vec3();
        let start = out.verts.len();
        out.verts.extend(overlay.ghosts.iter().map(|v| {
            let mut v = *v;
            v.pos = [v.pos[0] + by.x, v.pos[1] + by.y, v.pos[2] + by.z];
            v
        }));
        // Before every other see-through display.
        out.push(f32::MAX, 0, start..out.verts.len());
    }

    /// The last block of the one layer shown was placed: on to the next with something to place.
    fn finish_schematic_layer(&mut self) {
        let Some(building) = self.schematic_here() else {
            return;
        };
        let Layers::One(layer) = building.placement.layers else {
            return;
        };
        let count = self.count_schematic();
        let open = |l: &[u32; 2]| l[0] < l[1];
        if count.layers.get(layer as usize).is_some_and(open) {
            return;
        }
        let next = (layer as usize + 1..count.layers.len()).find(|&y| open(&count.layers[y]));
        if let (Some(y), Some(building)) = (next, &mut self.client.schematics.building) {
            building.placement.layers = Layers::One(y as i32);
            self.client.schematics.overlay.made = None;
            self.save_schematic();
        }
    }

    /// The hotbar's slot with the next block to place.
    fn next_block_slot(&self) -> Option<usize> {
        let next = self.client.schematics.overlay.next.as_ref()?;
        (0..9).find(|&slot| {
            self.common
                .stack_in(slot)
                .is_some_and(|s| *s.item == *next.item)
        })
    }

    /// The building's box and the blocks that are not as they should be.
    pub(in crate::game::client_side) fn schematic_gizmos(&self, g: &mut Gizmos) {
        let Some(building) = self.schematic_here() else {
            return;
        };
        let low = building.placement.origin.map(f64::from);
        let size = building.size();
        let high = std::array::from_fn(|i| low[i] + f64::from(size[i]));
        g.cuboid(low, high, GOLD, 2.5);
        if let Some(next) = &self.client.schematics.overlay.next
            && !building.placement.guide_off
        {
            let low = next.at.map(|v| f64::from(v) - 0.004);
            g.cuboid_on_top(low, low.map(|v| v + 1.008), GOLD, 3.5);
        }
        for (at, ink) in &self.client.schematics.overlay.marks {
            let low = at.map(|v| f64::from(v) - 0.004);
            g.cuboid_on_top(low, low.map(|v| v + 1.008), *ink, 2.5);
        }
    }

    fn schematic_feet(&self) -> [i32; 3] {
        self.common.player.as_ref().map_or([0; 3], |p| {
            [p.position.x, p.position.y, p.position.z].map(|v| v.floor() as i32)
        })
    }

    /// The building against the world, for the pages about it.
    fn count_schematic(&self) -> Count {
        let Some(building) = &self.client.schematics.building else {
            return Count::default();
        };
        let here = self.schematic_here().is_some();
        let only = self.client.schematics.only_shown;
        let feet = self.schematic_feet()[1];
        let origin = building.placement.origin;
        let [w, h, l] = building.size();
        let palette = &building.schematic.palette;
        let mut sums = vec![[0u32; 2]; palette.len()];
        let mut layers = vec![[0u32; 2]; h as usize];
        let mut unseen = 0;
        for z in 0..l {
            for x in 0..w {
                let (wx, wz) = (x + origin[0], z + origin[2]);
                let chunk = here
                    .then(|| self.common.world.chunk_at(wx >> 4, wz >> 4))
                    .flatten();
                for y in 0..h {
                    let index = building.index([x, y, z]);
                    let Some(state) = building.states[index] else {
                        continue;
                    };
                    let right = chunk.is_some() && {
                        let found =
                            self.common
                                .world
                                .block_with_chunk(wx, y + origin[1], wz, chunk);
                        self.schematic_verdict(found, state) == Verdict::Right
                    };
                    unseen += u32::from(chunk.is_none());
                    let add = |sum: &mut [u32; 2]| {
                        sum[0] += u32::from(right);
                        sum[1] += 1;
                    };
                    add(&mut layers[y as usize]);
                    if !only || building.shows(y, feet) {
                        add(&mut sums[index]);
                    }
                }
            }
        }
        let behaviours = self.common.res.behaviours();
        let mut by_item = std::collections::BTreeMap::<String, [u32; 2]>::new();
        for (i, block) in palette.iter().enumerate().skip(1) {
            let Some(state) = building.states[i].filter(|_| sums[i][1] > 0) else {
                continue;
            };
            let Some((item, many)) = items_of(block, &behaviours.data(state).item) else {
                continue;
            };
            let sum = by_item.entry(item).or_default();
            sum[0] += sums[i][0] * many;
            sum[1] += sums[i][1] * many;
            // A potted plant is the pot and what grows in it.
            if let Some(plant) = block.name.strip_prefix("minecraft:potted_") {
                let sum = by_item.entry(format!("minecraft:{plant}")).or_default();
                sum[0] += sums[i][0];
                sum[1] += sums[i][1];
            }
        }
        let mut materials: Vec<Material> = by_item
            .into_iter()
            .map(|(item, [placed, wanted])| Material {
                name: item_name(&item),
                carried: (0..OWN_SLOTS)
                    .filter_map(|slot| self.common.stack_in(slot))
                    .chain(self.common.offhand.as_ref())
                    .filter(|s| *s.item == *item)
                    .map(|s| s.count)
                    .sum(),
                stack: self
                    .common
                    .res
                    .items()
                    .get(&item)
                    .map_or(64, |i| i.max_stack),
                item,
                placed,
                wanted,
            })
            .collect();
        materials.sort_by_key(|m| std::cmp::Reverse(m.left()));
        Count {
            materials,
            layers,
            unseen,
        }
    }

    /// The shown layers from above: the highest block of each column in its colour on a map, pale
    /// where it is placed already.
    fn plan_schematic(&self) -> Plan {
        let Some(building) = &self.client.schematics.building else {
            return Plan::default();
        };
        let here = self.schematic_here().is_some();
        let feet = self.schematic_feet()[1];
        let origin = building.placement.origin;
        let [w, h, l] = building.size();
        let step = (w.max(l) + PLAN - 1) / PLAN;
        let cells = [w, l].map(|side| (side + step - 1) / step);
        let shown: Vec<i32> = (0..h).rev().filter(|&y| building.shows(y, feet)).collect();
        let mut runs: Vec<([i32; 2], i32, u32)> = Vec::new();
        for row in 0..cells[1] {
            for column in 0..cells[0] {
                let (x, z) = (column * step, row * step);
                let Some((y, state)) = shown
                    .iter()
                    .find_map(|&y| Some((y, building.wants([x, y, z])?)))
                else {
                    continue;
                };
                let map = self.common.res.facts().get(state).map_color;
                let [r, g, b, a] = sunrise_gameplay_common::game::maps::packed_rgba(map << 2 | 2);
                // Glass and the like have no colour on a map.
                let rgb = if a == 0 {
                    0x00C8_D8E0
                } else {
                    u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
                };
                let done = here
                    && self.schematic_verdict(
                        self.common
                            .world
                            .block(x + origin[0], y + origin[1], z + origin[2]),
                        state,
                    ) == Verdict::Right;
                let ink = color::hex(rgb, if done { 70 } else { 255 });
                match runs.last_mut() {
                    Some((at, length, same))
                        if *same == ink && at[1] == row && at[0] + *length == column =>
                    {
                        *length += 1;
                    }
                    _ => runs.push(([column, row], 1, ink)),
                }
            }
        }
        Plan { step, cells, runs }
    }

    /// The numbers on the open page, after anything that changes them.
    fn refresh_schematic_page(&mut self) {
        match self.client.schematics.panel {
            Panel::Layers => {
                self.client.schematics.count = self.count_schematic();
                self.client.schematics.plan = self.plan_schematic();
            }
            Panel::Materials | Panel::Measures => {
                self.client.schematics.count = self.count_schematic();
            }
            Panel::Closed | Panel::Files | Panel::Moving => {}
        }
    }

    /// A file the phone's picker or another app handed over went into `schematics/`: with the
    /// list open it is loaded at once.
    pub(in crate::game) fn schematic_imported(&mut self, path: &std::path::Path) {
        self.client.schematics.files = list_files();
        self.client.schematics.page = 0;
        if self.client.schematics.panel != Panel::Files || self.common.player.is_none() {
            return;
        }
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        let at = (self.client.schematics.files.iter()).position(|f| Some(f) == name.as_ref());
        if let Some(at) = at {
            self.schematic_act(Act::Load(at));
        }
    }

    fn schematic_act(&mut self, act: Act) {
        let yaw = self.common.yaw;
        let feet = self.schematic_feet();
        let place = self.schematic_place();
        // A new building's nearest corner: two blocks ahead.
        let ahead = ways(yaw)[0];
        let near = |size: [i32; 3]| {
            let start = |at: i32, way: i32, side: i32| match way {
                1 => at + 2,
                -1 => at - 1 - side,
                _ => at - side / 2,
            };
            [
                start(feet[0], ahead[0], size[0]),
                feet[1],
                start(feet[2], ahead[1], size[2]),
            ]
        };
        match act {
            Act::Open => {
                self.client.schematics.files = list_files();
                self.client.schematics.page = 0;
                self.client.schematics.panel = Panel::Files;
                return;
            }
            Act::Close => {
                self.client.schematics.panel = Panel::Closed;
                return;
            }
            Act::Go(panel) => {
                self.client.schematics.page = 0;
                self.client.schematics.panel = panel;
                self.refresh_schematic_page();
                return;
            }
            Act::Page => {
                let schematics = &mut self.client.schematics;
                let all = match schematics.panel {
                    Panel::Materials => schematics.count.materials.len(),
                    Panel::Measures => schematics.count.layers.len(),
                    _ => schematics.files.len(),
                };
                let each = schematics.rows.get().max(1);
                schematics.page = (schematics.page + 1) % all.div_ceil(each).max(1);
                return;
            }
            Act::Import => {
                if !sunrise_client::platform::pick_download() {
                    self.client.imports.say_failed(tr("no_picker"));
                }
                return;
            }
            Act::Pick => {
                if let Some(slot) = self.next_block_slot() {
                    self.selected = slot;
                }
                return;
            }
            Act::Shown => {
                self.client.schematics.only_shown ^= true;
                self.client.schematics.page = 0;
                self.refresh_schematic_page();
                return;
            }
            Act::Load(i) => {
                let Some(file) = self.client.schematics.files.get(i).cloned() else {
                    return;
                };
                let [world, dimension] = place;
                self.client.schematics.fresh = true;
                self.read_schematic(Placement {
                    file,
                    world,
                    dimension,
                    origin: feet,
                    turns: 0,
                    layers: Layers::All,
                    shown: true,
                    guide_off: false,
                });
                return;
            }
            Act::Remove => self.client.schematics.building = None,
            _ => {}
        }
        if let Some(building) = &mut self.client.schematics.building {
            let size = building.size();
            let p = &mut building.placement;
            let layer = feet[1] - p.origin[1];
            match act {
                Act::Move => {
                    p.shown = true;
                    self.client.schematics.panel = Panel::Moving;
                }
                Act::Here => {
                    p.origin = near(size);
                    [p.world, p.dimension] = place;
                    p.shown = true;
                }
                Act::Show => p.shown = !p.shown,
                Act::Guide => p.guide_off = !p.guide_off,
                Act::Shift([ahead, right, up]) => {
                    let [a, r] = ways(yaw);
                    p.origin[0] += a[0] * ahead + r[0] * right;
                    p.origin[1] += up;
                    p.origin[2] += a[1] * ahead + r[1] * right;
                }
                Act::Turn => p.turns = (p.turns + 1) % 4,
                Act::Layers => p.layers = p.layers.next(layer, size[1]),
                Act::Mode(mode) => p.layers = p.layers.as_mode(mode, layer, size[1]),
                Act::Layer(by) => p.layers = p.layers.moved(by, layer, size[1]),
                Act::Unfinished => {
                    let left = &self.client.schematics.count.layers;
                    if let Some(y) = left.iter().position(|[placed, wanted]| placed < wanted) {
                        p.layers = Layers::One(y as i32);
                    }
                }
                _ => {}
            }
        }
        if act == Act::Turn
            && let Some(building) = &self.client.schematics.building
        {
            let states = self.schematic_states(&building.schematic, building.placement.turns);
            if let Some(building) = &mut self.client.schematics.building {
                building.states = states;
            }
        }
        self.client.schematics.overlay.made = None;
        self.save_schematic();
        self.refresh_schematic_page();
        if act == Act::Move && self.client.screen != Screen::Playing {
            self.close_screen();
        }
    }

    /// The panel's touches: true when it took one. The rest of the screen stays the game's.
    pub(in crate::game) fn schematics_touch(&mut self, touch: &Touch) -> bool {
        if self.client.schematics.finger == Some(touch.id) {
            if matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                self.client.schematics.finger = None;
            }
            return true;
        }
        if touch.phase != TouchPhase::Started {
            return false;
        }
        let d = self.client.schematics.density.get().max(0.1);
        let at = [touch.location.x as f32 / d, touch.location.y as f32 / d];
        let act = self
            .client
            .schematics
            .buttons
            .borrow()
            .iter()
            .find(|(r, _)| hit(*r, at))
            .map(|(_, act)| *act);
        if act.is_none() && !hit(self.client.schematics.area.get(), at) {
            return false;
        }
        self.client.schematics.finger = Some(touch.id);
        if let Some(act) = act {
            self.schematic_act(act);
        }
        true
    }

    /// The card with the next block shows: a building is here and something of it is missing.
    fn guides(&self) -> bool {
        self.schematic_here()
            .is_some_and(|b| !b.placement.guide_off)
            && self.client.schematics.overlay.next.is_some()
            && !self.client.chat_ui.hide_gui
    }

    /// A page is over the pause menu: the other buttons give way.
    pub(in crate::game) fn schematics_open(&self) -> bool {
        !matches!(self.client.schematics.panel, Panel::Closed | Panel::Moving)
    }

    pub(in crate::game) fn draw_schematics(&mut self, batch: &mut HudBatch) {
        self.poll_schematics();
        // Back in the game with a page open: the page is done with.
        if self.client.screen == Screen::Playing && self.schematics_open() {
            self.client.schematics.panel = Panel::Closed;
        }
        let schematics = &self.client.schematics;
        schematics.buttons.borrow_mut().clear();
        schematics.area.set([0.0; 4]);
        if self.client.title.0.is_some() {
            return;
        }
        let paused = self.client.screen == Screen::Paused && !self.addon_page_open();
        match schematics.panel {
            Panel::Moving if self.client.screen == Screen::Playing => {}
            Panel::Closed if self.client.screen == Screen::Playing && self.guides() => {}
            _ if !paused => return,
            _ => {}
        }
        let mut ui = Ui::new(&self.client.gui.atlas, batch, (-1.0, -1.0));
        schematics.density.set(ui.density);
        let mut drawn = Vec::new();
        let mut icons = Vec::new();
        let feet = self.schematic_feet();
        // The row waits while the game is paused, its button there all the same.
        let panel = match schematics.panel {
            Panel::Moving if paused => Panel::Closed,
            panel => panel,
        };
        let slot = self.next_block_slot();
        let area = match panel {
            Panel::Closed if !paused => {
                let icon = 16.0 * ui.batch.scale / ui.density;
                schematics.draw_guide(
                    &mut ui,
                    &mut drawn,
                    (feet, slot.is_some()),
                    icon,
                    &mut icons,
                )
            }
            Panel::Closed => {
                let title = tr("title");
                super::panel::corner(
                    &mut ui,
                    &mut drawn,
                    [8.0, 8.0, 98.0, 20.0],
                    &title,
                    Act::Open,
                )
            }
            Panel::Files => schematics.draw_files(&mut ui, &mut drawn),
            Panel::Layers => schematics.draw_layers(&mut ui, &mut drawn, feet),
            Panel::Materials => {
                // An item is 16 GUI pixels, whatever the panel's own units are.
                let icon = 16.0 * ui.batch.scale / ui.density;
                schematics.draw_materials(&mut ui, &mut drawn, icon, &mut icons)
            }
            Panel::Measures => schematics.draw_measures(&mut ui, &mut drawn, feet),
            Panel::Moving => schematics.draw_row(&mut ui, &mut drawn),
        };
        ui.finish();
        schematics.area.set(area);
        *schematics.buttons.borrow_mut() = drawn;
        let to_gui = schematics.density.get() / batch.scale;
        for (item, [x, y]) in icons {
            let stack = ItemStack::new(&item, 1);
            self.draw_item(batch, &stack, (x * to_gui).round(), (y * to_gui).round());
        }
    }
}

type Drawn = Vec<([f32; 4], Act)>;

impl Schematics {
    /// The page's frame: with a building, the pages about it. The content's left edge, width and
    /// top.
    fn page(&self, ui: &mut Ui<'_>, drawn: &mut Drawn) -> (f32, f32, f32) {
        let (x, w) = card(ui, drawn, &tr("title"), Act::Close);
        if self.building.is_none() {
            return (x, w, TOP);
        }
        let tabs = [
            ("files", Panel::Files),
            ("layers", Panel::Layers),
            ("materials", Panel::Materials),
            ("measures", Panel::Measures),
        ]
        .map(|(key, panel)| (tr(key), Act::Go(panel), panel == self.panel));
        row(ui, drawn, [x, TOP, w, TALL], tabs.into());
        (x, w, TOP + TALL + 18.0)
    }

    fn draw_files(&self, ui: &mut Ui<'_>, drawn: &mut Drawn) -> [f32; 4] {
        let (x, w, mut y) = self.page(ui, drawn);
        if let Some(building) = &self.building {
            let [sx, sy, sz] = building.schematic.size;
            let name = fit(ui, Face::Semibold, 20.0, &building.schematic.name, w * 0.6);
            let nw = ui.text(Face::Semibold, 20.0, x, y, color::text(), &name);
            let info = trf(
                "info",
                &[
                    &sx.to_string(),
                    &sy.to_string(),
                    &sz.to_string(),
                    &building.blocks.to_string(),
                ],
            );
            ui.text(
                Face::Regular,
                17.0,
                x + nw + 18.0,
                y + 3.0,
                color::MUTED,
                &info,
            );
            y += 34.0;
            if building.unknown > 0 {
                let text = trf("unknown", &[&building.unknown.to_string()]);
                let text = fit(ui, Face::Regular, 16.0, &text, w);
                ui.text(Face::Regular, 16.0, x, y, color::DANGER, &text);
                y += 26.0;
            }
            let shown = if building.placement.shown {
                "hide"
            } else {
                "show"
            };
            let acts = [
                ("place", Act::Move),
                ("here", Act::Here),
                (shown, Act::Show),
                ("remove", Act::Remove),
            ]
            .map(|(key, act)| (tr(key), act, act == Act::Move));
            row(ui, drawn, [x, y, w, TALL], acts.into());
            y += TALL + 20.0;
        }
        // From the phone, then what is here already.
        let text = tr("import");
        let iw = (ui.measure(Face::Semibold, 18.0, &text) + 48.0).min(w * 0.5);
        let rect = [x, y, iw, TALL];
        button(ui, drawn, rect, &text, Act::Import, self.building.is_none());
        for (i, line) in lines(ui, 15.0, &tr("import_note"), w - iw - 20.0)
            .iter()
            .take(2)
            .enumerate()
        {
            let ly = y + 2.0 + i as f32 * 22.0;
            ui.text(Face::Regular, 15.0, x + iw + 20.0, ly, color::MUTED, line);
        }
        y += TALL + 18.0;
        let note = match (&self.failed, &self.reading) {
            (Some(failed), _) => Some((failed.clone(), color::DANGER)),
            (None, Some((file, _))) => Some((trf("reading", &[file]), color::MUTED)),
            _ if self.files.is_empty() => Some((tr("empty"), color::MUTED)),
            _ => None,
        };
        if let Some((text, ink)) = note {
            for line in lines(ui, 16.0, &text, w) {
                ui.text(Face::Regular, 16.0, x, y, ink, &line);
                y += 24.0;
            }
            y += 8.0;
        }
        let each = TALL + 8.0;
        let room = (((ui.h - 12.0 - y) / each) as usize).max(1);
        self.rows.set(room);
        for (i, file) in self
            .files
            .iter()
            .enumerate()
            .skip(self.page * room)
            .take(room)
        {
            ui.rounded(
                x,
                y,
                w,
                TALL,
                12.0,
                color::with_alpha(color::raised(), 0.45),
            );
            let name = fit(ui, Face::Medium, 18.0, file, w - 190.0);
            ui.text(Face::Medium, 18.0, x + 16.0, y + 11.0, color::text(), &name);
            let rect = [x + w - 150.0, y, 150.0, TALL];
            button(ui, drawn, rect, &tr("load"), Act::Load(i), false);
            y += each;
        }
        if self.files.len() > room {
            more(ui, drawn, x + w, Act::Page);
        }
        [0.0, 0.0, ui.w, ui.h]
    }

    /// Which layers show, how far each is, and the plan of what shows.
    fn draw_layers(&self, ui: &mut Ui<'_>, drawn: &mut Drawn, feet: [i32; 3]) -> [f32; 4] {
        let whole = [0.0, 0.0, ui.w, ui.h];
        let (x, w, top) = self.page(ui, drawn);
        let Some(building) = &self.building else {
            return whole;
        };
        let [bw, height, bl] = building.size();
        let origin = building.placement.origin;
        let layers = building.placement.layers;
        // The plan takes the right side, square.
        let side = (ui.h - top - 44.0).min(w * 0.46);
        let left = w - side - 28.0;
        let mut y = top;
        for modes in [&Mode::ALL[..3], &Mode::ALL[3..]] {
            let buttons = modes
                .iter()
                .map(|&m| (tr(m.key()), Act::Mode(m), m == layers.mode()))
                .collect();
            row(ui, drawn, [x, y, left, TALL], buttons);
            y += TALL + 8.0;
        }
        y += 6.0;
        let text = layers_text(layers, height);
        for (i, by) in [-10, -1, 1, 10].into_iter().enumerate() {
            let step = 66.0;
            let bx = match i {
                0 | 1 => x + i as f32 * (step + 6.0),
                _ => x + left - (4 - i) as f32 * (step + 6.0) + 6.0,
            };
            let text = format!("{}{}", if by < 0 { "−" } else { "+" }, i32::abs(by));
            button(ui, drawn, [bx, y, step, TALL], &text, Act::Layer(by), false);
        }
        let middle = left - 4.0 * 72.0 - 12.0;
        let text = fit(ui, Face::Semibold, 18.0, &text, middle);
        let cx = x + left / 2.0;
        ui.text_centered(Face::Semibold, 18.0, cx, y + 11.0, color::text(), &text);
        y += TALL + 16.0;
        // What shows, counted.
        let layer = feet[1] - origin[1];
        let (placed, wanted) = self
            .count
            .layers
            .iter()
            .enumerate()
            .filter(|(i, _)| layers.shows(*i as i32, layer))
            .fold((0, 0), |(p, n), (_, c)| (p + c[0], n + c[1]));
        let text = trf("placed", &[&placed.to_string(), &wanted.to_string()]);
        ui.text(Face::Medium, 17.0, x, y, color::text(), &text);
        if let Layers::One(at) | Layers::UpTo(at) | Layers::From(at) = layers {
            let text = trf("height", &[&(at + origin[1]).to_string()]);
            let tw = ui.measure(Face::Regular, 17.0, &text);
            ui.text(Face::Regular, 17.0, x + left - tw, y, color::MUTED, &text);
        }
        y += 30.0;
        progress(ui, [x, y, left, 8.0], placed, wanted);
        y += 24.0;
        let unfinished = self.count.layers.iter().any(|[p, n]| p < n);
        let half = (left - 8.0) / 2.0;
        if unfinished {
            let rect = [x, y, half, TALL];
            button(ui, drawn, rect, &tr("unfinished"), Act::Unfinished, false);
        }
        let on = !building.placement.guide_off;
        let rect = [x + half + 8.0, y, half, TALL];
        button(ui, drawn, rect, &tr("guide"), Act::Guide, on);
        y += TALL + 12.0;
        for line in lines(ui, 15.0, &tr("plan_note"), left) {
            if y + 22.0 > ui.h {
                break;
            }
            ui.text(Face::Regular, 15.0, x, y, color::MUTED, &line);
            y += 22.0;
        }
        // The plan, north up.
        let (px, py) = (x + w - side, top);
        ui.rounded(px, py, side, side, 14.0, color::raised());
        let [cw, cl] = self.plan.cells;
        if cw > 0 && cl > 0 {
            let cell = (side - 24.0) / cw.max(cl) as f32;
            let (ox, oy) = (
                px + (side - cell * cw as f32) / 2.0,
                py + (side - cell * cl as f32) / 2.0,
            );
            for ([cx, cy], length, ink) in &self.plan.runs {
                ui.fill(
                    ox + *cx as f32 * cell,
                    oy + *cy as f32 * cell,
                    *length as f32 * cell,
                    cell,
                    *ink,
                );
            }
            // The player, while over it.
            let (fx, fz) = (feet[0] - origin[0], feet[2] - origin[2]);
            if (0..bw).contains(&fx) && (0..bl).contains(&fz) {
                let at = |v: i32| (v as f32 + 0.5) / self.plan.step.max(1) as f32 * cell;
                let r = cell.max(10.0) / 2.0;
                let (mx, my) = (ox + at(fx) - r, oy + at(fz) - r);
                ui.rounded(
                    mx - 2.0,
                    my - 2.0,
                    2.0 * r + 4.0,
                    2.0 * r + 4.0,
                    r,
                    color::bg(),
                );
                ui.rounded(mx, my, 2.0 * r, 2.0 * r, r, color::ACCENT);
            }
        }
        let text = tr("north");
        ui.text_centered(
            Face::Regular,
            15.0,
            px + side / 2.0,
            py + side + 6.0,
            color::MUTED,
            &text,
        );
        whole
    }

    fn draw_materials(
        &self,
        ui: &mut Ui<'_>,
        drawn: &mut Drawn,
        icon: f32,
        icons: &mut Vec<(String, [f32; 2])>,
    ) -> [f32; 4] {
        let whole = [0.0, 0.0, ui.w, ui.h];
        let (x, w, mut y) = self.page(ui, drawn);
        let materials = &self.count.materials;
        let (placed, wanted) = materials
            .iter()
            .fold((0, 0), |(p, n), m| (p + m.placed, n + m.wanted));
        let boxes = shulker_boxes(materials);
        let mut total = trf("placed", &[&placed.to_string(), &wanted.to_string()]);
        if boxes > 0 {
            total += &format!(" · {}", trf("boxes", &[&boxes.to_string()]));
        }
        if self.count.unseen > 0 {
            total += &format!(" · {}", trf("unseen", &[&self.count.unseen.to_string()]));
        }
        let bw = 260.0;
        let total = fit(ui, Face::Regular, 17.0, &total, w - bw - 20.0);
        ui.text(Face::Regular, 17.0, x, y, color::MUTED, &total);
        let key = if self.only_shown { "only" } else { "every" };
        let rect = [x + w - bw, y, bw, 42.0];
        button(ui, drawn, rect, &tr(key), Act::Shown, self.only_shown);
        progress(ui, [x, y + 32.0, w - bw - 20.0, 8.0], placed, wanted);
        y += 56.0;
        if wanted > 0 && placed == wanted {
            let text = tr("missing_all");
            ui.text(Face::Semibold, 18.0, x, y, color::SUCCESS, &text);
            y += 32.0;
        }
        // The columns' right edges: what is missing, in stacks, and what the player carries.
        let (missing, carried) = (x + w * 0.74, x + w - 14.0);
        let right = |ui: &mut Ui<'_>, face, size, edge: f32, y, ink, text: &str| {
            let tw = ui.measure(face, size, text);
            ui.text(face, size, edge - tw, y, ink, text);
        };
        for (edge, key) in [(missing, "column.missing"), (carried, "column.carried")] {
            right(ui, Face::Regular, 15.0, edge, y, color::MUTED, &tr(key));
        }
        y += 26.0;
        let tall = (icon + 8.0).max(38.0);
        let room = (((ui.h - 10.0 - y) / (tall + 4.0)) as usize).max(1);
        self.rows.set(room);
        for m in materials.iter().skip(self.page * room).take(room) {
            ui.rounded(
                x,
                y,
                w,
                tall,
                10.0,
                color::with_alpha(color::raised(), 0.45),
            );
            icons.push((m.item.clone(), [x + 10.0, y + (tall - icon) / 2.0]));
            let ty = y + (tall - 26.0) / 2.0;
            let tx = x + icon + 24.0;
            let done = m.left() == 0;
            let ink = if done { color::MUTED } else { color::text() };
            let name = fit(ui, Face::Medium, 18.0, &m.name, w * 0.42 - icon);
            ui.text(Face::Medium, 18.0, tx, ty, ink, &name);
            let text = if done {
                tr("complete")
            } else {
                let stacks = stacks(m.left(), m.stack);
                if m.left() > m.stack {
                    format!("{stacks}  ({})", m.left())
                } else {
                    stacks
                }
            };
            let ink = if done { color::SUCCESS } else { color::text() };
            right(ui, Face::Medium, 17.0, missing, ty, ink, &text);
            let ink = match (done, m.carried >= m.left()) {
                (true, _) => color::MUTED,
                (false, true) => color::SUCCESS,
                (false, false) => color::DANGER,
            };
            let text = m.carried.to_string();
            right(ui, Face::Medium, 17.0, carried, ty, ink, &text);
            y += tall + 4.0;
        }
        if materials.len() > room {
            more(ui, drawn, x + w, Act::Page);
        }
        whole
    }

    /// The building in numbers, and each layer's.
    fn draw_measures(&self, ui: &mut Ui<'_>, drawn: &mut Drawn, feet: [i32; 3]) -> [f32; 4] {
        let whole = [0.0, 0.0, ui.w, ui.h];
        let (x, w, top) = self.page(ui, drawn);
        let Some(building) = &self.building else {
            return whole;
        };
        let half = (w - 28.0) / 2.0;
        let mut y = top;
        for (key, value) in measures(building, feet) {
            ui.text(Face::Regular, 17.0, x, y, color::MUTED, &tr(key));
            let vw = ui.measure(Face::Medium, 17.0, &value);
            ui.text(Face::Medium, 17.0, x + half - vw, y, color::text(), &value);
            y += 27.0;
            ui.fill(x, y, half, 1.0, color::raised());
            y += 7.0;
        }
        // Top layer first, as it stands.
        let rx = x + half + 28.0;
        let mut y = top;
        ui.text(Face::Semibold, 17.0, rx, y, color::text(), &tr("by_layer"));
        y += 32.0;
        let room = (((ui.h - 10.0 - y) / 30.0) as usize).max(1);
        self.rows.set(room);
        let layers = &self.count.layers;
        for (at, [placed, wanted]) in layers
            .iter()
            .enumerate()
            .rev()
            .skip(self.page * room)
            .take(room)
        {
            let height = building.placement.origin[1] + at as i32;
            let text = format!("{}  (y {height})", at + 1);
            ui.text(Face::Medium, 16.0, rx, y, color::text(), &text);
            let count = format!("{placed} / {wanted}");
            let cw = ui.measure(Face::Medium, 16.0, &count);
            ui.text(Face::Medium, 16.0, rx + half - cw, y, color::text(), &count);
            let bar = half * 0.36;
            progress(ui, [rx + half * 0.34, y + 9.0, bar, 7.0], *placed, *wanted);
            y += 30.0;
        }
        if layers.len() > room {
            more(ui, drawn, x + w, Act::Page);
        }
        whole
    }

    /// Two rows at the top, in the middle: the game goes on around them.
    /// Over the game: the next block to place, how far it is and how many are left around. A tap
    /// takes it in the hand, when the hotbar has it.
    fn draw_guide(
        &self,
        ui: &mut Ui<'_>,
        drawn: &mut Drawn,
        (feet, carried): ([i32; 3], bool),
        icon: f32,
        icons: &mut Vec<(String, [f32; 2])>,
    ) -> [f32; 4] {
        let Some(next) = &self.overlay.next else {
            return [0.0; 4];
        };
        let far = (0..3)
            .map(|i| f64::from(next.at[i] - feet[i]).powi(2))
            .sum::<f64>()
            .sqrt();
        let away = format!("{far:.0}");
        let left = self.overlay.left.to_string();
        let line = trf("guide.left", &[&away, &left]);
        let name = fit(ui, Face::Semibold, 15.0, &next.name, 220.0);
        let hint = tr(if carried {
            "guide.pick"
        } else {
            "guide.not_carried"
        });
        let wide = [
            (Face::Semibold, 15.0, &name),
            (Face::Regular, 12.0, &line),
            (Face::Regular, 12.0, &hint),
        ]
        .map(|(face, size, text)| ui.measure(face, size, text))
        .into_iter()
        .fold(0.0, f32::max);
        let rect = [8.0, 8.0, wide + icon + 30.0, 66.0];
        let [x, y, w, h] = rect;
        ui.rounded(x, y, w, h, 8.0, color::with_alpha(color::bg(), 0.72));
        icons.push((next.item.clone(), [x + 10.0, y + (h - icon) / 2.0]));
        let tx = x + icon + 20.0;
        ui.text(Face::Semibold, 15.0, tx, y + 6.0, color::text(), &name);
        ui.text(Face::Regular, 12.0, tx, y + 27.0, color::muted(), &line);
        let ink = if carried {
            color::accent()
        } else {
            color::muted()
        };
        ui.text(Face::Regular, 12.0, tx, y + 44.0, ink, &hint);
        if carried {
            drawn.push((rect, Act::Pick));
        }
        // Fingers go through a card with nothing to press.
        if carried { rect } else { [0.0; 4] }
    }

    fn draw_row(&self, ui: &mut Ui<'_>, drawn: &mut Vec<([f32; 4], Act)>) -> [f32; 4] {
        let Some(building) = &self.building else {
            return [0.0; 4];
        };
        let layers = layers_text(building.placement.layers, building.size()[1]);
        let rows: [&[(&str, Act)]; 2] = [
            &[
                ("forward", Act::Shift([1, 0, 0])),
                ("back", Act::Shift([-1, 0, 0])),
                ("left", Act::Shift([0, -1, 0])),
                ("right", Act::Shift([0, 1, 0])),
                ("up", Act::Shift([0, 0, 1])),
                ("down", Act::Shift([0, 0, -1])),
            ],
            &[
                ("here", Act::Here),
                ("turn", Act::Turn),
                ("", Act::Layers),
                ("−", Act::Layer(-1)),
                ("+", Act::Layer(1)),
                ("done", Act::Close),
            ],
        ];
        let w = (ui.w - 32.0).min(760.0);
        let (x, y) = ((ui.w - w) / 2.0, 8.0);
        let area = [x, y, w, 116.0];
        ui.rounded(x, y, w, 116.0, 16.0, color::with_alpha(color::bg(), 0.72));
        for (r, row) in rows.iter().enumerate() {
            // The layers' button says the most.
            let wide = |act: Act| match act {
                Act::Layers => 2.1,
                Act::Here => 1.5,
                _ => 1.0,
            };
            let parts: f32 = row.iter().map(|(_, act)| wide(*act)).sum();
            let one = (w - 16.0 - 6.0 * 5.0) / parts;
            let mut bx = x + 8.0;
            for &(key, act) in *row {
                let text = match act {
                    Act::Layers => layers.clone(),
                    Act::Layer(_) => key.to_owned(),
                    _ => tr(key),
                };
                let rect = [bx, y + 8.0 + r as f32 * 52.0, one * wide(act), 46.0];
                button(ui, drawn, rect, &text, act, act == Act::Close);
                bx += rect[2] + 6.0;
            }
        }
        area
    }
}

fn layers_text(layers: Layers, height: i32) -> String {
    let of = |key: &str, layer: i32| trf(key, &[&(layer + 1).to_string(), &height.to_string()]);
    match layers {
        Layers::All => tr("layers.all"),
        Layers::One(layer) => of("layers.one", layer),
        Layers::UpTo(layer) => of("layers.up_to", layer),
        Layers::From(layer) => of("layers.from", layer),
        Layers::Player => tr("layers.player"),
    }
}

/// How many shulker boxes what is missing fills, a slot for each stack begun.
fn shulker_boxes(materials: &[Material]) -> u32 {
    let slots: u32 = materials
        .iter()
        .map(|m| m.left().div_ceil(m.stack.max(1)))
        .sum();
    slots.div_ceil(BOX_SLOTS)
}

/// Each measure's name and value.
fn measures(building: &Building, feet: [i32; 3]) -> Vec<(&'static str, String)> {
    let size = building.size();
    let [w, h, l] = size;
    let low = building.placement.origin;
    let high: [i32; 3] = std::array::from_fn(|i| low[i] + size[i] - 1);
    let volume = i64::from(w) * i64::from(h) * i64::from(l);
    let at = |[x, y, z]: [i32; 3]| format!("{x}, {y}, {z}");
    let chunks = |i: usize| i64::from((high[i] >> 4) - (low[i] >> 4) + 1);
    // From the player to the nearest block of the box.
    let away: f64 = (0..3)
        .map(|i| f64::from(feet[i] - feet[i].clamp(low[i], high[i])).powi(2))
        .sum();
    let kinds: std::collections::BTreeSet<&str> = building
        .schematic
        .palette
        .iter()
        .skip(1)
        .map(|b| b.name.as_str())
        .collect();
    vec![
        ("measure.width", w.to_string()),
        ("measure.height", h.to_string()),
        ("measure.length", l.to_string()),
        ("measure.floor", (i64::from(w) * i64::from(l)).to_string()),
        ("measure.volume", volume.to_string()),
        ("measure.blocks", building.blocks.to_string()),
        (
            "measure.air",
            (volume - i64::from(building.blocks)).to_string(),
        ),
        ("measure.kinds", kinds.len().to_string()),
        ("measure.low", at(low)),
        ("measure.high", at(high)),
        (
            "measure.middle",
            at(std::array::from_fn(|i| low[i] + size[i] / 2)),
        ),
        ("measure.chunks", (chunks(0) * chunks(2)).to_string()),
        (
            "measure.turned",
            format!("{}°", u32::from(building.placement.turns) * 90),
        ),
        ("measure.away", format!("{:.0}", away.sqrt())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every place of the turned box comes from its own place of the file's, and a block ahead
    /// (north) of the middle is east of it a quarter clockwise later.
    #[test]
    fn turning_moves_every_block_once() {
        let size = [3, 2, 5];
        for turns in 0..4 {
            let [w, h, l] = turned_size(size, turns);
            let mut seen = std::collections::BTreeSet::new();
            for x in 0..w {
                for y in 0..h {
                    for z in 0..l {
                        let at = unturned(size, [x, y, z], turns);
                        assert!((0..3).all(|i| at[i] >= 0 && at[i] < size[i]), "{at:?}");
                        seen.insert(at);
                    }
                }
            }
            assert_eq!(seen.len(), 30, "{turns} turns");
        }
        // The middle of the north side ends in the middle of the east one.
        assert_eq!(unturned(size, [4, 0, 1], 1), [1, 0, 0]);
        assert_eq!(unturned(size, [1, 0, 4], 2), [1, 0, 0]);
        assert_eq!(unturned(size, [0, 0, 1], 3), [1, 0, 0]);
    }

    #[test]
    fn ahead_follows_where_the_player_looks() {
        // Yaw 0 is south (z grows), 90 west.
        assert_eq!(ways(0.0), [[0, 1], [-1, 0]]);
        assert_eq!(ways(88.0)[0], [-1, 0]);
        assert_eq!(ways(-179.0)[0], [0, -1]);
        assert_eq!(ways(-91.0)[0], [1, 0]);
        assert_eq!(ways(725.0)[0], [0, 1]);
    }

    #[test]
    fn layers_stay_in_the_building() {
        let one = Layers::All.moved(1, 9, 4);
        assert_eq!(one, Layers::One(0), "+ starts at the ground");
        assert_eq!(one.moved(-1, 0, 4), Layers::One(0));
        assert_eq!(one.moved(9, 0, 4), Layers::One(3));
        assert_eq!(Layers::All.moved(-1, 0, 4), Layers::One(3));
        assert_eq!(Layers::Player.moved(1, 1, 4), Layers::One(2));
        assert_eq!(Layers::One(2).next(0, 4), Layers::UpTo(2));
        assert_eq!(Layers::UpTo(2).next(0, 4), Layers::From(2));
        assert_eq!(Layers::From(2).next(0, 4), Layers::Player);
        assert_eq!(Layers::Player.next(0, 4), Layers::All);
        assert_eq!(Layers::Player.as_mode(Mode::One, 70, 4), Layers::One(3));
        let shown = |l: Layers| (0..4).filter(|&y| l.shows(y, 1)).collect::<Vec<_>>();
        assert_eq!(shown(Layers::All), [0, 1, 2, 3]);
        assert_eq!(shown(Layers::One(2)), [2]);
        assert_eq!(shown(Layers::UpTo(2)), [0, 1, 2]);
        assert_eq!(shown(Layers::From(2)), [2, 3]);
        assert_eq!(shown(Layers::Player), [1]);
    }

    #[test]
    fn a_block_costs_what_the_player_places() {
        let block = |name: &str, properties: &[(&str, &str)]| Block {
            name: format!("minecraft:{name}"),
            properties: properties
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        };
        let cost = |b: Block, item: &str| items_of(&b, &format!("minecraft:{item}"));
        let some = |item: &str, n| Some((format!("minecraft:{item}"), n));
        assert_eq!(cost(block("stone", &[]), "stone"), some("stone", 1));
        assert_eq!(cost(block("wall_torch", &[]), "torch"), some("torch", 1));
        let slab = block("oak_slab", &[("type", "double")]);
        assert_eq!(cost(slab, "oak_slab"), some("oak_slab", 2));
        for (half, n) in [("lower", some("oak_door", 1)), ("upper", None)] {
            assert_eq!(cost(block("oak_door", &[("half", half)]), "oak_door"), n);
        }
        assert_eq!(cost(block("red_bed", &[("part", "head")]), "red_bed"), None);
        let snow = block("snow", &[("layers", "3")]);
        assert_eq!(cost(snow, "snow"), some("snow", 3));
        let candles = block("red_candle", &[("candles", "4")]);
        assert_eq!(cost(candles, "red_candle"), some("red_candle", 4));
        let source = block("water", &[("level", "0")]);
        assert_eq!(cost(source, "air"), some("water_bucket", 1));
        assert_eq!(cost(block("water", &[("level", "3")]), "air"), None);
    }

    #[test]
    fn what_is_missing_is_told_in_stacks_and_boxes() {
        assert_eq!(stacks(5, 64), "5");
        assert_eq!(stacks(128, 64), "2 x 64");
        assert_eq!(stacks(197, 64), "3 x 64 + 5");
        assert_eq!(stacks(3, 1), "3");
        let material = |wanted, stack| Material {
            item: String::new(),
            name: String::new(),
            placed: 0,
            wanted,
            carried: 0,
            stack,
        };
        assert_eq!(shulker_boxes(&[]), 0);
        assert_eq!(shulker_boxes(&[material(27 * 64, 64)]), 1);
        assert_eq!(shulker_boxes(&[material(27 * 64, 64), material(1, 16)]), 2);
    }
}
