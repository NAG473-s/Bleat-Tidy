//! The gardens. Where the walls, obstacles, beds, weeds, sprinklers and start points are comes
//! from each garden's Blender file, as markers (see layout.rs). This file only adds what is
//! easier to say in code: the name, the goal, the par time and the tips.
//!
//! The Blender scenery and the individually drawn plants share these measurements.

use crate::layout::{self, Layout};
use bevy::{asset::io::file::FileAssetReader, math::Vec2};
use std::sync::OnceLock;

/// Every garden has the orchard's size, so the camera and the HUD fit all of them.
pub const HALF: Vec2 = Vec2::new(9.68, 5.47);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    pub pos: Vec2,
    pub r: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub pos: Vec2,
    pub half: Vec2,
}

impl Circle {
    pub fn contains(&self, p: Vec2) -> bool {
        self.depth(p) > 0.
    }

    /// How far `p` is inside, negative outside.
    pub fn depth(&self, p: Vec2) -> f32 {
        self.r - p.distance(self.pos)
    }
}

impl Rect {
    pub fn contains(&self, p: Vec2) -> bool {
        self.depth(p) > 0.
    }

    /// How far `p` is from the nearest edge, negative outside.
    pub fn depth(&self, p: Vec2) -> f32 {
        let d = self.half - (p - self.pos).abs();
        d.x.min(d.y)
    }

    pub fn grown(&self, by: f32) -> Rect {
        Rect {
            pos: self.pos,
            half: self.half + by,
        }
    }
}

/// A low stone wall. The goat can jump it, except where the gap is. The gap opens once the
/// brambles in it are eaten.
#[derive(Clone, Debug, PartialEq)]
pub struct Wall {
    pub body: Rect,
    pub gap: Option<Rect>,
    /// The goat can jump it. Walls can, streams only where marked.
    pub jumpable: bool,
    /// A stream instead of stones: drawn as water, its gap as a footbridge.
    pub water: bool,
    /// A creek on the coast: water only at high tide, dry mud at low tide.
    pub tidal: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeedKind {
    /// Grows in a wall gap and closes it for both animals.
    Bramble,
    /// Mountain pine scrub on a footbridge: a bramble in Alm dress.
    Scrub,
    /// A prickly patch that stops the sheep. The goat walks in and eats it.
    Thistle,
    /// Seaweed washed up on the shore: a thistle in coast dress.
    Seaweed,
    /// A dandelion clock: a small thistle that sows new ones on the seed spots around it.
    Dandelion,
}

impl WeedKind {
    /// A patch the sheep can't walk into, rather than a plug in a gap.
    pub fn stops_sheep(self) -> bool {
        matches!(
            self,
            WeedKind::Thistle | WeedKind::Seaweed | WeedKind::Dandelion
        )
    }
}

/// Ebb and flow: every `period` seconds the water stands high for the last `high` seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tide {
    pub period: f32,
    pub high: f32,
}

/// Where a flock of gulls can sit, and whether one sits there at the start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GullSpot {
    pub spot: Circle,
    pub taken: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Weed {
    pub kind: WeedKind,
    pub spot: Circle,
    /// The goat eats it from this close.
    pub reach: f32,
    /// Seconds of chewing until it is gone.
    pub chew: f32,
    /// A seed spot: nothing stands here until a dandelion sows it.
    pub seed: bool,
}

/// April showers: every `period` seconds it rains for the last `shower` seconds. When the rain
/// stops, the unmown grass of the lush areas has shot up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rain {
    pub period: f32,
    pub shower: f32,
}

/// A fenced pen that only lambs get into, through the creep. The sheep sends them in there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pen {
    pub area: Rect,
    pub creep: Vec2,
}

/// A cherry tree the goat shakes once: `count` cherries fall up to `throw` metres from its trunk.
/// The trunk is `Level::trees[tree]`, solid like any tree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CherryTree {
    pub tree: usize,
    pub count: u8,
    pub throw: f32,
}

/// A rose bush, `Level::trees[tree]`, ringed by a seam of thorny grass `seam` metres wide that
/// only the goat trims.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rose {
    pub tree: usize,
    pub seam: f32,
}

/// A gate in a hedge. It stands open while an animal or a bale weighs down one of its plates,
/// or while an animal stands in the opening. `out` points out of the room it closes: walking
/// that way it always lets an animal through.
#[derive(Clone, Debug, PartialEq)]
pub struct SwingGate {
    pub opening: Rect,
    pub out: Vec2,
    pub plates: Vec<Circle>,
    /// The leaf hangs at the right end, seen from inside. Only the look.
    pub hinge_right: bool,
}

/// A seesaw across a low hedge. The goat jumping onto one end sends a sheep standing on the
/// other end flying `reach` metres past the goat's end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seesaw {
    pub pivot: Vec2,
    /// Unit vector along the plank.
    pub axis: Vec2,
    pub half_long: f32,
    pub reach: f32,
}

impl Seesaw {
    /// Both ends of the plank.
    pub fn ends(&self) -> [Vec2; 2] {
        [
            self.pivot - self.axis * self.half_long,
            self.pivot + self.axis * self.half_long,
        ]
    }
}

/// Where a cow starts, which way it looks, and the round it walks. Without a round it stays at
/// its spot, like the cow at the trough.
#[derive(Clone, Debug, PartialEq)]
pub struct CowPath {
    pub start: Vec2,
    pub facing: Vec2,
    pub round: Vec<Vec2>,
}

/// Föhn: every `period` seconds a gust blows along `dir` for the last `gust` seconds of the
/// period and drives the animals `strength` metres per second (the goat less).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wind {
    pub dir: Vec2,
    pub period: f32,
    pub gust: f32,
    pub strength: f32,
}

/// Wets its circle for `on` seconds of every `period`. The sheep keeps out while it runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Sprinkler {
    pub spot: Circle,
    pub period: f32,
    pub on: f32,
    pub phase: f32,
}

#[derive(Clone, Copy, Default)]
pub enum Look {
    /// A finished Blender model of the whole garden.
    Model(&'static str),
    /// Drawn from simple shapes until the model is made.
    #[default]
    Shapes,
}

/// The regions of the game. Each has its own page on the garden map.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum World {
    #[default]
    Village,
    Alm,
    Kueste,
    Winter,
    Fruehling,
    Sommer,
}

impl World {
    pub const ALL: [World; 6] = [
        World::Village,
        World::Alm,
        World::Kueste,
        World::Winter,
        World::Fruehling,
        World::Sommer,
    ];

    pub fn name(self) -> &'static str {
        match self {
            World::Village => "Dorf",
            World::Alm => "Alm",
            World::Kueste => "Küste",
            World::Winter => "Winter",
            World::Fruehling => "Frühling",
            World::Sommer => "Sommer",
        }
    }

    /// The gardens of this world, in playing order.
    pub fn gardens(self) -> Vec<usize> {
        (0..GARDENS.len())
            .filter(|&i| GARDENS[i].world == self)
            .collect()
    }

    /// The world a garden belongs to.
    pub fn of(garden: usize) -> World {
        GARDENS[garden].world
    }

    /// The next page to the left or right, staying on the first or last.
    pub fn beside(self, right: bool) -> World {
        let i = World::ALL.iter().position(|w| *w == self).unwrap_or(0);
        let j = if right {
            (i + 1).min(World::ALL.len() - 1)
        } else {
            i.saturating_sub(1)
        };
        World::ALL[j]
    }
}

/// What the code says about a garden.
struct Info {
    name: &'static str,
    world: World,
    /// One line for the garden choice: what is new in this garden.
    about: &'static str,
    look: Look,
    /// The layout source under assets/: the garden GLB or a marker-only file for a prototype.
    markers: &'static str,
    goal: usize,
    /// Seconds for the time star. Set from `cargo run --release -- --bot`, see bot.rs.
    par: f32,
    sheep_tip: &'static str,
    goat_tip: &'static str,
}

const GARDENS: [Info; 30] = [
    Info {
        name: "Die Obstwiese",
        world: World::Village,
        about: "Brombeeren in der Mauerlücke",
        look: Look::Model("models/orchard.glb#Mesh0/Primitive0"),
        markers: "models/orchard.glb",
        goal: 80,
        par: 65.,
        sheep_tip: "Halt die Bahn, dann grast du von allein geradeaus.",
        goat_tip: "Knabbere die Brombeeren aus der Mauerlücke. Über die Mauer springst du.",
    },
    Info {
        name: "Der Pfarrgarten",
        world: World::Village,
        about: "Beete, die das Schaf nicht fressen darf",
        look: Look::Model("models/vicarage.glb#Mesh0/Primitive0"),
        markers: "models/vicarage.glb",
        goal: 80,
        par: 60.,
        sheep_tip: "Mähe um die Beete herum, Blumen sind tabu.",
        goat_tip: "Knabbere die Brombeeren aus der Mauerlücke.",
    },
    Info {
        name: "Der Schrebergarten",
        world: World::Village,
        about: "Disteln, die nur die Ziege frisst",
        look: Look::Model("models/allotment.glb#Mesh0/Primitive0"),
        markers: "models/allotment.glb",
        goal: 80,
        par: 75.,
        sheep_tip: "Disteln stechen. Erst muss die Ziege sie fressen.",
        goat_tip: "Friss die Disteln, damit das Schaf durchkommt.",
    },
    Info {
        name: "Der Schlosspark",
        world: World::Village,
        about: "Hohes Gras braucht zwei Bahnen",
        look: Look::Model("models/palace_park.glb#Mesh0/Primitive0"),
        markers: "models/palace_park.glb",
        goal: 80,
        par: 95.,
        sheep_tip: "Hohes Gras braucht zwei Bahnen. Mäh hin und zurück oder bleib kurz stehen.",
        goat_tip: "Friss die Disteln hinter den Hecken.",
    },
    Info {
        name: "Der Vorgarten",
        world: World::Village,
        about: "Rasensprenger verscheuchen das Schaf",
        look: Look::Model("models/front_garden.glb#Mesh0/Primitive0"),
        markers: "models/front_garden.glb",
        goal: 80,
        par: 70.,
        sheep_tip: "Läuft ein Sprenger, flieht das Schaf. Warte ab.",
        goat_tip: "Friss die Disteln am Zaun.",
    },
    Info {
        name: "Die Almwiese",
        world: World::Alm,
        about: "Ein Bach, über den nur ein Steg führt",
        look: Look::Model("models/alm_wiese.glb#Mesh0/Primitive0"),
        markers: "models/alm_wiese.glb",
        goal: 80,
        par: 105.,
        sheep_tip: "Über den Bach kommst du nur auf dem Steg.",
        goat_tip: "Friss die Latschen am Steg. Schmale Stellen im Bach überspringst du.",
    },
    Info {
        name: "Der Kuhweg",
        world: World::Alm,
        about: "Kühe, die den Enzian zertreten",
        look: Look::Model("models/kuhweg.glb#Mesh0/Primitive0"),
        markers: "models/kuhweg.glb",
        goal: 80,
        par: 125.,
        sheep_tip: "Kühe zertreten den Enzian. Halt sie mit der Ziege fern.",
        goat_tip: "Scheuch die Kühe von den Enzianbeeten weg.",
    },
    Info {
        name: "Die Heuwiese",
        world: World::Alm,
        about: "Heuballen, die nur die Ziege schiebt",
        look: Look::Model("models/heuwiese.glb#Mesh0/Primitive0"),
        markers: "models/heuwiese.glb",
        goal: 80,
        par: 175.,
        sheep_tip: "Hohes Gras braucht zwei Bahnen.",
        goat_tip: "Schieb die Heuballen aus den Durchgängen. Pass auf, dass keiner klemmt.",
    },
    Info {
        name: "Der Föhnhang",
        world: World::Alm,
        about: "Föhnböen, die die Tiere davontreiben",
        look: Look::Model("models/foehnhang.glb#Mesh0/Primitive0"),
        markers: "models/foehnhang.glb",
        goal: 80,
        par: 145.,
        sheep_tip: "Der Föhn treibt dich weg. Bleib in der Böe stehen oder mäh im Windschatten.",
        goat_tip: "Friss die Disteln am Hang. Hinter Felsen weht kein Wind.",
    },
    Info {
        name: "Die Gipfelalm",
        world: World::Alm,
        about: "Die Glocke ruft die Kühe in den Stall",
        look: Look::Model("models/gipfelalm.glb#Mesh0/Primitive0"),
        markers: "models/gipfelalm.glb",
        goal: 80,
        par: 230.,
        sheep_tip: "Mäh, wo die Kühe nicht sind, bis die Glocke läutet.",
        goat_tip: "Roll die Heuballen weit aus dem Durchgang. Dann läute die Glocke.",
    },
    Info {
        name: "Der Strand",
        world: World::Kueste,
        about: "Seetang, in den das Schaf nicht tritt",
        look: Look::Model("models/strand.glb#Mesh0/Primitive0"),
        markers: "models/strand.glb",
        goal: 80,
        par: 110.,
        sheep_tip: "Strandhafer hält die Düne. Lass ihn stehen.",
        goat_tip: "Friss den Seetang im Spülsaum. Das Schaf tritt nicht hinein.",
    },
    Info {
        name: "Die Salzwiese",
        world: World::Kueste,
        about: "Priele, die bei Flut volllaufen",
        look: Look::Model("models/salzwiese.glb#Mesh0/Primitive0"),
        markers: "models/salzwiese.glb",
        goal: 80,
        par: 115.,
        sheep_tip: "Bei Ebbe kommst du durch die Priele. Bei Flut warte.",
        goat_tip: "Du springst über die Priele, auch bei Flut.",
    },
    Info {
        name: "Der Seedeich",
        world: World::Kueste,
        about: "Möwen, die die Ziege aufscheucht",
        look: Look::Model("models/seedeich.glb#Mesh0/Primitive0"),
        markers: "models/seedeich.glb",
        goal: 80,
        par: 120.,
        sheep_tip: "Wo Möwen sitzen, kommst du nicht ran. Ruf die Ziege.",
        goat_tip: "Scheuch die Möwen vom Gras, das das Schaf mähen will.",
    },
    Info {
        name: "Der Koog",
        world: World::Kueste,
        about: "Ein Siel, das den Koog trockenlegt",
        look: Look::Model("models/koog.glb#Mesh0/Primitive0"),
        markers: "models/koog.glb",
        goal: 80,
        par: 150.,
        sheep_tip: "Der Koog steht unter Wasser. Mäh erst drumherum.",
        goat_tip: "Öffne das Siel am Deich, dann läuft der Koog leer.",
    },
    Info {
        name: "Die Hallig",
        world: World::Kueste,
        about: "Ebbe, Flut, Möwen und das Siel zusammen",
        look: Look::Model("models/hallig.glb#Mesh0/Primitive0"),
        markers: "models/hallig.glb",
        goal: 80,
        par: 190.,
        sheep_tip: "Quere die Priele bei Ebbe und mäh, wo keine Möwen sitzen.",
        goat_tip: "Öffne das Siel, friss den Seetang, scheuch die Möwen.",
    },
    Info {
        name: "Die Winterweide",
        world: World::Winter,
        about: "Schnee, den die Ziege wegscharrt",
        look: Look::Model("models/winterweide.glb#Mesh0/Primitive0"),
        markers: "models/winterweide.glb",
        goal: 80,
        par: 155.,
        sheep_tip: "Unter dem Schnee kommst du nicht ans Gras. Folge der Ziege.",
        goat_tip: "Scharr den Schnee weg, wo das Schaf mähen soll.",
    },
    Info {
        name: "Der Dorfteich",
        world: World::Winter,
        about: "Eis, auf dem das Schaf rutscht",
        look: Look::Model("models/dorfteich.glb#Mesh0/Primitive0"),
        markers: "models/dorfteich.glb",
        goal: 80,
        par: 170.,
        sheep_tip: "Auf dem Eis rutschst du geradeaus bis ans Ufer. Pass auf, wo du landest.",
        goat_tip: "Du rutschst nicht. Scharr den Schnee rund um den Teich weg.",
    },
    Info {
        name: "Der Tannenhof",
        world: World::Winter,
        about: "Schneefall deckt alles Ungemähte wieder zu",
        look: Look::Model("models/tannenhof.glb#Mesh0/Primitive0"),
        markers: "models/tannenhof.glb",
        goal: 80,
        par: 220.,
        sheep_tip: "Mäh schnell, was frei ist. Bald schneit es wieder.",
        goat_tip: "Scharr nur so viel frei, wie das Schaf schafft. Unter den Tannen bleibt es frei.",
    },
    Info {
        name: "Der Rodelhang",
        world: World::Winter,
        about: "Schneekugeln in den Durchgängen",
        look: Look::Model("models/rodelhang.glb#Mesh0/Primitive0"),
        markers: "models/rodelhang.glb",
        goal: 80,
        par: 200.,
        sheep_tip: "Auf der Eisbahn rutschst du durch. Nimm sie quer.",
        goat_tip: "Roll die Schneekugeln aus den Durchgängen und scharr dahinter frei.",
    },
    Info {
        name: "Der Winterhof",
        world: World::Winter,
        about: "Schnee, Eis, Schneekugel und Schneefall zusammen",
        look: Look::Model("models/winterhof.glb#Mesh0/Primitive0"),
        markers: "models/winterhof.glb",
        goal: 80,
        par: 280.,
        sheep_tip: "Mäh hinter der Ziege her und meide das Eis.",
        goat_tip: "Roll die Schneekugel weg und scharr frei, bevor es wieder schneit.",
    },
    Info {
        name: "Die Löwenzahnwiese",
        world: World::Fruehling,
        about: "Pusteblumen, die sich aussäen",
        look: Look::Model("models/loewenzahnwiese.glb#Mesh0/Primitive0"),
        markers: "models/loewenzahnwiese.glb",
        goal: 80,
        par: 120.,
        sheep_tip: "An den Pusteblumen kommst du nicht vorbei. Ruf die Ziege.",
        goat_tip: "Friss die Pusteblumen, bevor ihre Samen fliegen.",
    },
    Info {
        name: "Die Lämmerweide",
        world: World::Fruehling,
        about: "Lämmer, die mitlaufen und mitmähen",
        look: Look::Model("models/laemmerweide.glb#Mesh0/Primitive0"),
        markers: "models/laemmerweide.glb",
        goal: 80,
        par: 115.,
        sheep_tip: "Hol deine Lämmer. Sie laufen neben dir her und mähen mit.",
        goat_tip: "Friss die Pusteblumen, dann hat die Herde freie Bahn.",
    },
    Info {
        name: "Der Aprilgarten",
        world: World::Fruehling,
        about: "Regenschauer lassen das Gras hochschießen",
        look: Look::Model("models/aprilgarten.glb#Mesh0/Primitive0"),
        markers: "models/aprilgarten.glb",
        goal: 80,
        par: 165.,
        sheep_tip: "Mäh die feuchten Senken, bevor der Schauer vorbei ist. Danach steht das Gras doppelt so hoch.",
        goat_tip: "Friss die Pusteblumen aus den Senken. Hier fliegen keine Samen.",
    },
    Info {
        name: "Der Lämmerpferch",
        world: World::Fruehling,
        about: "Ein Pferch, in den nur die Lämmer passen",
        look: Look::Model("models/laemmerpferch.glb#Mesh0/Primitive0"),
        markers: "models/laemmerpferch.glb",
        goal: 80,
        par: 145.,
        sheep_tip: "In den Pferch passen nur die Lämmer. Bring sie zum Schlupf und hol sie später wieder ab.",
        goat_tip: "Friss die Pusteblumen. In den Pferch kommst auch du nicht.",
    },
    Info {
        name: "Die Maiwiese",
        world: World::Fruehling,
        about: "Lämmer, Pferche, Pusteblumen und Regen zusammen",
        look: Look::Model("models/maiwiese.glb#Mesh0/Primitive0"),
        markers: "models/maiwiese.glb",
        goal: 80,
        par: 190.,
        sheep_tip: "Sammle die Lämmer zuerst, dann die Senken, dann die Pferche.",
        goat_tip: "Friss die Pusteblumen, bevor sie sich aussäen.",
    },
    Info {
        name: "Der Kirschgarten",
        world: World::Sommer,
        about: "Kirschen, die das Schaf breiter mähen lassen",
        look: Look::Model("models/kirschgarten.glb#Mesh0/Primitive0"),
        markers: "models/kirschgarten.glb",
        goal: 80,
        par: 125.,
        sheep_tip: "Friss die Kirschen unter den Bäumen. Dann mähst du eine Weile viel breiter.",
        goat_tip: "Stell dich an einen Kirschbaum und drück deinen Knopf. Dann fallen die Kirschen.",
    },
    Info {
        name: "Der Rosengarten",
        world: World::Sommer,
        about: "Rosensäume, die nur die Ziege schneidet",
        look: Look::Model("models/rosengarten.glb#Mesh0/Primitive0"),
        markers: "models/rosengarten.glb",
        goal: 80,
        par: 135.,
        sheep_tip: "An den Rosen hängen Dornen. Den Saum um die Büsche schneidet die Ziege.",
        goat_tip: "Lauf Runden um die Rosenbüsche. Dabei schneidest du den Saum.",
    },
    Info {
        name: "Die Heckenzimmer",
        world: World::Sommer,
        about: "Pforten, die nur auf der Trittplatte aufgehen",
        look: Look::Model("models/heckenzimmer.glb#Mesh0/Primitive0"),
        markers: "models/heckenzimmer.glb",
        goal: 80,
        par: 200.,
        sheep_tip: "Stell dich auf die Trittplatte, dann geht die Pforte für die Ziege auf. Hinaus kommst du immer allein.",
        goat_tip: "Halt dem Schaf die Pforte auf. Oder schieb den Heuballen auf die Platte.",
    },
    Info {
        name: "Der Spielplatz",
        world: World::Sommer,
        about: "Eine Wippe, die das Schaf über die Hecke schickt",
        look: Look::Model("models/spielplatz.glb#Mesh0/Primitive0"),
        markers: "models/spielplatz.glb",
        goal: 80,
        par: 180.,
        sheep_tip: "Stell dich auf ein Ende der Wippe. Springt die Ziege aufs andere, fliegst du über die Hecke.",
        goat_tip: "Stell dich auf das freie Ende der Wippe und spring, sobald das Schaf auf dem anderen steht.",
    },
    Info {
        name: "Das Seegut",
        world: World::Sommer,
        about: "Kirschen, Rosen, Pforten und Wippe am See",
        look: Look::Model("models/seegut.glb#Mesh0/Primitive0"),
        markers: "models/seegut.glb",
        goal: 80,
        par: 235.,
        sheep_tip: "Über die Hecke kommst du mit der Wippe oder durch den Rosengarten. Nimm die Kirschen mit.",
        goat_tip: "Roll den Heuballen auf die Platte an der Südpforte. Dann bleibt der Rosengarten offen.",
    },
];

pub struct Level {
    pub name: &'static str,
    pub world: World,
    /// Half the width and depth of the pasture, centred on the origin.
    pub half: Vec2,
    pub about: &'static str,
    pub look: Look,
    /// Percent of the lawn to mow before the job is done.
    pub goal: usize,
    /// Seconds for the time star.
    pub par: f32,
    pub sheep_tip: &'static str,
    pub goat_tip: &'static str,
    /// Position and facing of the sheep, then the goat.
    pub spawns: [(Vec2, Vec2); 2],
    pub walls: Vec<Wall>,
    pub water: Vec<crate::water::Patch>,
    /// Solid round things: trunks, fountains, gnomes. Big ones are drawn as trees or fountains.
    pub trees: Vec<Circle>,
    /// Solid square things: benches, sheds, hedges.
    pub blocks: Vec<Rect>,
    /// Blocks measured at the eaves, where an animal's head must stay outside the roof.
    pub roofs: Vec<Rect>,
    /// Decorative beds without grass.
    pub beds: Vec<Circle>,
    /// Flowerbeds the sheep must not eat.
    pub flowers: Vec<Circle>,
    /// No grass here: paths, the picnic blanket.
    pub bare: Vec<Rect>,
    /// Tall grass, which the sheep has to mow twice.
    pub tall: Vec<Rect>,
    pub weeds: Vec<Weed>,
    pub picnic: Option<Vec2>,
    pub sprinklers: Vec<Sprinkler>,
    pub cows: Vec<CowPath>,
    /// Round hay bales where they lie at the start; the goat pushes them.
    pub bales: Vec<Circle>,
    pub wind: Option<Wind>,
    /// The bell post: rung by the goat, it calls the cows home to the `stall`.
    pub bell: Option<Vec2>,
    pub stall: Option<Vec2>,
    /// The gate the Almabtrieb leaves through, the finale instead of a picnic.
    pub gate: Option<Vec2>,
    /// Pier where the shrimp trawler departs after the Hallig.
    pub quay: Option<Vec2>,
    /// Gathering place in front of the decorated winter stable.
    pub feast: Option<Vec2>,
    pub mayfest: Option<Vec2>,
    /// The jetty where the raft casts off after the Seegut.
    pub raft: Option<Vec2>,
    pub tide: Option<Tide>,
    pub gulls: Vec<GullSpot>,
    /// The sluice the goat opens to drain the flooded `koogs`.
    pub sluice: Option<Vec2>,
    pub koogs: Vec<Rect>,
    /// Where snow lies at the start. The goat scrapes it away before the sheep can mow.
    pub snow: Vec<Rect>,
    /// Ice without grass: the sheep slides straight across it.
    pub ice: Vec<Rect>,
    /// Seconds between snowfalls that cover everything unmown again.
    pub snowfall: Option<f32>,
    /// Seconds between the flights of the dandelion seeds.
    pub seeding: Option<f32>,
    /// Where the lambs wait for the sheep.
    pub lambs: Vec<Vec2>,
    pub rain: Option<Rain>,
    /// Damp hollows where the unmown grass shoots up after every shower.
    pub lush: Vec<Rect>,
    pub pens: Vec<Pen>,
    pub cherry_trees: Vec<CherryTree>,
    pub roses: Vec<Rose>,
    pub swing_gates: Vec<SwingGate>,
    pub seesaws: Vec<Seesaw>,
}

impl Level {
    fn new(info: &Info, layout: Layout) -> Self {
        Self {
            name: info.name,
            world: info.world,
            about: info.about,
            look: info.look,
            goal: info.goal,
            par: info.par,
            sheep_tip: info.sheep_tip,
            goat_tip: info.goat_tip,
            half: layout.half,
            spawns: layout.spawns,
            walls: layout.walls,
            water: layout.water,
            trees: layout.trees,
            blocks: layout.blocks,
            roofs: layout.roofs,
            beds: layout.beds,
            flowers: layout.flowers,
            bare: layout.bare,
            tall: layout.tall,
            weeds: layout.weeds,
            picnic: layout.picnic.filter(|_| {
                layout.quay.is_none()
                    && layout.feast.is_none()
                    && layout.mayfest.is_none()
                    && layout.raft.is_none()
            }),
            sprinklers: layout.sprinklers,
            cows: layout.cows,
            bales: layout.bales,
            wind: layout.wind,
            bell: layout.bell,
            stall: layout.stall,
            gate: layout.gate,
            quay: layout.quay,
            feast: layout.feast,
            mayfest: layout.mayfest,
            raft: layout.raft,
            tide: layout.tide,
            gulls: layout.gulls,
            sluice: layout.sluice,
            koogs: layout.koogs,
            snow: layout.snow,
            ice: layout.ice,
            snowfall: layout.snowfall,
            seeding: layout.seeding,
            lambs: layout.lambs,
            rain: layout.rain,
            lush: layout.lush,
            pens: layout.pens,
            cherry_trees: layout.cherry_trees,
            roses: layout.roses,
            swing_gates: layout.swing_gates,
            seesaws: layout.seesaws,
        }
    }
}

static LEVELS: OnceLock<Vec<Level>> = OnceLock::new();

/// All gardens. Their markers are read from the asset folder the first time this is called.
pub fn levels() -> &'static [Level] {
    LEVELS.get_or_init(|| {
        let assets = FileAssetReader::get_base_path().join("assets");
        let load = |info: &Info| {
            let path = assets.join(info.markers);
            let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
            let layout = layout::parse(&bytes)?;
            Ok::<_, String>(Level::new(info, layout))
        };
        GARDENS
            .iter()
            .map(|info| {
                load(info)
                    .unwrap_or_else(|e| panic!("The garden {} can't be read: {e}", info.markers))
            })
            .collect()
    })
}
