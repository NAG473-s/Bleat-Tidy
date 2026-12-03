//! The gardens as plain data: garden.rs plays them, meadow.rs draws them.
//!
//! Only the orchard has a Blender model so far. The other gardens are drawn from simple shapes
//! until their models arrive (ordered in zeichnen.md), which is enough to find out whether they
//! are fun.

use bevy::math::Vec2;

/// Every garden has the orchard's size, so the camera and the HUD fit all of them.
pub const HALF: Vec2 = Vec2::new(9.68, 5.47);

#[derive(Clone, Copy, Debug)]
pub struct Circle {
    pub pos: Vec2,
    pub r: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub pos: Vec2,
    pub half: Vec2,
}

const fn circle(x: f32, z: f32, r: f32) -> Circle {
    Circle {
        pos: Vec2::new(x, z),
        r,
    }
}

const fn rect(x: f32, z: f32, half_x: f32, half_z: f32) -> Rect {
    Rect {
        pos: Vec2::new(x, z),
        half: Vec2::new(half_x, half_z),
    }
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
pub struct Wall {
    pub body: Rect,
    pub gap: Option<Rect>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeedKind {
    /// Grows in a wall gap and closes it for both animals.
    Bramble,
    /// A prickly patch that stops the sheep. The goat walks in and eats it.
    Thistle,
}

pub struct Weed {
    pub kind: WeedKind,
    pub spot: Circle,
    /// The goat eats it from this close.
    pub reach: f32,
    /// Seconds of chewing until it is gone.
    pub chew: f32,
}

const fn bramble(x: f32, z: f32, reach: f32) -> Weed {
    Weed {
        kind: WeedKind::Bramble,
        spot: circle(x, z, 0.45),
        reach,
        chew: 0.74,
    }
}

const fn thistle(x: f32, z: f32, r: f32) -> Weed {
    Weed {
        kind: WeedKind::Thistle,
        spot: circle(x, z, r),
        reach: r + 0.4,
        chew: 1.1,
    }
}

/// Wets its circle for `on` seconds of every `period`. The sheep keeps out while it runs.
pub struct Sprinkler {
    pub spot: Circle,
    pub period: f32,
    pub on: f32,
    pub phase: f32,
}

const fn sprinkler(x: f32, z: f32, r: f32, period: f32, on: f32, phase: f32) -> Sprinkler {
    Sprinkler {
        spot: circle(x, z, r),
        period,
        on,
        phase,
    }
}

pub enum Look {
    /// A finished Blender model of the whole garden.
    Model(&'static str),
    /// Drawn from simple shapes until the model is made.
    Shapes,
}

pub struct Level {
    pub name: &'static str,
    /// One line for the garden choice: what is new in this garden.
    pub about: &'static str,
    pub look: Look,
    /// Position and facing of the sheep, then the goat.
    pub spawns: [(Vec2, Vec2); 2],
    pub walls: &'static [Wall],
    /// Solid round things: trunks, fountains, gnomes. Big ones are drawn as trees or fountains.
    pub trees: &'static [Circle],
    /// Solid square things: benches, sheds, hedges.
    pub blocks: &'static [Rect],
    /// Decorative beds without grass.
    pub beds: &'static [Circle],
    /// Flowerbeds the sheep must not eat.
    pub flowers: &'static [Circle],
    /// No grass here: paths, the picnic blanket.
    pub bare: &'static [Rect],
    /// Tall grass, which the sheep has to mow twice.
    pub tall: &'static [Rect],
    pub weeds: &'static [Weed],
    pub sprinklers: &'static [Sprinkler],
    /// Percent of the lawn to mow before the job is done.
    pub goal: usize,
    /// Seconds for the time star.
    pub par: f32,
    pub sheep_tip: &'static str,
    pub goat_tip: &'static str,
}

const SOUTH: Vec2 = Vec2::new(0., 1.);

pub static LEVELS: [Level; 5] = [
    Level {
        name: "Die Obstwiese",
        about: "Brombeeren in der Mauerlücke",
        look: Look::Model("models/orchard.glb#Mesh0/Primitive0"),
        spawns: [
            (Vec2::new(-5.65, 1.5), Vec2::new(0.7, 1.)),
            (Vec2::new(-2.2, -0.55), Vec2::new(-0.45, 1.)),
        ],
        walls: &[Wall {
            body: rect(0., 0., 0.73, 6.),
            gap: Some(rect(0., 0., 0.74, 1.24)),
        }],
        trees: &[
            circle(-8.57, -4.63, 0.69),
            circle(7.51, -4.26, 0.78),
            circle(9., -2.92, 0.58),
            circle(8.47, 4.32, 0.56),
            circle(2.12, -4.85, 0.29),
            circle(3.72, -4.85, 0.29),
        ],
        blocks: &[rect(-8.60, -3.48, 1.05, 0.65)],
        beds: &[
            circle(-9.05, 4.5, 0.78),
            circle(5.5, -1.55, 0.90),
            circle(1.57, 4.8, 0.69),
            circle(-1.7, -4.67, 0.68),
        ],
        flowers: &[],
        bare: &[rect(8.5, 4.6, 1.8, 1.12)],
        tall: &[],
        weeds: &[
            bramble(0., -0.92, 1.43),
            bramble(0., 0., 1.43),
            bramble(0., 0.92, 1.43),
        ],
        sprinklers: &[],
        goal: 80,
        par: 75.,
        sheep_tip: "Grase eine Bahn durch das hohe Gras.",
        goat_tip: "Knabbere die drei Brombeerranken am Tor ab.",
    },
    Level {
        name: "Der Pfarrgarten",
        about: "Beete, die das Schaf nicht fressen darf",
        look: Look::Shapes,
        spawns: [
            (Vec2::new(-7.4, 0.2), Vec2::new(1., 0.)),
            (Vec2::new(-1.9, -0.4), Vec2::new(0.4, -1.)),
        ],
        walls: &[Wall {
            body: rect(0., -1.75, 10., 0.35),
            gap: Some(rect(0., -1.75, 1.05, 0.36)),
        }],
        trees: &[circle(-8.6, 4.4, 0.55), circle(8.7, -4.5, 0.6)],
        blocks: &[rect(8.2, 4.4, 0.95, 0.35)],
        beds: &[],
        flowers: &[
            circle(-4.8, 1.9, 1.3),
            circle(0.4, 2.9, 1.1),
            circle(5.2, 1.3, 1.35),
            circle(-3.6, -4.1, 1.0),
            circle(4.0, -4.0, 1.05),
        ],
        bare: &[rect(-0.2, 4.7, 0.65, 0.9)],
        tall: &[],
        weeds: &[bramble(-0.45, -1.75, 1.25), bramble(0.45, -1.75, 1.25)],
        sprinklers: &[],
        goal: 80,
        par: 100.,
        sheep_tip: "Mähe um die Beete herum, Blumen sind tabu.",
        goat_tip: "Knabbere die Brombeeren aus der Mauerlücke.",
    },
    Level {
        name: "Der Schrebergarten",
        about: "Disteln, die nur die Ziege frisst",
        look: Look::Shapes,
        spawns: [
            (Vec2::new(-7.2, 1.2), Vec2::new(1., 0.)),
            (Vec2::new(-5.2, -1.4), Vec2::new(1., 0.)),
        ],
        walls: &[],
        trees: &[circle(8.6, 4.3, 0.55)],
        blocks: &[
            // Hedges with a gap each, plugged by thistles.
            rect(-3.2, -3.0, 0.3, 2.5),
            rect(-3.2, 3.6, 0.3, 1.9),
            rect(3.4, -3.6, 0.3, 1.9),
            rect(3.4, 2.6, 0.3, 2.9),
            // The shed and two raised beds.
            rect(-7.6, -4.1, 1.3, 0.9),
            rect(0.1, -3.7, 1.6, 0.5),
            rect(6.8, -3.9, 1.4, 0.5),
        ],
        beds: &[],
        flowers: &[],
        bare: &[],
        tall: &[],
        weeds: &[
            thistle(-3.2, 0.6, 1.25),
            thistle(3.4, -1.0, 1.0),
            thistle(0.2, 3.3, 0.9),
            thistle(7.0, 1.5, 1.0),
        ],
        sprinklers: &[],
        goal: 80,
        par: 100.,
        sheep_tip: "Disteln stechen. Erst muss die Ziege sie fressen.",
        goat_tip: "Friss die Disteln, damit das Schaf durchkommt.",
    },
    Level {
        name: "Der Schlosspark",
        about: "Hohes Gras braucht zwei Bahnen",
        look: Look::Shapes,
        spawns: [
            (Vec2::new(-3.0, 1.3), Vec2::new(1., 0.)),
            (Vec2::new(3.0, -1.3), Vec2::new(-1., 0.)),
        ],
        walls: &[],
        trees: &[
            circle(0., 0., 1.3),
            circle(-2.7, -2.4, 0.3),
            circle(2.7, -2.4, 0.3),
            circle(-2.7, 2.4, 0.3),
            circle(2.7, 2.4, 0.3),
        ],
        blocks: &[
            rect(-5.4, -3.0, 1.8, 0.3),
            rect(5.4, -3.0, 1.8, 0.3),
            rect(-5.4, 3.0, 1.8, 0.3),
            rect(5.4, 3.0, 1.8, 0.3),
        ],
        beds: &[],
        flowers: &[],
        bare: &[],
        tall: &[
            rect(-7.7, 0., 1.9, 2.3),
            rect(7.7, 0., 1.9, 2.3),
            rect(0., -4.5, 2.4, 0.9),
            rect(0., 4.5, 2.4, 0.9),
        ],
        weeds: &[thistle(-5.4, -4.4, 0.8), thistle(5.4, 4.4, 0.8)],
        sprinklers: &[],
        goal: 80,
        par: 110.,
        sheep_tip: "Hohes Gras braucht zwei Bahnen.",
        goat_tip: "Friss die Disteln hinter den Hecken.",
    },
    Level {
        name: "Der Vorgarten",
        about: "Rasensprenger verscheuchen das Schaf",
        look: Look::Shapes,
        spawns: [(Vec2::new(-1.4, 0.4), SOUTH), (Vec2::new(1.4, 0.4), SOUTH)],
        walls: &[],
        trees: &[
            circle(-8.8, -4.5, 0.55),
            circle(8.8, -4.5, 0.55),
            circle(-2.3, 4.6, 0.25),
            circle(2.4, -2.9, 0.25),
        ],
        blocks: &[rect(0., -4.95, 4.2, 0.6)],
        beds: &[],
        flowers: &[],
        bare: &[rect(0., 1.6, 0.65, 3.9)],
        tall: &[],
        weeds: &[thistle(-8.7, 3.9, 0.8), thistle(8.6, 0.8, 0.8)],
        sprinklers: &[
            sprinkler(-5.0, -1.6, 2.1, 6., 3., 0.),
            sprinkler(5.0, -1.6, 2.1, 6., 3., 3.),
            sprinkler(-5.4, 2.9, 1.7, 5., 2.5, 1.5),
            sprinkler(5.5, 2.9, 1.7, 5., 2.5, 4.),
        ],
        goal: 80,
        par: 110.,
        sheep_tip: "Läuft ein Sprenger, flieht das Schaf. Warte ab.",
        goat_tip: "Friss die Disteln am Zaun.",
    },
];
