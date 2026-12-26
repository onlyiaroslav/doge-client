//! Schematics: buildings saved to a file, read into one box of blocks. Three formats:
//! Litematica's `.litematic` (named regions, each a palette and bit-packed indices), Sponge's
//! `.schem` (versions 2 and 3: one palette and variable-length indices) and the old
//! `.schematic` of MCEdit, WorldEdit and Schematica (a number and four bits a block). Written
//! from the formats alone, not from any mod's code. Blocks an older Minecraft saved take
//! today's names, as a world's do.
use mod_api::NbtDataType;
use std::{collections::BTreeMap, io::Read as _, path::Path};
use sunrise_core::nbt::{self, Compound, JavaString, Tag};
use sunrise_world::datafix;

/// Where imported schematics are kept, in the game folder.
pub const DIR: &str = "schematics";
/// The endings of the files that are read, and of the same files as players also write them.
const ENDINGS: [&str; 5] = [
    "litematic",
    "schem",
    "schematic",
    "litematica",
    "schematica",
];

/// Whether a file of this name is taken for a schematic.
pub fn is_schematic(name: &str) -> bool {
    Path::new(name).extension().is_some_and(|e| {
        let e = e.to_string_lossy();
        ENDINGS.iter().any(|known| e.eq_ignore_ascii_case(known))
    })
}

/// The largest box, in blocks: two bytes each stay in memory.
const MAX_VOLUME: i64 = 16_000_000;
/// The largest file once unpacked.
const MAX_BYTES: u64 = 256 * 1024 * 1024;
/// From this DataVersion on a block state is `{id, properties}`.
const RENAMED_FIELDS: i32 = 5006;

/// A block as a file writes it: its name and what sets its state.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Block {
    pub name: String,
    pub properties: BTreeMap<String, String>,
}

#[derive(Debug)]
pub struct Schematic {
    pub name: String,
    pub author: String,
    pub size: [i32; 3],
    /// Index 0 is air, or nothing at all.
    pub palette: Vec<Block>,
    cells: Vec<u16>,
}

impl Block {
    fn air() -> Self {
        Self {
            name: "minecraft:air".into(),
            properties: BTreeMap::new(),
        }
    }

    fn is_air(&self) -> bool {
        matches!(
            self.name.as_str(),
            "minecraft:air"
                | "minecraft:cave_air"
                | "minecraft:void_air"
                | "minecraft:structure_void"
        )
    }

    /// `minecraft:oak_stairs[facing=east,half=top]`.
    fn from_text(text: &str) -> Self {
        let (name, rest) = text.split_once('[').unwrap_or((text, ""));
        Self {
            name: full_name(name),
            properties: rest
                .trim_end_matches(']')
                .split(',')
                .filter_map(|p| p.split_once('='))
                .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
                .collect(),
        }
    }

    /// `{Name, Properties}`, or `{id, properties}` as 26.3 writes them.
    fn from_tag(tag: &Tag) -> Self {
        let properties = match tag.get("Properties").or_else(|| tag.get("properties")) {
            Some(Tag::Compound(p)) => p
                .iter()
                .filter_map(|(k, v)| match v {
                    Tag::String(v) => Some((k.to_string_lossy(), v.to_string_lossy())),
                    _ => None,
                })
                .collect(),
            _ => BTreeMap::new(),
        };
        Self {
            name: full_name(&if tag.get("Name").is_some() {
                text(tag, "Name")
            } else {
                text(tag, "id")
            }),
            properties,
        }
    }

    /// The block as today's Minecraft names it, saved by the one of DataVersion `version` (0
    /// where the file does not say). A block that can't be brought over stays as it is written.
    fn upgraded(self, version: i32) -> Self {
        if version <= 0 || version >= datafix::CURRENT {
            return self;
        }
        let string = |s: &str| Tag::String(JavaString::from(s));
        let (name, sides) = if version < RENAMED_FIELDS {
            ("Name", "Properties")
        } else {
            ("id", "properties")
        };
        let mut tag = Compound::new();
        tag.insert(JavaString::from(name), string(&self.name));
        if !self.properties.is_empty() {
            let mut properties = Compound::new();
            for (k, v) in &self.properties {
                properties.insert(JavaString::from(k.as_str()), string(v));
            }
            tag.insert(JavaString::from(sides), Tag::Compound(properties));
        }
        datafix::upgrade_compound(NbtDataType::BlockState, version, tag)
            .map_or(self, |tag| Self::from_tag(&Tag::Compound(tag)))
    }

    /// The block of a 1.12 number and its four bits.
    fn from_number(id: u16, data: u8) -> Self {
        let state = u8::try_from(id)
            .ok()
            .and_then(|id| datafix::legacy_block_state(id, data));
        match state {
            Some(tag) => Self::from_tag(&tag).upgraded(datafix::FLATTENED),
            // A mod's number, which only its own game can name.
            None => Self {
                name: format!("legacy:{id}"),
                properties: BTreeMap::new(),
            },
        }
    }

    fn property(&self, key: &str) -> &str {
        self.properties.get(key).map_or("", String::as_str)
    }

    /// Turned `turns` quarters clockwise seen from above, by what its properties say: the way it
    /// faces, its axis, its sixteenth of a turn, its sides, a rail's shape and a jigsaw's or
    /// crafter's orientation.
    pub fn turned(&self, turns: u8) -> Self {
        let mut out = self.clone();
        for _ in 0..turns % 4 {
            out = out.quarter();
        }
        out
    }

    fn quarter(&self) -> Self {
        const WAYS: [&str; 4] = ["north", "east", "south", "west"];
        let next = |way: &str| {
            WAYS.iter()
                .position(|w| *w == way)
                .map_or(way, |i| WAYS[(i + 1) % 4])
                .to_owned()
        };
        let mut properties = BTreeMap::new();
        for (key, value) in &self.properties {
            // A side's value moves to the next side.
            let key = next(key);
            let value = match key.as_str() {
                "facing" | "horizontal_facing" => next(value),
                "axis" | "horizontal_axis" => match value.as_str() {
                    "x" => "z".into(),
                    "z" => "x".into(),
                    other => other.to_owned(),
                },
                "rotation" => value
                    .parse::<u8>()
                    .map_or_else(|_| value.clone(), |r| ((r + 4) % 16).to_string()),
                "orientation" => value.split('_').map(next).collect::<Vec<_>>().join("_"),
                // Rails: a stair's shape (inner_left...) names no way and stays.
                "shape" => match value.as_str() {
                    "north_south" => "east_west".into(),
                    "east_west" => "north_south".into(),
                    "south_east" => "south_west".into(),
                    "south_west" => "north_west".into(),
                    "north_west" => "north_east".into(),
                    "north_east" => "south_east".into(),
                    other => match other.strip_prefix("ascending_") {
                        Some(way) => format!("ascending_{}", next(way)),
                        None => other.to_owned(),
                    },
                },
                _ => value.clone(),
            };
            properties.insert(key, value);
        }
        Self {
            name: self.name.clone(),
            properties,
        }
    }
}

fn full_name(name: &str) -> String {
    let name = name.trim();
    if name.contains(':') {
        name.to_owned()
    } else {
        format!("minecraft:{name}")
    }
}

impl Schematic {
    fn volume(size: [i32; 3]) -> Result<usize, String> {
        let volume = size
            .iter()
            .try_fold(1i64, |v, &s| v.checked_mul(i64::from(s)))
            .filter(|_| size.iter().all(|&s| s > 0))
            .ok_or("it is empty")?;
        if volume > MAX_VOLUME {
            return Err(format!(
                "it is too big for a phone: {} x {} x {} blocks",
                size[0], size[1], size[2]
            ));
        }
        Ok(volume as usize)
    }

    /// The palette's index at a place in the box; 0 (nothing) outside it.
    pub fn at(&self, [x, y, z]: [i32; 3]) -> u16 {
        let [sx, sy, sz] = self.size;
        if x < 0 || y < 0 || z < 0 || x >= sx || y >= sy || z >= sz {
            return 0;
        }
        self.cells[cell(self.size, [x, y, z])]
    }

    /// How many blocks each of the palette's has, air left out (0).
    pub fn counts(&self) -> Vec<u32> {
        let mut counts = vec![0; self.palette.len()];
        for &c in &self.cells {
            counts[usize::from(c)] += 1;
        }
        counts[0] = 0;
        counts
    }

    pub fn read(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        Self::parse(&bytes, &stem)
    }

    /// `bytes`, gzipped or not, named `stem` when they carry no name.
    pub fn parse(bytes: &[u8], stem: &str) -> Result<Self, String> {
        let mut unpacked = Vec::new();
        let bytes = if bytes.starts_with(&[0x1f, 0x8b]) {
            flate2::read::GzDecoder::new(bytes)
                .take(MAX_BYTES + 1)
                .read_to_end(&mut unpacked)
                .map_err(|e| e.to_string())?;
            &unpacked[..]
        } else {
            bytes
        };
        if bytes.len() as u64 > MAX_BYTES {
            return Err("it is too big for a phone".into());
        }
        let limits = nbt::Limits {
            max_bytes: MAX_BYTES as usize,
            max_nodes: 8_000_000,
            max_depth: 128,
        };
        let (root, _) = nbt::read_named(bytes, limits).map_err(|_| "it is damaged")?;
        let root = root.tag;
        if root.get("Regions").is_some() {
            return litematic(&root, stem);
        }
        // Sponge 3 keeps everything one compound down.
        let sponge = root.get("Schematic").unwrap_or(&root);
        if sponge.get("Width").is_some() {
            // The old format's blocks are plain numbers.
            return match sponge.get("Blocks") {
                Some(Tag::ByteArray(numbers)) => mcedit(sponge, numbers, stem),
                _ => sponge_schem(sponge, stem),
            };
        }
        Err("it is not a .litematic, .schem or .schematic schematic".into())
    }
}

fn cell([sx, _, sz]: [i32; 3], [x, y, z]: [i32; 3]) -> usize {
    (y as usize * sz as usize + z as usize) * sx as usize + x as usize
}

fn int(tag: &Tag, key: &str) -> i32 {
    match tag.get(key) {
        Some(Tag::Int(v)) => *v,
        // Sponge's sides are unsigned shorts.
        Some(Tag::Short(v)) => i32::from(*v as u16),
        Some(Tag::Byte(v)) => i32::from(*v),
        _ => 0,
    }
}

fn text(tag: &Tag, key: &str) -> String {
    match tag.get(key) {
        Some(Tag::String(s)) => s.to_string_lossy(),
        _ => String::new(),
    }
}

fn triple(tag: Option<&Tag>) -> [i32; 3] {
    tag.map_or([0; 3], |t| [int(t, "x"), int(t, "y"), int(t, "z")])
}

/// Every block once, air first.
#[derive(Default)]
struct Palette {
    ids: BTreeMap<Block, u16>,
    list: Vec<Block>,
}

impl Palette {
    fn new() -> Self {
        Self {
            ids: BTreeMap::new(),
            list: vec![Block::air()],
        }
    }

    fn id(&mut self, block: Block) -> Result<u16, String> {
        if block.is_air() {
            return Ok(0);
        }
        if let Some(&id) = self.ids.get(&block) {
            return Ok(id);
        }
        let id = u16::try_from(self.list.len()).map_err(|_| "it has too many kinds of block")?;
        self.list.push(block.clone());
        self.ids.insert(block, id);
        Ok(id)
    }
}

fn named(name: String, stem: &str) -> String {
    let name = name.trim();
    // What Litematica writes when nobody named it.
    if name.is_empty() || name == "Unnamed" {
        stem.to_owned()
    } else {
        name.to_owned()
    }
}

fn litematic(root: &Tag, stem: &str) -> Result<Schematic, String> {
    let Some(Tag::Compound(regions)) = root.get("Regions") else {
        return Err("it is damaged".into());
    };
    // A region's size may be negative: it grows the other way from its corner.
    let boxes: Vec<([i32; 3], [i32; 3], &Tag)> = regions
        .values()
        .map(|region| {
            let at = triple(region.get("Position"));
            let size = triple(region.get("Size"));
            let min = std::array::from_fn(|i| {
                at[i].saturating_add(if size[i] < 0 { size[i] + 1 } else { 0 })
            });
            (min, size.map(i32::saturating_abs), region)
        })
        .filter(|(_, size, _)| size.iter().all(|&s| s > 0))
        .collect();
    let (mut low, mut high) = ([i32::MAX; 3], [i32::MIN; 3]);
    for (min, size, _) in &boxes {
        for i in 0..3 {
            low[i] = low[i].min(min[i]);
            high[i] = high[i].max(min[i].saturating_add(size[i]));
        }
    }
    if boxes.is_empty() {
        return Err("it is empty".into());
    }
    let size: [i32; 3] = std::array::from_fn(|i| high[i].saturating_sub(low[i]));
    let mut cells = vec![0u16; Schematic::volume(size)?];
    let mut palette = Palette::new();
    let version = int(root, "MinecraftDataVersion");
    for (min, side, region) in boxes {
        let Some(Tag::List(states)) = region.get("BlockStatePalette") else {
            return Err("it is damaged".into());
        };
        let Some(Tag::LongArray(packed)) = region.get("BlockStates") else {
            return Err("it is damaged".into());
        };
        let ids = states
            .iter()
            .map(|s| palette.id(Block::from_tag(s).upgraded(version)))
            .collect::<Result<Vec<_>, _>>()?;
        let volume = Schematic::volume(side)?;
        // At least two bits an index, one after the other: an index may start in one long and
        // end in the next.
        let bits = (usize::BITS - ids.len().saturating_sub(1).leading_zeros()).max(2) as usize;
        if packed.len() < (volume * bits).div_ceil(64) {
            return Err("it is damaged".into());
        }
        let mask = (1u64 << bits) - 1;
        for i in 0..volume {
            let (long, bit) = (i * bits / 64, i * bits % 64);
            let mut value = packed[long] as u64 >> bit;
            if bit + bits > 64 {
                value |= (packed[long + 1] as u64) << (64 - bit);
            }
            let Some(&id) = ids.get((value & mask) as usize) else {
                return Err("it is damaged".into());
            };
            if id != 0 {
                let (sx, sz) = (side[0] as usize, side[2] as usize);
                let at = [i % sx, i / (sx * sz), i / sx % sz];
                let at = std::array::from_fn(|a| min[a] - low[a] + at[a] as i32);
                cells[cell(size, at)] = id;
            }
        }
    }
    let about = root.get("Metadata").unwrap_or(&Tag::End);
    Ok(Schematic {
        name: named(text(about, "Name"), stem),
        author: text(about, "Author"),
        size,
        palette: palette.list,
        cells,
    })
}

fn sponge_schem(root: &Tag, stem: &str) -> Result<Schematic, String> {
    let size = [int(root, "Width"), int(root, "Height"), int(root, "Length")];
    let volume = Schematic::volume(size)?;
    let blocks = root.get("Blocks");
    let states = blocks.unwrap_or(root).get("Palette");
    let data = match blocks {
        Some(blocks) => blocks.get("Data"),
        None => root.get("BlockData"),
    };
    let (Some(Tag::Compound(states)), Some(Tag::ByteArray(data))) = (states, data) else {
        return Err("it is damaged".into());
    };
    let mut palette = Palette::new();
    let mut ids = BTreeMap::new();
    let version = int(root, "DataVersion");
    for (state, id) in states.iter() {
        if let Tag::Int(id) = id {
            let block = Block::from_text(&state.to_string_lossy()).upgraded(version);
            ids.insert(*id, palette.id(block)?);
        }
    }
    let mut cells = Vec::with_capacity(volume);
    let mut bytes = data.iter().copied();
    for _ in 0..volume {
        let (mut value, mut shift) = (0i32, 0);
        loop {
            let byte = bytes.next().ok_or("it is damaged")?;
            value |= i32::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                break;
            }
            shift += 7;
            if shift > 28 {
                return Err("it is damaged".into());
            }
        }
        cells.push(*ids.get(&value).ok_or("it is damaged")?);
    }
    let about = root.get("Metadata").unwrap_or(&Tag::End);
    Ok(Schematic {
        name: named(text(about, "Name"), stem),
        author: text(about, "Author"),
        size,
        palette: palette.list,
        cells,
    })
}

/// MCEdit's: a byte and four bits a block, east first, then south, then up.
fn mcedit(root: &Tag, numbers: &[u8], stem: &str) -> Result<Schematic, String> {
    let size = [int(root, "Width"), int(root, "Height"), int(root, "Length")];
    let volume = Schematic::volume(size)?;
    let Some(Tag::ByteArray(data)) = root.get("Data") else {
        return Err("it is damaged".into());
    };
    if numbers.len() < volume || data.len() < volume {
        return Err("it is damaged".into());
    }
    // Four more bits for a mod's numbers past 255.
    let more = match root.get("AddBlocks") {
        Some(Tag::ByteArray(more)) => &more[..],
        _ => &[],
    };
    let mut palette = Palette::new();
    let mut ids = BTreeMap::new();
    let mut cells = Vec::with_capacity(volume);
    for i in 0..volume {
        let high = more.get(i / 2).map_or(0, |v| v >> (i % 2 * 4) & 15);
        let number = u16::from(numbers[i]) | u16::from(high) << 8;
        let bits = data[i] & 15;
        let id = match ids.get(&(number, bits)) {
            Some(&id) => id,
            None => {
                let id = palette.id(Block::from_number(number, bits))?;
                ids.insert((number, bits), id);
                id
            }
        };
        cells.push(id);
    }
    join_halves(size, &mut palette, &mut cells)?;
    Ok(Schematic {
        name: stem.to_owned(),
        author: String::new(),
        size,
        palette: palette.list,
        cells,
    })
}

/// Four bits did not hold a whole door or tall plant: each half kept its part, and the game
/// looked at the other for the rest.
fn join_halves(size: [i32; 3], palette: &mut Palette, cells: &mut [u16]) -> Result<(), String> {
    let floor = (size[0] * size[2]) as usize;
    for i in floor..cells.len() {
        let upper = &palette.list[usize::from(cells[i])];
        if upper.property("half") != "upper" {
            continue;
        }
        let lower = &palette.list[usize::from(cells[i - floor])];
        if lower.property("half") != "lower" {
            continue;
        }
        let (mut top, mut bottom) = (upper.clone(), lower.clone());
        if upper.name.ends_with("_door") && upper.name == lower.name {
            for key in ["facing", "open"] {
                top.properties
                    .insert(key.into(), lower.property(key).to_owned());
            }
            for key in ["hinge", "powered"] {
                bottom
                    .properties
                    .insert(key.into(), upper.property(key).to_owned());
            }
        } else if !upper.name.ends_with("_door") && !lower.name.ends_with("_door") {
            // The top of a plant is whatever grows under it.
            top.name.clone_from(&lower.name);
        } else {
            continue;
        }
        cells[i] = palette.id(top)?;
        cells[i - floor] = palette.id(bottom)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compound(fields: Vec<(&str, Tag)>) -> Tag {
        let mut c = Compound::new();
        for (key, value) in fields {
            c.insert(JavaString::from(key), value);
        }
        Tag::Compound(c)
    }
    fn string(s: &str) -> Tag {
        Tag::String(JavaString::from(s))
    }
    fn vec3(v: [i32; 3]) -> Tag {
        compound(vec![
            ("x", Tag::Int(v[0])),
            ("y", Tag::Int(v[1])),
            ("z", Tag::Int(v[2])),
        ])
    }
    fn block(name: &str, properties: &[(&str, &str)]) -> Block {
        Block {
            name: format!("minecraft:{name}"),
            properties: properties
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        }
    }

    /// Five kinds of block take three bits each, so the 22nd index straddles two longs.
    #[test]
    fn a_litematic_region_that_grows_backwards_is_read_in_place() {
        let names = ["air", "stone", "dirt", "glass", "oak_log"];
        let indices: Vec<u64> = (0..3 * 2 * 5).map(|i| (i % 5) as u64).collect();
        let mut packed = vec![0u64; 2];
        for (i, value) in indices.iter().enumerate() {
            for b in 0..3 {
                if value >> b & 1 == 1 {
                    packed[(i * 3 + b) / 64] |= 1 << ((i * 3 + b) % 64);
                }
            }
        }
        let far = compound(vec![
            // From (2, 1, 4) back to (0, 0, 0).
            ("Position", vec3([2, 1, 4])),
            ("Size", vec3([-3, -2, -5])),
            (
                "BlockStatePalette",
                Tag::List(
                    names
                        .iter()
                        .map(|n| compound(vec![("Name", string(&format!("minecraft:{n}")))]))
                        .collect(),
                ),
            ),
            (
                "BlockStates",
                Tag::LongArray(packed.iter().map(|v| *v as i64).collect()),
            ),
        ]);
        // A second region, one torch two blocks past the first.
        let torch = compound(vec![
            ("Position", vec3([4, 0, 0])),
            ("Size", vec3([1, 1, 1])),
            (
                "BlockStatePalette",
                Tag::List(vec![compound(vec![
                    ("Name", string("minecraft:wall_torch")),
                    ("Properties", compound(vec![("facing", string("east"))])),
                ])]),
            ),
            ("BlockStates", Tag::LongArray(vec![0])),
        ]);
        let root = compound(vec![
            ("Metadata", compound(vec![("Name", string("Casa"))])),
            ("Regions", compound(vec![("a", far), ("b", torch)])),
        ]);
        let s = litematic(&root, "file").unwrap();
        assert_eq!((s.name.as_str(), s.size), ("Casa", [5, 2, 5]));
        for (i, &value) in indices.iter().enumerate() {
            let at = [(i % 3) as i32, (i / 15) as i32, (i / 3 % 5) as i32];
            let found = &s.palette[usize::from(s.at(at))];
            assert_eq!(found.name, format!("minecraft:{}", names[value as usize]));
        }
        let torch = &s.palette[usize::from(s.at([4, 0, 0]))];
        assert_eq!(*torch, block("wall_torch", &[("facing", "east")]));
        assert_eq!(s.at([3, 0, 0]), 0, "between the regions");
        assert_eq!(s.at([5, 0, 0]), 0, "outside");
        assert_eq!(s.counts().iter().sum::<u32>(), 24 + 1);
    }

    #[test]
    fn a_sponge_schem_of_either_version_is_read() {
        // 200 is two bytes long.
        let states = compound(vec![
            ("minecraft:air", Tag::Int(0)),
            ("minecraft:oak_stairs[facing=west,half=top]", Tag::Int(200)),
        ]);
        let data = Tag::ByteArray([0u8, 0xc8, 0x01, 0].iter().map(|b| *b as _).collect());
        let sides = || {
            vec![
                ("Width", Tag::Short(3)),
                ("Height", Tag::Short(1)),
                ("Length", Tag::Short(1)),
            ]
        };
        let mut two = sides();
        two.extend([("Palette", states.clone()), ("BlockData", data.clone())]);
        let mut three = sides();
        three.push((
            "Blocks",
            compound(vec![("Palette", states), ("Data", data)]),
        ));
        for root in [compound(two), compound(three)] {
            let s = sponge_schem(&root, "scala").unwrap();
            assert_eq!((s.name.as_str(), s.size), ("scala", [3, 1, 1]));
            let stairs = block("oak_stairs", &[("facing", "west"), ("half", "top")]);
            assert_eq!(s.palette[usize::from(s.at([1, 0, 0]))], stairs);
        }
    }

    #[test]
    fn damaged_or_huge_files_are_refused() {
        let root = compound(vec![
            ("Width", Tag::Short(-1)),
            ("Height", Tag::Short(-1)),
            ("Length", Tag::Short(-1)),
        ]);
        assert!(sponge_schem(&root, "x").unwrap_err().contains("too big"));
        assert!(Schematic::parse(b"nonsense", "x").is_err());
        assert!(Schematic::parse(&[0x1f, 0x8b, 8, 0], "x").is_err());
    }

    #[test]
    fn the_endings_players_write_are_all_taken() {
        for name in [
            "a.litematic",
            "b.LITEMATICA",
            "c.schem",
            "d d.schematic",
            "e.schematica",
        ] {
            assert!(is_schematic(name), "{name}");
        }
        for name in ["a.zip", "litematic", "a.litematic.txt"] {
            assert!(!is_schematic(name), "{name}");
        }
    }

    /// A name that changed since: `grass` is `short_grass` from 1.20.3.
    #[test]
    fn an_older_games_blocks_take_todays_names() {
        assert_eq!(
            block("grass", &[]).upgraded(3120).name,
            "minecraft:short_grass"
        );
        let same = block("oak_stairs", &[("facing", "east")]);
        assert_eq!(same.clone().upgraded(3120), same);
        assert_eq!(same.clone().upgraded(0), same, "no version, no change");
        assert_eq!(same.clone().upgraded(datafix::CURRENT), same);
    }

    /// Without Minecraft's own table the numbers have no names, but the shape is read.
    #[test]
    fn an_old_schematic_is_read_and_a_door_gets_both_halves() {
        let bytes = |v: &[u8]| Tag::ByteArray(v.iter().map(|b| *b as _).collect());
        let root = compound(vec![
            ("Width", Tag::Short(2)),
            ("Height", Tag::Short(1)),
            ("Length", Tag::Short(2)),
            ("Blocks", bytes(&[1, 1, 7, 1])),
            ("Data", bytes(&[0, 1, 0, 0])),
            ("AddBlocks", bytes(&[0x00, 0x01])),
        ]);
        let Some(Tag::ByteArray(numbers)) = root.get("Blocks") else {
            unreachable!()
        };
        let s = mcedit(&root, numbers, "old").unwrap();
        assert_eq!((s.name.as_str(), s.size), ("old", [2, 1, 2]));
        assert_eq!(s.palette[usize::from(s.at([0, 0, 1]))].name, "legacy:263");
        let mut palette = Palette::new();
        let half = |half, facing, hinge| {
            block(
                "oak_door",
                &[
                    ("facing", facing),
                    ("half", half),
                    ("hinge", hinge),
                    ("open", "false"),
                    ("powered", "false"),
                ],
            )
        };
        let mut cells = vec![
            palette.id(half("lower", "south", "left")).unwrap(),
            palette.id(half("upper", "east", "right")).unwrap(),
        ];
        join_halves([1, 2, 1], &mut palette, &mut cells).unwrap();
        for (cell, name) in cells.iter().zip(["lower", "upper"]) {
            assert_eq!(
                palette.list[usize::from(*cell)],
                half(name, "south", "right")
            );
        }
    }

    #[test]
    fn a_quarter_turn_moves_what_names_a_way() {
        let turned = |b: Block, turns| b.turned(turns);
        assert_eq!(
            turned(
                block("oak_stairs", &[("facing", "north"), ("half", "top")]),
                1
            ),
            block("oak_stairs", &[("facing", "east"), ("half", "top")])
        );
        assert_eq!(
            turned(
                block("oak_fence", &[("north", "true"), ("east", "false")]),
                1
            ),
            block("oak_fence", &[("east", "true"), ("south", "false")])
        );
        assert_eq!(
            turned(block("oak_log", &[("axis", "x")]), 1),
            block("oak_log", &[("axis", "z")])
        );
        assert_eq!(
            turned(block("rail", &[("shape", "south_east")]), 2),
            block("rail", &[("shape", "north_west")])
        );
        let all = block(
            "x",
            &[
                ("facing", "west"),
                ("rotation", "13"),
                ("orientation", "up_north"),
                ("shape", "ascending_south"),
                ("west", "low"),
            ],
        );
        assert_eq!(turned(all.clone(), 4), all, "four quarters are none");
        assert_ne!(turned(all.clone(), 3), all);
    }
}
