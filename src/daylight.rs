//! Regional daylight, winter lamplight and the sunset on the lake.

use crate::{
    garden::Garden,
    level::World,
    meadow::{Candle, Celebration},
    menu::Screen,
};
use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

#[derive(Asset, AsBindGroup, Clone, TypePath)]
pub struct BladeLight {}

impl MaterialExtension for BladeLight {
    fn fragment_shader() -> ShaderRef {
        "shaders/grass.wesl".into()
    }
}

pub type GrassMaterial = ExtendedMaterial<StandardMaterial, BladeLight>;

pub fn grass(unlit: bool) -> GrassMaterial {
    GrassMaterial {
        base: StandardMaterial {
            cull_mode: None,
            perceptual_roughness: 1.,
            reflectance: 0.12,
            unlit,
            ..default()
        },
        extension: BladeLight {},
    }
}

struct Daylight {
    from: Vec3,
    sun: Srgba,
    lux: f32,
    sky: Srgba,
    fill: f32,
}

impl Daylight {
    fn in_world(world: World) -> Self {
        let (from, [r, g, b], lux, [sr, sg, sb], fill) = match world {
            World::Fruehling => (
                [-9., 17., 5.],
                [255, 242, 222],
                3330.,
                [215, 236, 226],
                490.,
            ),
            World::Sommer => (
                [-12., 22., -3.],
                [255, 238, 199],
                3650.,
                [217, 234, 249],
                450.,
            ),
            World::Village => (
                [-13., 17., 7.],
                [255, 239, 209],
                3520.,
                [215, 233, 245],
                430.,
            ),
            World::Alm => (
                [-8., 21., -6.],
                [255, 250, 231],
                3400.,
                [202, 226, 251],
                400.,
            ),
            World::Kueste => (
                [-6., 14., 12.],
                [250, 247, 232],
                2790.,
                [223, 239, 250],
                610.,
            ),
            World::Winter => (
                [-16., 12., 6.],
                [255, 239, 215],
                2910.,
                [201, 222, 251],
                495.,
            ),
        };
        Self {
            from: Vec3::from_array(from),
            sun: Srgba::rgb_u8(r, g, b),
            lux,
            sky: Srgba::rgb_u8(sr, sg, sb),
            fill,
        }
    }

    fn apply(&self, dusk: f32, ambient: &mut GlobalAmbientLight, sun: &mut DirectionalLight) {
        ambient.color = self.sky.mix(&Srgba::rgb_u8(182, 204, 245), dusk).into();
        ambient.brightness = self.fill.lerp(283., dusk);
        sun.color = self.sun.mix(&Srgba::rgb_u8(208, 206, 233), dusk).into();
        sun.illuminance = self.lux.lerp(1210., dusk);
    }
}

pub fn illuminate(
    garden: Res<Garden>,
    celebration: Res<Celebration>,
    screen: Res<State<Screen>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sunlight: Single<(&mut DirectionalLight, &mut Transform), Without<Candle>>,
    mut candles: Query<(&Transform, &mut PointLight), With<Candle>>,
    mut previous: Local<Option<(World, f32)>>,
) {
    for (core, mut light) in &mut candles {
        let power = core.scale.x * 5800.;
        if light.intensity != power {
            light.intensity = power;
        }
    }
    let level = garden.level();
    let dusk = if garden.finished
        && (level.feast.is_some() || level.raft.is_some())
        && *screen.get() == Screen::Playing
    {
        celebration.since.unwrap_or(0.).smoothstep(0., 3.6)
    } else {
        0.
    };
    if *previous == Some((level.world, dusk)) {
        return;
    }
    let day = Daylight::in_world(level.world);
    let (sun, transform) = &mut *sunlight;
    if previous.is_none_or(|(world, _)| world != level.world) {
        **transform = Transform::from_translation(day.from).looking_at(Vec3::ZERO, Vec3::Y);
    }
    day.apply(dusk, &mut ambient, sun);
    if level.raft.is_some() && dusk > 0. {
        ambient.color = day.sky.mix(&Srgba::rgb_u8(192, 214, 240), dusk).into();
        ambient.brightness = day.fill.lerp(400., dusk);
        sun.color = day.sun.mix(&Srgba::rgb_u8(255, 192, 138), dusk).into();
        sun.illuminance = day.lux.lerp(2100., dusk);
    }
    *previous = Some((level.world, dusk));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_regions_and_leaving_the_feast_restore_their_own_light() {
        let mut app = App::new();
        app.insert_resource(Garden::new(1))
            .insert_resource(State::new(Screen::Playing))
            .init_resource::<Celebration>()
            .init_resource::<GlobalAmbientLight>()
            .add_systems(Update, illuminate);
        let sun = app
            .world_mut()
            .spawn((DirectionalLight::default(), Transform::default()))
            .id();
        let light = |app: &App| {
            let world = app.world();
            let sun_light = world.get::<DirectionalLight>(sun).unwrap();
            let sky = world.resource::<GlobalAmbientLight>();
            (
                sun_light.illuminance,
                sun_light.color,
                world.get::<Transform>(sun).unwrap().rotation,
                sky.brightness,
                sky.color,
            )
        };
        app.update();
        let village = light(&app);
        app.insert_resource(Garden::new(19)).update();
        let winter = light(&app);
        assert_ne!(village.2, winter.2);
        assert_ne!(village.4, winter.4);
        app.world_mut().resource_mut::<Garden>().finished = true;
        app.world_mut().resource_mut::<Celebration>().since = Some(6.);
        app.update();
        assert!(light(&app).0 < winter.0);
        app.world_mut().resource_mut::<Garden>().reset();
        app.update();
        assert_eq!(light(&app), winter);
        app.insert_resource(Garden::new(1)).update();
        assert_eq!(light(&app), village);
    }
}
