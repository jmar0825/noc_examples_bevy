use bevy::{prelude::*, window::WindowResolution};
use noise::NoiseFn;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 640;

const WIDTHF: f32 = 1280.0;
const HEIGHTF: f32 = 640.0;
const SPEED: f64 = 0.02;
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
        .add_systems(Update, update)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    let circle = Mesh2d(meshes.add(Circle::new(25.0)));
    let pink_color = MeshMaterial2d(materials.add(Color::srgb(1.0, 0.77, 0.82)));
    let walker_transform = Transform::from_xyz(0.0, 0.0, 0.0);

    commands.spawn((circle, pink_color, walker_transform, Walker));

    // The t-values are arbitrary but different.
    // If they are set to the same value then the walker will be constrained to the line y = x
    commands.insert_resource(TValues { x: 5.0, y: 100.0 });
}

fn update(mut query: Query<&mut Transform, With<Walker>>, mut t_values: ResMut<TValues>) {
    // Safe to call since there's only one walker that we spawn
    let mut walker_transform = query.single_mut().unwrap();

    let perlin = noise::Perlin::new(1);

    let x_change = map(
        -1.0,
        1.0,
        -WIDTHF / 2.0,
        WIDTHF / 2.0,
        perlin.get([t_values.x]) as f32,
    );
    walker_transform.translation.x = x_change;

    let y_change = map(
        -1.0,
        1.0,
        -HEIGHTF / 2.0,
        HEIGHTF / 2.0,
        perlin.get([t_values.y]) as f32,
    );
    walker_transform.translation.y = y_change;

    t_values.x += SPEED;
    t_values.y += SPEED;
}

fn map(input_min: f32, input_max: f32, output_min: f32, output_max: f32, input_t: f32) -> f32 {
    ((output_max - output_min) / (input_max - input_min)) * (input_t - input_min) + output_min
}

#[derive(Component)]
struct Walker;

#[derive(Resource)]
struct TValues {
    x: f64,
    y: f64,
}
