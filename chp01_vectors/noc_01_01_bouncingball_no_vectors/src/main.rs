// Note that while I attempted to avoid it, it is virtually impossible to not interact with vectors in some way in bevy.
// To mimic the desired data abstraction, I created a monolithic struct to keep track of all values separately.
use bevy::{prelude::*, window::WindowResolution};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 640;

const TOP_BORDER: f32 = HEIGHT as f32 / 2.0;
const BOTTOM_BORDER: f32 = -(HEIGHT as f32) / 2.0;
const RIGHT_BORDER: f32 = WIDTH as f32 / 2.0;
const LEFT_BORDER: f32 = -(WIDTH as f32) / 2.0;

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

    let x_speed: f32 = 5.0;
    let y_speed: f32 = 5.0;

    let circle = Mesh2d(meshes.add(Circle::new(25.0)));
    let pink_color = MeshMaterial2d(materials.add(Color::srgb(1.0, 0.77, 0.82)));
    let ball_transform = Transform::from_xyz(0.0, 0.0, 0.0);
    let bounce = Bounce {
        left_limit: LEFT_BORDER,
        right_limit: RIGHT_BORDER,
        top_limit: TOP_BORDER,
        bottom_limit: BOTTOM_BORDER,
        x_speed,
        y_speed,
    };
    commands.spawn((circle, pink_color, ball_transform, bounce));
}
fn update(mut query: Query<(&mut Bounce, &mut Transform)>) {
    let (mut bounce, mut ball_transform) = query.single_mut().unwrap();

    ball_transform.translation.x += bounce.x_speed;
    ball_transform.translation.y += bounce.y_speed;

    if ball_transform.translation.x > bounce.right_limit
        || ball_transform.translation.x < bounce.left_limit
    {
        bounce.x_speed = bounce.x_speed * -1.0;
    }
    if ball_transform.translation.y > bounce.top_limit
        || ball_transform.translation.y < bounce.bottom_limit
    {
        bounce.y_speed = bounce.y_speed * -1.0;
    }
}

// generic component for any entity which is meant to bounce within a constrained area
#[derive(Component)]
struct Bounce {
    left_limit: f32,
    right_limit: f32,
    top_limit: f32,
    bottom_limit: f32,
    x_speed: f32,
    y_speed: f32,
}
