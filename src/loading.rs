//! The loading screen. It covers the window until the garden's models, materials and pictures
//! are loaded and the GPU has compiled every shader they need, instead of showing an empty scene
//! for seconds. It comes back while a new garden is being set up.

use crate::{
    garden::Garden,
    hud::{Clicked, FOREST, PAPER, column, text_label},
};
use bevy::{
    asset::{LoadState, UntypedAssetId},
    prelude::*,
    render::{Render, RenderApp, RenderSystems, render_resource::PipelineCache},
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

/// Frames in a row with everything loaded and no shader compiling before the screen lifts.
const CALM_FRAMES: u32 = 10;

/// Shaders still compiling, counted in the render world and read in the main world.
#[derive(Resource, Clone, Default)]
struct Compiling(Arc<AtomicUsize>);

#[derive(Resource, Default)]
pub struct Loading {
    pub ready: bool,
    calm: u32,
    level: Option<usize>,
}

#[derive(Component)]
struct Screen;

#[derive(Component)]
struct Dots;

#[derive(Component)]
struct Logo;

/// Run condition for everything that needs the garden on screen.
pub fn ready(loading: Res<Loading>) -> bool {
    loading.ready
}

pub fn install(app: &mut App) {
    let compiling = Compiling::default();
    app.insert_resource(compiling.clone())
        .init_resource::<Loading>()
        .add_systems(Startup, spawn_screen)
        .add_systems(Update, (check, show_screen).chain());
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .insert_resource(compiling)
            .add_systems(Render, count_compiling.in_set(RenderSystems::Cleanup));
    }
}

fn count_compiling(cache: Res<PipelineCache>, compiling: Res<Compiling>) {
    compiling
        .0
        .store(cache.waiting_pipelines().count(), Ordering::Relaxed);
}

fn spawn_screen(mut commands: Commands, assets: Res<AssetServer>) {
    let body = assets.load("fonts/Barlow-Medium.ttf");
    commands
        .spawn((
            Screen,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..column(18.)
            },
            GlobalZIndex(100),
            BackgroundColor(FOREST),
        ))
        .with_children(|p| {
            p.spawn((
                Logo,
                ImageNode::new(assets.load("ui/garden_cover.png")),
                Node {
                    width: px(205),
                    height: px(307.5),
                    ..default()
                },
            ));
            p.spawn((Dots, text_label("", &body, 20., PAPER)));
        });
}

/// Still loading from disk? Assets made in code have no load state and count as ready.
fn pending(assets: &AssetServer, id: impl Into<UntypedAssetId>) -> bool {
    matches!(
        assets.get_load_state(id),
        Some(LoadState::Loading | LoadState::NotLoaded)
    )
}

#[allow(clippy::too_many_arguments)]
fn check(
    garden: Res<Garden>,
    compiling: Res<Compiling>,
    assets: Res<AssetServer>,
    meshes: Query<&Mesh3d>,
    materials: Query<&MeshMaterial3d<StandardMaterial>>,
    images: Query<&ImageNode>,
    mut loading: ResMut<Loading>,
    mut clicked: ResMut<Clicked>,
) {
    if loading.level != Some(garden.level) {
        *loading = Loading {
            level: Some(garden.level),
            ..default()
        };
    }
    if loading.ready {
        return;
    }
    // Clicks and keys during loading would fire once it is over.
    clicked.0.clear();
    let loaded = !meshes.is_empty()
        && !meshes.iter().any(|m| pending(&assets, &m.0))
        && !materials.iter().any(|m| pending(&assets, &m.0))
        && !images.iter().any(|i| pending(&assets, &i.image));
    let idle = compiling.0.load(Ordering::Relaxed) == 0;
    loading.calm = if loaded && idle { loading.calm + 1 } else { 0 };
    loading.ready = loading.calm >= CALM_FRAMES;
}

/// Seconds the screen takes to fade out once everything is ready.
const FADE_SECONDS: f32 = 0.4;

#[allow(clippy::type_complexity)]
fn show_screen(
    loading: Res<Loading>,
    time: Res<Time>,
    mut opacity: Local<f32>,
    mut screen: Query<(&mut Node, &mut BackgroundColor), With<Screen>>,
    mut logo: Query<&mut ImageNode, With<Logo>>,
    mut dots: Query<(&mut Text, &mut TextColor), With<Dots>>,
) {
    *opacity = if loading.ready {
        (*opacity - time.delta_secs() / FADE_SECONDS).max(0.)
    } else {
        1.
    };
    let display = if *opacity > 0. {
        Display::Flex
    } else {
        Display::None
    };
    for (mut node, mut background) in &mut screen {
        if node.display != display {
            node.display = display;
        }
        background.0.set_alpha(*opacity);
    }
    for mut image in &mut logo {
        image.color.set_alpha(*opacity);
    }
    let count = 1 + (time.elapsed_secs() * 2.) as usize % 3;
    for (mut text, mut color) in &mut dots {
        color.0.set_alpha(*opacity);
        if !loading.ready {
            text.0 = format!("Der Garten wird angelegt{}", ".".repeat(count));
        }
    }
}
