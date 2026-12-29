//! Visual demo: Bird nesting lifecycle
//!
//! A single tree with 2 birds. Birds are auto-fed on a timer so the
//! lifecycle progresses reliably without depending on actual hunting.
//! Watch birds fly to a branch, build a nest, incubate, and hatch.
//!
//! Run: cargo run --example nesting_demo
//!
//! Uses VivariumPlugin for all simulation systems — same behavior as main app.

use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;
use std::time::Duration;
use bevy::ecs::message::MessageWriter;
use vivarium::components::*;
use vivarium::config::{Colors, Config, SimScale};
use vivarium::lsystem_tree::spawn_tree;
use vivarium::nav_graph::NavGraph;
use vivarium::orbit_camera::OrbitCamera;
use vivarium::stage::{corner_text, ground, sun};
use vivarium::{VivariumPlugin, VivariumSystems};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(VivariumPlugin)
        .insert_resource(ClearColor(Colors::BACKGROUND))
        .add_systems(Startup, setup)
        .add_systems(Update, (
            auto_feed_system,
            status_text_system,
            log_state_system.run_if(on_timer(Duration::from_secs(2))),
        ).chain_weak().in_set(VivariumSystems::Present))
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    scale: Res<SimScale>,
) {
    let half = scale.size(Config::WORLD_HALF_SIZE);

    commands.spawn_scene_list(bsn_list! {
        Camera3d
        OrbitCamera {
            radius: 150.0,
            pitch: 0.6,
        }
        --
        @sun()
        --
        @ground(half)
        --
        @corner_text("", 18.0)
        StatusText
    });

    // One tree
    let mut nav_graph = NavGraph::new();
    let ground_y = -half;
    spawn_tree(&mut commands, &mut meshes, &mut materials, &mut nav_graph, Vec3::new(0.0, ground_y, 0.0), 1.0);
    nav_graph.build_ground_nodes(half);
    commands.insert_resource(nav_graph);

    // 2 birds (logic only — observers in VivariumPlugin add the visuals)
    commands.spawn((
        Bird,
        Transform::from_translation(Vec3::new(10.0, -10.0, 10.0)),
        Velocity(Vec3::new(1.0, 0.0, 0.0).normalize() * Config::BIRD_SPEED),
        AutoFeedTimer(0.0),
    ));

    commands.spawn((
        Bird,
        Transform::from_translation(Vec3::new(-20.0, 0.0, -15.0)),
        Velocity(Vec3::new(-1.0, 0.0, 1.0).normalize() * Config::BIRD_SPEED),
        AutoFeedTimer(1.5),
    ));

    info!("[nesting_demo] Setup complete: 2 birds (auto-fed), 1 tree");
}

/// Timer for auto-feeding birds in hunting phases.
#[derive(Component)]
struct AutoFeedTimer(f32);

/// Every 3 seconds, fire InsectEaten for birds that are in a hunting phase.
/// This bypasses the hunt/eat loop so the lifecycle progresses reliably.
const AUTO_FEED_INTERVAL: f32 = 3.0;

fn auto_feed_system(
    time: Res<Time>,
    mut birds: Query<(Entity, &BirdNestingState, &mut AutoFeedTimer), With<Bird>>,
    mut eaten_events: MessageWriter<InsectEaten>,
) {
    let dt = time.delta_secs();
    for (entity, nesting, mut timer) in &mut birds {
        let dominated = matches!(
            nesting.phase,
            BirdLifecycle::Hunting | BirdLifecycle::HuntingForEgg | BirdLifecycle::Parenting
        );
        if !dominated {
            continue;
        }
        timer.0 += dt;
        if timer.0 >= AUTO_FEED_INTERVAL {
            timer.0 = 0.0;
            info!("[nesting_demo] Auto-feeding bird {:?} (phase={:?})", entity, nesting.phase);
            eaten_events.write(InsectEaten { bird: entity });
        }
    }
}

#[derive(Component, Default, Clone)]
struct StatusText;

/// Log lifecycle transitions periodically for observability.
fn log_state_system(
    birds: Query<(Entity, &BirdNestingState), With<Bird>>,
    nests: Query<&Nest>,
    hatchlings: Query<&Hatchling>,
) {
    for (entity, nesting) in &birds {
        let phase = match nesting.phase {
            BirdLifecycle::Hunting => "Hunting",
            BirdLifecycle::FlyingToNest => "FlyingToNest",
            BirdLifecycle::Building => "Building",
            BirdLifecycle::HuntingForEgg => "HuntingForEgg",
            BirdLifecycle::Incubating => "Incubating",
            BirdLifecycle::Parenting => "Parenting",
            BirdLifecycle::Defending => "Defending",
        };
        info!(
            "[nesting_demo] Bird {:?}: phase={}, eaten={}, timer={:.1}, nest={:?}",
            entity, phase, nesting.insects_eaten, nesting.timer, nesting.nest
        );
    }

    let nest_count = nests.iter().count();
    let hatchling_count = hatchlings.iter().count();
    if nest_count > 0 || hatchling_count > 0 {
        info!(
            "[nesting_demo] World: nests={}, hatchlings={}",
            nest_count, hatchling_count
        );
    }
}

/// Update status text with current state.
fn status_text_system(
    birds: Query<&BirdNestingState, With<Bird>>,
    nests: Query<&Nest>,
    hatchlings: Query<&Hatchling>,
    mut text: Single<&mut Text, With<StatusText>>,
) {
    let mut lines = vec!["Nesting Demo (auto-fed)".to_string()];

    for (i, nesting) in birds.iter().enumerate() {
        let phase = match nesting.phase {
            BirdLifecycle::Hunting => "Hunting",
            BirdLifecycle::FlyingToNest => "Flying to nest",
            BirdLifecycle::Building => "Building nest",
            BirdLifecycle::HuntingForEgg => "Hunting for egg",
            BirdLifecycle::Incubating => "Incubating",
            BirdLifecycle::Parenting => "Parenting",
            BirdLifecycle::Defending => "Defending!",
        };
        lines.push(format!("Bird {}: {}", i + 1, phase));
    }

    lines.push(format!("Nests: {}  Hatchlings: {}", nests.iter().count(), hatchlings.iter().count()));

    text.set_if_neq(Text(lines.join("\n")));
}
