//! Dresses simulation entities with meshes as soon as they are spawned.
//!
//! These are observers, so nothing has to search for undressed entities every frame. The parts
//! use `children![]` and not a BSN scene: applying a scene to an existing entity replaces the
//! children it already has.

use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use crate::components::*;
use crate::config::Config;

/// Mesh, material and placement of one body part.
fn part(
    mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    transform: Transform,
) -> impl Bundle {
    (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), transform)
}

pub fn dress_bird(bird: On<Add<Bird>>, mut commands: Commands, shared: Res<SharedMeshes>) {
    commands.entity(bird.entity).insert((
        Mesh3d(shared.bird_mesh.clone()),
        MeshMaterial3d(shared.bird_material.clone()),
    ));
}

/// 3D asterisk made of thin crossed bars.
pub fn dress_insect(insect: On<Add<Insect>>, mut commands: Commands, shared: Res<SharedMeshes>) {
    let bar = |rotation| {
        part(&shared.insect_bar_mesh, &shared.insect_material, Transform::from_rotation(rotation))
    };
    let sideways = Quat::from_rotation_y(FRAC_PI_2);
    commands.entity(insect.entity).insert(children![
        bar(Quat::IDENTITY),
        bar(Quat::from_rotation_x(FRAC_PI_4)),
        bar(Quat::from_rotation_x(-FRAC_PI_4)),
        bar(sideways),
        bar(Quat::from_rotation_z(FRAC_PI_4) * sideways),
        bar(Quat::from_rotation_z(-FRAC_PI_4) * sideways),
    ]);
}

/// Multi-part body: body, head, ears, tail and feet.
pub fn dress_squirrel(
    squirrel: On<Add<Squirrel>>,
    mut commands: Commands,
    shared: Res<SharedMeshes>,
) {
    let s = Config::SQUIRREL_BODY_SCALE;
    let fur = &shared.squirrel_fur;
    let dark = &shared.squirrel_dark;
    let ear = |side: f32| {
        part(&shared.squirrel_ear, dark, Transform::from_xyz(side * s * 0.2, s * 0.45, s * 0.55))
    };
    let foot = |x: f32, z: f32| {
        part(&shared.squirrel_foot, dark, Transform::from_xyz(x * s, -s * 0.35, z * s))
    };

    commands.entity(squirrel.entity).insert(children![
        part(&shared.squirrel_body, fur, Transform::from_scale(Vec3::new(0.7, 0.5, 1.0))),
        part(&shared.squirrel_head, fur, Transform::from_xyz(0.0, s * 0.25, s * 0.6)),
        ear(-1.0),
        ear(1.0),
        // Tail: a pivot where it meets the body, with the mesh offset from it
        (
            Transform::from_xyz(0.0, s * 0.1, -s * 0.3)
                .with_rotation(Quat::from_rotation_x(-0.8)),
            Visibility::default(),
            children![part(
                &shared.squirrel_tail,
                fur,
                Transform::from_xyz(0.0, s * 0.4, 0.0).with_scale(Vec3::new(0.4, 1.2, 0.5)),
            )],
        ),
        foot(-0.3, 0.3),
        foot(0.3, 0.3),
        foot(-0.3, -0.2),
        foot(0.3, -0.2),
    ]);
}

pub fn dress_nest(nest: On<Add<Nest>>, mut commands: Commands, shared: Res<SharedMeshes>) {
    commands.entity(nest.entity).insert(children![part(
        &shared.nest_mesh,
        &shared.nest_material,
        Transform::default(),
    )]);
}

pub fn dress_hatchling(
    hatchling: On<Add<Hatchling>>,
    mut commands: Commands,
    shared: Res<SharedMeshes>,
) {
    commands.entity(hatchling.entity).insert(children![part(
        &shared.hatchling_mesh,
        &shared.hatchling_material,
        Transform::from_xyz(0.0, 1.5, 0.0),
    )]);
}
