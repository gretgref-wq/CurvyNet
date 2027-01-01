mod animation;
mod camera;
mod physics;
mod player;

use bevy::prelude::*;

use animation::{Animations, keyboard_control};
use camera::{clear_input, rotate_camera, spawn_camera, translate_camera};
use physics::{
    DidFixedTimestepRunThisFrame, PhysicsHandle, PhysicsWorldRes, advance_physics,
    clear_fixed_timestep_flag, did_fixed_timestep_run_this_frame, interpolate_rendered_transform,
    set_fixed_time_step_flag, step_physics, sync_physics_world_with_render,
};
use player::{accumulate_input, load_character_res, spawn_character_asset_when_ready};
use rapier3d::{na::Translation, prelude::*};

use physics::{Emitter, PhysicalTranslation, PreviousPhysicalTranslation, Velocity};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<PhysicsWorldRes>()
        .init_resource::<DidFixedTimestepRunThisFrame>()
        .add_systems(Startup, (setup, spawn_camera, load_character_res))
        .add_systems(
            Update,
            spawn_character_asset_when_ready.run_if(not(resource_exists::<Animations>)),
        )
        .add_systems(
            Update,
            keyboard_control.run_if(resource_exists::<Animations>),
        )
        .add_systems(PreUpdate, clear_fixed_timestep_flag)
        .add_systems(FixedPreUpdate, set_fixed_time_step_flag)
        .add_systems(
            FixedUpdate,
            (
                advance_physics,
                step_physics,
                sync_physics_world_with_render,
            ),
        )
        .add_systems(
            // The `RunFixedMainLoop` schedule allows us to schedule systems to run before and after the fixed timestep loop.
            RunFixedMainLoop,
            (
                (
                    // The camera needs to be rotated before the physics simulation is advanced in before the fixed timestep loop,
                    // so that the physics simulation can use the current rotation.
                    // Note that if we ran it in `Update`, it would be too late, as the physics simulation would already have been advanced.
                    // If we ran this in `FixedUpdate`, it would sometimes not register player input, as that schedule may run zero times per frame.
                    rotate_camera,
                    // Accumulate our input before the fixed timestep loop to tell the physics simulation what it should do during the fixed timestep.
                    accumulate_input,
                )
                    .chain()
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
                (
                    // Clear our accumulated input after it was processed during the fixed timestep.
                    // By clearing the input *after* the fixed timestep, we can still use `AccumulatedInput` inside `FixedUpdate` if we need it.
                    clear_input.run_if(did_fixed_timestep_run_this_frame),
                    // The player's visual representation needs to be updated after the physics simulation has been advanced.
                    // This could be run in `Update`, but if we run it here instead, the systems in `Update`
                    // will be working with the `Transform` that will actually be shown on screen.
                    interpolate_rendered_transform,
                    // The camera can then use the interpolated transform to position itself correctly.
                    translate_camera,
                )
                    .chain()
                    .in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
            ),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut world: ResMut<PhysicsWorldRes>,
) {
    // Light

    commands.spawn((
        PointLight {
            intensity: 10_000_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-4.0, 8.0, 13.0),
    ));

    // Ground
    let (ground_body_handle, ground_collider_handle) = world.insert(
        RigidBodyBuilder::fixed().translation(Vec3::new(0.0, -1.0, 0.0)),
        ColliderBuilder::cylinder(0.5, 7.0),
    );

    let transform: Transform = Transform {
        translation: Vec3::new(0.0, -0.5, 0.0),
        rotation: Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        scale: Vec3 {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        },
    };

    commands.spawn((
        Mesh3d(meshes.add(Circle::new(7.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.5, 0.3))),
        transform,
        PhysicsHandle(ground_body_handle, ground_collider_handle),
    ));

    //Cube

    let (cube_body_handle, cube_collider_handle) = world.insert(
        RigidBodyBuilder::dynamic().translation(Vec3::new(0.5, 1.3, -0.75)),
        ColliderBuilder::cuboid(0.5, 0.5, 0.5),
    );

    commands.spawn((
        Mesh3d(meshes.add(bevy::prelude::Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.23, 0.9, 0.1))),
        Transform::from_translation(Vec3::new(0.5, 1.3, -0.75)),
        PhysicalTranslation::default(),
        PreviousPhysicalTranslation::default(),
        PhysicsHandle(cube_body_handle, cube_collider_handle),
    ));
}
