use bevy::{prelude::*, window::WindowResolution};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 640;
fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(WIDTH, HEIGHT),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, walk)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    commands.spawn((
        Mesh2d(meshes.add(Circle::new(25.0))),
        MeshMaterial2d(materials.add(Color::srgb(1.0, 0.77, 0.82))),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Walker,
    ));
}

fn walk(mut query: Query<&mut Transform, With<Walker>>) {
    let mut walker_transform = query
        .single_mut()
        .expect("Failed to query walker transform");
    let step = rand::random_range(0.0..1.0);

    match step {
        0.0..0.4 => walker_transform.translation.x += 1.0,
        0.4..0.6 => walker_transform.translation.x -= 1.0,
        0.6..0.8 => walker_transform.translation.y += 1.0,
        0.8..1.0 => walker_transform.translation.y -= 1.0,
        _ => {}
    }
}

#[derive(Component)]
struct Walker;
