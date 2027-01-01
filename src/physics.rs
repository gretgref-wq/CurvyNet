use bevy::ecs::system::command;
use bevy::prelude::*;
use bevy::time::Stopwatch;
use bevy::transform::commands;
use rapier3d::prelude::*;

#[derive(Debug, Component, Clone, Copy, PartialEq, Default, Deref, DerefMut)]
pub struct Velocity(pub Vec3);

#[derive(Debug, Component, Clone, Copy, PartialEq, Default, Deref, DerefMut)]
pub struct PhysicalTranslation(pub Vec3);

#[derive(Debug, Component, Clone, Copy, PartialEq, Default, Deref, DerefMut)]
pub struct PreviousPhysicalTranslation(pub Vec3);

#[derive(Resource, Debug, Deref, DerefMut, Default)]
pub struct DidFixedTimestepRunThisFrame(bool);

#[derive(Component, Default)]
pub struct Emitter {
    stopwatch: Stopwatch,
}

#[derive(Component, Default)]
pub struct LastQuat(pub Quat);

#[derive(Resource, Deref, DerefMut, Default)]
pub struct PhysicsWorldRes(PhysicsWorld);

#[derive(Component, Default)]
pub struct PhysicsHandle(pub RigidBodyHandle, pub ColliderHandle);

pub fn interpolate_rendered_transform(
    fixed_time: Res<Time<Fixed>>,
    mut query: Query<(
        &mut Transform,
        &PhysicalTranslation,
        &PreviousPhysicalTranslation,
    )>,
) {
    for (mut transform, current_physical_translation, previous_physical_translation) in
        query.iter_mut()
    {
        let previous = previous_physical_translation.0;
        let current = current_physical_translation.0;
        // The overstep fraction is a value between 0 and 1 that tells us how far we are between two fixed timesteps.
        let alpha = fixed_time.overstep_fraction();

        let rendered_translation = previous.lerp(current, alpha);
        transform.translation = rendered_translation;
    }
}

/// Reset the flag at the start of every frame.
pub fn clear_fixed_timestep_flag(
    mut did_fixed_timestep_run_this_frame: ResMut<DidFixedTimestepRunThisFrame>,
) {
    did_fixed_timestep_run_this_frame.0 = false;
}

/// Set the flag during each fixed timestep.
pub fn set_fixed_time_step_flag(
    mut did_fixed_timestep_run_this_frame: ResMut<DidFixedTimestepRunThisFrame>,
) {
    did_fixed_timestep_run_this_frame.0 = true;
}

pub fn did_fixed_timestep_run_this_frame(
    did_fixed_timestep_run_this_frame: Res<DidFixedTimestepRunThisFrame>,
) -> bool {
    did_fixed_timestep_run_this_frame.0
}

pub fn advance_physics(
    fixed_time: Res<Time<Fixed>>,
    mut query: Query<(
        &mut PhysicalTranslation,
        &mut PreviousPhysicalTranslation,
        &Velocity,
        &PhysicsHandle,
    )>,
    mut world: ResMut<PhysicsWorldRes>,
) {
    for (
        mut current_physical_translation,
        mut previous_physical_translation,
        velocity,
        physics_handle,
    ) in query.iter_mut()
    {
        //previous_physical_translation.0 = current_physical_translation.0;
        //current_physical_translation.0 += velocity.0 * fixed_time.delta_secs();
        if let Some(rigid_body) = world.bodies.get_mut(physics_handle.0) {
            //rigid_body.add_force(velocity.0 * fixed_time.delta_secs(), true);
            rigid_body.set_linvel(
                rigid_body.linvel() + velocity.0 * fixed_time.delta_secs() * 3.14 * 1.5,
                true,
            );
        }
    }
}

pub fn step_physics(mut world: ResMut<PhysicsWorldRes>) {
    world.step();
}

pub fn sync_physics_world_with_render(
    mut query: Query<(
        &mut PhysicalTranslation,
        &mut PreviousPhysicalTranslation,
        &PhysicsHandle,
    )>,
    world: Res<PhysicsWorldRes>,
) {
    for (mut current_physical_translation, mut previous_physical_translation, physics_handle) in
        query.iter_mut()
    {
        if let Some(rigid_body) = world.bodies.get(physics_handle.0) {
            previous_physical_translation.0 = current_physical_translation.0;
            current_physical_translation.0 = rigid_body.translation();
        }
    }
}
