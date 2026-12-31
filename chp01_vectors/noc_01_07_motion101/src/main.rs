use bevy::{prelude::*, window::WindowResolution};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 640;

const WIDTHF: f32 = 1280.0;
const HEIGHTF: f32 = 640.0;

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

    let circle = Mesh2d(meshes.add(Circle::new(50.0)));
    let color_pink = MeshMaterial2d(materials.add(Color::srgb(1.0, 0.88, 0.72)));
    let circle_transform = Transform::from_xyz(0.0, 0.0, 0.0);
    let circle_position = Position(Vec2::new(0.0, 0.0));
    let circle_velocity = Velocity(Vec2::new(5.0, 5.0));

    commands.spawn((
        circle,
        color_pink,
        circle_transform,
        circle_position,
        circle_velocity,
    ));
}

fn update(q_mover: Single<(&mut Transform, &mut Position, &Velocity)>) {
    let (mut mover_transform, mut mover_position, mover_velocity) = q_mover.into_inner();
    mover_position.0 = mover_position.0 + mover_velocity.0;
    mover_transform.translation = Vec3::new(mover_position.0.x, mover_position.0.y, 0.0);

    check_edges(&mut mover_position);
}

// Since bevy uses an ECS rather than an object based system for representing things,
// rather than constructin a class, the class members are components, and the class method is a function on just thoese components

fn check_edges(position: &mut Position) {
    if position.0.x > WIDTHF / 2.0 {
        position.0.x = -WIDTHF / 2.0;
    }
    if position.0.x < -WIDTHF / 2.0 {
        position.0.x = WIDTHF / 2.0;
    }

    if position.0.y > HEIGHTF / 2.0 {
        position.0.y = -HEIGHTF / 2.0;
    }
    if position.0.y < -HEIGHTF / 2.0 {
        position.0.y = HEIGHTF / 2.0;
    }
}

#[derive(Component)]
struct Position(Vec2);

#[derive(Component)]
struct Velocity(Vec2);
