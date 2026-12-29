use bevy::ecs::message::{Message, MessageReader};
use bevy::prelude::*;
use bevy_audio::{AudioPlayer, AudioSource, PlaybackMode, PlaybackSettings, SpatialListener, SpatialScale};
use crate::config::{Config, SimScale};

const SAMPLE_RATE: u32 = 44100;

fn generate_wav(samples: &[f32]) -> Vec<u8> {
    let num_samples = samples.len() as u32;
    let num_channels: u16 = 1;
    let bits_per_sample: u16 = 16;
    let byte_rate = SAMPLE_RATE * num_channels as u32 * bits_per_sample as u32 / 8;
    let block_align: u16 = num_channels * bits_per_sample / 8;
    let data_size = num_samples * 2;
    let file_size = 36 + data_size;

    let mut wav = Vec::with_capacity(44 + data_size as usize);

    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&file_size.to_le_bytes());
    wav.extend_from_slice(b"WAVE");

    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    wav.extend_from_slice(&num_channels.to_le_bytes());
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&bits_per_sample.to_le_bytes());

    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());

    for &s in samples {
        let clipped = s.clamp(-1.0, 1.0);
        let sample = (clipped * 32767.0) as i16;
        wav.extend_from_slice(&sample.to_le_bytes());
    }

    wav
}

fn generate_bird_call() -> Vec<u8> {
    let duration = 0.15;
    let num_samples = (duration * SAMPLE_RATE as f32) as usize;
    let mut samples = Vec::with_capacity(num_samples);
    let mut phase = 0.0_f32;

    for i in 0..num_samples {
        let progress = i as f32 / num_samples as f32;

        // Sweep from 2000 to 800 Hz. The phase is summed per sample: `freq * t` would sweep
        // much lower, because `freq` itself changes with time.
        let freq = 2000.0 * (1.0 - progress * 0.6);
        phase += std::f32::consts::TAU * freq / SAMPLE_RATE as f32;
        let mod_index = 2.0;
        let value = (phase + mod_index * (phase * 1.5).sin()).sin();

        let envelope = if progress < 0.05 {
            progress / 0.05
        } else {
            (-((progress - 0.05) * 8.0)).exp()
        };

        samples.push(value * envelope * 0.4);
    }

    generate_wav(&samples)
}

fn generate_squirrel_chitter() -> Vec<u8> {
    let duration = 0.2;
    let num_samples = (duration * SAMPLE_RATE as f32) as usize;
    let mut samples = Vec::with_capacity(num_samples);

    for i in 0..num_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let progress = i as f32 / num_samples as f32;

        let base_freq = 1200.0;
        let amplitude_mod = 0.5 + 0.5 * (base_freq * 0.0167 * t * 2.0 * std::f32::consts::PI).sin();
        let fundamental = (base_freq * t * 2.0 * std::f32::consts::PI).sin();
        let harmonic2 = (base_freq * 2.0 * t * 2.0 * std::f32::consts::PI).sin() * 0.3;
        let harmonic3 = (base_freq * 3.0 * t * 2.0 * std::f32::consts::PI).sin() * 0.1;
        let value = (fundamental + harmonic2 + harmonic3) * amplitude_mod;

        let envelope = if progress < 0.02 {
            progress / 0.02
        } else {
            (-(progress - 0.02) * 3.0).exp()
        };

        samples.push(value * envelope * 0.3);
    }

    generate_wav(&samples)
}

#[derive(Message)]
pub struct BirdCallEvent {
    pub position: Vec3,
}

#[derive(Message)]
pub struct BirdDiveEvent {
    pub position: Vec3,
}

#[derive(Message)]
pub struct SquirrelAlertEvent {
    pub position: Vec3,
}

#[derive(Resource)]
pub struct AudioAssets {
    pub bird_call: Handle<AudioSource>,
    pub squirrel_chitter: Handle<AudioSource>,
}

pub struct VivariumAudioPlugin;

impl Plugin for VivariumAudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BirdCallEvent>()
            .add_message::<BirdDiveEvent>()
            .add_message::<SquirrelAlertEvent>()
            .add_systems(Startup, init_audio)
            .add_systems(Update, (attach_listener, play_audio_events));
    }
}

fn init_audio(mut commands: Commands, mut assets: ResMut<Assets<AudioSource>>) {
    let bird_call_wav = generate_bird_call();
    let bird_call_handle = assets.add(AudioSource {
        bytes: bird_call_wav.into(),
    });

    let squirrel_chitter_wav = generate_squirrel_chitter();
    let squirrel_chitter_handle = assets.add(AudioSource {
        bytes: squirrel_chitter_wav.into(),
    });

    commands.insert_resource(AudioAssets {
        bird_call: bird_call_handle,
        squirrel_chitter: squirrel_chitter_handle,
    });
}

/// Hear from the camera. Runs every frame because the camera may be spawned after startup.
fn attach_listener(
    mut commands: Commands,
    cameras: Query<Entity, With<Camera3d>>,
    listeners: Query<(), With<SpatialListener>>,
) {
    if listeners.is_empty() && let Some(camera) = cameras.iter().next() {
        commands.entity(camera).insert(SpatialListener::default());
    }
}

/// Volume falls with the square of the distance, starting at 1 unit. Scaling by the world size
/// gives full volume within half a world width instead.
fn spatial_once_settings(world_half: f32) -> PlaybackSettings {
    PlaybackSettings {
        mode: PlaybackMode::Despawn,
        spatial: true,
        spatial_scale: Some(SpatialScale::new(1.0 / world_half)),
        ..PlaybackSettings::ONCE
    }
}

fn play_audio_events(
    mut bird_calls: MessageReader<BirdCallEvent>,
    mut bird_dives: MessageReader<BirdDiveEvent>,
    mut squirrel_alerts: MessageReader<SquirrelAlertEvent>,
    audio_assets: Res<AudioAssets>,
    scale: Res<SimScale>,
    mut commands: Commands,
) {
    let settings = spatial_once_settings(scale.size(Config::WORLD_HALF_SIZE));
    for event in bird_calls.read() {
        commands.spawn((
            Transform::from_translation(event.position),
            AudioPlayer::new(audio_assets.bird_call.clone()),
            settings,
        ));
    }

    for event in bird_dives.read() {
        commands.spawn((
            Transform::from_translation(event.position),
            AudioPlayer::new(audio_assets.bird_call.clone()),
            settings,
        ));
    }

    for event in squirrel_alerts.read() {
        commands.spawn((
            Transform::from_translation(event.position),
            AudioPlayer::new(audio_assets.squirrel_chitter.clone()),
            settings,
        ));
    }
}
