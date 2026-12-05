//! Garden layouts as Blender markers in glTF files.
//!
//! Everything the rules need (walls, obstacles, beds, weeds, sprinklers, start points) is an
//! empty object in the garden's Blender file. Its name says what it is, its position and scale
//! say where and how big. Blender exports them as glTF nodes without a mesh, which is what
//! this module reads. Nodes with a mesh are the model itself and are ignored here.
//!
//! | Name        | What                         | Size from the empty's scale    | Custom properties              |
//! | ----------- | ---------------------------- | ------------------------------ | ------------------------------ |
//! | `Schaf`     | where the sheep starts       | facing -Y in Blender (+Z in glTF) |                                |
//! | `Ziege`     | where the goat starts        | (same)                         |                                |
//! | `Weide`     | the pasture (centred)        | half width and depth (cube)    |                                |
//! | `Mauer`     | low wall, the goat jumps it  | half width and depth (cube)    |                                |
//! | `Bach`      | stream, stops both animals   | half width and depth (cube)    | `springbar` (the goat jumps it)|
//! | `Luecke`    | gap in the wall it lies on   | half width and depth (cube)    |                                |
//! | `Stroemung` | flowing glints on water     | half width and length, on the surface plane |                 |
//! | `Wasserkreis` | rings where water falls   | radii on the surface plane     |                                |
//! | `Steg`      | footbridge over a stream     | half width and depth (cube)    |                                |
//! | `Baum`      | solid round obstacle         | radius (sphere)                |                                |
//! | `Block`     | solid rectangular obstacle   | half width and depth (cube)    | `dach` for the whole chalet roof |
//! | `Beet`      | bed without grass            | radius                         |                                |
//! | `Blumen`    | flowerbed, must not be eaten | radius                         |                                |
//! | `Kies`      | no grass: path, blanket      | half width and depth           |                                |
//! | `HohesGras` | tall grass, mown twice       | half width and depth           |                                |
//! | `Brombeere` | bramble in a wall gap        | radius                         | `reichweite`, `kauzeit`        |
//! | `Latsche`   | scrub on a footbridge        | radius                         | `reichweite`, `kauzeit`        |
//! | `Distel`    | thistle patch                | radius                         | `reichweite`, `kauzeit`        |
//! | `Picknick`  | centre of the finish picnic  |                                |                                |
//! | `Sprenger`  | sprinkler                    | radius of the wet circle       | `takt`, `an`, `versatz` (s)    |
//! | `Kuh`       | a cow, facing like the starts | its `Kuhweg` children in name order are its round |   |
//! | `Heuballen` | hay bale the goat pushes     | radius                         |                                |
//! | `Wind`      | föhn, blowing where it faces |                                | `takt`, `dauer` (s), `staerke` (m/s) |
//! | `Glocke`    | bell post: calls the cows home |                              |                                |
//! | `Stall`     | where the cows go home to    |                                |                                |
//! | `Tor`       | gate of the Almabtrieb       |                                |                                |
//! | `Gezeiten`  | ebb and flow, once a garden  |                                | `takt`, `flut` (s)             |
//! | `Priel`     | creek, water at high tide    | half width and depth (cube)    | `springbar` (default yes)      |
//! | `Seetang`   | seaweed, stops the sheep     | radius                         | `reichweite`, `kauzeit`        |
//! | `Moewe`     | where gulls can sit          | radius                         | `besetzt` (a flock sits there) |
//! | `Siel`      | sluice: drains the koogs     |                                |                                |
//! | `Kai`       | shrimp trawler at the finish | centre at the wharf           |                                |
//! | `Koog`      | flooded until the sluice opens | half width and depth (cube)  |                                |
//! | `Fest`       | winter gathering at the stable |                              |                                |
//! | `Schnee`    | snow lies here at the start  | half width and depth (cube)    |                                |
//! | `Eis`       | ice, the sheep slides on it  | half width and depth (cube)    |                                |
//! | `Schneefall` | snowfall, once a garden     |                                | `takt` (s)                     |
//! | `Schneekugel` | snowball, like `Heuballen` | radius                         |                                |
//! | `Loewenzahn` | dandelion, stops the sheep  | radius                         | `reichweite`, `kauzeit`        |
//! | `Saat`      | where a dandelion can sprout | radius                         | `reichweite`, `kauzeit`        |
//! | `Samenflug` | seeds fly, once a garden     |                                | `takt` (s)                     |
//! | `Lamm`      | a lamb waiting for the sheep |                                |                                |
//! | `Regen`     | showers, once a garden       |                                | `takt`, `dauer` (s)            |
//! | `Wuchs`     | grass shoots up after rain   | half width and depth (cube)    |                                |
//! | `Pferch`    | pen only lambs get into      | half width and depth (cube)    |                                |
//! | `Schlupf`   | creep of the pen it lies at  |                                |                                |
//! | `Kirschbaum` | cherry tree, solid, the goat shakes it | trunk radius       | `kirschen` (count), `wurf` (m) |
//! | `Rosen`     | rose bush with a thorny seam | bush radius                    | `dornen` (seam width, m)       |
//! | `Pforte`    | gate in a hedge, facing out of the room | half width and depth (cube) | `scharnier` (`links`/`rechts`) |
//! | `Platte`    | plate of the nearest gate    | radius                         |                                |
//! | `Wippe`     | seesaw, the long side is the plank | half width and depth (cube) | `weite` (m)                 |
//! | `Maifest`   | ribbon dance at the maypole  |                                |                                |
//! | `Floss`     | raft at the finish           |                                |                                |
//!
//! Blender's numbering (`Baum.001`) is fine. Rotation only counts for the start points, the
//! cows, the wind, the gates and the visual water patches.

use crate::level::{
    CherryTree, Circle, CowPath, GullSpot, HALF, Pen, Rain, Rect, Rose, Seesaw, Sprinkler,
    SwingGate, Tide, Wall, Weed, WeedKind, Wind,
};
use crate::water::Patch;
use bevy::math::{Mat4, Quat, Vec2, Vec3};
use serde_json::Value;
#[cfg(test)]
use serde_json::json;

#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    /// Half the width and depth of the pasture. Without a `Weide` marker, the village size.
    pub half: Vec2,
    /// Position and facing of the sheep, then the goat.
    pub spawns: [(Vec2, Vec2); 2],
    pub walls: Vec<Wall>,
    pub water: Vec<Patch>,
    pub trees: Vec<Circle>,
    pub blocks: Vec<Rect>,
    pub roofs: Vec<Rect>,
    pub beds: Vec<Circle>,
    pub flowers: Vec<Circle>,
    pub bare: Vec<Rect>,
    pub tall: Vec<Rect>,
    pub weeds: Vec<Weed>,
    pub picnic: Option<Vec2>,
    pub sprinklers: Vec<Sprinkler>,
    pub cows: Vec<CowPath>,
    pub bales: Vec<Circle>,
    pub wind: Option<Wind>,
    pub bell: Option<Vec2>,
    pub stall: Option<Vec2>,
    pub gate: Option<Vec2>,
    pub quay: Option<Vec2>,
    pub feast: Option<Vec2>,
    pub mayfest: Option<Vec2>,
    pub tide: Option<Tide>,
    pub gulls: Vec<GullSpot>,
    pub sluice: Option<Vec2>,
    pub koogs: Vec<Rect>,
    pub snow: Vec<Rect>,
    pub ice: Vec<Rect>,
    pub snowfall: Option<f32>,
    pub seeding: Option<f32>,
    pub lambs: Vec<Vec2>,
    pub rain: Option<Rain>,
    pub lush: Vec<Rect>,
    pub pens: Vec<Pen>,
    pub raft: Option<Vec2>,
    /// Their trunks and bushes are in `trees`, after the plain trees.
    pub cherry_trees: Vec<CherryTree>,
    pub roses: Vec<Rose>,
    pub swing_gates: Vec<SwingGate>,
    pub seesaws: Vec<Seesaw>,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            half: HALF,
            spawns: Default::default(),
            walls: Vec::new(),
            water: Vec::new(),
            trees: Vec::new(),
            blocks: Vec::new(),
            roofs: Vec::new(),
            beds: Vec::new(),
            flowers: Vec::new(),
            bare: Vec::new(),
            tall: Vec::new(),
            weeds: Vec::new(),
            picnic: None,
            sprinklers: Vec::new(),
            cows: Vec::new(),
            bales: Vec::new(),
            wind: None,
            bell: None,
            stall: None,
            gate: None,
            quay: None,
            feast: None,
            mayfest: None,
            tide: None,
            gulls: Vec::new(),
            sluice: None,
            koogs: Vec::new(),
            snow: Vec::new(),
            ice: Vec::new(),
            snowfall: None,
            seeding: None,
            lambs: Vec::new(),
            rain: None,
            lush: Vec::new(),
            pens: Vec::new(),
            raft: None,
            cherry_trees: Vec::new(),
            roses: Vec::new(),
            swing_gates: Vec::new(),
            seesaws: Vec::new(),
        }
    }
}

// Defaults for markers without custom properties.
const BRAMBLE_REACH: f32 = 1.3;
const BRAMBLE_CHEW: f32 = 0.74;
const THISTLE_MARGIN: f32 = 0.4;
const THISTLE_CHEW: f32 = 1.1;
const DANDELION_CHEW: f32 = 0.9;
/// A creep belongs to the pen it lies in or this close to.
const CREEP_MARGIN: f32 = 1.5;
const CHERRIES: f32 = 6.;
const CHERRY_THROW: f32 = 2.4;
const ROSE_SEAM: f32 = 0.9;
const PLATE_RADIUS: f32 = 0.6;
const SEESAW_REACH: f32 = 2.4;

/// A direction snapped to the nearest of ±X and ±Z.
fn axis_of(v: Vec2) -> Vec2 {
    if v.x.abs() > v.y.abs() {
        Vec2::new(v.x.signum(), 0.)
    } else {
        Vec2::new(0., v.y.signum())
    }
}

/// The JSON part of a .gltf file, or of the JSON chunk of a .glb file.
fn gltf_json(bytes: &[u8]) -> Result<&[u8], String> {
    if !bytes.starts_with(b"glTF") {
        return Ok(bytes);
    }
    let word = |at: usize| {
        let b = bytes.get(at..at + 4).ok_or("the .glb file is cut off")?;
        Ok::<u32, String>(u32::from_le_bytes(b.try_into().unwrap()))
    };
    let length = word(12)? as usize;
    if word(16)? != 0x4E4F_534A {
        return Err("the .glb file does not start with JSON".into());
    }
    bytes
        .get(20..20 + length)
        .ok_or_else(|| "the .glb file is cut off".into())
}

fn node_matrix(node: &Value) -> Mat4 {
    let floats = |key: &str| -> Option<Vec<f32>> {
        let list = node.get(key)?.as_array()?;
        list.iter().map(|v| v.as_f64().map(|f| f as f32)).collect()
    };
    if let Some(m) = floats("matrix").filter(|m| m.len() == 16) {
        return Mat4::from_cols_slice(&m);
    }
    let t = floats("translation").filter(|v| v.len() == 3);
    let r = floats("rotation").filter(|v| v.len() == 4);
    let s = floats("scale").filter(|v| v.len() == 3);
    Mat4::from_scale_rotation_translation(
        s.map_or(Vec3::ONE, |v| Vec3::from_slice(&v)),
        r.map_or(Quat::IDENTITY, |v| Quat::from_slice(&v)),
        t.map_or(Vec3::ZERO, |v| Vec3::from_slice(&v)),
    )
}

/// `Baum.004` and `Baum_2` are both a `baum`.
fn marker_kind(name: &str) -> String {
    let base = name.split('.').next().unwrap_or(name);
    let base = base.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_' || c == ' ');
    base.to_lowercase().replace('ü', "ue")
}

fn property(extras: &Value, key: &str, default: f32) -> f32 {
    extras
        .get(key)
        .and_then(Value::as_f64)
        .map_or(default, |v| v as f32)
}

pub fn parse(bytes: &[u8]) -> Result<Layout, String> {
    let doc: Value = serde_json::from_slice(gltf_json(bytes)?).map_err(|e| e.to_string())?;
    let nodes = doc["nodes"].as_array().ok_or("the file has no nodes")?;
    let scene = doc["scene"].as_u64().unwrap_or(0) as usize;
    let roots: Vec<usize> = match doc["scenes"][scene]["nodes"].as_array() {
        Some(list) => list
            .iter()
            .filter_map(|v| v.as_u64())
            .map(|i| i as usize)
            .collect(),
        None => (0..nodes.len()).collect(),
    };
    let mut layout = Layout::default();
    let mut spawns = [None, None];
    let mut gaps = Vec::new();
    let mut creeps = Vec::new();
    // Cherry trees and roses go into `trees` once the plain trees are in file order.
    let mut cherries: Vec<(Circle, u8, f32)> = Vec::new();
    let mut roses: Vec<(Circle, f32)> = Vec::new();
    let mut plates: Vec<Circle> = Vec::new();
    let mut stack: Vec<(usize, Mat4)> = roots.into_iter().map(|i| (i, Mat4::IDENTITY)).collect();
    let mut visited = vec![false; nodes.len()];
    while let Some((index, parent)) = stack.pop() {
        let Some(node) = nodes.get(index) else {
            return Err(format!("node {index} does not exist"));
        };
        if std::mem::replace(&mut visited[index], true) {
            continue;
        }
        let world = parent * node_matrix(node);
        if let Some(children) = node["children"].as_array() {
            for child in children.iter().filter_map(Value::as_u64) {
                stack.push((child as usize, world));
            }
        }
        // Only empties are markers; meshes are the garden model.
        if node.get("mesh").is_some() {
            continue;
        }
        let Some(name) = node["name"].as_str() else {
            continue;
        };
        let (scale, rotation, t) = world.to_scale_rotation_translation();
        let pos = Vec2::new(t.x, t.z);
        let r = scale.x.abs();
        let half = Vec2::new(scale.x.abs(), scale.z.abs());
        let circle = Circle { pos, r };
        let rect = Rect { pos, half };
        let extras = &node["extras"];
        let ahead = rotation * Vec3::Z;
        let facing = Vec2::new(ahead.x, ahead.z).normalize_or(Vec2::Y);
        match marker_kind(name).as_str() {
            "schaf" | "ziege" => {
                spawns[(marker_kind(name) == "ziege") as usize] = Some((pos, facing));
            }
            "kuh" => {
                // The waypoints are children of the cow, in the order of their names.
                let mut round: Vec<(&str, Vec2)> = node["children"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|c| nodes.get(c.as_u64()? as usize))
                    .filter_map(|c| {
                        let name = c["name"].as_str()?;
                        let t = (world * node_matrix(c)).w_axis;
                        (marker_kind(name) == "kuhweg").then_some((name, Vec2::new(t.x, t.z)))
                    })
                    .collect();
                round.sort_by(|a, b| a.0.cmp(b.0));
                layout.cows.push(CowPath {
                    start: pos,
                    facing,
                    round: round.into_iter().map(|(_, p)| p).collect(),
                });
            }
            "stroemung" => layout.water.push(Patch::Current(world)),
            "wasserkreis" => layout.water.push(Patch::Rings(world)),
            "picknick" => layout.picnic = Some(pos),
            "weide" => layout.half = half,
            "mauer" => layout.walls.push(Wall {
                body: rect,
                gap: None,
                jumpable: true,
                water: false,
                tidal: false,
            }),
            "priel" => layout.walls.push(Wall {
                body: rect,
                gap: None,
                jumpable: extras
                    .get("springbar")
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
                water: true,
                tidal: true,
            }),
            "gezeiten" => {
                layout.tide = Some(Tide {
                    period: property(extras, "takt", 16.).max(1.),
                    high: property(extras, "flut", 7.).max(0.),
                })
            }
            "seetang" => layout.weeds.push(Weed {
                kind: WeedKind::Seaweed,
                spot: circle,
                reach: property(extras, "reichweite", r + THISTLE_MARGIN),
                chew: property(extras, "kauzeit", THISTLE_CHEW),
                seed: false,
            }),
            "moewe" => layout.gulls.push(GullSpot {
                spot: circle,
                taken: extras
                    .get("besetzt")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            }),
            "siel" => layout.sluice = Some(pos),
            "koog" => layout.koogs.push(rect),
            "schnee" => layout.snow.push(rect),
            "eis" => layout.ice.push(rect),
            "schneefall" => layout.snowfall = Some(property(extras, "takt", 25.).max(4.)),
            "loewenzahn" | "saat" => layout.weeds.push(Weed {
                kind: WeedKind::Dandelion,
                spot: circle,
                reach: property(extras, "reichweite", r + THISTLE_MARGIN),
                chew: property(extras, "kauzeit", DANDELION_CHEW),
                seed: marker_kind(name) == "saat",
            }),
            "samenflug" => layout.seeding = Some(property(extras, "takt", 18.).max(4.)),
            "lamm" => layout.lambs.push(pos),
            "regen" => {
                layout.rain = Some(Rain {
                    period: property(extras, "takt", 22.).max(4.),
                    shower: property(extras, "dauer", 5.).max(0.),
                })
            }
            "wuchs" => layout.lush.push(rect),
            // The creep is set once all markers are read.
            "pferch" => layout.pens.push(Pen {
                area: rect,
                creep: Vec2::NAN,
            }),
            "schlupf" => creeps.push(pos),
            "kirschbaum" => {
                let count = property(extras, "kirschen", CHERRIES).round();
                if count < 1. {
                    return Err(format!("the cherry tree at {pos} has no cherries"));
                }
                let throw = property(extras, "wurf", CHERRY_THROW).max(0.5);
                cherries.push((circle, count.min(8.) as u8, throw));
            }
            "rosen" => roses.push((circle, property(extras, "dornen", ROSE_SEAM).max(0.))),
            "pforte" => layout.swing_gates.push(SwingGate {
                // The marker is turned to face out of the room: its box turns with it.
                opening: Rect {
                    pos,
                    half: {
                        let turned = (rotation * Vec3::new(scale.x, 0., scale.z)).abs();
                        // Marker files keep four decimals; drop the rounding of the turn.
                        (Vec2::new(turned.x, turned.z) * 10_000.).round() / 10_000.
                    },
                },
                out: axis_of(facing),
                plates: Vec::new(),
                hinge_right: extras["scharnier"].as_str() == Some("rechts"),
            }),
            "platte" => plates.push(Circle {
                pos,
                r: if r > 0. { r } else { PLATE_RADIUS },
            }),
            "wippe" => {
                if (half.x - half.y).abs() < 1e-3 {
                    return Err(format!("the seesaw at {pos} has no long side"));
                }
                let along_x = half.x > half.y;
                layout.seesaws.push(Seesaw {
                    pivot: pos,
                    axis: if along_x { Vec2::X } else { Vec2::Y },
                    half_long: half.x.max(half.y),
                    reach: property(extras, "weite", SEESAW_REACH).max(0.7),
                });
            }
            "floss" => layout.raft = Some(pos),
            "bach" => layout.walls.push(Wall {
                body: rect,
                gap: None,
                jumpable: extras
                    .get("springbar")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                water: true,
                tidal: false,
            }),
            "luecke" | "steg" => gaps.push(rect),
            "baum" => layout.trees.push(circle),
            "block" => {
                layout.blocks.push(rect);
                if extras["dach"].as_bool() == Some(true) {
                    layout.roofs.push(rect);
                }
            }
            "beet" => layout.beds.push(circle),
            "blumen" => layout.flowers.push(circle),
            "kies" => layout.bare.push(rect),
            "hohesgras" => layout.tall.push(rect),
            "brombeere" | "latsche" => layout.weeds.push(Weed {
                kind: if marker_kind(name) == "latsche" {
                    WeedKind::Scrub
                } else {
                    WeedKind::Bramble
                },
                spot: circle,
                reach: property(extras, "reichweite", BRAMBLE_REACH),
                chew: property(extras, "kauzeit", BRAMBLE_CHEW),
                seed: false,
            }),
            "distel" => layout.weeds.push(Weed {
                kind: WeedKind::Thistle,
                spot: circle,
                reach: property(extras, "reichweite", r + THISTLE_MARGIN),
                chew: property(extras, "kauzeit", THISTLE_CHEW),
                seed: false,
            }),
            "heuballen" | "schneekugel" => layout.bales.push(circle),
            "wind" => {
                layout.wind = Some(Wind {
                    dir: facing,
                    period: property(extras, "takt", 8.).max(1.),
                    gust: property(extras, "dauer", 2.).max(0.),
                    strength: property(extras, "staerke", 2.5).max(0.),
                })
            }
            "glocke" => layout.bell = Some(pos),
            "stall" => layout.stall = Some(pos),
            "tor" => layout.gate = Some(pos),
            "kai" => layout.quay = Some(pos),
            "fest" => layout.feast = Some(pos),
            "maifest" => layout.mayfest = Some(pos),
            "sprenger" => layout.sprinklers.push(Sprinkler {
                spot: circle,
                period: property(extras, "takt", 6.).max(0.5),
                on: property(extras, "an", 3.).max(0.),
                phase: property(extras, "versatz", 0.),
            }),
            // Other empties (cameras, helpers) are not part of the rules.
            _ => {}
        }
    }
    for gap in gaps {
        let wall = layout
            .walls
            .iter_mut()
            .find(|w| w.body.contains(gap.pos))
            .ok_or_else(|| format!("the gap at {} lies on no wall", gap.pos))?;
        wall.gap = Some(gap);
    }
    close_slits(&layout.walls, &mut layout.blocks);
    for creep in creeps {
        let pen = layout
            .pens
            .iter_mut()
            .filter(|p| p.creep.is_nan() && p.area.grown(CREEP_MARGIN).contains(creep))
            .max_by(|a, b| a.area.depth(creep).total_cmp(&b.area.depth(creep)))
            .ok_or_else(|| format!("the creep at {creep} lies at no pen"))?;
        pen.creep = creep;
    }
    if let Some(pen) = layout.pens.iter().find(|p| p.creep.is_nan()) {
        return Err(format!("the pen at {} has no creep", pen.area.pos));
    }
    // A plate opens the gate nearest to it.
    for plate in plates.into_iter().rev() {
        let far = |g: &SwingGate| {
            let d = (plate.pos - g.opening.pos).abs() - g.opening.half;
            d.max(Vec2::ZERO).length()
        };
        let gate = (layout.swing_gates.iter_mut())
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .ok_or_else(|| format!("the plate at {} has no gate", plate.pos))?;
        gate.plates.push(plate);
    }
    let [Some(sheep), Some(goat)] = spawns else {
        return Err("the start points \"Schaf\" and \"Ziege\" are missing".into());
    };
    layout.spawns = [sheep, goat];
    // Nodes come off a stack, so restore file order for stable ids and drawing.
    layout.reverse_lists();
    for (trunk, count, throw) in cherries.into_iter().rev() {
        layout.cherry_trees.push(CherryTree {
            tree: layout.trees.len(),
            count,
            throw,
        });
        layout.trees.push(trunk);
    }
    for (bush, seam) in roses.into_iter().rev() {
        layout.roses.push(Rose {
            tree: layout.trees.len(),
            seam,
        });
        layout.trees.push(bush);
    }
    Ok(layout)
}

/// Blocks thinner than this are fences, which are meant to close off what they run into.
const FENCE_THIN: f32 = 0.2;
/// A fence ending this close short of a wall or another block is meant to touch it.
pub const SLIT: f32 = 0.15;

/// Markers that miss each other by a hair would leave a slit an animal (a point to the rules)
/// slips through. Each end of a thin block that stops short of another blocker by up to `SLIT`
/// is drawn out a centimetre into it.
fn close_slits(walls: &[Wall], blocks: &mut [Rect]) {
    for i in 0..blocks.len() {
        let mut fence = blocks[i];
        if fence.half.min_element() >= FENCE_THIN {
            continue;
        }
        // Along its length, and across.
        let (a, c) = if fence.half.x >= fence.half.y {
            (0, 1)
        } else {
            (1, 0)
        };
        let others: Vec<Rect> = (walls.iter().map(|w| w.body))
            .chain((blocks.iter().enumerate()).filter_map(|(j, b)| (j != i).then_some(*b)))
            .collect();
        for side in [-1., 1.] {
            let end = fence.pos[a] + side * fence.half[a];
            let short = (others.iter())
                .filter(|o| (o.pos[c] - fence.pos[c]).abs() < o.half[c] + fence.half[c])
                .map(|o| (o.pos[a] - side * o.half[a] - end) * side)
                .filter(|&d| d > 0. && d <= SLIT)
                .fold(f32::INFINITY, f32::min);
            if short.is_finite() {
                let grow = short + 0.01;
                fence.half[a] += grow / 2.;
                fence.pos[a] += side * grow / 2.;
            }
        }
        blocks[i] = fence;
    }
}

impl Layout {
    fn reverse_lists(&mut self) {
        self.walls.reverse();
        self.water.reverse();
        self.trees.reverse();
        self.blocks.reverse();
        self.roofs.reverse();
        self.beds.reverse();
        self.flowers.reverse();
        self.bare.reverse();
        self.tall.reverse();
        self.weeds.reverse();
        self.sprinklers.reverse();
        self.cows.reverse();
        self.bales.reverse();
        self.gulls.reverse();
        self.koogs.reverse();
        self.snow.reverse();
        self.ice.reverse();
        self.lambs.reverse();
        self.lush.reverse();
        self.pens.reverse();
        self.swing_gates.reverse();
        self.seesaws.reverse();
    }
}

/// Four decimals are plenty and keep the file readable.
#[cfg(test)]
fn n(v: f32) -> f64 {
    (v as f64 * 10_000.).round() / 10_000.
}

/// Writes a layout as a .gltf file with one empty per marker, the same as Blender would.
/// It made the first marker files from the old hard-coded gardens; now the tests use it.
#[cfg(test)]
pub fn to_gltf(layout: &Layout) -> String {
    let mut nodes: Vec<Value> = Vec::new();
    let mut add = |kind: &str, pos: Vec2, scale: Vec2, extras: Value, facing: Option<Vec2>| {
        let mut node = json!({
            "name": format!("{kind}.{:03}", nodes.len()),
            "translation": [n(pos.x), 0.0, n(pos.y)],
            "scale": [n(scale.x), 1.0, n(scale.y)],
        });
        if let Some(facing) = facing {
            let q = Quat::from_rotation_y(facing.x.atan2(facing.y));
            node["rotation"] = json!([n(q.x), n(q.y), n(q.z), n(q.w)]);
        }
        if extras.as_object().is_some_and(|o| !o.is_empty()) {
            node["extras"] = extras;
        }
        nodes.push(node);
    };
    for (kind, (pos, facing)) in ["Schaf", "Ziege"].into_iter().zip(layout.spawns) {
        add(kind, pos, Vec2::ONE, json!({}), Some(facing));
    }
    if let Some(pos) = layout.picnic {
        add("Picknick", pos, Vec2::ONE, json!({}), None);
    }
    if layout.half != HALF {
        add("Weide", Vec2::ZERO, layout.half, json!({}), None);
    }
    for wall in &layout.walls {
        if wall.tidal {
            let extras = json!({ "springbar": wall.jumpable });
            add("Priel", wall.body.pos, wall.body.half, extras, None);
        } else if wall.water {
            let extras = json!({ "springbar": wall.jumpable });
            add("Bach", wall.body.pos, wall.body.half, extras, None);
        } else {
            add("Mauer", wall.body.pos, wall.body.half, json!({}), None);
        }
        if let Some(gap) = wall.gap {
            let kind = if wall.water { "Steg" } else { "Luecke" };
            add(kind, gap.pos, gap.half, json!({}), None);
        }
    }
    let special: Vec<usize> = (layout.cherry_trees.iter().map(|c| c.tree))
        .chain(layout.roses.iter().map(|r| r.tree))
        .collect();
    let plain: Vec<Circle> = (layout.trees.iter().enumerate())
        .filter(|(i, _)| !special.contains(i))
        .map(|(_, c)| *c)
        .collect();
    let circles = [
        ("Baum", &plain),
        ("Beet", &layout.beds),
        ("Blumen", &layout.flowers),
    ];
    for (kind, list) in circles {
        for c in list {
            add(kind, c.pos, Vec2::splat(c.r), json!({}), None);
        }
    }
    for c in &layout.cherry_trees {
        let trunk = layout.trees[c.tree];
        let extras = json!({ "kirschen": c.count, "wurf": n(c.throw) });
        add("Kirschbaum", trunk.pos, Vec2::splat(trunk.r), extras, None);
    }
    for rose in &layout.roses {
        let bush = layout.trees[rose.tree];
        let extras = json!({ "dornen": n(rose.seam) });
        add("Rosen", bush.pos, Vec2::splat(bush.r), extras, None);
    }
    for gate in &layout.swing_gates {
        let extras = if gate.hinge_right {
            json!({ "scharnier": "rechts" })
        } else {
            json!({})
        };
        // The box is in the marker's own axes, which the facing turns.
        let half = if gate.out.x != 0. {
            Vec2::new(gate.opening.half.y, gate.opening.half.x)
        } else {
            gate.opening.half
        };
        add("Pforte", gate.opening.pos, half, extras, Some(gate.out));
        for plate in &gate.plates {
            add("Platte", plate.pos, Vec2::splat(plate.r), json!({}), None);
        }
    }
    for s in &layout.seesaws {
        let half = s.axis.abs() * s.half_long + (Vec2::ONE - s.axis.abs()) * 0.25;
        add("Wippe", s.pivot, half, json!({ "weite": n(s.reach) }), None);
    }
    let rects = [("Kies", &layout.bare), ("HohesGras", &layout.tall)];
    for (kind, list) in rects {
        for r in list {
            add(kind, r.pos, r.half, json!({}), None);
        }
    }
    for r in &layout.blocks {
        let extras = if layout.roofs.contains(r) {
            json!({ "dach": true })
        } else {
            json!({})
        };
        add("Block", r.pos, r.half, extras, None);
    }
    for w in &layout.weeds {
        let kind = match w.kind {
            WeedKind::Bramble => "Brombeere",
            WeedKind::Scrub => "Latsche",
            WeedKind::Thistle => "Distel",
            WeedKind::Seaweed => "Seetang",
            WeedKind::Dandelion if w.seed => "Saat",
            WeedKind::Dandelion => "Loewenzahn",
        };
        let extras = json!({ "reichweite": n(w.reach), "kauzeit": n(w.chew) });
        add(kind, w.spot.pos, Vec2::splat(w.spot.r), extras, None);
    }
    for s in &layout.sprinklers {
        let extras = json!({ "takt": n(s.period), "an": n(s.on), "versatz": n(s.phase) });
        add("Sprenger", s.spot.pos, Vec2::splat(s.spot.r), extras, None);
    }
    for b in &layout.bales {
        add("Heuballen", b.pos, Vec2::splat(b.r), json!({}), None);
    }
    if let Some(w) = layout.wind {
        let extras = json!({ "takt": n(w.period), "dauer": n(w.gust), "staerke": n(w.strength) });
        add("Wind", Vec2::ZERO, Vec2::ONE, extras, Some(w.dir));
    }
    if let Some(t) = layout.tide {
        let extras = json!({ "takt": n(t.period), "flut": n(t.high) });
        add("Gezeiten", Vec2::ZERO, Vec2::ONE, extras, None);
    }
    for g in &layout.gulls {
        let extras = if g.taken {
            json!({ "besetzt": true })
        } else {
            json!({})
        };
        add("Moewe", g.spot.pos, Vec2::splat(g.spot.r), extras, None);
    }
    for k in &layout.koogs {
        add("Koog", k.pos, k.half, json!({}), None);
    }
    for (kind, list) in [("Schnee", &layout.snow), ("Eis", &layout.ice)] {
        for r in list {
            add(kind, r.pos, r.half, json!({}), None);
        }
    }
    if let Some(period) = layout.snowfall {
        add(
            "Schneefall",
            Vec2::ZERO,
            Vec2::ONE,
            json!({ "takt": n(period) }),
            None,
        );
    }
    if let Some(period) = layout.seeding {
        let extras = json!({ "takt": n(period) });
        add("Samenflug", Vec2::ZERO, Vec2::ONE, extras, None);
    }
    for &lamb in &layout.lambs {
        add("Lamm", lamb, Vec2::ONE, json!({}), None);
    }
    if let Some(rain) = layout.rain {
        let extras = json!({ "takt": n(rain.period), "dauer": n(rain.shower) });
        add("Regen", Vec2::ZERO, Vec2::ONE, extras, None);
    }
    for r in &layout.lush {
        add("Wuchs", r.pos, r.half, json!({}), None);
    }
    for pen in &layout.pens {
        add("Pferch", pen.area.pos, pen.area.half, json!({}), None);
        add("Schlupf", pen.creep, Vec2::ONE, json!({}), None);
    }
    for (kind, spot) in [
        ("Glocke", layout.bell),
        ("Stall", layout.stall),
        ("Tor", layout.gate),
        ("Kai", layout.quay),
        ("Fest", layout.feast),
        ("Maifest", layout.mayfest),
        ("Floss", layout.raft),
        ("Siel", layout.sluice),
    ] {
        if let Some(pos) = spot {
            add(kind, pos, Vec2::ONE, json!({}), None);
        }
    }
    for patch in &layout.water {
        let (kind, transform) = match patch {
            Patch::Current(t) => ("Stroemung", t),
            Patch::Rings(t) => ("Wasserkreis", t),
        };
        nodes.push(json!({
            "name": format!("{kind}.{:03}", nodes.len()),
            "matrix": transform.to_cols_array(),
        }));
    }
    let mut children = Vec::new();
    for cow in &layout.cows {
        let q = Quat::from_rotation_y(cow.facing.x.atan2(cow.facing.y));
        let parent = nodes.len();
        nodes.push(json!({
            "name": format!("Kuh.{parent:03}"),
            "translation": [n(cow.start.x), 0.0, n(cow.start.y)],
            "rotation": [n(q.x), n(q.y), n(q.z), n(q.w)],
        }));
        let turn = q.inverse();
        let mut list = Vec::new();
        for (i, p) in cow.round.iter().enumerate() {
            // Waypoints sit relative to the turned cow, like children in Blender.
            let local = turn * Vec3::new(p.x - cow.start.x, 0., p.y - cow.start.y);
            list.push(nodes.len());
            nodes.push(json!({
                "name": format!("Kuhweg.{:03}", i + 1),
                "translation": [n(local.x), 0.0, n(local.z)],
            }));
        }
        nodes[parent]["children"] = json!(list);
        children.extend(list);
    }
    let roots: Vec<usize> = (0..nodes.len()).filter(|i| !children.contains(i)).collect();
    let doc = json!({
        "asset": { "version": "2.0", "generator": "Bleat & Tidy" },
        "scene": 0,
        "scenes": [{ "name": "Garten", "nodes": roots }],
        "nodes": nodes,
    });
    serde_json::to_string_pretty(&doc).unwrap() + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Layout {
        let chalet = Rect {
            pos: Vec2::new(4., 5.),
            half: Vec2::new(1.83, 1.41),
        };
        Layout {
            spawns: [
                (Vec2::new(-5.65, 1.5), Vec2::new(0.6, 0.8)),
                (Vec2::new(-2.2, -0.55), Vec2::new(-1., 0.)),
            ],
            walls: vec![Wall {
                body: Rect {
                    pos: Vec2::ZERO,
                    half: Vec2::new(0.73, 6.),
                },
                gap: Some(Rect {
                    pos: Vec2::ZERO,
                    half: Vec2::new(0.74, 1.24),
                }),
                jumpable: true,
                water: false,
                tidal: false,
            }],
            tide: Some(Tide {
                period: 16.,
                high: 7.,
            }),
            gulls: vec![GullSpot {
                spot: Circle {
                    pos: Vec2::new(-3., 3.),
                    r: 1.6,
                },
                taken: true,
            }],
            sluice: Some(Vec2::new(-8., -4.)),
            koogs: vec![Rect {
                pos: Vec2::new(6., 2.),
                half: Vec2::new(2., 1.5),
            }],
            snow: vec![Rect {
                pos: Vec2::new(-6., -3.),
                half: Vec2::new(3., 2.),
            }],
            ice: vec![Rect {
                pos: Vec2::new(-6., 3.),
                half: Vec2::new(2., 1.),
            }],
            snowfall: Some(24.),
            trees: vec![
                Circle {
                    pos: Vec2::new(-8.57, -4.63),
                    r: 0.69,
                },
                Circle {
                    pos: Vec2::new(7., -1.),
                    r: 0.6,
                },
                Circle {
                    pos: Vec2::new(-2., 4.),
                    r: 1.,
                },
            ],
            cherry_trees: vec![CherryTree {
                tree: 1,
                count: 5,
                throw: 2.4,
            }],
            roses: vec![Rose { tree: 2, seam: 0.9 }],
            swing_gates: vec![SwingGate {
                opening: Rect {
                    pos: Vec2::new(0., -2.),
                    half: Vec2::new(0.25, 0.75),
                },
                out: Vec2::NEG_X,
                plates: vec![
                    Circle {
                        pos: Vec2::new(3., 1.),
                        r: 0.6,
                    },
                    Circle {
                        pos: Vec2::new(-3., -4.5),
                        r: 0.6,
                    },
                ],
                hinge_right: true,
            }],
            seesaws: vec![Seesaw {
                pivot: Vec2::new(-6., 0.),
                axis: Vec2::X,
                half_long: 1.8,
                reach: 2.4,
            }],
            raft: Some(Vec2::new(0., -5.)),
            blocks: vec![chalet],
            roofs: vec![chalet],
            water: vec![
                Patch::Current(Mat4::from_rotation_x(0.25)),
                Patch::Rings(Mat4::from_translation(Vec3::new(2., 0.402, 3.))),
            ],
            flowers: vec![Circle {
                pos: Vec2::new(1., 2.),
                r: 1.1,
            }],
            tall: vec![Rect {
                pos: Vec2::new(7.7, 0.),
                half: Vec2::new(1.9, 2.3),
            }],
            weeds: vec![
                Weed {
                    kind: WeedKind::Bramble,
                    spot: Circle {
                        pos: Vec2::new(0., 0.92),
                        r: 0.45,
                    },
                    reach: 1.43,
                    chew: 0.74,
                    seed: false,
                },
                Weed {
                    kind: WeedKind::Thistle,
                    spot: Circle {
                        pos: Vec2::new(3., 1.),
                        r: 1.,
                    },
                    reach: 1.4,
                    chew: 1.1,
                    seed: false,
                },
                Weed {
                    kind: WeedKind::Dandelion,
                    spot: Circle {
                        pos: Vec2::new(-3., -4.),
                        r: 0.7,
                    },
                    reach: 1.15,
                    chew: 0.9,
                    seed: false,
                },
                Weed {
                    kind: WeedKind::Dandelion,
                    spot: Circle {
                        pos: Vec2::new(-1., -4.),
                        r: 0.7,
                    },
                    reach: 1.15,
                    chew: 0.9,
                    seed: true,
                },
            ],
            seeding: Some(18.),
            lambs: vec![Vec2::new(3., -4.), Vec2::new(8., 4.)],
            rain: Some(Rain {
                period: 22.,
                shower: 5.,
            }),
            lush: vec![Rect {
                pos: Vec2::new(6., -3.),
                half: Vec2::new(2., 1.5),
            }],
            pens: vec![Pen {
                area: Rect {
                    pos: Vec2::new(-7., 4.),
                    half: Vec2::new(1.5, 1.2),
                },
                creep: Vec2::new(-7., 2.4),
            }],
            picnic: Some(Vec2::new(1.5, 3.)),
            bales: vec![Circle {
                pos: Vec2::new(2., -2.),
                r: 0.55,
            }],
            wind: Some(Wind {
                dir: Vec2::new(0.6, 0.8),
                period: 8.,
                gust: 2.,
                strength: 2.5,
            }),
            bell: Some(Vec2::new(6., 3.)),
            stall: Some(Vec2::new(7., -4.)),
            gate: Some(Vec2::new(0., 5.47)),
            feast: Some(Vec2::new(5., 3.)),
            mayfest: Some(Vec2::new(1., 0.)),
            cows: vec![
                CowPath {
                    start: Vec2::new(-4., -3.),
                    facing: Vec2::new(0., 1.),
                    round: vec![Vec2::new(-4., 2.), Vec2::new(-7., 2.), Vec2::new(-7., -3.)],
                },
                CowPath {
                    start: Vec2::new(5., 1.),
                    facing: Vec2::new(1., 0.),
                    round: vec![],
                },
            ],
            sprinklers: vec![Sprinkler {
                spot: Circle {
                    pos: Vec2::new(-5., -1.6),
                    r: 2.1,
                },
                period: 6.,
                on: 3.,
                phase: 1.5,
            }],
            ..Layout::default()
        }
    }

    fn same(a: &Layout, b: &Layout) {
        for ((pa, fa), (pb, fb)) in a.spawns.iter().zip(&b.spawns) {
            assert!(
                pa.distance(*pb) < 1e-4 && fa.distance(*fb) < 1e-3,
                "{pa}/{fa} vs {pb}/{fb}"
            );
        }
        let mut a = a.clone();
        a.spawns = b.spawns;
        if let (Some(wa), Some(wb)) = (&mut a.wind, b.wind) {
            assert!(wa.dir.distance(wb.dir) < 1e-3, "{} vs {}", wa.dir, wb.dir);
            wa.dir = wb.dir;
        }
        assert_eq!(a.cows.len(), b.cows.len());
        for (ca, cb) in a.cows.iter_mut().zip(&b.cows) {
            assert!(
                ca.facing.distance(cb.facing) < 1e-3,
                "{} vs {}",
                ca.facing,
                cb.facing
            );
            assert_eq!(ca.round.len(), cb.round.len());
            for (pa, pb) in ca.round.iter().zip(&cb.round) {
                assert!(pa.distance(*pb) < 1e-3, "{pa} vs {pb}");
            }
            *ca = cb.clone();
        }
        assert_eq!(&a, b);
    }

    #[test]
    fn a_layout_survives_the_round_trip() {
        let layout = sample();
        same(&layout, &parse(to_gltf(&layout).as_bytes()).unwrap());
    }

    #[test]
    fn reads_blender_style_files() {
        // Parented markers, Blender numbering, a mesh that must be skipped, a glb container.
        let gltf = json!({
            "asset": { "version": "2.0" },
            "scenes": [{ "nodes": [0] }],
            "nodes": [
                { "name": "Layout", "translation": [1.0, 0.0, 0.0], "children": [1, 2, 3, 4] },
                { "name": "Schaf" },
                { "name": "Ziege.001", "translation": [2.0, 0.0, 0.0] },
                { "name": "Baum.003", "translation": [0.0, 0.0, 2.0], "scale": [0.5, 0.5, 0.5] },
                { "name": "Baum", "mesh": 0 },
                { "name": "Distel", "extras": { "kauzeit": 2.0 } }
            ]
        })
        .to_string();
        let mut glb = b"glTF".to_vec();
        glb.extend(2u32.to_le_bytes());
        glb.extend((28 + gltf.len() as u32).to_le_bytes());
        glb.extend((gltf.len() as u32).to_le_bytes());
        glb.extend(0x4E4F_534Au32.to_le_bytes());
        glb.extend(gltf.as_bytes());
        let layout = parse(&glb).unwrap();
        assert_eq!(layout.spawns[0].0, Vec2::new(1., 0.));
        assert_eq!(layout.spawns[1].0, Vec2::new(3., 0.));
        assert_eq!(
            layout.trees,
            vec![Circle {
                pos: Vec2::new(1., 2.),
                r: 0.5
            }]
        );
        // Node 5 is not in the scene, so the thistle is not part of the garden.
        assert!(layout.weeds.is_empty());
    }

    #[test]
    fn broken_layouts_say_what_is_wrong() {
        let no_goat = json!({ "nodes": [{ "name": "Schaf" }] }).to_string();
        assert!(parse(no_goat.as_bytes()).unwrap_err().contains("Ziege"));
        let stray_gap = json!({
            "nodes": [{ "name": "Schaf" }, { "name": "Ziege" }, { "name": "Luecke", "translation": [5.0, 0.0, 0.0] }]
        })
        .to_string();
        assert!(parse(stray_gap.as_bytes()).unwrap_err().contains("gap"));
        let open_pen = json!({
            "nodes": [{ "name": "Schaf" }, { "name": "Ziege" }, { "name": "Pferch" }]
        })
        .to_string();
        assert!(parse(open_pen.as_bytes()).unwrap_err().contains("creep"));
        let stray_plate = json!({
            "nodes": [{ "name": "Schaf" }, { "name": "Ziege" }, { "name": "Platte" }]
        })
        .to_string();
        assert!(parse(stray_plate.as_bytes()).unwrap_err().contains("gate"));
        let square_seesaw = json!({
            "nodes": [{ "name": "Schaf" }, { "name": "Ziege" }, { "name": "Wippe" }]
        })
        .to_string();
        assert!(
            parse(square_seesaw.as_bytes())
                .unwrap_err()
                .contains("long side")
        );
        assert!(parse(b"glTF\x02\x00\x00\x00").is_err());
        assert!(parse(b"not json").is_err());
    }

    #[test]
    fn reads_the_cows_and_their_rounds() {
        let layout = parse(&std::fs::read("assets/models/kuhweg.glb").unwrap()).unwrap();
        let rounds: Vec<usize> = layout.cows.iter().map(|c| c.round.len()).collect();
        assert_eq!(rounds, vec![4, 5, 0]);
        // Waypoints are children: their place is relative to the cow.
        assert!(layout.cows[0].round[0].distance(Vec2::new(-2.2, -6.4)) < 1e-3);
        assert!(layout.cows[1].round[4].distance(Vec2::new(8.05, 5.55)) < 1e-3);
        // The cow at the trough looks along +x.
        assert!(layout.cows[2].facing.distance(Vec2::X) < 1e-3);
    }

    #[test]
    fn reads_snow_ice_snowfall_and_snowballs() {
        let read = |name: &str| {
            parse(&std::fs::read(format!("assets/gardens/{name}.gltf")).unwrap()).unwrap()
        };
        assert_eq!(read("winterweide").snow.len(), 1);
        assert_eq!(read("dorfteich").ice.len(), 1);
        assert_eq!(read("tannenhof").snowfall, Some(24.));
        let slope = read("rodelhang");
        assert_eq!(
            (slope.bales.len(), slope.ice.len(), slope.snow.len()),
            (2, 1, 2)
        );
    }

    #[test]
    fn reads_dandelions_lambs_rain_and_pens() {
        let read = |name: &str| {
            parse(&std::fs::read(format!("assets/gardens/{name}.gltf")).unwrap()).unwrap()
        };
        let meadow = read("loewenzahnwiese");
        let seeds = meadow.weeds.iter().filter(|w| w.seed).count();
        assert_eq!((meadow.weeds.len() - seeds, seeds), (5, 10));
        assert!(meadow.weeds.iter().all(|w| w.kind == WeedKind::Dandelion));
        assert_eq!(meadow.seeding, Some(12.));
        assert_eq!(read("laemmerweide").lambs.len(), 3);
        let april = read("aprilgarten");
        assert_eq!(
            april.rain,
            Some(Rain {
                period: 22.,
                shower: 5.
            })
        );
        assert_eq!(april.lush.len(), 2);
        let pens = read("laemmerpferch").pens;
        assert_eq!(pens.len(), 2);
        // Each creep lies just outside its own pen.
        for pen in &pens {
            assert!(!pen.area.contains(pen.creep) && pen.area.grown(1.).contains(pen.creep));
        }
    }

    #[test]
    fn reads_cherries_roses_gates_and_seesaws() {
        let read = |name: &str| {
            parse(&std::fs::read(format!("assets/gardens/{name}.gltf")).unwrap()).unwrap()
        };
        let cherries = read("kirschgarten");
        assert_eq!(cherries.cherry_trees.len(), 5);
        // The trunks are solid trees, after the plain ones.
        for c in &cherries.cherry_trees {
            assert!(c.tree < cherries.trees.len() && c.count == 6);
        }
        let roses = read("rosengarten");
        assert_eq!(roses.roses.len(), 10);
        let rooms = read("heckenzimmer");
        assert_eq!(rooms.swing_gates.len(), 3);
        let plates: Vec<usize> = rooms.swing_gates.iter().map(|g| g.plates.len()).collect();
        assert_eq!(plates, vec![1, 2, 2]);
        // The gates open out of their rooms, towards the camera.
        assert!(rooms.swing_gates.iter().all(|g| g.out == Vec2::Y));
        let play = read("spielplatz");
        assert_eq!(play.seesaws.len(), 2);
        assert!(
            play.seesaws
                .iter()
                .all(|s| s.axis == Vec2::X && s.reach == 2.4)
        );
        assert_eq!(play.swing_gates[0].out, Vec2::NEG_X);
        let lake = read("seegut");
        assert!(lake.raft.is_some() && lake.picnic.is_none());
        assert_eq!(lake.seesaws[0].axis, Vec2::Y);
    }

    #[test]
    fn reads_bales_wind_bell_and_gate() {
        let read = |name: &str| {
            parse(&std::fs::read(format!("assets/models/{name}.glb")).unwrap()).unwrap()
        };
        assert_eq!(read("heuwiese").bales.len(), 3);
        let wind = read("foehnhang").wind.expect("the Föhnhang has wind");
        assert_eq!((wind.period, wind.gust, wind.strength), (8., 2., 2.5));
        assert!((wind.dir.length() - 1.).abs() < 1e-3);
        let summit = read("gipfelalm");
        assert_eq!((summit.bales.len(), summit.cows.len()), (2, 3));
        assert!(summit.bell.is_some() && summit.stall.is_some() && summit.gate.is_some());
    }

    #[test]
    fn marker_names_ignore_numbering_and_case() {
        assert_eq!(marker_kind("Baum.004"), "baum");
        assert_eq!(marker_kind("HohesGras_2"), "hohesgras");
        assert_eq!(marker_kind("Lücke"), "luecke");
    }
}
