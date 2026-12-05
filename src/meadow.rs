use crate::{
    Sounds,
    daylight::{self, GrassMaterial},
    garden::{
        BALE_STEP, CellKind, Garden, Gust, JUMP_HEIGHT, Kind, LEFTOVER_PERCENT, LambState, Spray,
    },
    grazing::{Feeding, GardenClock, Pluck, browse_depth, feeding_mouth, smooth},
    level::{Circle, Look, Pen, Rect, WeedKind, World},
};
use bevy::{
    camera::ScalingMode,
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    gltf::GltfAssetLabel,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster},
    mesh::morph::MeshMorphWeights,
    prelude::*,
};

#[derive(Component)]
pub struct Model(Kind);
#[derive(Component)]
pub struct Marker(Kind);
#[derive(Component)]
pub struct Shadow(Kind);
/// Everything that belongs to the current garden and goes when another one is loaded.
#[derive(Component)]
pub struct LevelPiece;
#[derive(Component)]
pub struct Tuft {
    index: usize,
    /// The turn it was planted with; the wind sways it around that.
    yaw: f32,
    /// A grass variant within its region, or the species index of a protected flower.
    variety: usize,
    planted_scale: Vec3,
    pluck: Pluck,
    /// Out of the föhn, behind a rock or a hut.
    lee: bool,
}
/// A hay bale of the garden, by its index in `Garden::bales`. It rolls to where the rules put it.
#[derive(Component)]
pub struct BalePiece {
    index: usize,
    shown: Vec2,
    /// Turn of the roll axis, and how far it has rolled.
    yaw: f32,
    roll: f32,
    /// Winter bales rotate around the centre of their packed snow.
    ball: bool,
}
/// Water that comes and goes: a creek with the tide, or a koog until the sluice opens.
#[derive(Component)]
pub struct Water {
    body: Rect,
    kind: WaterKind,
    wet: Option<Rect>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WaterKind {
    Creek,
    Koog,
}

impl Water {
    pub fn flooded_meadow(&self) -> Option<Rect> {
        if self.kind == WaterKind::Koog {
            self.wet
        } else {
            None
        }
    }

    fn extent(&self, fill: f32, outlet: Option<Vec2>) -> Rect {
        let mut wet = self.body;
        match self.kind {
            WaterKind::Creek => {
                let width = 0.16 + 0.84 * smooth(fill);
                if wet.half.x < wet.half.y {
                    wet.half.x *= width;
                } else {
                    wet.half.y *= width;
                }
            }
            WaterKind::Koog => {
                // Retreat towards the closest point on the flooded meadow to the sluice.
                let drain = outlet
                    .unwrap_or(wet.pos)
                    .clamp(wet.pos - wet.half, wet.pos + wet.half);
                let scale = fill.sqrt();
                wet.pos = drain.lerp(wet.pos, scale);
                wet.half *= scale;
            }
        }
        wet
    }
}
/// One gull of a flock, by the flock's index in `Garden::gulls` and its place in the flock.
#[derive(Component)]
pub struct Gull {
    flock: usize,
    bird: usize,
}
/// The Almabtrieb: the festive cows walking out through the gate.
#[derive(Component)]
pub struct Procession;

#[derive(Component)]
pub struct SluiceGate;

struct Finale {
    scene: Handle<WorldAsset>,
    graph: Handle<AnimationGraph>,
    clip: AnimationNodeIndex,
}

impl Finale {
    fn load(path: &'static str, assets: &AssetServer, graphs: &mut Assets<AnimationGraph>) -> Self {
        let (graph, clip) =
            AnimationGraph::from_clip(assets.load(GltfAssetLabel::Animation(0).from_asset(path)));
        Self {
            scene: assets.load(GltfAssetLabel::Scene(0).from_asset(path)),
            graph: graphs.add(graph),
            clip,
        }
    }
}
/// The mown stripe under a lawn cell: light or dark, like the lanes of a lawnmower.
#[derive(Component)]
pub struct Stripe {
    index: usize,
    yaw: f32,
    heading: Option<u8>,
}

#[derive(Component)]
pub struct PicnicPiece {
    /// None is the blanket, the three numbered meshes are its guests.
    guest: Option<usize>,
}

#[derive(Component)]
pub struct WaterJets(usize);

/// How long ago the garden was finished. The animals cheer and confetti flies before the stars
/// appear.
#[derive(Resource, Default)]
pub struct Celebration {
    pub since: Option<f32>,
    walks: [Vec<Vec2>; 2],
    level: Option<usize>,
}

pub const PICNIC_SEATS: [(Kind, Vec2); 2] = [
    (Kind::Sheep, Vec2::new(-1.06, -0.64)),
    (Kind::Goat, Vec2::new(1.04, -0.78)),
];

/// Time for the animals to cheer before the stars appear.
pub const CHEER_SECONDS: f32 = 4.3;
/// Duration of the Hallig departure clip, from the quay to open water.
pub const DEPARTURE_SECONDS: f32 = 10.;
/// The last lamp lights before the guests settle.
pub const FEAST_SECONDS: f32 = 9.;
#[derive(Component)]
pub struct WeedPiece {
    index: usize,
    planted: Quat,
    left: f32,
}
#[derive(Component)]
pub struct WetZone(usize);
/// A lamb of the garden, by its index in `Garden::lambs`, and where it was drawn last.
#[derive(Component)]
pub struct LambPiece {
    index: usize,
    shown: Vec2,
    feeding: Feeding,
}
/// A cow of the garden, by its index in `Garden::cows`.
#[derive(Component)]
pub struct CowPiece {
    index: usize,
    stride: f32,
}
/// The scenery around the gardens of one world: the linen tabletop or the mountains.
#[derive(Component)]
pub struct Backdrop(World);
#[derive(Component)]
pub struct Clipping {
    velocity: Vec3,
    gravity: f32,
    life: f32,
}

#[derive(Clone, Copy)]
pub enum Chip {
    Grass,
    Snow,
    Weed(WeedKind),
    Thorn,
    Blossom(usize),
}

#[derive(Resource)]
pub struct Effects {
    chip: Handle<Mesh>,
    blade: Handle<Mesh>,
    browse: [Handle<Mesh>; 6],
    seed: Handle<Mesh>,
    drop: Handle<Mesh>,
    pigment: Handle<StandardMaterial>,
    blossom_clippings: [Handle<Mesh>; 18],
    snow: Handle<StandardMaterial>,
    rain: Handle<StandardMaterial>,
    confetti: Vec<Handle<StandardMaterial>>,
}

/// The plants of a world: lawn tufts, tall grass and the flowers in the beds.
pub struct Flora {
    stubble: Handle<Mesh>,
    grass: [Handle<Mesh>; 3],
    tall: Handle<Mesh>,
    blossoms: [Handle<Mesh>; 3],
}

/// Meshes and materials the gardens are built from.
#[derive(Resource)]
pub struct Kit {
    pigment: Handle<StandardMaterial>,
    village: Flora,
    alm: Flora,
    coast: Flora,
    winter: Flora,
    spring: Flora,
    summer: Flora,
    thorn_grass: Handle<Mesh>,
    thorn_stubble: Handle<Mesh>,
    dandelion: Handle<Mesh>,
    rosettes: [Handle<Mesh>; 18],
    undergrowth: Handle<Mesh>,
    ground_paint: Handle<StandardMaterial>,
    cut_ground: Handle<Mesh>,
    picnic: Handle<Mesh>,
    guests: [Handle<Mesh>; 3],
    jets: Handle<Mesh>,
    grass_paint: Handle<GrassMaterial>,
    /// The last tufts, glowing golden so they are found.
    glow_paint: Handle<GrassMaterial>,
    bramble: Handle<Mesh>,
    scrub: Handle<Mesh>,
    cow: Handle<Mesh>,
    lamb: Handle<Mesh>,
    bale: Handle<Mesh>,
    parade: Finale,
    departure: Finale,
    feast: Finale,
    mayfest: Finale,
    raft: Finale,
    sluice_gate: Handle<Mesh>,
    wrack: Handle<Mesh>,
    cube: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    sphere: Handle<Mesh>,
    cone: Handle<Mesh>,
    lawn: Handle<StandardMaterial>,
    soil: Handle<StandardMaterial>,
    wood: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    hedge: Handle<StandardMaterial>,
    crown: Handle<StandardMaterial>,
    gravel: Handle<StandardMaterial>,
    /// The damp green of a hollow where the grass shoots up after rain.
    lush: Handle<StandardMaterial>,
    gnome: Handle<StandardMaterial>,
    snowball: Handle<Mesh>,
    gulls: [Handle<Mesh>; 2],
    thistle: Handle<Mesh>,
    sprinkler: Handle<Mesh>,
    water: Handle<StandardMaterial>,
    stream: Handle<StandardMaterial>,
    stripe_light: Handle<StandardMaterial>,
    stripe_dark: Handle<StandardMaterial>,
}

impl Kit {
    fn finale(&self, level: &crate::level::Level) -> Option<(Vec2, &Finale)> {
        level
            .quay
            .map(|p| (p, &self.departure))
            .or_else(|| level.gate.map(|p| (p, &self.parade)))
            .or_else(|| level.feast.map(|p| (p, &self.feast)))
            .or_else(|| level.mayfest.map(|p| (p, &self.mayfest)))
            .or_else(|| level.raft.map(|p| (p, &self.raft)))
    }

    fn flora(&self, world: World) -> &Flora {
        match world {
            World::Winter => &self.winter,
            World::Village => &self.village,
            World::Fruehling => &self.spring,
            World::Sommer => &self.summer,
            World::Kueste => &self.coast,
            World::Alm => &self.alm,
        }
    }
}

fn matte(hex: u32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8),
        perceptual_roughness: 1.,
        ..default()
    }
}

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    garden: Res<Garden>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut grass_materials: ResMut<Assets<GrassMaterial>>,
) {
    commands.insert_resource(ClearColor(sky(World::Village)));
    commands.insert_resource(DirectionalLightShadowMap { size: 2048 });
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 65.,
            ..default()
        }
        .build(),
        Transform::default(),
    ));
    commands.spawn((
        Camera3d::default(),
        Msaa::Sample4,
        // Flat colours straight from the palette: no tonemapping, and dithering would do nothing.
        Tonemapping::None,
        DebandDither::Disabled,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 25.7,
                min_height: 16.0,
            },
            ..OrthographicProjection::default_3d()
        }),
        camera_view(Vec2::ZERO),
    ));
    let pigment: Handle<StandardMaterial> = assets.load("models/grass.glb#Material0/std");
    commands.spawn((
        Backdrop(World::Village),
        Mesh3d(assets.load("models/tabletop.glb#Mesh0/Primitive0")),
        MeshMaterial3d(pigment.clone()),
        Transform::from_xyz(0., -1.10, 0.),
    ));
    for (world, path) in [
        (World::Alm, "models/alm_kulisse.glb#Mesh0/Primitive0"),
        (World::Kueste, "models/kueste_kulisse.glb#Mesh0/Primitive0"),
        (World::Winter, "models/winter_kulisse.glb#Mesh0/Primitive0"),
        (
            World::Fruehling,
            "models/fruehling_kulisse.glb#Mesh0/Primitive0",
        ),
        (World::Sommer, "models/sommer_kulisse.glb#Mesh0/Primitive0"),
    ] {
        commands.spawn((
            Backdrop(world),
            Mesh3d(assets.load(path)),
            MeshMaterial3d(pigment.clone()),
            Visibility::Hidden,
        ));
    }
    let ring = meshes.add(Torus::new(0.78, 0.825));
    // The ground-wash mesh has feathered vertex alpha, including when a shadow falls on water.
    let shade: Handle<Mesh> = assets.load("models/undergrowth.glb#Mesh0/Primitive0");
    let shadow_paint = materials.add(StandardMaterial {
        base_color: Color::srgba(0.23, 0.25, 0.27, 0.32),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    for (kind, path, mark) in [
        (Kind::Sheep, "models/sheep.glb#Mesh0/Primitive0", 0xffd376),
        (Kind::Goat, "models/goat.glb#Mesh0/Primitive0", 0x62c5b4),
    ] {
        let p = garden.animals[kind.index()].pos;
        commands.spawn((
            Model(kind),
            Feeding::default(),
            MeshMorphWeights::Value {
                weights: vec![0.; crate::crew::TARGETS],
            },
            Mesh3d(assets.load(path)),
            MeshMaterial3d(pigment.clone()),
            Transform::from_xyz(p.x, 0.04, p.y),
        ));
        commands.spawn((
            Marker(kind),
            Mesh3d(ring.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                unlit: true,
                ..matte(mark)
            })),
            Transform::from_xyz(p.x, 0.060, p.y),
        ));
        commands.spawn((
            Shadow(kind),
            NotShadowCaster,
            Mesh3d(shade.clone()),
            MeshMaterial3d(shadow_paint.clone()),
            Transform::from_xyz(p.x, 0.046, p.y).with_scale(Vec3::new(1., 1., 1.24)),
        ));
    }
    commands.insert_resource(Effects {
        chip: meshes.add(Sphere::new(0.085).mesh().ico(0).unwrap()),
        blade: assets.load("models/grazing_blades.glb#Mesh0/Primitive0"),
        seed: assets.load("models/dandelion_seed.glb#Mesh0/Primitive0"),
        drop: assets.load("models/raindrop.glb#Mesh0/Primitive0"),
        browse: std::array::from_fn(|i| {
            assets.load(format!("models/browse_clippings.glb#Mesh{i}/Primitive0"))
        }),
        pigment: pigment.clone(),
        blossom_clippings: std::array::from_fn(|i| {
            assets.load(format!("models/flower_clippings.glb#Mesh{i}/Primitive0"))
        }),
        snow: materials.add(matte(0xf6f8fa)),
        rain: materials.add(matte(0x8fbfdc)),
        confetti: [0xc26140, 0xf2d26b, 0xe79bb3, 0xfaf5e6, 0x62c5b4, 0xc5d67a]
            .map(|c| materials.add(matte(c)))
            .to_vec(),
    });
    let regional_flora = |season: &str, flowers: [&str; 3]| Flora {
        stubble: assets.load(format!("models/{season}_stubble.glb#Mesh0/Primitive0")),
        grass: std::array::from_fn(|i| {
            assets.load(format!("models/{season}_grass.glb#Mesh{i}/Primitive0"))
        }),
        tall: assets.load(format!("models/{season}_grass_tall.glb#Mesh0/Primitive0")),
        blossoms: flowers.map(|name| assets.load(format!("models/{name}.glb#Mesh0/Primitive0"))),
    };
    commands.insert_resource(Kit {
        pigment,
        village: Flora {
            stubble: assets.load("models/stubble.glb#Mesh0/Primitive0"),
            grass: ["grass", "grass_fine", "grass_clover"]
                .map(|name| assets.load(format!("models/{name}.glb#Mesh0/Primitive0"))),
            tall: assets.load("models/tall_grass.glb#Mesh0/Primitive0"),
            blossoms: ["flower_pink", "flower_yellow", "flower_white"]
                .map(|name| assets.load(format!("models/{name}.glb#Mesh0/Primitive0"))),
        },
        coast: Flora {
            stubble: assets.load("models/coast_stubble.glb#Mesh0/Primitive0"),
            grass: std::array::from_fn(|_| assets.load("models/coast_grass.glb#Mesh0/Primitive0")),
            tall: assets.load("models/coast_grass_tall.glb#Mesh0/Primitive0"),
            blossoms: ["marram", "sea_lavender", "sea_aster"]
                .map(|name| assets.load(format!("models/{name}.glb#Mesh0/Primitive0"))),
        },
        winter: regional_flora("winter", ["christmas_rose", "snowdrop", "winter_heath"]),
        spring: regional_flora("spring", ["tulip", "daffodil", "crocus"]),
        summer: regional_flora("summer", ["lavender", "cornflower", "poppy"]),
        dandelion: assets.load("models/dandelion.glb#Mesh0/Primitive0"),
        thorn_grass: assets.load("models/thorn_grass.glb#Mesh0/Primitive0"),
        thorn_stubble: assets.load("models/thorn_stubble.glb#Mesh0/Primitive0"),
        alm: Flora {
            stubble: assets.load("models/alm_stubble.glb#Mesh0/Primitive0"),
            grass: ["alm_grass", "alm_matgrass", "alm_mantle"]
                .map(|name| assets.load(format!("models/{name}.glb#Mesh0/Primitive0"))),
            tall: assets.load("models/alm_grass_tall.glb#Mesh0/Primitive0"),
            blossoms: ["gentian_blue", "gentian_violet", "edelweiss"]
                .map(|name| assets.load(format!("models/{name}.glb#Mesh0/Primitive0"))),
        },
        rosettes: std::array::from_fn(|i| {
            assets.load(format!("models/flower_rosettes.glb#Mesh{i}/Primitive0"))
        }),
        undergrowth: shade,
        ground_paint: materials.add(StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 1.,
            reflectance: 0.,
            ..default()
        }),
        cut_ground: assets.load("models/grazed_turf.glb#Mesh0/Primitive0"),
        picnic: assets.load("models/picnic.glb#Mesh0/Primitive0"),
        guests: [0, 1, 2].map(|i| assets.load(format!("models/guests.glb#Mesh{i}/Primitive0"))),
        jets: assets.load("models/spray.glb#Mesh0/Primitive0"),
        grass_paint: grass_materials.add(daylight::grass(false)),
        glow_paint: grass_materials.add(daylight::grass(true)),
        bramble: assets.load("models/bramble.glb#Mesh0/Primitive0"),
        scrub: assets.load("models/scrub.glb#Mesh0/Primitive0"),
        cow: assets.load("models/cow.glb#Mesh0/Primitive0"),
        lamb: assets.load("models/lamb.glb#Mesh0/Primitive0"),
        bale: assets.load("models/hay_bale.glb#Mesh0/Primitive0"),
        mayfest: Finale::load("models/maifest.glb", &assets, &mut graphs),
        raft: Finale::load("models/flossfahrt.glb", &assets, &mut graphs),
        parade: Finale::load("models/almabtrieb.glb", &assets, &mut graphs),
        departure: Finale::load("models/kutter.glb", &assets, &mut graphs),
        feast: Finale::load("models/winterfest.glb", &assets, &mut graphs),
        sluice_gate: assets.load("models/sluice_gate.glb#Mesh0/Primitive0"),
        wrack: assets.load("models/seaweed.glb#Mesh0/Primitive0"),
        cube: meshes.add(Cuboid::new(1., 1., 1.)),
        cylinder: meshes.add(Cylinder::new(0.5, 1.)),
        sphere: meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap()),
        cone: meshes.add(Cone::new(0.5, 1.)),
        lawn: materials.add(matte(0x9cbb6c)),
        soil: materials.add(matte(0x8a6a4a)),
        wood: materials.add(matte(0xb08a5a)),
        stone: materials.add(matte(0xa9a99e)),
        hedge: materials.add(matte(0x5f8a4a)),
        crown: materials.add(matte(0x87ad62)),
        gravel: materials.add(matte(0xd9cfb4)),
        lush: materials.add(matte(0x7fa65c)),
        gnome: materials.add(matte(0xc4553a)),
        snowball: assets.load("models/snowball.glb#Mesh0/Primitive0"),
        gulls: std::array::from_fn(|i| assets.load(format!("models/gull.glb#Mesh{i}/Primitive0"))),
        thistle: assets.load("models/thistle.glb#Mesh0/Primitive0"),
        sprinkler: assets.load("models/sprinkler.glb#Mesh0/Primitive0"),
        stream: materials.add(matte(0x7fb3d5)),
        water: materials.add(StandardMaterial {
            base_color: Color::srgba(0.34, 0.72, 0.76, 0.24),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        // A thin veil over the lawn, so the stripes work on every garden's green.
        stripe_light: materials.add(StandardMaterial {
            base_color: Color::srgba(0.93, 0.92, 0.59, 0.33),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 1.,
            reflectance: 0.,
            ..default()
        }),
        stripe_dark: materials.add(StandardMaterial {
            base_color: Color::srgba(0.24, 0.42, 0.24, 0.25),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 1.,
            reflectance: 0.,
            ..default()
        }),
    });
    commands.insert_resource(Sounds {
        grass: assets.load("audio/grass.wav"),
        berries: assets.load("audio/berry.wav"),
        finish: assets.load("audio/finish.wav"),
        bleat: assets.load("audio/bleat.wav"),
        moo: assets.load("audio/moo.wav"),
        gulls: assets.load("audio/gulls.wav"),
        sluice: assets.load("audio/sluice.wav"),
        roll: assets.load("audio/hay_roll.wav"),
        snowball: assets.load("audio/snowball.wav"),
        scrape: assets.load("audio/snow_scrape.wav"),
        snowfall: assets.load("audio/snowfall.wav"),
        bell: assets.load("audio/bell.wav"),
    });
}

fn piece(mesh: &Handle<Mesh>, paint: &Handle<StandardMaterial>, at: Transform) -> impl Bundle {
    (
        LevelPiece,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(paint.clone()),
        at,
    )
}

/// A box standing on the lawn.
fn slab(kit: &Kit, paint: &Handle<StandardMaterial>, r: Rect, height: f32) -> impl Bundle {
    piece(
        &kit.cube,
        paint,
        Transform::from_xyz(r.pos.x, height / 2., r.pos.y).with_scale(Vec3::new(
            r.half.x * 2.,
            height,
            r.half.y * 2.,
        )),
    )
}

fn disc(kit: &Kit, paint: &Handle<StandardMaterial>, c: Circle, y: f32) -> impl Bundle {
    piece(
        &kit.cylinder,
        paint,
        Transform::from_xyz(c.pos.x, y, c.pos.y).with_scale(Vec3::new(c.r * 2., 0.04, c.r * 2.)),
    )
}

/// The village haze and the sky colours of the mountain and coastal backdrops.
fn sky(world: World) -> Color {
    match world {
        World::Village => Color::srgb_u8(180, 191, 160),
        World::Alm => Color::srgb_u8(0xbb, 0xd9, 0xe0),
        World::Kueste => Color::srgb_u8(0xc1, 0xdc, 0xe0),
        World::Winter => Color::srgb_u8(0xdc, 0xe6, 0xec),
        World::Fruehling => Color::srgb_u8(0xcd, 0xe4, 0xd2),
        World::Sommer => Color::srgb_u8(0xbf, 0xe3, 0xf0),
    }
}

/// The same species supplies the living bloom, bent leaves and fragments when grazed.
pub fn blossom_index(garden: &Garden, cell: usize) -> usize {
    match (garden.level().world, garden.level) {
        (World::Village, _) => cell % 3,
        (World::Fruehling, _) => 12 + cell % 3,
        (World::Sommer, _) => 15 + cell % 3,
        (World::Alm, _) => 3 + cell % 3,
        // The beach protects marram, the marsh sea lavender and the dike sea asters.
        (World::Kueste, 10..=12) => 6 + (garden.level - 10),
        (World::Kueste, _) => 6 + cell % 3,
        (World::Winter, 15..=16) => 9,
        (World::Winter, _) => 9 + cell % 3,
    }
}

/// Rebuild the scene after a garden change, including on an online guest.
#[allow(clippy::too_many_arguments)]
pub fn build_level(
    mut commands: Commands,
    assets: Res<AssetServer>,
    garden: Res<Garden>,
    kit: Res<Kit>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut water_materials: ResMut<Assets<crate::water::WaterLight>>,
    snow: Res<crate::snow::SnowArt>,
    summer: Res<crate::summer::SummerArt>,
    old: Query<Entity, With<LevelPiece>>,
    mut backdrops: Query<(&Backdrop, &mut Visibility, &mut Transform)>,
    mut built: Local<Option<usize>>,
) {
    if *built == Some(garden.level) {
        return;
    }
    *built = Some(garden.level);
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let level = garden.level();
    commands.insert_resource(ClearColor(sky(level.world)));
    for (backdrop, mut visible, mut at) in &mut backdrops {
        if backdrop.0 == level.world
            && matches!(
                level.world,
                World::Winter | World::Fruehling | World::Sommer
            )
        {
            // The ring was built around the 40 × 24 m farm. Bring it to smaller gardens' fences.
            at.scale = Vec3::new(level.half.x / 20., 1., level.half.y / 12.);
        }
        visible.set_if_neq(if backdrop.0 == level.world {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    crate::water::spawn(&mut commands, level, &mut meshes, &mut water_materials);
    crate::visitors::spawn(&mut commands, &garden, &assets, &kit.pigment);
    let flora = kit.flora(level.world);
    if level.tide.is_some() || !level.koogs.is_empty() {
        let surface = meshes.add(crate::water::tidal_mesh());
        let paint = water_materials.add(crate::water::WaterLight::default());
        let creeks = level
            .walls
            .iter()
            .filter(|w| w.tidal)
            .map(|w| (WaterKind::Creek, w.body, 0.07));
        let koogs = level.koogs.iter().map(|&r| (WaterKind::Koog, r, 0.08));
        for (kind, area, height) in creeks.chain(koogs) {
            commands.spawn((
                LevelPiece,
                Water {
                    kind,
                    body: area,
                    wet: Some(area),
                },
                NotShadowCaster,
                Mesh3d(surface.clone()),
                MeshMaterial3d(paint.clone()),
                Transform::from_xyz(area.pos.x, height / 2., area.pos.y).with_scale(Vec3::new(
                    area.half.x * 2.,
                    height,
                    area.half.y * 2.,
                )),
            ));
        }
    }
    if let Some(pos) = level.sluice {
        commands.spawn((
            SluiceGate,
            piece(
                &kit.sluice_gate,
                &kit.pigment,
                Transform::from_xyz(pos.x, 0., pos.y),
            ),
        ));
    }
    for flock in 0..garden.gulls.len() {
        for bird in 0..GULLS_PER_FLOCK {
            commands.spawn((
                Gull { flock, bird },
                piece(&kit.gulls[0], &kit.pigment, Transform::IDENTITY),
            ));
        }
    }
    match level.look {
        Look::Model(path) => {
            commands.spawn((
                LevelPiece,
                Mesh3d(assets.load(path)),
                MeshMaterial3d(kit.pigment.clone()),
            ));
        }
        Look::Shapes => shapes(&mut commands, &kit, &garden),
    }
    if let Some(pos) = level.picnic {
        for (guest, mesh) in std::iter::once((None, &kit.picnic))
            .chain(kit.guests.iter().enumerate().map(|(i, m)| (Some(i), m)))
        {
            commands.spawn((
                PicnicPiece { guest },
                Visibility::Hidden,
                piece(mesh, &kit.pigment, Transform::from_xyz(pos.x, 0.05, pos.y)),
            ));
        }
    }
    for (i, &pos) in garden.bales.iter().enumerate() {
        // Lying across the way it can roll: along x when there's room there, else along z.
        let along_x = [Vec2::X, Vec2::NEG_X]
            .iter()
            .any(|d| garden.bale_fits(i, pos + *d * BALE_STEP));
        let yaw = if along_x {
            std::f32::consts::FRAC_PI_2
        } else {
            0.
        };
        let ball = level.world == World::Winter;
        let bale = BalePiece {
            index: i,
            shown: pos,
            yaw,
            roll: 0.,
            ball,
        };
        if ball {
            commands.spawn((
                bale,
                piece(&kit.snowball, &kit.pigment, ball_pose(pos, yaw, 0.)),
            ));
        } else {
            commands.spawn((
                bale,
                piece(&kit.bale, &kit.pigment, bale_pose(pos, yaw, 0.)),
            ));
        }
    }
    crate::snow::spawn(&mut commands, &garden, &snow);
    crate::summer::spawn(&mut commands, &garden, &summer);
    for (i, cow) in garden.cows.iter().enumerate() {
        let at = Transform::from_xyz(cow.pos.x, 0.02, cow.pos.y)
            .with_rotation(Quat::from_rotation_y(cow.facing.x.atan2(cow.facing.y)));
        commands.spawn((
            CowPiece {
                index: i,
                stride: i as f32 * 1.7,
            },
            MeshMorphWeights::Value {
                weights: vec![0.; 3],
            },
            piece(&kit.cow, &kit.pigment, at),
        ));
    }
    for (i, lamb) in garden.lambs.iter().enumerate() {
        commands.spawn((
            LambPiece {
                index: i,
                shown: lamb.pos,
                feeding: Feeding::default(),
            },
            MeshMorphWeights::Value {
                weights: vec![0.; 4],
            },
            piece(&kit.lamb, &kit.pigment, Transform::IDENTITY),
        ));
    }
    for (i, weed) in level.weeds.iter().enumerate() {
        let (mesh, radius) = match weed.kind {
            WeedKind::Bramble => (&kit.bramble, 1.),
            WeedKind::Scrub => (&kit.scrub, 1.),
            WeedKind::Thistle => (&kit.thistle, weed.spot.r),
            WeedKind::Dandelion => (&kit.dandelion, weed.spot.r),
            WeedKind::Seaweed => (&kit.wrack, weed.spot.r / 0.5),
        };
        // At the alpine crossings the branches rest on the plank deck.
        let on_bridge = level.world == World::Alm
            && level.walls.iter().any(|wall| {
                wall.water && wall.gap.is_some_and(|deck| deck.contains(weed.spot.pos))
            });
        let height = if on_bridge { 0.229 } else { 0.02 };
        let left = garden.weeds[i];
        let planted = Quat::from_rotation_y(i as f32 * 2.3);
        let at = Transform::from_xyz(weed.spot.pos.x, height, weed.spot.pos.y)
            .with_rotation(planted)
            .with_scale(Vec3::new(radius, 1., radius));
        commands.spawn((
            WeedPiece {
                index: i,
                planted,
                left,
            },
            MeshMorphWeights::Value {
                weights: browse_weights(left).into(),
            },
            piece(mesh, &kit.pigment, at),
        ));
    }
    for (i, cell) in garden.cells.iter().enumerate() {
        // A reproducible planting pattern on both peers, with continuous orientation.
        let seed = (i as u32 + garden.level as u32 * 283 + 1).wrapping_mul(0x9e37_79b9);
        let seed = (seed ^ (seed >> 16)).wrapping_mul(0x85eb_ca6b);
        let angle = (seed & 0xffff) as f32 * (std::f32::consts::TAU / 65536.);
        let grass = ((seed >> 12) as usize) % flora.grass.len();
        let (mesh, variety, height) = match cell.kind {
            _ if cell.thorny => (&kit.thorn_grass, grass, 0.028),
            CellKind::Tall => (&flora.tall, grass, 0.028),
            CellKind::Grass => (&flora.grass[grass], grass, 0.028),
            CellKind::Flower => {
                let species = blossom_index(&garden, i);
                (&flora.blossoms[species % 3], species, 0.072)
            }
        };
        let (root, size) = if cell.kind == CellKind::Flower {
            (cell.pos, 1.)
        } else {
            grass_root(cell.pos, &level.walls)
        };
        let at = Transform::from_xyz(root.x, height, root.y)
            .with_rotation(Quat::from_rotation_y(angle))
            .with_scale(Vec3::splat(size));
        // A little height variation breaks the repeating silhouette along the water and fence.
        let mut planted_scale = at.scale;
        if cell.kind != CellKind::Flower {
            planted_scale.y *=
                1. + 0.13 * (angle * 2. + cell.pos.x * 0.51 + cell.pos.y * 0.32).sin();
        }
        let mut tuft = commands.spawn((
            Tuft {
                index: i,
                yaw: angle,
                variety,
                planted_scale,
                pluck: Pluck::new(cell.bites),
                lee: level
                    .wind
                    .is_some_and(|w| garden.sheltered(cell.pos, w.dir)),
            },
            NotShadowCaster,
            LevelPiece,
            Mesh3d(mesh.clone()),
            at,
        ));
        if cell.kind == CellKind::Flower {
            tuft.insert(MeshMaterial3d(kit.pigment.clone()));
        } else {
            tuft.insert(MeshMaterial3d(kit.grass_paint.clone()));
            let ground = at.with_translation(Vec3::new(root.x, 0.034, root.y));
            commands.spawn((
                Stripe {
                    index: i,
                    yaw: angle,
                    heading: None,
                },
                NotShadowCaster,
                piece(&kit.undergrowth, &kit.ground_paint, ground),
            ));
        }
    }
    for (i, s) in level.sprinklers.iter().enumerate() {
        commands.spawn(piece(
            &kit.sprinkler,
            &kit.pigment,
            Transform::from_xyz(s.spot.pos.x, 0.028, s.spot.pos.y),
        ));
        commands.spawn((
            WaterJets(i),
            NotShadowCaster,
            Visibility::Hidden,
            piece(
                &kit.jets,
                &kit.pigment,
                Transform::from_xyz(s.spot.pos.x, 0.03, s.spot.pos.y)
                    .with_scale(Vec3::new(s.spot.r, 1., s.spot.r)),
            ),
        ));
        commands.spawn((
            WetZone(i),
            NotShadowCaster,
            disc(&kit, &kit.water, s.spot, 0.09),
        ));
    }
}

/// Leave the flat faces of the ford clear. Only the visible tuft and its ground wash move.
fn grass_root(cell: Vec2, walls: &[crate::level::Wall]) -> (Vec2, f32) {
    for wall in walls.iter().filter(|wall| wall.water && wall.jumpable) {
        let body = wall.body;
        let across = if body.half.x <= body.half.y {
            Vec2::X
        } else {
            Vec2::Y
        };
        let along = Vec2::ONE - across;
        let offset = cell - body.pos;
        let bank = offset.dot(across);
        let shore = bank.abs() - body.half.dot(across);
        let distance = offset.dot(along).abs();
        if (0.0..1.1).contains(&shore) && distance < body.half.dot(along) + 0.22 {
            let retreat = (1.1 - shore).clamp(0., 1.) * (2.1 - 1.6 * distance).clamp(0., 1.);
            return (
                cell + across * bank.signum() * 0.54 * retreat,
                1. - 0.46 * retreat,
            );
        }
    }
    (cell, 1.)
}

/// The parts of a wall on both sides of its gap, cut off at the edge of the pasture.
fn wall_pieces(body: Rect, gap: Option<Rect>, half: Vec2) -> Vec<Rect> {
    let low = (body.pos - body.half).max(-half - 0.3);
    let high = (body.pos + body.half).min(half + 0.3);
    let rect = |low: Vec2, high: Vec2| Rect {
        pos: (low + high) / 2.,
        half: (high - low) / 2.,
    };
    let Some(gap) = gap else {
        return vec![rect(low, high)];
    };
    let (gap_low, gap_high) = (gap.pos - gap.half, gap.pos + gap.half);
    // Cut along the wall's long side.
    let pieces = if body.half.x > body.half.y {
        [
            rect(low, Vec2::new(gap_low.x, high.y)),
            rect(Vec2::new(gap_high.x, low.y), high),
        ]
    } else {
        [
            rect(low, Vec2::new(high.x, gap_low.y)),
            rect(Vec2::new(low.x, gap_high.y), high),
        ]
    };
    pieces
        .into_iter()
        .filter(|r| r.half.min_element() > 0.)
        .collect()
}

/// The fence around a pen as boxes: closed all round but for the creep.
fn pen_fence(pen: &Pen, half: Vec2) -> Vec<Rect> {
    let (c, h) = (pen.area.pos, pen.area.half);
    let sides = [
        (c - Vec2::Y * h.y, Vec2::new(h.x, 0.07)),
        (c + Vec2::Y * h.y, Vec2::new(h.x, 0.07)),
        (c - Vec2::X * h.x, Vec2::new(0.07, h.y)),
        (c + Vec2::X * h.x, Vec2::new(0.07, h.y)),
    ]
    .map(|(pos, half)| Rect { pos, half });
    let far = |side: &Rect| {
        ((pen.creep - side.pos).abs() - side.half)
            .max(Vec2::ZERO)
            .length()
    };
    let open = (0..sides.len())
        .min_by(|&a, &b| far(&sides[a]).total_cmp(&far(&sides[b])))
        .unwrap_or(0);
    let mut fence = Vec::new();
    for (i, side) in sides.into_iter().enumerate() {
        let creep = (i == open).then_some(Rect {
            pos: pen.creep,
            half: Vec2::splat(0.4),
        });
        fence.extend(wall_pieces(side, creep, half));
    }
    fence
}

/// The stand-in for a garden without a Blender model: lawn, fence, walls and props as plain
/// boxes, cylinders and balls in the game's colours.
fn shapes(commands: &mut Commands, kit: &Kit, garden: &Garden) {
    let level = garden.level();
    let outer = Rect {
        pos: Vec2::ZERO,
        half: level.half + 0.45,
    };
    commands.spawn(piece(
        &kit.cube,
        &kit.lawn,
        Transform::from_xyz(0., -0.2, 0.).with_scale(Vec3::new(
            outer.half.x * 2.,
            0.4,
            outer.half.y * 2.,
        )),
    ));
    commands.spawn(piece(
        &kit.cube,
        &kit.soil,
        Transform::from_xyz(0., -0.62, 0.).with_scale(Vec3::new(
            outer.half.x * 2. + 0.1,
            0.45,
            outer.half.y * 2. + 0.1,
        )),
    ));
    let fence = level.half + 0.25;
    for (pos, half) in [
        (Vec2::new(0., -fence.y), Vec2::new(fence.x, 0.05)),
        (Vec2::new(0., fence.y), Vec2::new(fence.x, 0.05)),
        (Vec2::new(-fence.x, 0.), Vec2::new(0.05, fence.y)),
        (Vec2::new(fence.x, 0.), Vec2::new(0.05, fence.y)),
    ] {
        commands.spawn(slab(kit, &kit.wood, Rect { pos, half }, 0.45));
    }
    let summer = level.world == World::Sommer;
    for wall in &level.walls {
        let (paint, height) = if wall.tidal {
            // Mud at low tide; the water comes on top.
            (&kit.soil, 0.03)
        } else if wall.water {
            (&kit.stream, 0.06)
        } else if summer {
            // A low box hedge the goat jumps.
            (&kit.hedge, 0.6)
        } else {
            (&kit.stone, 0.55)
        };
        for piece in wall_pieces(wall.body, wall.gap, level.half) {
            commands.spawn(slab(kit, paint, piece, height));
        }
        // A footbridge over the gap of a stream; the scrub sits on it until the goat eats it.
        if let (true, Some(gap)) = (wall.water, wall.gap) {
            commands.spawn(slab(kit, &kit.wood, gap.grown(0.1), 0.12));
        }
    }
    // Cherry trees and rose bushes are drawn with the summer pieces.
    let summer_trees: Vec<usize> = (level.cherry_trees.iter().map(|c| c.tree))
        .chain(level.roses.iter().map(|r| r.tree))
        .collect();
    for (i, &tree) in level.trees.iter().enumerate() {
        if summer_trees.contains(&i) {
            continue;
        }
        let at = Transform::from_xyz(tree.pos.x, 0., tree.pos.y);
        if tree.r >= 1. {
            // A fountain: stone basin with water.
            commands.spawn(piece(
                &kit.cylinder,
                &kit.stone,
                at.with_translation(at.translation.with_y(0.25))
                    .with_scale(Vec3::new(tree.r * 2., 0.5, tree.r * 2.)),
            ));
            commands.spawn(disc(
                kit,
                &kit.water,
                Circle {
                    r: tree.r - 0.15,
                    ..tree
                },
                0.52,
            ));
        } else if tree.r >= 0.45 {
            commands.spawn(piece(
                &kit.cylinder,
                &kit.wood,
                at.with_translation(at.translation.with_y(0.65))
                    .with_scale(Vec3::new(0.36, 1.3, 0.36)),
            ));
            commands.spawn(piece(
                &kit.sphere,
                &kit.crown,
                at.with_translation(at.translation.with_y(1.75))
                    .with_scale(Vec3::splat(tree.r * 3.2)),
            ));
        } else {
            // Gnomes and statues.
            commands.spawn(piece(
                &kit.cone,
                &kit.gnome,
                at.with_translation(at.translation.with_y(0.4))
                    .with_scale(Vec3::new(tree.r * 2., 0.8, tree.r * 2.)),
            ));
        }
    }
    for &block in &level.blocks {
        let hedge = block.half.min_element() < 0.4 && block.half.max_element() > 1.2;
        if summer && block.half.min_element() < 0.4 {
            // The tall hedges around the garden rooms, cut off where they reach past the fence.
            let low = (block.pos - block.half).max(-level.half - 0.3);
            let high = (block.pos + block.half).min(level.half + 0.3);
            let inside = Rect {
                pos: (low + high) / 2.,
                half: (high - low) / 2.,
            };
            commands.spawn(slab(kit, &kit.hedge, inside, 1.8));
        } else if hedge {
            commands.spawn(slab(kit, &kit.hedge, block, 0.9));
        } else {
            commands.spawn(slab(kit, &kit.wood, block, 0.7));
        }
    }
    for &bed in &level.flowers {
        commands.spawn(disc(kit, &kit.soil, bed, 0.03));
    }
    for &path in &level.bare {
        commands.spawn(slab(kit, &kit.gravel, path, 0.04));
    }
    if let Some(raft) = level.raft {
        // The lake beyond the north fence, and the raft waiting off the jetty.
        let depth = 2.2;
        let shore = level.half.y + 0.45;
        commands.spawn(piece(
            &kit.cube,
            &kit.stream,
            Transform::from_xyz(0., -0.25, -(shore + depth)).with_scale(Vec3::new(
                outer.half.x * 2.,
                0.5,
                depth * 2.,
            )),
        ));
        commands.spawn(piece(
            &kit.cube,
            &kit.wood,
            Transform::from_xyz(raft.x, 0.06, -(shore + 1.3)).with_scale(Vec3::new(2.6, 0.18, 1.7)),
        ));
    }
    for &hollow in &level.lush {
        commands.spawn(slab(kit, &kit.lush, hollow, 0.012));
        // A damp shimmer over the grass, so the hollow shows before the first shower.
        commands.spawn((
            NotShadowCaster,
            piece(
                &kit.cube,
                &kit.water,
                Transform::from_xyz(hollow.pos.x, 0.11, hollow.pos.y).with_scale(Vec3::new(
                    hollow.half.x * 2.,
                    0.02,
                    hollow.half.y * 2.,
                )),
            ),
        ));
    }
    for pen in &level.pens {
        for side in pen_fence(pen, level.half) {
            commands.spawn(slab(kit, &kit.wood, side, 0.75));
        }
        // Two posts mark the creep.
        // The creep lies outside the pen across one of its sides: that side runs along `along`.
        let outside = (pen.creep - pen.area.pos).abs() - pen.area.half;
        let along = if outside.x > outside.y {
            Vec2::Y
        } else {
            Vec2::X
        };
        let across = Vec2::ONE - along;
        let fence =
            pen.creep - (pen.creep - pen.area.pos).signum() * across * outside.dot(across).max(0.);
        for end in [-0.45, 0.45] {
            let post = fence + along * end;
            commands.spawn(piece(
                &kit.cylinder,
                &kit.wood,
                Transform::from_xyz(post.x, 0.55, post.y).with_scale(Vec3::new(0.16, 1.1, 0.16)),
            ));
        }
    }
}

/// The Blender meshes share left stride, right stride and grazing poses. The goat also
/// folds its legs in the air. Blend the head independently so the sheep can eat on the move.
fn pose_animal(
    morphs: &mut MeshMorphWeights,
    goat: bool,
    step: f32,
    graze: f32,
    tuck: f32,
    chew: f32,
    dt: f32,
) {
    let MeshMorphWeights::Value { weights } = morphs else {
        return;
    };
    weights[0] = step.max(0.) * (1. - tuck);
    weights[1] = (-step).max(0.) * (1. - tuck);
    weights[2] += (graze * (1. - tuck) - weights[2]) * (1. - (-dt * 13.).exp());
    let jaw_stroke = weights[2] * chew;
    match &mut weights[3..] {
        [gather, jaw, ..] if goat => {
            *gather = tuck;
            *jaw = jaw_stroke;
        }
        [jaw, flight, ..] => {
            *jaw = jaw_stroke;
            *flight = tuck;
        }
        [jaw] => *jaw = jaw_stroke,
        _ => {}
    }
}

pub fn move_animals(
    garden: Res<Garden>,
    time: Res<Time>,
    celebration: Res<Celebration>,
    mut clock: Local<GardenClock>,
    mut actors: Query<(
        &Model,
        &mut Feeding,
        &mut Transform,
        &mut MeshMorphWeights,
        &mut Visibility,
    )>,
) {
    let dt = time.delta_secs().min(0.06);
    let elapsed = clock.advance(&garden);
    let plant = garden
        .browse_target()
        .map(|i| (&garden.level().weeds[i], garden.weeds[i]));
    for (model, mut feeding, mut at, mut morphs, mut visible) in &mut actors {
        visible.set_if_neq(if garden.finished && garden.level().raft.is_some() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        let animal = &garden.animals[model.0.index()];
        let (pos, facing, traveling) = celebration.crew_pose(model.0, animal);
        let phase = celebration.since.map_or(0.8 * animal.stride, |since| {
            since * 8.6 + model.0.index() as f32
        });
        let step = phase.sin() * traveling;
        let cheer = celebration.since.map_or(0., |since| {
            (0.32 + traveling) * (since * 7.).sin().abs() * 0.075
        });
        // The sheep flies over a hedge from a seesaw.
        let flight = if model.0 == Kind::Sheep {
            garden.flight_height()
        } else {
            0.
        };
        let height = animal.height() + flight;
        at.translation = Vec3::new(
            pos.x,
            0.049 + crate::snow::height(&garden, pos) + height + 0.016 * step.abs() + cheer,
            pos.y,
        );
        if elapsed.is_none() {
            *feeding = Feeding::default();
            if let MeshMorphWeights::Value { weights } = &mut *morphs {
                weights.fill(0.);
            }
            at.rotation = Quat::from_rotation_y(facing.x.atan2(facing.y));
        }
        if garden.paused && !garden.finished {
            continue;
        }
        let goat = model.0 == Kind::Goat;
        let eating = animal.nibble > 0. && height < 0.06 && !garden.finished;
        let browsing = plant.filter(|_| goat && eating);
        let depth = browsing.map_or(1., |(plant, left)| browse_depth(plant.kind, left));
        let cycle = feeding.advance(
            elapsed.filter(|_| height < 0.06 && !garden.finished),
            eating,
            goat,
            depth,
        );
        let tuck = (height / JUMP_HEIGHT).clamp(0., 1.);
        pose_animal(&mut morphs, goat, step, cycle.dip, tuck, cycle.chew, dt);
        let heading = facing.x.atan2(facing.y);
        let target = browsing.and_then(|(plant, _)| {
            let aim = plant.spot.pos - pos;
            (aim.length_squared() > 0.001).then(|| aim.x.atan2(aim.y))
        });
        let forward = at.rotation * Vec3::Z;
        let (body_yaw, look) =
            feeding.aim(heading, forward.x.atan2(forward.z), traveling, target, dt);
        let neck = if target.is_some() {
            look
        } else {
            -0.19 * cycle.food
        };
        if let MeshMorphWeights::Value { weights } = &mut *morphs {
            let blend = 1. - (-dt * 16.).exp();
            for (weight, target) in weights[5..8].iter_mut().zip([
                (-neck).max(0.) * (1. - tuck),
                neck.max(0.) * (1. - tuck),
                cycle.food,
            ]) {
                *weight += (target - *weight) * blend;
            }
            let time = garden.time + celebration.since.unwrap_or(0.);
            crate::crew::pose(weights, model.0, time, phase, traveling, tuck, neck);
        }
        // Biting into a thorny seam, the sheep shakes its head.
        let shake = if model.0 == Kind::Sheep && garden.pricked().is_some() {
            0.2 * (time.elapsed_secs() * 28.).sin()
        } else {
            0.
        };
        let rotation =
            Quat::from_rotation_y(body_yaw + shake) * Quat::from_rotation_z(step * 0.046);
        at.rotation = at.rotation.slerp(rotation, 1. - (-dt * 12.).exp());
    }
}

/// Lambs wait hopping on the spot so they are seen, then trot where the rules put them.
pub fn move_lambs(
    garden: Res<Garden>,
    time: Res<Time>,
    mut clock: Local<GardenClock>,
    mut lambs: Query<(&mut LambPiece, &mut Transform, &mut MeshMorphWeights)>,
) {
    let dt = time.delta_secs().min(0.06);
    let elapsed = clock.advance(&garden);
    for (mut piece, mut at, mut morphs) in &mut lambs {
        let Some(lamb) = garden.lambs.get(piece.index) else {
            continue;
        };
        // They all hop for joy once the garden is done.
        let hops = lamb.state == LambState::Waiting || garden.finished;
        let hop_time = if garden.finished {
            time.elapsed_secs()
        } else {
            garden.time
        };
        let beat = hop_time * 6.5 + piece.index as f32 * 1.9;
        let hop = if hops { beat.sin().max(0.) * 0.17 } else { 0. };
        let pace = (lamb.pos.distance(piece.shown) / dt.max(0.001) / 2.).clamp(0., 1.);
        piece.shown = lamb.pos;
        let step = (0.8 * lamb.stride).sin() * pace;
        at.translation = Vec3::new(lamb.pos.x, 0.035 + hop + 0.02 * step.abs(), lamb.pos.y);
        if garden.paused && !garden.finished {
            continue;
        }
        let cycle = piece
            .feeding
            .advance(elapsed.filter(|_| !hops), lamb.nibble > 0., false, 1.);
        pose_animal(&mut morphs, false, step, cycle.dip, 0., cycle.chew, dt);
        let rotation = Quat::from_rotation_y(lamb.facing.x.atan2(lamb.facing.y));
        at.rotation = at.rotation.slerp(rotation, 1. - (-dt * 12.).exp());
    }
}

/// Spring weather: rain drops during a shower, and dandelion seeds drifting off the clocks
/// just before they land.
pub fn spring_weather(
    mut commands: Commands,
    garden: Res<Garden>,
    art: Res<Effects>,
    time: Res<Time>,
    mut count: Local<u32>,
    mut remainder: Local<(f32, f32)>,
) {
    if garden.paused || garden.finished {
        return;
    }
    let dt = time.delta_secs().min(0.25);
    let level = garden.level();
    // A cheap scatter that needs no random numbers.
    let mut spread = |salt: f32| {
        *count = count.wrapping_add(1);
        ((*count as f32 * salt).sin() * 43758.547).fract()
    };
    if garden.raining() {
        remainder.0 += dt * 150.;
        let drops = remainder.0.floor() as u32;
        remainder.0 -= drops as f32;
        for _ in 0..drops {
            let (x, z) = (spread(12.9898), spread(78.233));
            commands.spawn((
                Clipping {
                    velocity: Vec3::new(0.5, -7.2, 0.15),
                    gravity: 3.,
                    life: 0.52,
                },
                NotShadowCaster,
                Mesh3d(art.drop.clone()),
                MeshMaterial3d(art.rain.clone()),
                LevelPiece,
                Transform::from_xyz(x * level.half.x, 4.2, z * level.half.y)
                    .with_scale(Vec3::new(0.8, 1.4, 0.8)),
            ));
        }
    }
    if garden.seeds_soon() {
        remainder.1 += dt * 9.;
        let puffs = remainder.1.floor() as u32;
        remainder.1 -= puffs as f32;
        let clocks = level.weeds.iter().zip(&garden.weeds);
        for (clock, _) in clocks.filter(|(w, left)| w.kind == WeedKind::Dandelion && **left > 0.) {
            for _ in 0..puffs {
                let (x, z) = (spread(12.9898), spread(78.233));
                commands.spawn((
                    Clipping {
                        velocity: Vec3::new(1.5 * x, 0.75 + 0.3 * z.abs(), 1.5 * z),
                        gravity: 0.35,
                        life: 1.7,
                    },
                    NotShadowCaster,
                    Mesh3d(art.seed.clone()),
                    MeshMaterial3d(art.pigment.clone()),
                    LevelPiece,
                    Transform::from_xyz(clock.spot.pos.x, 0.75, clock.spot.pos.y)
                        .with_scale(Vec3::splat(1.7)),
                ));
            }
        }
    }
}

/// The GLBs keep the roots and fold three layers back to their own attachment points.
fn browse_weights(left: f32) -> [f32; 3] {
    let eaten = 1. - left;
    [
        smooth(eaten / 0.42),
        smooth((eaten - 0.35) / 0.4),
        smooth((eaten - 0.72) / 0.28),
    ]
}

pub fn browse_plants(
    mut commands: Commands,
    garden: Res<Garden>,
    art: Res<Effects>,
    actors: Query<(&Model, &Feeding, &Transform), Without<WeedPiece>>,
    mut plants: Query<(
        &mut WeedPiece,
        &mut Transform,
        &mut MeshMorphWeights,
        &mut Visibility,
    )>,
) {
    let goat = &garden.animals[Kind::Goat.index()];
    let feeding = garden.browse_target();
    let goat_pose = actors.iter().find(|(model, _, _)| model.0 == Kind::Goat);
    for (mut piece, mut at, mut morphs, mut visible) in &mut plants {
        let Some(&left) = garden.weeds.get(piece.index) else {
            continue;
        };
        // A seed spot shows nothing until its dandelion sprouts, and nothing once it is eaten.
        let gone = left <= 0. && garden.level().weeds[piece.index].kind == WeedKind::Dandelion;
        visible.set_if_neq(if gone {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        if piece.left != left {
            if let MeshMorphWeights::Value { weights } = &mut *morphs {
                weights.copy_from_slice(&browse_weights(left));
            }
            // Only scatter tips when we saw the goat start this bite. Joining a garden
            // halfway through draws the existing plants without replaying older particles.
            if feeding == Some(piece.index) && piece.left < 1. && piece.left > 0.68 && left <= 0.68
            {
                let plant = &garden.level().weeds[piece.index];
                let facing =
                    goat_pose.map_or(goat.facing, |(_, _, at)| (at.rotation * Vec3::Z).xz());
                let lip = goat.pos + facing * 0.84;
                let near_goat = (lip - plant.spot.pos).clamp_length_max(plant.spot.r * 0.88);
                scatter(
                    &mut commands,
                    &art,
                    at.translation + Vec3::new(near_goat.x, 0., near_goat.y),
                    Chip::Weed(plant.kind),
                );
            }
            piece.left = left;
        }
        let mut rotation = piece.planted;
        if feeding == Some(piece.index) && goat.nibble > 0. && !garden.finished {
            let plant = &garden.level().weeds[piece.index];
            let tug = smooth((1. - left) / 0.10)
                * smooth(left / 0.15)
                * goat_pose.map_or(0., |(_, motion, _)| motion.tug);
            if plant.kind == WeedKind::Seaweed {
                // The wet ribbons drag along the sand.
                rotation *= Quat::from_rotation_y(0.18 * tug);
            } else {
                let dir = (goat.pos - plant.spot.pos).normalize_or_zero() * (0.25 * tug);
                let stem = Vec3::new(dir.x, 1., dir.y).normalize();
                rotation = Quat::from_rotation_arc(Vec3::Y, stem) * rotation;
            }
        }
        if at.rotation != rotation {
            at.rotation = rotation;
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn animate(
    garden: Res<Garden>,
    time: Res<Time>,
    kit: Res<Kit>,
    celebration: Res<Celebration>,
    water: Query<&Water>,
    mut clock: Local<GardenClock>,
    mut parts: Query<(
        &mut Transform,
        &mut Visibility,
        &mut Mesh3d,
        AnyOf<(&mut Tuft, &WetZone, &Marker, &Shadow, &Stripe)>,
    )>,
) {
    let elapsed = clock.advance(&garden);
    let flooded: Vec<Rect> = water.iter().filter_map(Water::flooded_meadow).collect();
    let hooves = [Kind::Sheep, Kind::Goat].map(|kind| {
        let animal = &garden.animals[kind.index()];
        let (pos, _, _) = celebration.crew_pose(kind, animal);
        (pos, (1. - animal.height()).max(0.))
    });
    let flora = kit.flora(garden.level().world);
    // Before and during a föhn gust the grass lies down downwind, except in the lee.
    let lean = garden.level().wind.map(|wind| {
        let t = garden.time.rem_euclid(wind.period);
        let rise = smooth((t - (wind.period - wind.gust - 1.)) / 0.5);
        let fall = smooth((t - (wind.period - 0.4)) / 0.4);
        let axis = Vec3::new(wind.dir.y, 0., -wind.dir.x);
        (
            axis,
            rise * (1. - fall)
                * if garden.gust() == Gust::Blowing {
                    0.6
                } else {
                    0.45
                },
        )
    });
    let shown = |show: bool| {
        if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    let submerged = |position| flooded.iter().any(|r| r.contains(position));
    for (mut t, mut v, mut mesh, parts) in &mut parts {
        match parts {
            (Some(mut tuft), ..) => {
                let Some(cell) = garden.cells.get(tuft.index) else {
                    continue;
                };
                let under_blanket = garden.finished
                    && garden
                        .level()
                        .picnic
                        .is_some_and(|p| (cell.pos - p).abs().cmple(Vec2::new(1.0, 0.8)).all());
                let visible = !(under_blanket || submerged(cell.pos) || cell.snow);
                v.set_if_neq(shown(visible));
                let contact = if visible && cell.bites < tuft.pluck.observed && elapsed.is_some() {
                    feeding_mouth(&garden, cell)
                } else {
                    None
                };
                let (standing, pull, height) =
                    tuft.pluck
                        .advance(cell.bites, elapsed.filter(|_| visible), contact);
                t.scale = tuft.planted_scale * Vec3::new(1., height, 1.);
                let stage = match (cell.kind, standing) {
                    (CellKind::Flower, 0) => &kit.rosettes[tuft.variety],
                    (CellKind::Flower, _) => &flora.blossoms[tuft.variety % 3],
                    (_, 0) if cell.thorny => &kit.thorn_stubble,
                    _ if cell.thorny => &kit.thorn_grass,
                    (_, 0) => &flora.stubble,
                    (_, 2) => &flora.tall,
                    _ => &flora.grass[tuft.variety],
                };
                if mesh.0 != *stage {
                    mesh.0 = stage.clone();
                }
                if standing == 0 {
                    let yaw = if cell.kind == CellKind::Flower {
                        tuft.yaw
                    } else {
                        // The clipped blades lie in the direction the sheep last grazed here.
                        cell.cut_yaw() + 0.22 * tuft.yaw.sin()
                    };
                    t.rotation = Quat::from_rotation_y(yaw);
                    continue;
                }
                let reach = match (cell.kind, standing) {
                    (CellKind::Tall, 2) => 0.145,
                    (CellKind::Flower, _) => 0.035,
                    _ => 0.085,
                };
                let wave = garden.time * 1.85 - cell.pos.x * 0.83 - cell.pos.y * 0.43;
                // Slow, broad fronts cross multiple tiles, with a shorter ripple on their leading edge.
                let front = (0.5 + 0.5 * (wave * 0.48).sin()).powi(2);
                let breeze =
                    (0.45 + front) * wave.sin() + 0.26 * (wave * 1.91 + tuft.yaw * 0.27).sin();
                let wind =
                    Quat::from_rotation_x(reach * (0.48 * breeze + 0.23 * (wave + 1.1).cos()))
                        * Quat::from_rotation_z(reach * breeze)
                        * Quat::from_rotation_y(tuft.yaw);
                let mut push = Vec2::ZERO;
                if cell.kind != CellKind::Flower {
                    // Nearby tufts yield outwards. A goat in the air doesn't press the lawn flat.
                    for (pos, contact) in hooves {
                        let offset = t.translation.xz() - pos;
                        let overlap = (1. - offset.length_squared()).max(0.);
                        push += offset * (1.9 * overlap * overlap * contact);
                    }
                }
                if pull != Vec2::ZERO {
                    push = push * 0.20 + pull;
                }
                let flat = match lean {
                    Some((axis, amount)) if !tuft.lee && amount > 0. => {
                        Quat::from_axis_angle(axis, amount * (1. + 0.15 * (wave * 3.).sin()))
                    }
                    _ => Quat::IDENTITY,
                };
                t.rotation = if push.length_squared() > 0.0001 {
                    let up = Vec3::new(push.x, 1., push.y).normalize();
                    flat * Quat::from_rotation_arc(Vec3::Y, up) * wind
                } else {
                    flat * wind
                };
            }
            (_, Some(zone), ..) => {
                if zone.0 >= garden.level().sprinklers.len() {
                    continue;
                }
                let r = garden.level().sprinklers[zone.0].spot.r * 2.;
                let grow = match garden.spray(zone.0) {
                    _ if garden.finished => None,
                    Spray::On => Some(1.),
                    // A small pulsing puddle warns before the water starts.
                    Spray::Soon => Some(0.2 + 0.06 * (time.elapsed_secs() * 12.).sin()),
                    Spray::Off => None,
                };
                v.set_if_neq(shown(grow.is_some()));
                if let Some(grow) = grow {
                    t.scale = Vec3::new(r * grow, 0.04, r * grow);
                }
            }
            (_, _, Some(marker), _, _) => {
                let p = garden.animals[marker.0.index()].pos;
                t.translation = Vec3::new(p.x, 0.060 + crate::snow::height(&garden, p), p.y);
                v.set_if_neq(shown(
                    !garden.finished && (garden.coop || garden.active == marker.0),
                ));
            }
            (_, _, _, Some(shadow), _) => {
                let a = &garden.animals[shadow.0.index()];
                v.set_if_neq(shown(!(garden.finished && garden.level().raft.is_some())));
                let (pos, facing, _) = celebration.crew_pose(shadow.0, a);
                t.translation = Vec3::new(pos.x, 0.046 + crate::snow::height(&garden, pos), pos.y);
                t.rotation = Quat::from_rotation_y(facing.x.atan2(facing.y));
                let size = 1. - 0.28 * a.height();
                t.scale = Vec3::new(size, 1., size * 1.24);
            }
            (.., Some(stripe)) => {
                if let Some(cell) = garden.cells.get(stripe.index) {
                    // Soft ground cover uses alpha and must stay below the visible waterline.
                    v.set_if_neq(shown(!submerged(cell.pos)));
                }
            }
            _ => {}
        }
    }
}

/// Shows the stripe of every cell the moment it is mown: light when the sheep walks right or
/// towards the camera, dark the other way, so its lanes show like a lawnmower's.
pub fn stripes(
    garden: Res<Garden>,
    kit: Res<Kit>,
    mut veils: Query<(
        &mut Stripe,
        &mut Transform,
        &mut Mesh3d,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    for (mut stripe, mut at, mut mesh, mut paint) in &mut veils {
        let Some(cell) = garden.cells.get(stripe.index) else {
            continue;
        };
        let heading = cell.cut().then_some(cell.cut_heading);
        if stripe.heading == heading {
            continue;
        }
        stripe.heading = heading;
        if let Some(octant) = heading {
            mesh.0 = kit.cut_ground.clone();
            paint.0 = if octant < 4 {
                kit.stripe_light.clone()
            } else {
                kit.stripe_dark.clone()
            };
            at.rotation = Quat::from_rotation_y(cell.cut_yaw());
        } else {
            mesh.0 = kit.undergrowth.clone();
            paint.0 = kit.ground_paint.clone();
            at.rotation = Quat::from_rotation_y(stripe.yaw);
        }
    }
}

/// Starts the cheering when a garden is finished: confetti over the garden, a running clock
/// for the hops and the delayed stars.
pub fn celebrate(
    mut commands: Commands,
    garden: Res<Garden>,
    art: Res<Effects>,
    kit: Res<Kit>,
    time: Res<Time>,
    processions: Query<Entity, With<Procession>>,
    mut celebration: ResMut<Celebration>,
) {
    if celebration.level != Some(garden.level) {
        celebration.since = None;
        celebration.level = Some(garden.level);
    }
    match (garden.finished, celebration.since) {
        (true, None) => {
            celebration.since = Some(0.);
            celebration.walks = [Vec::new(), Vec::new()];
            // Play at the anchor supplied by the garden model.
            let level = garden.level();
            if let Some((anchor, film)) = kit.finale(level) {
                commands.spawn((
                    LevelPiece,
                    Procession,
                    WorldAssetRoot(film.scene.clone()),
                    Transform::from_xyz(anchor.x, 0., anchor.y),
                ));
            }
            if let Some(picnic) = level.feast.or(level.mayfest).or(level.picnic) {
                for (kind, seat) in PICNIC_SEATS {
                    let mut path = garden.route_to(kind, picnic + seat);
                    path.push(garden.animals[kind.index()].pos);
                    path.reverse();
                    celebration.walks[kind.index()] = path;
                }
            }
            for i in 0..48 {
                let angle = i as f32 * 2.399;
                let from = garden.animals[i % 2].pos;
                let paint = art.confetti[i % art.confetti.len()].clone();
                commands.spawn((
                    Clipping {
                        velocity: Vec3::new(
                            angle.cos() * 1.6,
                            3.2 + (i % 5) as f32 * 0.35,
                            angle.sin() * 1.6,
                        ),
                        gravity: 4.6,
                        life: 1.6,
                    },
                    NotShadowCaster,
                    Mesh3d(art.chip.clone()),
                    MeshMaterial3d(paint),
                    Transform::from_xyz(from.x, 0.6, from.y).with_scale(Vec3::new(1.2, 0.4, 0.9)),
                ));
            }
        }
        (true, Some(since)) => celebration.since = Some(since + time.delta_secs()),
        (false, Some(_)) => {
            celebration.since = None;
            // Starting over clears the previous finish scene.
            for entity in &processions {
                commands.entity(entity).despawn();
            }
        }
        (false, None) => {}
    }
}

/// Height of a bale's roll axis above the ground.
const BALE_AXLE: f32 = 0.55;

/// A bale lying at `pos`, its roll axis turned by `yaw`, rolled by `roll` around that axis.
fn bale_pose(pos: Vec2, yaw: f32, roll: f32) -> Transform {
    let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(roll);
    let axle = Vec3::new(pos.x, BALE_AXLE, pos.y);
    Transform::from_translation(axle + turn * Vec3::new(0., -BALE_AXLE, 0.)).with_rotation(turn)
}

/// A snowball of a bale's size, rolling about its middle.
fn ball_pose(pos: Vec2, yaw: f32, roll: f32) -> Transform {
    Transform::from_xyz(pos.x, BALE_AXLE, pos.y)
        .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(roll))
}

/// The first flakes before a snowfall: they drift down all over the pasture.
pub fn snow_flurry(
    mut commands: Commands,
    garden: Res<Garden>,
    art: Res<Effects>,
    time: Res<Time>,
    mut count: Local<u32>,
    mut remainder: Local<f32>,
) {
    if garden.paused || garden.finished || !garden.snow_soon() {
        return;
    }
    let half = garden.level().half;
    *remainder += time.delta_secs().min(0.25) * 92.;
    let flakes = remainder.floor() as u32;
    *remainder -= flakes as f32;
    for _ in 0..flakes {
        *count = count.wrapping_add(1);
        // A cheap scatter that needs no random numbers.
        let spread = |salt: f32| (*count as f32 * salt).sin() * 43758.547;
        let (x, z) = (spread(12.9898).fract(), spread(78.233).fract());
        commands.spawn((
            Clipping {
                velocity: Vec3::new(0.45 + 0.32 * z, -1.32 - 0.36 * x.abs(), 0.16 * x),
                gravity: 0.18,
                life: 2.4,
            },
            NotShadowCaster,
            Mesh3d(art.chip.clone()),
            MeshMaterial3d(art.snow.clone()),
            LevelPiece,
            Transform::from_xyz(x * half.x, 3.4 + 0.55 * z, z * half.y)
                .with_scale(Vec3::new(0.61, 0.26, 0.66) * (1. + 0.37 * x)),
        ));
    }
}

/// Bales roll to where the rules put them, turning about their axis as they go.
pub fn roll_bales(
    garden: Res<Garden>,
    time: Res<Time>,
    mut bales: Query<(&mut BalePiece, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.06);
    for (mut bale, mut t) in &mut bales {
        let Some(&target) = garden.bales.get(bale.index) else {
            continue;
        };
        let offset = target - bale.shown;
        if offset.length() < 1e-4 {
            continue;
        }
        let step = offset.clamp_length_max(2.2 * dt);
        // The roll axis lies across the way it rolls.
        bale.yaw = if step.x.abs() > step.y.abs() {
            std::f32::consts::FRAC_PI_2
        } else {
            0.
        };
        let forward = Quat::from_rotation_y(bale.yaw) * Vec3::Z;
        bale.roll += Vec2::new(forward.x, forward.z).dot(step) / BALE_AXLE;
        bale.shown += step;
        *t = if bale.ball {
            ball_pose(bale.shown, bale.yaw, bale.roll)
        } else {
            bale_pose(bale.shown, bale.yaw, bale.roll)
        };
    }
}

/// Play the graph belonging to the finish scene when its animated objects appear.
pub fn start_procession(
    mut commands: Commands,
    kit: Res<Kit>,
    garden: Res<Garden>,
    mut players: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
) {
    let Some((_, film)) = kit.finale(garden.level()) else {
        return;
    };
    for (entity, mut player) in &mut players {
        commands
            .entity(entity)
            .insert(AnimationGraphHandle(film.graph.clone()));
        player.play(film.clip);
    }
}

const GULLS_PER_FLOCK: usize = 5;

/// How full the creeks look: rising just before high water, draining just after it.
fn creek_water(garden: &Garden) -> f32 {
    let Some(tide) = garden.level().tide else {
        return 0.;
    };
    let t = garden.time.rem_euclid(tide.period);
    let start = tide.period - tide.high;
    if t >= start {
        1.
    } else if t < 0.6 {
        1. - smooth(t / 0.6)
    } else {
        smooth((t - (start - 0.8)) / 0.8)
    }
}

/// Creeks rise and fall with the tide; a koog runs dry once the sluice is open.
pub fn move_water(
    garden: Res<Garden>,
    celebration: Res<Celebration>,
    mut opened: Local<Option<(usize, f32)>>,
    mut water: Query<(&mut Water, &mut Transform, &mut Visibility), Without<SluiceGate>>,
    mut gates: Query<&mut Transform, With<SluiceGate>>,
) {
    let now = garden.time + celebration.since.unwrap_or(0.);
    if !garden.drained || opened.is_some_and(|(level, at)| level != garden.level || at > now) {
        *opened = None;
    }
    let remaining = if garden.drained {
        let (_, start) = opened.get_or_insert((garden.level, now));
        (1. - (now - *start) / 2.).clamp(0., 1.)
    } else {
        1.
    };
    // A finished garden has no high water (`Garden::high_tide`): the creeks drain in a second.
    let creek = if garden.finished {
        creek_water(&garden) * (1. - smooth(celebration.since.unwrap_or(0.)))
    } else {
        creek_water(&garden)
    };
    for (mut sheet, mut transform, mut visible) in &mut water {
        let (fill, depth) = match sheet.kind {
            WaterKind::Creek => (creek, 0.07),
            WaterKind::Koog => (remaining, 0.08),
        };
        let wet = sheet.extent(fill, garden.level().sluice);
        let height = 0.012 + fill * depth;
        transform.translation = Vec3::new(wet.pos.x, height / 2., wet.pos.y);
        transform.scale =
            Vec3::new(2. * wet.half.x, height, 2. * wet.half.y).max(Vec3::splat(0.001));
        sheet.wet = (fill > 0.02).then_some(wet);
        visible.set_if_neq(if sheet.wet.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for mut gate in &mut gates {
        gate.translation.y = (1. - remaining) * 1.12;
    }
}

/// Gulls sit in a loose ring on their spot, bobbing, and fly in an arc to the next one.
pub fn fly_gulls(
    garden: Res<Garden>,
    kit: Res<Kit>,
    mut gulls: Query<(&Gull, &mut Transform, &mut Mesh3d)>,
) {
    let spots = &garden.level().gulls;
    for (gull, mut t, mut mesh) in &mut gulls {
        let Some(flock) = garden.gulls.get(gull.flock) else {
            continue;
        };
        let to = spots[flock.spot].spot.pos;
        let total = (flock.from.distance(to) / 7.).max(1.2);
        let progress = if flock.flight > 0. {
            1. - flock.flight / total
        } else {
            1.
        };
        let angle = gull.bird as f32 * 2.4 + gull.flock as f32;
        let ring = Vec2::from_angle(angle) * (0.45 + 0.3 * (gull.bird % 2) as f32);
        let pos = flock.from.lerp(to, smooth(progress)) + ring;
        let flying = flock.flight > 0.;
        mesh.set_if_neq(Mesh3d(kit.gulls[usize::from(flying)].clone()));
        let flap = (garden.time * 7. + angle).sin();
        let lift = (std::f32::consts::PI * progress).sin() * 2.5;
        t.translation = Vec3::new(
            pos.x,
            0.028 + lift + if flying { 0.04 * flap } else { 0. },
            pos.y,
        );
        let heading = if flock.flight > 0. {
            (to - flock.from).normalize_or(Vec2::Y)
        } else {
            Vec2::from_angle(angle + 1.2)
        };
        t.rotation = Quat::from_rotation_y(heading.x.atan2(heading.y))
            * Quat::from_rotation_z(if flying { flap * 0.14 } else { 0. });
    }
}

/// Once most of the lawn is mown, the tufts still standing glow golden like the ears of tall
/// grass, with a slow pulse, so the last ones are easy to find.
pub fn light_leftovers(
    garden: Res<Garden>,
    time: Res<Time>,
    kit: Res<Kit>,
    mut materials: ResMut<Assets<GrassMaterial>>,
    mut tufts: Query<(&Tuft, &mut MeshMaterial3d<GrassMaterial>)>,
) {
    let glowing = !garden.finished && garden.percent() >= LEFTOVER_PERCENT;
    for (tuft, mut paint) in &mut tufts {
        let Some(cell) = garden.cells.get(tuft.index) else {
            continue;
        };
        let wanted = if glowing && !cell.cut() {
            &kit.glow_paint
        } else {
            &kit.grass_paint
        };
        if paint.0 != *wanted {
            paint.0 = wanted.clone();
        }
    }
    if glowing && let Some(mut glow) = materials.get_mut(&kit.glow_paint) {
        // The vertex colours are multiplied: lift red, keep green, drop blue for gold.
        let k = 0.8 + 0.2 * (time.elapsed_secs() * 3.).sin();
        glow.base.base_color = Color::linear_rgb(1. + 1.8 * k, 1. + 0.9 * k, 1. - 0.85 * k);
    }
}

/// Cows plod along their rounds and trot with a livelier bob when the goat scares them.
pub fn move_cows(
    garden: Res<Garden>,
    time: Res<Time>,
    mut cows: Query<(
        &mut CowPiece,
        &mut Transform,
        &mut MeshMorphWeights,
        &mut Visibility,
    )>,
) {
    let dt = time.delta_secs().min(0.06);
    for (mut piece, mut t, mut morphs, mut visible) in &mut cows {
        let Some(cow) = garden.cows.get(piece.index) else {
            continue;
        };
        // In the stall, out of sight; at the Almabtrieb the festive cows take over.
        let parade = garden.finished && garden.level().gate.is_some();
        visible.set_if_neq(if cow.stabled || parade {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        let distance = t.translation.xz().distance(cow.pos);
        piece.stride += distance.min(0.45) * 4.9;
        let pace = (cow.speed / 1.1).clamp(0., 1.);
        let step = piece.stride.sin() * pace;
        t.translation = Vec3::new(cow.pos.x, 0.02 + 0.043 * step.abs(), cow.pos.y);
        if garden.paused {
            continue;
        }
        let graze = if cow.scared > 0. {
            0.
        } else {
            (1. - pace) * (0.88 + 0.09 * (garden.time * 3. + piece.index as f32).sin())
        };
        pose_animal(&mut morphs, false, step, graze, 0., 0., dt);
        let rotation = Quat::from_rotation_y(cow.facing.x.atan2(cow.facing.y))
            * Quat::from_rotation_z(0.027 * step);
        t.rotation = t.rotation.slerp(rotation, 1. - (-dt * 10.).exp());
    }
}

impl Celebration {
    fn crew_pose(&self, kind: Kind, animal: &crate::garden::Animal) -> (Vec2, Vec2, f32) {
        let Some(since) = self.since else {
            return (animal.pos, animal.facing, (animal.speed / 4.).clamp(0., 1.));
        };
        let path = &self.walks[kind.index()];
        let distance: f32 = path.windows(2).map(|p| p[0].distance(p[1])).sum();
        let progress = smooth((since - 0.18) / 3.15);
        if progress < 1. {
            let mut left = distance * progress;
            for pair in path.windows(2) {
                let step = pair[1] - pair[0];
                let length = step.length();
                if left < length {
                    let dir = step / length;
                    return (pair[0] + left * dir, dir, 1.);
                }
                left -= length;
            }
        }
        let facing = match kind {
            Kind::Sheep => Vec2::new(0.5, 0.87),
            Kind::Goat => Vec2::new(-0.49, 0.87),
        };
        (path.last().copied().unwrap_or(animal.pos), facing, 0.)
    }
}

/// Where the camera looks and how far it is zoomed out. On pastures bigger than the screen it
/// follows the selected animal and stops at the fence; the village gardens fit and stay still.
#[derive(Resource, Default)]
pub struct CameraRig {
    focus: Vec2,
    zoom: f32,
    level: Option<usize>,
}

/// The camera's position relative to the spot it looks at.
const CAMERA_OFFSET: Vec3 = Vec3::new(1.7, 19.6, 17.7);
/// Ground the camera shows beyond the fence: at the sides, and behind and in front of the
/// pasture, where the bars cover part of it.
const RIM: Vec2 = Vec2::new(1.6, 1.6);
/// How quickly the camera catches up, per second.
const FOLLOW_RATE: f32 = 4.;
/// Room around both animals in co-op, so neither walks along the screen edge.
const COOP_ROOM: Vec2 = Vec2::new(8., 6.);
/// Orthographic scale of the picnic close-up.
const PICNIC_SCALE: f32 = 0.285;

/// The camera looking at a spot of the pasture. Slightly behind the middle, so the pasture sits
/// between the bars.
fn camera_view(focus: Vec2) -> Transform {
    let look = Vec3::new(focus.x, 0.2, focus.y - 0.3);
    Transform::from_translation(look + CAMERA_OFFSET).looking_at(look, Vec3::Y)
}

/// Ground metres the camera sees at zoom 1: across, and in depth along the tilted view.
fn footprint(projection: &Projection) -> Vec2 {
    let tilt = CAMERA_OFFSET.y / CAMERA_OFFSET.length();
    match projection {
        Projection::Orthographic(o) if o.area.width() > 0. && o.scale > 0. => {
            Vec2::new(o.area.width(), o.area.height() / tilt) / o.scale
        }
        _ => Vec2::new(25.7, 16. / tilt),
    }
}

/// Where the camera should look and how far out: on the followed animal, on both in co-op, or
/// on the whole pasture for the overview. `view` is the ground seen at zoom 1.
pub fn camera_goal(
    half: Vec2,
    animals: [Vec2; 2],
    follow: Option<Kind>,
    overview: bool,
    view: Vec2,
) -> (Vec2, f32) {
    let whole = ((half + RIM) * 2. / view).max_element().max(1.);
    let (focus, zoom) = match follow {
        _ if overview => (Vec2::ZERO, whole),
        Some(kind) => (animals[kind.index()], 1.),
        None => {
            let [a, b] = animals;
            let need = ((a - b).abs() + COOP_ROOM) / view;
            ((a + b) / 2., need.max_element().clamp(1., whole))
        }
    };
    let room = (half + RIM - view * zoom / 2.).max(Vec2::ZERO);
    (focus.clamp(-room, room), zoom)
}

/// Moves the rig smoothly towards its goal. Q or LB held shows the whole pasture.
#[allow(clippy::too_many_arguments)]
pub fn follow_camera(
    garden: Res<Garden>,
    screen: Res<State<crate::menu::Screen>>,
    online: Res<crate::online::Online>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    projection: Single<&Projection, With<Camera3d>>,
    time: Res<Time>,
    mut rig: ResMut<CameraRig>,
) {
    let overview = *screen.get() == crate::menu::Screen::Playing
        && !garden.finished
        && (keys.pressed(KeyCode::KeyQ)
            || pads.iter().any(|p| p.pressed(GamepadButton::LeftTrigger)));
    // Online each player follows their own animal; local co-op keeps both in view.
    let follow = match online.plays() {
        Some(kind) => Some(kind),
        None if garden.coop => None,
        None => Some(garden.active),
    };
    let animals = [Kind::Sheep, Kind::Goat].map(|kind| garden.animals[kind.index()].pos);
    let (focus, zoom) = camera_goal(
        garden.level().half,
        animals,
        follow,
        overview,
        footprint(&projection),
    );
    if rig.level != Some(garden.level) {
        *rig = CameraRig {
            focus,
            zoom,
            level: Some(garden.level),
        };
        return;
    }
    let catch_up = 1. - (-time.delta_secs() * FOLLOW_RATE).exp();
    rig.focus = rig.focus.lerp(focus, catch_up);
    rig.zoom += (zoom - rig.zoom) * catch_up;
}

/// Frame the animals during play, then glide to the picnic, parade or departing boat.
pub fn picnic_camera(
    garden: Res<Garden>,
    screen: Res<State<crate::menu::Screen>>,
    celebration: Res<Celebration>,
    rig: Res<CameraRig>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    let (transform, projection) = &mut *camera;
    let normal = camera_view(rig.focus);
    let since = celebration.since.unwrap_or(0.);
    let level = garden.level();
    let sailing = smooth((since - 0.15) / DEPARTURE_SECONDS);
    let wharf = level
        .quay
        .map(|q| q + Vec2::new(1.1 + 6.3 * sailing, 1.8 + 4.4 * sailing * sailing));
    let lake = level.raft.map(|p| {
        let travel = smooth((since - 2.67) / 6.33);
        p + Vec2::new(3.2 * travel, -3.98 - 4.37 * travel)
    });
    let spot = wharf
        .or(lake)
        .or(level.mayfest)
        .or(level.feast)
        .or(level.picnic)
        .or(level.gate.map(|g| g + Vec2::new(1.65, -3.)));
    let blend =
        if *screen.get() == crate::menu::Screen::Playing && garden.finished && spot.is_some() {
            smooth((since - 0.45) / 2.55)
        } else {
            0.
        };
    let p = spot.unwrap_or_default();
    let close_scale = if level.mayfest.is_some() {
        0.43
    } else if level.feast.is_some() || lake.is_some() {
        0.34
    } else if level.picnic.is_some() {
        PICNIC_SCALE
    } else {
        0.5
    };
    let target = if level.mayfest.is_some() || lake.is_some() {
        Vec3::new(p.x, 1.15, p.y)
    } else if level.feast.is_some() {
        Vec3::new(p.x, 1.26, p.y - 0.45)
    } else {
        Vec3::new(p.x - 1.65, 0.42, p.y - 0.2)
    };
    let close =
        Transform::from_translation(target + Vec3::new(1.3, 5.3, 7.8)).looking_at(target, Vec3::Y);
    let view = Transform::from_translation(normal.translation.lerp(close.translation, blend))
        .with_rotation(normal.rotation.slerp(close.rotation, blend));
    transform.set_if_neq(view);
    let zoom = rig.zoom.max(0.1);
    let scale = zoom + (close_scale - zoom) * blend;
    if matches!(&**projection, Projection::Orthographic(o) if o.scale != scale)
        && let Projection::Orthographic(o) = projection.as_mut()
    {
        o.scale = scale;
    }
}

pub fn welcome_guests(
    garden: Res<Garden>,
    celebration: Res<Celebration>,
    mut pieces: Query<(&PicnicPiece, &mut Transform, &mut Visibility)>,
) {
    let Some(p) = garden.level().picnic else {
        return;
    };
    for (piece, mut transform, mut visible) in &mut pieces {
        let Some(since) = celebration.since else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        let Some(i) = piece.guest else {
            // The cloth unfolds before its guests arrive.
            let spread = smooth(since / 0.5).max(0.01);
            transform.scale = Vec3::new(spread, spread, spread);
            visible.set_if_neq(Visibility::Inherited);
            continue;
        };
        let elapsed = since - (0.42 + i as f32 * 0.32);
        if elapsed < 0. {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        }
        visible.set_if_neq(Visibility::Inherited);
        let seat = [
            Vec2::new(-0.98, 0.52),
            Vec2::new(0.08, 0.98),
            Vec2::new(1., 0.48),
        ][i];
        let to = p + seat;
        let edge = garden.level().half.y;
        let from = Vec2::new(to.x + [-2.4, -0.5, 2.6][i], edge + 3.1);
        let walk = smooth(elapsed / 2.35);
        let at = from.lerp(to, walk);
        let hop = (elapsed * [12., 16., 9.][i]).sin().abs() * (1. - walk) * [0.23, 0.07, 0.116][i];
        let fence = 1. - ((at.y - (edge + 0.32)) / 0.90).abs().min(1.);
        let ground = -1.06 + 1.11 * smooth((edge + 1.3 - at.y) / 0.88);
        transform.translation = Vec3::new(at.x, ground + hop + smooth(fence) * 0.66, at.y);
        let greeting = smooth((elapsed - 2.15) / 0.65);
        let towards_camera = Vec2::new([0.57, 0.24, -0.52][i], 0.86);
        let dir = (to - from)
            .normalize()
            .lerp(-seat.normalize(), walk)
            .lerp(towards_camera, greeting);
        transform.translation.y +=
            greeting * (0.5 + 0.5 * (elapsed * 5.2).sin()) * [0.042, 0.012, 0.025][i];
        let waddle = (elapsed * 10.).sin() * 0.085 * (1. - walk);
        transform.rotation =
            Quat::from_rotation_y(dir.x.atan2(dir.y)) * Quat::from_rotation_z(waddle);
    }
}

pub fn spray_jets(
    garden: Res<Garden>,
    mut jets: Query<(&WaterJets, &mut Transform, &mut Visibility)>,
) {
    for (jets, mut transform, mut visibility) in &mut jets {
        let on = !garden.finished && garden.spray(jets.0) == Spray::On;
        visibility.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if on {
            transform.rotation = Quat::from_rotation_y(garden.time * 2.7 + jets.0 as f32);
        }
    }
}

pub fn scatter(commands: &mut Commands, art: &Effects, base: Vec3, chip: Chip) {
    let (mesh, paint, scale) = match chip {
        Chip::Grass => (&art.blade, &art.pigment, Vec3::ONE),
        Chip::Snow => (&art.chip, &art.snow, Vec3::splat(0.9)),
        Chip::Weed(kind) => {
            let index = match kind {
                WeedKind::Bramble => 0,
                WeedKind::Scrub => 1,
                WeedKind::Thistle => 2,
                WeedKind::Dandelion => 4,
                WeedKind::Seaweed => 3,
            };
            (&art.browse[index], &art.pigment, Vec3::ONE)
        }
        Chip::Thorn => (&art.browse[5], &art.pigment, Vec3::ONE),
        Chip::Blossom(i) => (&art.blossom_clippings[i], &art.pigment, Vec3::ONE),
    };
    let (count, height, gravity, life) = match chip {
        Chip::Grass => (3, 0.21, 3.9, 0.37),
        Chip::Blossom(_) => (4, 0.39, 3.8, 0.68),
        Chip::Weed(WeedKind::Bramble) => (3, 0.61, 6., 0.58),
        Chip::Weed(WeedKind::Thistle) => (4, 0.66, 1.6, 0.90),
        Chip::Weed(WeedKind::Scrub) => (3, 0.32, 3.8, 0.51),
        Chip::Weed(WeedKind::Seaweed) => (3, 0.08, 5.6, 0.39),
        _ => (5, 0.26, 4.6, 0.42),
    };
    for i in 0..count {
        let angle = i as f32 * 2.4 + base.x;
        let velocity = Vec3::new(angle.cos() * 0.9, 1.1 + i as f32 * 0.13, angle.sin() * 0.9);
        commands.spawn((
            Clipping {
                velocity: if matches!(chip, Chip::Grass) {
                    velocity * 0.65
                } else {
                    velocity
                },
                gravity,
                life,
            },
            LevelPiece,
            NotShadowCaster,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(paint.clone()),
            Transform::from_translation(base + Vec3::Y * height)
                .with_rotation(Quat::from_rotation_y(angle))
                .with_scale(scale),
        ));
    }
}

pub fn clippings(
    mut commands: Commands,
    time: Res<Time>,
    garden: Res<Garden>,
    mut bits: Query<(Entity, &mut Clipping, &mut Transform)>,
) {
    if garden.paused {
        return;
    }
    let dt = time.delta_secs();
    for (entity, mut c, mut t) in &mut bits {
        c.life -= dt;
        if c.life <= 0. {
            commands.entity(entity).despawn();
            continue;
        }
        t.translation += c.velocity * dt;
        c.velocity.y -= c.gravity * dt;
        t.rotate_z(6. * dt);
        if c.life < 0.13 {
            t.scale *= c.life / (c.life + dt).min(0.13);
        }
    }
}

/// The animated glTF candle cores carry the ignition timing, including their first flicker.
#[derive(Component)]
pub struct Candle;

pub fn attach_candles(mut commands: Commands, new_names: Query<(Entity, &Name), Added<Name>>) {
    for (entity, name) in &new_names {
        if name.starts_with("Lantern ") && name.ends_with("| light") {
            commands.entity(entity).insert((
                Candle,
                PointLight {
                    color: Color::srgb_u8(255, 188, 105),
                    intensity: 0.,
                    range: 5.2,
                    ..default()
                },
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::HALF;

    const VIEW: Vec2 = Vec2::new(28.4, 21.6);
    const ALM: Vec2 = Vec2::new(20., 12.);

    #[test]
    fn a_browsed_plant_loses_its_tips_before_its_stems() {
        assert_eq!(browse_weights(1.), [0., 0., 0.]);
        let [tips, shoots, stems] = browse_weights(0.5);
        assert_eq!((tips, stems), (1., 0.));
        assert!(shoots > 0. && shoots < 1.);
        assert_eq!(browse_weights(0.), [1., 1., 1.]);
    }

    #[test]
    fn draining_meadow_retreats_towards_the_sluice() {
        let body = Rect {
            pos: Vec2::new(5., 0.),
            half: Vec2::new(7., 6.),
        };
        let water = Water {
            body,
            kind: WaterKind::Koog,
            wet: Some(body),
        };
        let sluice = Some(Vec2::new(-8., -3.));
        assert_eq!(water.extent(1., sluice), body);
        let quarter = water.extent(0.25, sluice);
        assert_eq!(quarter.half, body.half * 0.5);
        assert_eq!(quarter.pos, Vec2::new(1.5, -1.5));
        assert_eq!(water.extent(0., sluice).pos, Vec2::new(-2., -3.));
    }

    #[test]
    fn village_gardens_keep_the_camera_still() {
        for at in [Vec2::new(-9., -5.), Vec2::new(9., 5.), Vec2::ZERO] {
            for follow in [Some(Kind::Sheep), Some(Kind::Goat), None] {
                assert_eq!(
                    camera_goal(HALF, [at, -at], follow, false, VIEW),
                    (Vec2::ZERO, 1.)
                );
            }
            assert_eq!(
                camera_goal(HALF, [at, at], None, true, VIEW),
                (Vec2::ZERO, 1.)
            );
        }
    }

    #[test]
    fn the_camera_follows_on_big_pastures_and_stops_at_the_fence() {
        let sheep = Vec2::new(2., 1.);
        let goat = Vec2::new(-19., 11.);
        let (focus, zoom) = camera_goal(ALM, [sheep, goat], Some(Kind::Sheep), false, VIEW);
        assert_eq!((focus, zoom), (sheep, 1.));
        let (focus, _) = camera_goal(ALM, [sheep, goat], Some(Kind::Goat), false, VIEW);
        // The fence plus its rim ends right at the screen edge.
        assert!((focus.x - (-(ALM.x + RIM.x) + VIEW.x / 2.)).abs() < 1e-4);
        assert!((focus.y - (ALM.y + RIM.y - VIEW.y / 2.)).abs() < 1e-4);
    }

    #[test]
    fn overview_and_coop_show_what_is_needed() {
        let (focus, zoom) = camera_goal(ALM, [Vec2::ZERO; 2], Some(Kind::Sheep), true, VIEW);
        assert_eq!(focus, Vec2::ZERO);
        let seen = VIEW * zoom;
        assert!(seen.x >= 2. * (ALM.x + RIM.x) - 1e-3 && seen.y >= 2. * (ALM.y + RIM.y) - 1e-3);
        // Close together the camera stays at zoom 1, far apart it zooms out up to the overview.
        let near = [Vec2::new(3., 0.), Vec2::new(5., 2.)];
        assert_eq!(
            camera_goal(ALM, near, None, false, VIEW),
            (Vec2::new(4., 1.), 1.)
        );
        let far = [Vec2::new(-19., -11.), Vec2::new(19., 11.)];
        assert_eq!(camera_goal(ALM, far, None, false, VIEW).1, zoom);
        let apart = [Vec2::new(-10., 0.), Vec2::new(14., 0.)];
        let (focus, coop) = camera_goal(ALM, apart, None, false, VIEW);
        assert!(coop > 1. && coop < zoom);
        for animal in apart {
            assert!((animal - focus).abs().x <= VIEW.x * coop / 2.);
        }
    }
}
