use bevy::{prelude::*, window::WindowResolution};
use rand;
use rand_distr::{self, Distribution};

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
        .add_systems(Update, update)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn update(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mean = 0.0;
    let std_dev = 120.0;

    // This constructor only panics if the standard deviation is not finite
    // so it is safe to unwrap
    let normal_distr = rand_distr::Normal::new(mean, std_dev).unwrap();
    let sample = normal_distr.sample(&mut rand::rng());

    let circle = Mesh2d(meshes.add(Circle::new(25.0)));
    let pink_transp_color = MeshMaterial2d(materials.add(Color::srgba(1.0, 0.77, 0.82, 0.25)));
    let circle_transform = Transform::from_xyz(sample, 0.0, 0.0);

    commands.spawn((circle, pink_transp_color, circle_transform));
}
