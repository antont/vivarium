pub mod audio;
pub mod bird_mesh;
pub mod components;
pub mod config;
pub mod lsystem_tree;
pub mod nav_graph;
pub mod orbit_camera;
pub mod spatial;
pub mod squirrel;
pub mod stage;
pub mod systems;
pub mod wind;

use bevy::prelude::*;
use rand::Rng;

use components::*;
use config::{Colors, Config};

/// Plugin that registers all vivarium simulation systems, resources, and messages.
/// Add this plugin to any App (main, examples, tests) to get the full simulation.
/// You still need to provide your own Startup system to spawn entities.
pub struct VivariumPlugin;

/// The steps of one simulation frame, in order. Within and between steps, systems that touch
/// the same data run in the order listed; the rest may run in parallel (`chain_weak`).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum VivariumSystems {
    /// Update the wind and the index of who is where.
    Sense,
    /// Choose velocities.
    Steer,
    /// Apply velocities and wind to positions.
    Move,
    /// Eat, then advance nesting and hatchling alerts.
    React,
    /// Squirrels climb, hunt and flee.
    Squirrels,
    /// Camera, sound and on-screen text.
    Present,
}

fn init_shared_meshes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let s = Config::SQUIRREL_BODY_SCALE;
    let r = Config::INSECT_RADIUS;
    commands.insert_resource(SharedMeshes {
        bird_mesh: meshes.add(bird_mesh::create_bird_mesh(Config::BIRD_RADIUS * 0.5)),
        bird_material: materials.add(StandardMaterial {
            base_color: Colors::BIRD,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        insect_bar_mesh: meshes.add(Cuboid::new(r * 0.15, r * 0.15, r * 2.5)),
        insect_material: materials.add(StandardMaterial {
            base_color: Colors::INSECT,
            unlit: true,
            ..default()
        }),
        nest_mesh: meshes.add(Cylinder::new(3.0, 1.0)),
        nest_material: materials.add(StandardMaterial {
            base_color: Colors::NEST,
            ..default()
        }),
        hatchling_mesh: meshes.add(Sphere::new(1.5)),
        hatchling_material: materials.add(StandardMaterial {
            base_color: Colors::HATCHLING,
            unlit: true,
            ..default()
        }),
        squirrel_body: meshes.add(Sphere::new(s * 0.5)),
        squirrel_head: meshes.add(Sphere::new(s * 0.3)),
        squirrel_ear: meshes.add(Sphere::new(s * 0.1)),
        squirrel_tail: meshes.add(Sphere::new(s * 0.35)),
        squirrel_foot: meshes.add(Sphere::new(s * 0.1)),
        squirrel_fur: materials.add(StandardMaterial {
            base_color: Colors::SQUIRREL_FUR,
            unlit: true,
            ..default()
        }),
        squirrel_dark: materials.add(StandardMaterial {
            base_color: Colors::SQUIRREL_DARK,
            unlit: true,
            ..default()
        }),
    });
}

impl Plugin for VivariumPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(audio::VivariumAudioPlugin)
            // Before Startup, where apps spawn the entities the observers below dress
            .add_systems(PreStartup, init_shared_meshes)
            .insert_resource(spatial::SpatialIndex::new(Config::SPATIAL_CELL_SIZE))
            .insert_resource(wind::Wind::default())
            .insert_resource(orbit_camera::CameraMode::default())
            // init, not insert: keep a scale the app has already set
            .init_resource::<config::SimScale>()
            .add_message::<InsectEaten>()
            .add_observer(systems::visuals::dress_bird)
            .add_observer(systems::visuals::dress_insect)
            .add_observer(systems::visuals::dress_squirrel)
            .add_observer(systems::visuals::dress_nest)
            .add_observer(systems::visuals::dress_hatchling)
            .configure_sets(
                Update,
                (
                    VivariumSystems::Sense,
                    VivariumSystems::Steer,
                    VivariumSystems::Move,
                    VivariumSystems::React,
                    VivariumSystems::Squirrels,
                    VivariumSystems::Present,
                )
                    .chain_weak(),
            )
            .add_systems(
                Update,
                (
                    (wind::wind_update_system, systems::spatial_update::rebuild_spatial_index)
                        .chain_weak()
                        .in_set(VivariumSystems::Sense),
                    (
                        systems::brownian::brownian_motion_system,
                        systems::swarm_cohesion::swarm_cohesion_system,
                        systems::flocking::flocking_system,
                        systems::hunt::hunt_system,
                        systems::nesting::bird_fly_to_target_system,
                    )
                        .chain_weak()
                        .in_set(VivariumSystems::Steer),
                    (
                        systems::movement::movement_system,
                        systems::boundary::boundary_force_system,
                        systems::face_velocity::face_velocity_system,
                        wind::wind_tree_system,
                    )
                        .chain_weak()
                        .in_set(VivariumSystems::Move),
                    (
                        systems::eating::eating_system,
                        systems::nesting::bird_lifecycle_system,
                        systems::nesting::hatchling_alert_system,
                    )
                        .chain_weak()
                        .in_set(VivariumSystems::React),
                    (
                        squirrel::squirrel_hatchling_detection_system,
                        squirrel::squirrel_behavior_system,
                        squirrel::squirrel_movement_system,
                        squirrel::squirrel_flee_system,
                    )
                        .chain_weak()
                        .in_set(VivariumSystems::Squirrels),
                    (orbit_camera::camera_mode_system, orbit_camera::orbit_camera_system)
                        .chain_weak()
                        .in_set(VivariumSystems::Present),
                ),
            );
    }
}

pub fn random_direction(rng: &mut impl Rng) -> Vec3 {
    Vec3::new(
        rng.random_range(-1.0..1.0),
        rng.random_range(-1.0..1.0),
        rng.random_range(-1.0..1.0),
    )
    .normalize_or_zero()
}

/// Random point in a cube that reaches `half` from its center.
fn random_position(rng: &mut impl Rng, half: f32) -> Vec3 {
    Vec3::new(
        rng.random_range(-half..half),
        rng.random_range(-half..half),
        rng.random_range(-half..half),
    )
}

/// An insect somewhere in the world, flying in a random direction.
pub fn random_insect<R: Rng>(rng: &mut R, world_half: f32) -> impl Bundle + use<R> {
    (
        Insect,
        Transform::from_translation(random_position(rng, world_half)),
        Velocity(random_direction(rng) * Config::INSECT_SPEED),
    )
}

/// A bird near the middle of the world, flying in a random direction.
pub fn random_bird<R: Rng>(rng: &mut R, world_half: f32) -> impl Bundle + use<R> {
    (
        Bird,
        Transform::from_translation(random_position(rng, world_half * 0.3)),
        Velocity(random_direction(rng) * Config::BIRD_SPEED),
    )
}

/// Spawn insect swarm entities. Returns the number spawned.
pub fn spawn_insects(world: &mut World) -> usize {
    let mut rng = rand::rng();
    for _ in 0..Config::INSECT_COUNT {
        world.spawn(random_insect(&mut rng, Config::WORLD_HALF_SIZE));
    }
    Config::INSECT_COUNT
}

/// Spawn bird entities. Returns the number spawned.
pub fn spawn_birds(world: &mut World) -> usize {
    let mut rng = rand::rng();
    for _ in 0..Config::BIRD_COUNT {
        world.spawn(random_bird(&mut rng, Config::WORLD_HALF_SIZE));
    }
    Config::BIRD_COUNT
}
