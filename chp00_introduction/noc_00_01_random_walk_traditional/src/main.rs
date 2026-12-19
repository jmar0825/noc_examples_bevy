use bevy::{prelude::*, window::WindowResolution};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 840;

const WIDTHF: f32 = 1280.0;
const HEIGHTF: f32 = 840.0;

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
        Mesh2d(meshes.add(Circle::new(50.0))),
        MeshMaterial2d(materials.add(Color::srgb(1.0, 0.77, 0.82))),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Walker,
    ));
}

fn walk(mut query: Query<&mut Transform, With<Walker>>) {
    let mut walker_transform = query.single_mut().expect("Failed to query Transform");
    let step = rand::random_range(1..4);

    match step {
        1 => walker_transform.translation.x += 1.0,

        2 => walker_transform.translation.x -= 1.0,
        3 => walker_transform.translation.y += 1.0,
        4 => walker_transform.translation.y -= 1.0,
        _ => {}
    }
}

#[derive(Component)]
struct Walker;
