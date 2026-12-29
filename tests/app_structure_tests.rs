//! How the plugin is put together: system order, required components, visuals and UI updates.

use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};
use bevy::input::InputPlugin;
use bevy::prelude::*;
use vivarium::VivariumPlugin;
use vivarium::components::*;
use vivarium::config::Config;
use vivarium::nav_graph::NavGraph;
use vivarium::wind::{Wind, WindIndicator, wind_indicator_system};

fn headless_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), InputPlugin));
    app.init_asset::<Mesh>();
    app.init_asset::<StandardMaterial>();
    app.init_asset::<AudioSource>();
    app.insert_resource(NavGraph::new());
    app.add_plugins(VivariumPlugin);
    app
}

/// Systems that touch the same data must have a defined order, or the simulation can change
/// whenever an unrelated system is added. Panics with the list of conflicts if any are left.
#[test]
fn simulation_order_is_fully_defined() {
    let mut app = headless_app();
    fn forbid_ambiguity(schedule: &mut Schedule) {
        schedule.set_build_settings(ScheduleBuildSettings {
            ambiguity_detection: LogLevel::Error,
            ..default()
        });
    }
    app.edit_schedule(Update, forbid_ambiguity).edit_schedule(PostUpdate, forbid_ambiguity);

    app.update();
}

#[test]
fn bird_brings_everything_it_needs() {
    let mut world = World::new();
    let bird = world.spawn(Bird).id();
    let bird = world.entity(bird);

    assert_eq!(bird.get::<Predator>().unwrap().sight_range, Config::BIRD_SIGHT_RANGE);
    assert_eq!(bird.get::<Flocking>().unwrap().cohesion_weight, Config::COHESION_WEIGHT);
    assert_eq!(bird.get::<Wander>().unwrap().strength, Config::BIRD_WANDER_STRENGTH);
    assert!(bird.get_components::<(&HuntState, &BirdNestingState, &Velocity, &BoundaryWrap)>().is_ok());
    assert!(bird.get_components::<(&Transform, &Visibility)>().is_ok());
}

#[test]
fn insect_brings_everything_it_needs() {
    let mut world = World::new();
    let insect = world.spawn(Insect).id();
    let insect = world.entity(insect);

    assert_eq!(
        insect.get::<BrownianMotion>().unwrap().wander_strength,
        Config::INSECT_WANDER_STRENGTH
    );
    assert_eq!(insect.get::<SwarmCohesion>().unwrap().radius, Config::SWARM_COHESION_RADIUS);
    assert!(insect.get_components::<(&Velocity, &BoundaryWrap, &Transform, &Visibility)>().is_ok());
}

/// Number of meshes on `entity` and everything below it.
fn mesh_count(app: &App, entity: Entity) -> usize {
    let entity = app.world().entity(entity);
    let below: usize = entity
        .get::<Children>()
        .map_or(0, |children| children.iter().map(|child| mesh_count(app, child)).sum());
    below + usize::from(entity.contains::<Mesh3d>())
}

fn spawn_one_of_each(mut commands: Commands) {
    commands.spawn(Bird);
    // Out of the bird's reach, or it is eaten on the first frame
    commands.spawn((Insect, Transform::from_xyz(100.0, 0.0, 0.0)));
    commands.spawn(Squirrel);
    let nest = commands
        .spawn(Nest {
            parent_bird: Entity::PLACEHOLDER,
            nav_node: 0,
            has_egg: false,
            has_hatchling: true,
        })
        .id();
    commands.spawn((
        Hatchling { nest, parent_bird: Entity::PLACEHOLDER, alert: false },
        ChildOf(nest),
    ));
}

fn single<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> Entity {
    let mut query = app.world_mut().query_filtered::<Entity, F>();
    query.single(app.world()).unwrap()
}

/// Apps spawn animals in Startup, in no fixed order with the plugin's own startup systems.
#[test]
fn animals_spawned_at_startup_or_later_get_visuals() {
    for at_startup in [true, false] {
        let mut app = headless_app();
        if at_startup {
            app.add_systems(Startup, spawn_one_of_each);
            app.update();
        } else {
            app.update();
            app.world_mut().run_system_cached(spawn_one_of_each).unwrap();
        }
        app.update();

        let bird = single::<With<Bird>>(&mut app);
        let insect = single::<With<Insect>>(&mut app);
        let squirrel = single::<With<Squirrel>>(&mut app);
        let nest = single::<With<Nest>>(&mut app);
        let hatchling = single::<With<Hatchling>>(&mut app);

        assert_eq!(mesh_count(&app, bird), 1, "bird, at_startup={at_startup}");
        assert_eq!(mesh_count(&app, insect), 6, "insect, at_startup={at_startup}");
        assert_eq!(mesh_count(&app, squirrel), 9, "squirrel, at_startup={at_startup}");
        assert_eq!(mesh_count(&app, hatchling), 1, "hatchling, at_startup={at_startup}");
        // The nest's own mesh plus the hatchling's: dressing the nest must keep its hatchling
        assert_eq!(mesh_count(&app, nest), 2, "nest, at_startup={at_startup}");
        assert_eq!(app.world().get::<ChildOf>(hatchling).unwrap().parent(), nest);
    }
}

/// Without this Bevy warns (B0004), and hiding a branch would not hide the nest on it.
#[test]
fn nests_and_hatchlings_pass_visibility_on() {
    let mut app = headless_app();
    app.update();
    app.world_mut().run_system_cached(spawn_one_of_each).unwrap();
    app.update();

    let nest = single::<With<Nest>>(&mut app);
    let hatchling = single::<With<Hatchling>>(&mut app);
    assert!(app.world().entity(nest).contains::<Visibility>());
    assert!(app.world().entity(hatchling).contains::<Visibility>());
}

#[derive(Resource, Default)]
struct TextChanges(usize);

/// Changed text is laid out again, so unchanged text must not be marked as changed.
#[test]
fn wind_text_changes_only_when_its_content_does() {
    let mut app = App::new();
    app.init_resource::<Wind>().init_resource::<TextChanges>().add_systems(
        Update,
        (
            wind_indicator_system,
            |changed: Query<(), Changed<Text>>, mut changes: ResMut<TextChanges>| {
                changes.0 += changed.iter().count();
            },
        )
            .chain(),
    );
    app.world_mut().spawn((Text::default(), WindIndicator));

    for _ in 0..5 {
        app.update();
    }
    assert_eq!(app.world().resource::<TextChanges>().0, 1, "same wind, same text");

    app.world_mut().resource_mut::<Wind>().strength = 0.0;
    app.update();
    assert_eq!(app.world().resource::<TextChanges>().0, 2, "new wind, new text");
}
