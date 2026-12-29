use bevy::audio::{PlaybackSettings, SpatialListener};
use bevy::input::InputPlugin;
use bevy::prelude::*;
use vivarium::VivariumPlugin;
use vivarium::audio::{AudioAssets, BirdCallEvent};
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

/// Share of a 16-bit mono WAV's energy that lies below `cutoff` Hz.
fn energy_share_below(wav: &[u8], cutoff: f32) -> f32 {
    let samples: Vec<f32> = wav[44..]
        .chunks_exact(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32767.0)
        .collect();
    let n = samples.len() as f32;
    let total: f32 = samples.iter().map(|s| s * s).sum();
    let bins = (cutoff * n / 44100.0) as usize;
    let low: f32 = (1..=bins)
        .map(|k| {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, s) in samples.iter().enumerate() {
                let angle = std::f32::consts::TAU * k as f32 * i as f32 / n;
                re += s * angle.cos();
                im += s * angle.sin();
            }
            2.0 * (re * re + im * im) / n
        })
        .sum();
    low / total
}

#[test]
fn animal_sounds_do_not_rumble() {
    let mut app = headless_app();
    app.update();
    let handles = app.world().resource::<AudioAssets>();
    let sounds = app.world().resource::<Assets<AudioSource>>();
    for (name, handle) in [
        ("bird call", &handles.bird_call),
        ("squirrel chitter", &handles.squirrel_chitter),
    ] {
        let share = energy_share_below(&sounds.get(handle).unwrap().bytes, 400.0);
        assert!(share < 0.05, "{:.0}% of the {name} is below 400 Hz", share * 100.0);
    }
}
