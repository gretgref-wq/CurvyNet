use crate::camera::AccumulatedInput;
use crate::physics::Velocity;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use std::time::Duration;

#[derive(Resource)]
pub struct Animations {
    pub animations: Vec<AnimationNodeIndex>,
    pub graph_handle: Handle<AnimationGraph>,
}

pub fn keyboard_control(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut animation_players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    animations: Res<Animations>,
    mut current_animation: Local<usize>,
    mut sinks: Query<&mut SpatialAudioSink>,
    player_vel: Single<(&AccumulatedInput, &Velocity)>,
) {
    let (input, velocity) = player_vel.into_inner();
    for (mut player, mut transitions) in &mut animation_players {
        let Some((&playing_animation_index, _)) = player.playing_animations().next() else {
            continue;
        };

        if velocity.0 != Vec3::ZERO
            && keyboard_input.any_just_pressed([
                KeyCode::KeyW,
                KeyCode::KeyA,
                KeyCode::KeyS,
                KeyCode::KeyD,
            ])
        {
            *current_animation = 1 % animations.animations.len();
            transitions
                .play(
                    &mut player,
                    animations.animations[*current_animation],
                    Duration::from_millis(250),
                )
                .set_speed(2.325)
                .repeat();
            for mut sink in sinks.iter_mut() {
                sink.play();
            }
        } else {
            if keyboard_input.any_just_released([
                KeyCode::KeyW,
                KeyCode::KeyA,
                KeyCode::KeyS,
                KeyCode::KeyD,
            ]) && velocity.0 == Vec3::ZERO
            {
                *current_animation = 0 % animations.animations.len();
                transitions
                    .play(
                        &mut player,
                        animations.animations[*current_animation],
                        Duration::from_millis(250),
                    )
                    .repeat();
                for mut sink in sinks.iter_mut() {
                    sink.toggle_playback();
                }
            }
        }
    }
}

pub fn setup_scene(
    _ready: On<WorldInstanceReady>,
    mut commands: Commands,
    animations: Res<Animations>,
    player: Single<(Entity, &mut AnimationPlayer)>,
) {
    let (entity, mut player) = player.into_inner();
    let mut transitions = AnimationTransitions::new();

    // Make sure to start the animation via the `AnimationTransitions`
    // component. The `AnimationTransitions` component wants to manage all
    // the animations and will get confused if the animations are started
    // directly via the `AnimationPlayer`.
    transitions
        .play(&mut player, animations.animations[0], Duration::ZERO)
        .repeat();

    commands
        .entity(entity)
        .insert(AnimationGraphHandle(animations.graph_handle.clone()))
        .insert(transitions);
}
