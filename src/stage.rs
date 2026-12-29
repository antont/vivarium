//! Scenes shared by the app and the demos, written in BSN.

use bevy::prelude::*;
use crate::config::Colors;

pub fn sun() -> impl Scene {
    bsn! {
        DirectionalLight {
            illuminance: 10000.0,
            shadow_maps_enabled: false,
        }
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.5, 0.0))
    }
}

/// Ground plane at the bottom of a world that reaches `world_half` from its center.
pub fn ground(world_half: f32) -> impl Scene {
    let plane = Plane3d::new(Vec3::Y, Vec2::splat(world_half));
    let material = StandardMaterial {
        base_color: Colors::GROUND,
        perceptual_roughness: 1.0,
        ..default()
    };
    bsn! {
        Mesh3d(asset_value(plane))
        MeshMaterial3d::<StandardMaterial>(asset_value(material))
        Transform::from_xyz(0.0, -world_half, 0.0)
    }
}

/// Text in the top left corner. Add a marker component to find it again.
pub fn corner_text(text: &str, size: f32) -> impl Scene {
    let text = text.to_string();
    bsn! {
        Text({text})
        TextFont { font_size: px(size) }
        TextColor(Color::srgb(0.15, 0.15, 0.15))
        Node {
            position_type: PositionType::Absolute,
            top: px(10),
            left: px(10),
        }
    }
}
