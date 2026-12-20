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
        .add_systems(Update, update_counts)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    let rect_width = WIDTHF / 20.0;
    let rect_half_width = WIDTHF / 40.0;
    for i in 0..20 {
        commands.spawn((
            Mesh2d(meshes.add(Rectangle::new(rect_width, 0.0))),
            MeshMaterial2d(materials.add(Color::srgb(1.0, 0.77, 0.82))),
            Transform::from_xyz(
                (-WIDTHF / 2.0) + rect_half_width + (rect_width * i as f32),
                -HEIGHTF / 2.0,
                0.0,
            ),
            Rect { id: i, height: 0.0 },
        ));
    }
}

fn update_counts(
    mut query: Query<(&mut Transform, &mut Mesh2d, &mut Rect)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let rect_half_width = WIDTHF / 40.0;

    let rand_rect = rand::random_range(0..20);
    for (mut rect_transform, mut rect_mesh, mut rect) in query.iter_mut() {
        if rect.id == rand_rect {
            rect.height += 1.0;
            rect_transform.translation.y += 0.5;
            rect_mesh.0 = meshes
                .add(Rectangle::new(rect_half_width, rect.height))
                .clone()
        }
    }
}

#[derive(Component)]
struct Rect {
    id: i32,
    height: f32,
}
