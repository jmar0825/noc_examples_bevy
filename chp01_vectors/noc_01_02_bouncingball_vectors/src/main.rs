use std::ops::{Add, Div, Mul, Sub};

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

    let circle = Mesh2d(meshes.add(Circle::new(25.0)));
    let pink_color = MeshMaterial2d(materials.add(Color::srgb(1.0, 0.77, 0.82)));
    let ball_transform = Transform::from_xyz(0.0, 0.0, 0.0);
    let ball_velocity = Velocity(Vec2::<f32>::new(2.5, 5.0));

    commands.spawn((circle, pink_color, ball_transform, ball_velocity));
}

fn update(mut query: Query<(&mut Transform, &mut Velocity)>) {
    // we only spawn one ball so this is safe to unwrap
    let (mut ball_transform, mut ball_velocity) = query.single_mut().unwrap();

    // bevy's logic with how we update an entity's transform somewhat defeats the purpose of the example
    // since we had to use a vector from the start
    // it does let us abstract the velocity into it's own component which is convenient
    ball_transform.translation.x += ball_velocity.0.x;
    ball_transform.translation.y += ball_velocity.0.y;

    if ball_transform.translation.x > RIGHT_BORDER || ball_transform.translation.x < LEFT_BORDER {
        ball_velocity.0.x = ball_velocity.0.x * -1.0;
    }

    if ball_transform.translation.y > TOP_BORDER || ball_transform.translation.y < BOTTOM_BORDER {
        ball_velocity.0.y = ball_velocity.0.y * -1.0;
    }
}

#[derive(Component)]
struct Velocity(Vec2<f32>);

#[derive(Component)]
struct Vec2<T: Num> {
    x: T,
    y: T,
}

impl Vec2<f32> {
    fn new(x: f32, y: f32) -> Self {
        Vec2 { x, y }
    }
}

trait NumOps<Rhs = Self, Output = Self>:
    Add<Rhs, Output = Output>
    + Sub<Rhs, Output = Output>
    + Mul<Rhs, Output = Output>
    + Div<Rhs, Output = Output>
{
}

trait Num: PartialEq + NumOps + Sized {}

impl NumOps for f32 {}
impl Num for f32 {}
