use bevy::audio::{PlaybackSettings, SpatialListener};
use bevy::input::InputPlugin;
use bevy::prelude::*;
use vivarium::VivariumPlugin;
use vivarium::audio::BirdCallEvent;
use vivarium::config::{Config, SimScale};
use vivarium::nav_graph::NavGraph;
use vivarium::orbit_camera::OrbitCamera;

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

/// Volume of a bird call heard from `distance`, using the falloff of Bevy's audio backend.
fn heard_volume(sim_scale: f32, distance: f32) -> f32 {
    let mut app = headless_app();
    app.insert_resource(SimScale(sim_scale));
    app.update();
    app.world_mut().write_message(BirdCallEvent { position: Vec3::ZERO });
    app.update();

    let mut sounds = app.world_mut().query::<&PlaybackSettings>();
    let settings = sounds.single(app.world()).expect("one sound should be playing");
    assert!(settings.spatial);
    let scale = settings.spatial_scale.unwrap_or_default().0.x;
    (1.0 / (distance * scale).powi(2)).min(1.0)
}

#[test]
fn sounds_are_audible_from_default_camera() {
    let volume = heard_volume(1.0, OrbitCamera::default().radius);
    assert!(volume > 0.1, "Too quiet from the default camera: {volume}");
    assert!(volume < 1.0, "Sounds should still fade with distance");
}

#[test]
fn sound_falloff_follows_world_size() {
    for sim_scale in [0.25, 1.0, 4.0] {
        let across_world = SimScale(sim_scale).size(Config::WORLD_HALF_SIZE) * 2.0;
        let volume = heard_volume(sim_scale, across_world);
        assert!((volume - 0.25).abs() < 1e-4, "SIM_SCALE={sim_scale}: got {volume}");
    }
}

/// Apps spawn their camera in a Startup system, in no fixed order with the audio setup.
#[test]
fn camera_becomes_listener_whenever_it_is_spawned() {
    let mut app = headless_app();
    app.update();
    let camera = app.world_mut().spawn((Camera3d::default(), Transform::default())).id();
    app.update();
    app.update();

    assert!(app.world().get::<SpatialListener>(camera).is_some());
}
