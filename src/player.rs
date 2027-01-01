use crate::animation::{Animations, setup_scene};
use crate::camera::AccumulatedInput;
use crate::physics::{
    Emitter, LastQuat, PhysicalTranslation, PhysicsHandle, PhysicsWorldRes,
    PreviousPhysicalTranslation, Velocity,
};
use bevy::audio::Volume;
use bevy::mesh::Indices;
use bevy::{gltf::GltfMaterialName, mesh::VertexAttributeValues, prelude::*};
use bevy_gltf::GltfMesh;
use rapier3d::geometry::ColliderBuilder;
use rapier3d::prelude::Vector;
use rapier3d::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

const CHARACTER_PATH: &str = "models/animated/Character.glb";

#[derive(Resource)]
pub struct Character(Handle<Gltf>);

#[derive(Resource, Debug, Deref, DerefMut, Default)]
pub struct PlayerFlag(bool);

pub fn load_character_res(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(Character(asset_server.load(CHARACTER_PATH)));
}

pub fn accumulate_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    player: Single<(&mut AccumulatedInput, &mut Velocity, &PhysicsHandle)>,
    camera: Single<&Transform, With<Camera>>,
    player_transform: Single<(&mut Transform, &mut LastQuat), (With<PlayerFlag>, Without<Camera>)>,
    mut world: ResMut<PhysicsWorldRes>,
) {
    /// Since Bevy's 3D renderer assumes SI units, this has the unit of meters per second.
    /// Note that about 1.5 is the average walking speed of a human.
    const SPEED: f32 = 1.25;
    let (mut input, mut velocity, physics_handle) = player.into_inner();
    let (mut player_transform, mut lastQuat) = player_transform.into_inner();
    // Reset the input to zero before reading the new input. As mentioned above, we can only do this
    // because this is continuously pressed by the user. Do not reset e.g. whether the user wants to boost.
    input.movement = Vec2::ZERO;
    let (yaw, _, _) = camera.rotation.to_euler(EulerRot::YXZ);
    if keyboard_input.pressed(KeyCode::KeyW) {
        input.movement.y += 1.0;
        //player_transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw + PI, 0.0, 0.0);
    }
    if keyboard_input.pressed(KeyCode::KeyS) {
        input.movement.y -= 1.0;
        //player_transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw + PI, 0.0, 0.0);
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        input.movement.x -= 1.0;
        //player_transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw + PI, 0.0, 0.0);
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        input.movement.x += 1.0;
        //player_transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw + PI, 0.0, 0.0);
    }

    // Remap the 2D input to Bevy's 3D coordinate system.
    // Pressing W makes `input.y` go up. Since Bevy assumes that -Z is forward, we make our new Z equal to -input.y
    let input_3d = Vec3 {
        x: input.movement.x,
        y: 0.0,
        z: -input.movement.y,
    };

    // Rotate the input so that forward is aligned with the camera's forward direction.
    let rotated_input = Quat::from_euler(EulerRot::YXZ, yaw, 0.0, 0.0) * input_3d;
    if true {
        let new_rotation = if input_3d != Vec3::ZERO {
            Quat::from_rotation_arc(Vec3::NEG_Z, rotated_input.normalize_or_zero())
                * Quat::from_rotation_y(PI)
        } else {
            lastQuat.0
        };
        lastQuat.0 = new_rotation;
        if let Some(rigid_body) = world.bodies.get_mut(physics_handle.0) {
            let current_rotation = rigid_body.rotation();

            let mut delta_rotation = new_rotation * current_rotation.inverse();

            // Ensure shortest rotation
            if delta_rotation.w < 0.0 {
                delta_rotation = -delta_rotation;
            }

            // Convert quaternion difference to axis-angle
            let (axis, angle) = delta_rotation.to_axis_angle();

            // Desired angular velocity
            let angvel = axis * angle * 5.0;

            rigid_body.set_angvel(angvel, true);
            player_transform.rotation = player_transform
                .rotation
                .slerp(*rigid_body.rotation(), 0.25);
        }
    }
    // We need to normalize and scale because otherwise
    // diagonal movement would be faster than horizontal or vertical movement.
    // We use `clamp_length_max` instead of `.normalize_or_zero()` because gamepad input
    // may be smaller than 1.0 when the player is pushing the stick just a little bit.
    velocity.0 = rotated_input.clamp_length_max(1.0) * SPEED;
}

pub fn spawn_character_asset_when_ready(
    mut commands: Commands,
    character_handle: Res<Character>,
    asset_server: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    meshes: Res<Assets<Mesh>>,
    gtlf_meshes: Res<Assets<GltfMesh>>,
    mut world: ResMut<PhysicsWorldRes>,
) {
    if !asset_server.is_loaded_with_dependencies(&character_handle.0) {
        // fox is not loaded yet
        return;
    }

    let character = gltfs
        .get(&character_handle.0)
        .expect("a loaded asset should exist in the glTF assets collection");

    // Build the animation graph
    let (graph, node_indices) = AnimationGraph::from_clips([
        character.named_animations["rigIDLE"].clone(),
        character.named_animations["rigWALK"].clone(),
    ]);

    // Keep our animation graph in a Resource so that it can be inserted onto
    // the correct entity once the scene actually loads.
    let graph_handle = graphs.add(graph);
    commands.insert_resource(Animations {
        animations: node_indices,
        graph_handle,
    });

    let mut points: Vec<Vector> = Vec::new();
    for gtlf_mesh_handle in &character.meshes {
        if let Some(gtlf_mesh) = gtlf_meshes.get(gtlf_mesh_handle) {
            for primitive in &gtlf_mesh.primitives {
                let mesh_handle = &primitive.mesh;
                if let Some(mesh) = meshes.get(mesh_handle)
                    && let Some(VertexAttributeValues::Float32x3(vertices)) =
                        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                {
                    //warn!("Mesh and Vertices Exists");
                    if let Some(indices) = mesh.indices()
                        && let Indices::U16(_) = indices
                    {
                        let u32_indices: Vec<u32> = indices.iter().map(|i| i as u32).collect();
                        /*let points: Vec<Vector> = vertices
                        .iter()
                        .map(|item| Vector::new(item[0], item[1], item[2]))
                        .collect();*/
                        for vertice in vertices {
                            points.push(Vector::new(vertice[0], vertice[1], vertice[2]))
                        }
                        //let (chunks, remainder) = u32_indices.as_chunks::<3>();
                        //let collider = ColliderBuilder::convex_mesh(points, chunks);
                    }
                }
            }
        }
    }
    let collider = ColliderBuilder::capsule_y(0.5, 0.3).translation(Vec3 {
        x: 0.0,
        y: 0.8,
        z: 0.0,
    });
    let (body_handle, collider_handle) = world.insert(
        RigidBodyBuilder::dynamic()
            //.lock_rotations()
            .translation(Vec3::new(0.0, 1.0, 0.0))
            .rotation(Vector::new(0.0, 0.0, 0.0)),
        collider,
    );

    let listener = SpatialListener::new(0.23);
    commands
        .spawn((
            Name::new("Player"),
            WorldAssetRoot(
                character
                    .default_scene
                    .clone()
                    .expect("a default scene exists in this file"),
            ),
            Transform::from_scale(Vec3::splat(1.0)),
            AccumulatedInput::default(),
            Velocity::default(),
            LastQuat::default(),
            PhysicalTranslation::default(),
            PreviousPhysicalTranslation::default(),
            PlayerFlag(true),
            PhysicsHandle(body_handle, collider_handle),
            children![
                (
                    Transform::default(),
                    Emitter::default(),
                    AudioPlayer::new(asset_server.load("audio/FootSteps.mp3")),
                    PlaybackSettings {
                        paused: true,
                        volume: Volume::Linear(7.0), // 2x volume
                        speed: 0.7875,
                        ..PlaybackSettings::LOOP.with_spatial(true)
                    },
                ),
                (
                    Transform::from_xyz(0.0, 1.8, 0.0),
                    listener.clone(),
                    children![
                        // left ear indicator
                        (Transform::from_translation(listener.left_ear_offset),),
                        // right ear indicator
                        (Transform::from_translation(listener.right_ear_offset),)
                    ],
                )
            ],
        ))
        .observe(setup_scene);
}
