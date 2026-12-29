use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;
use std::time::Duration;
use vivarium::components::*;
use vivarium::config::{Colors, Config, SimScale};
use vivarium::lsystem_tree::spawn_tree;
use vivarium::nav_graph::NavGraph;
use vivarium::orbit_camera::OrbitCamera;
use vivarium::stage::{corner_text, ground, sun};
use vivarium::wind::{wind_indicator, wind_indicator_system};
use vivarium::{VivariumPlugin, VivariumSystems, random_bird, random_insect};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins((
            bevy::diagnostic::FrameTimeDiagnosticsPlugin::default(),
            bevy::diagnostic::EntityCountDiagnosticsPlugin::default(),
            bevy::diagnostic::LogDiagnosticsPlugin::default(),
            bevy::render::diagnostic::RenderDiagnosticsPlugin,
        ))
        .add_plugins(VivariumPlugin)
        .insert_resource(SimScale::default())
        .insert_resource(ClearColor(Colors::BACKGROUND))
        .add_systems(Startup, setup)
        .add_systems(Update, (
            insect_respawn_system,
            wind_indicator_system,
            status_ui_system,
            periodic_log_system.run_if(on_timer(Duration::from_secs(5))),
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
    info!("[sim] SIM_SCALE={} world_half={} insects={} birds={} squirrels={}",
        scale.0, half,
        scale.count(Config::INSECT_COUNT),
        scale.count(Config::BIRD_COUNT),
        scale.count(Config::SQUIRREL_COUNT));

    commands.spawn_scene_list(bsn_list! {
        Camera3d
        // Not None: since Bevy 0.20 that also skips dithering and shows color bands
        Tonemapping::Linear
        OrbitCamera
        --
        @sun()
        --
        @ground(half)
        --
        @wind_indicator()
        --
        @corner_text("", 14.0)
        StatusText
    });

    // Build navigation graph and L-system trees
    let mut nav_graph = NavGraph::new();
    let ground_y = -half;
    spawn_tree(&mut commands, &mut meshes, &mut materials, &mut nav_graph, Vec3::new(0.0, ground_y, 0.0), 1.0);
    spawn_tree(&mut commands, &mut meshes, &mut materials, &mut nav_graph, Vec3::new(-80.0, ground_y, 60.0), 0.8);
    spawn_tree(&mut commands, &mut meshes, &mut materials, &mut nav_graph, Vec3::new(50.0, ground_y, -70.0), 1.2);
    nav_graph.build_ground_nodes(half);

    // Spawn squirrels near tree bases, slightly above ground
    let tree_bases = [(-10.0, 10.0), (-90.0, 70.0), (40.0, -60.0)];
    for i in 0..scale.count(Config::SQUIRREL_COUNT) {
        let (x, z) = tree_bases[i % tree_bases.len()];
        vivarium::squirrel::spawn_squirrel(&mut commands, Vec3::new(x, ground_y + 3.0, z), i);
    }

    commands.insert_resource(nav_graph);

    // Logic only: observers in VivariumPlugin add the visuals
    let mut rng = rand::rng();
    for _ in 0..scale.count(Config::INSECT_COUNT) {
        commands.spawn(random_insect(&mut rng, half));
    }
    for _ in 0..scale.count(Config::BIRD_COUNT) {
        commands.spawn(random_bird(&mut rng, half));
    }
}

#[derive(Component, Default, Clone)]
struct StatusText;

fn status_ui_system(
    birds: Query<&BirdNestingState, With<Bird>>,
    insects: Query<&Insect>,
    nests: Query<&Nest>,
    hatchlings: Query<&Hatchling>,
    squirrels: Query<(&SquirrelState, Option<&SquirrelTarget>), With<Squirrel>>,
    mut text: Single<&mut Text, With<StatusText>>,
) {
    let mut phase_counts = [0u32; 7];
    for nesting in &birds {
        let idx = match nesting.phase {
            BirdLifecycle::Hunting => 0,
            BirdLifecycle::FlyingToNest => 1,
            BirdLifecycle::Building => 2,
            BirdLifecycle::HuntingForEgg => 3,
            BirdLifecycle::Incubating => 4,
            BirdLifecycle::Parenting => 5,
            BirdLifecycle::Defending => 6,
        };
        phase_counts[idx] += 1;
    }

    let mut sq_phases = [0u32; 4];
    let mut sq_targeting = 0u32;
    for (state, target) in &squirrels {
        let idx = match state.phase {
            SquirrelPhase::Idle => 0,
            SquirrelPhase::Moving => 1,
            SquirrelPhase::Hunting => 2,
            SquirrelPhase::Fleeing => 3,
        };
        sq_phases[idx] += 1;
        if target.is_some() { sq_targeting += 1; }
    }

    let mut lines = Vec::new();
    lines.push(format!(
        "Insects: {}  Birds: {}  Nests: {}  Hatchlings: {}",
        insects.iter().count(), birds.iter().count(),
        nests.iter().count(), hatchlings.iter().count(),
    ));

    let labels = ["Hunt", "FlyToNest", "Build", "HuntEgg", "Incubate", "Parent", "Defend"];
    let bird_parts: Vec<String> = labels.iter().zip(phase_counts.iter())
        .filter(|(_, c)| **c > 0)
        .map(|(l, c)| format!("{}:{}", l, c))
        .collect();
    if !bird_parts.is_empty() {
        lines.push(format!("Birds: {}", bird_parts.join(" ")));
    }

    let sq_labels = ["Idle", "Moving", "Hunting", "Fleeing"];
    let sq_parts: Vec<String> = sq_labels.iter().zip(sq_phases.iter())
        .filter(|(_, c)| **c > 0)
        .map(|(l, c)| format!("{}:{}", l, c))
        .collect();
    if !sq_parts.is_empty() {
        lines.push(format!("Squirrels: {}  targeting:{}", sq_parts.join(" "), sq_targeting));
    }

    // Only touch the text when it differs: a changed Text is laid out again
    text.set_if_neq(Text(lines.join("\n")));
}

fn periodic_log_system(
    birds: Query<&BirdNestingState, With<Bird>>,
    insects: Query<&Insect>,
    nests: Query<&Nest>,
    hatchlings: Query<&Hatchling>,
    squirrels: Query<(&SquirrelState, Option<&SquirrelTarget>), With<Squirrel>>,
    time: Res<Time>,
) {
    let mut phase_counts = [0u32; 7];
    for nesting in &birds {
        let idx = match nesting.phase {
            BirdLifecycle::Hunting => 0,
            BirdLifecycle::FlyingToNest => 1,
            BirdLifecycle::Building => 2,
            BirdLifecycle::HuntingForEgg => 3,
            BirdLifecycle::Incubating => 4,
            BirdLifecycle::Parenting => 5,
            BirdLifecycle::Defending => 6,
        };
        phase_counts[idx] += 1;
    }

    let labels = ["Hunt", "FlyToNest", "Build", "HuntEgg", "Incubate", "Parent", "Defend"];
    let bird_summary: Vec<String> = labels.iter().zip(phase_counts.iter())
        .filter(|(_, c)| **c > 0)
        .map(|(l, c)| format!("{}:{}", l, c))
        .collect();

    let mut sq_hunting = 0;
    let mut sq_fleeing = 0;
    for (state, _) in &squirrels {
        match state.phase {
            SquirrelPhase::Hunting => sq_hunting += 1,
            SquirrelPhase::Fleeing => sq_fleeing += 1,
            _ => {}
        }
    }

    info!(
        "[sim] t={:.0}s insects={} birds=[{}] nests={} hatchlings={} sq_hunt={} sq_flee={}",
        time.elapsed_secs(),
        insects.iter().count(),
        bird_summary.join(" "),
        nests.iter().count(),
        hatchlings.iter().count(),
        sq_hunting,
        sq_fleeing,
    );
}

fn insect_respawn_system(
    mut commands: Commands,
    insects: Query<&Insect>,
    scale: Res<SimScale>,
) {
    let count = insects.iter().count();
    if count >= scale.count(Config::MIN_INSECT_COUNT) {
        return;
    }

    let mut rng = rand::rng();
    let half = scale.size(Config::WORLD_HALF_SIZE);
    for _ in 0..scale.count(Config::INSECT_RESPAWN_BATCH) {
        commands.spawn(random_insect(&mut rng, half));
    }
}
