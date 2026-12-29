pub mod audio;
pub mod bird_mesh;
pub mod components;
pub mod config;
pub mod lsystem_tree;
pub mod nav_graph;
pub mod orbit_camera;
pub mod spatial;
pub mod squirrel;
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
            .add_systems(Startup, init_shared_meshes)
            .insert_resource(spatial::SpatialIndex::new(Config::SPATIAL_CELL_SIZE))
            .insert_resource(wind::Wind::default())
            .insert_resource(orbit_camera::CameraMode::default())
            // init, not insert: keep a scale the app has already set
            .init_resource::<config::SimScale>()
            .add_message::<InsectEaten>()
            .add_systems(
                Update,
                (
                    wind::wind_update_system,
                    systems::spatial_update::rebuild_spatial_index,
                    systems::brownian::brownian_motion_system,
                    systems::swarm_cohesion::swarm_cohesion_system,
                    systems::flocking::flocking_system,
                    systems::hunt::hunt_system,
                    systems::nesting::bird_fly_to_target_system,
                    systems::movement::movement_system,
                    wind::wind_tree_system,
                    systems::face_velocity::face_velocity_system,
                    systems::eating::eating_system,
                    // lifecycle reads InsectEaten events from eating
                    systems::nesting::bird_lifecycle_system.after(systems::eating::eating_system),
                    systems::nesting::hatchling_alert_system,
                ),
            )
            .add_systems(
                Update,
                (
                    orbit_camera::camera_mode_system,
                    orbit_camera::orbit_camera_system,
                    squirrel::squirrel_hatchling_detection_system,
                    squirrel::squirrel_behavior_system,
                    squirrel::squirrel_movement_system,
                    squirrel::squirrel_flee_system,
                    systems::nesting::nest_visual_system,
                    systems::nesting::hatchling_visual_system,
                    systems::visuals::bird_visual_system,
                    systems::visuals::insect_visual_system,
                    systems::visuals::squirrel_visual_system,
                ),
            )
            .add_systems(PostUpdate, systems::boundary::boundary_force_system);
    }
}

/// Spawn insect swarm entities. Returns the number spawned.
pub fn spawn_insects(world: &mut World) -> usize {
    let mut rng = rand::rng();
    let half = Config::WORLD_HALF_SIZE;

    for _ in 0..Config::INSECT_COUNT {
        let position = Vec3::new(
            rng.random_range(-half..half),
            rng.random_range(-half..half),
            rng.random_range(-half..half),
        );
        let direction = Vec3::new(
            rng.random_range(-1.0..1.0),
            rng.random_range(-1.0..1.0),
            rng.random_range(-1.0..1.0),
        )
        .normalize_or_zero();

        world.spawn((
            Insect,
            Transform::from_translation(position),
            Velocity(direction * Config::INSECT_SPEED),
            BrownianMotion {
                wander_strength: Config::INSECT_WANDER_STRENGTH,
            },
            SwarmCohesion {
                radius: Config::SWARM_COHESION_RADIUS,
                weight: Config::SWARM_COHESION_WEIGHT,
            },
            BoundaryWrap,
            Visibility::default(),
        ));
    }

    Config::INSECT_COUNT
}

/// Spawn bird entities. Returns the number spawned.
pub fn spawn_birds(world: &mut World) -> usize {
    let mut rng = rand::rng();
    let half = Config::WORLD_HALF_SIZE;

    for _ in 0..Config::BIRD_COUNT {
        let position = Vec3::new(
            rng.random_range(-half * 0.3..half * 0.3),
            rng.random_range(-half * 0.3..half * 0.3),
            rng.random_range(-half * 0.3..half * 0.3),
        );
        let direction = Vec3::new(
            rng.random_range(-1.0..1.0),
            rng.random_range(-1.0..1.0),
            rng.random_range(-1.0..1.0),
        )
        .normalize_or_zero();

        world.spawn((
            Bird,
            Transform::from_translation(position),
            Velocity(direction * Config::BIRD_SPEED),
            Predator {
                sight_range: Config::BIRD_SIGHT_RANGE,
                sight_half_angle: Config::BIRD_SIGHT_HALF_ANGLE,
            },
            Flocking {
                separation_weight: Config::SEPARATION_WEIGHT,
                alignment_weight: Config::ALIGNMENT_WEIGHT,
                cohesion_weight: Config::COHESION_WEIGHT,
            },
            HuntState::default(),
            BirdNestingState::default(),
            Wander {
                strength: Config::BIRD_WANDER_STRENGTH,
            },
            BoundaryWrap,
            Visibility::default(),
        ));
    }

    Config::BIRD_COUNT
}
