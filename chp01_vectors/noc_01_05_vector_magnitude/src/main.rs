use bevy::{
    math::FloatPow,
    prelude::*,
    window::{PrimaryWindow, WindowResolution},
};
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

    let rectangle = Mesh2d(meshes.add(Rectangle::new(WIDTHF / 2.0 - 50.0, 50.0)));
    let color_pink = MeshMaterial2d(materials.add(Color::srgb(1.0, 0.82, 0.77)));
    let rectangle_transform =
        Transform::from_xyz((-WIDTHF / 2.0 + 50.0) / 2.0, HEIGHTF / 2.0 - 50.0, 0.0);

    commands.spawn((rectangle, color_pink, rectangle_transform));
}

fn update(
    mut gizmos: Gizmos,
    window: Single<&Window, With<PrimaryWindow>>,
    q_camera: Single<(&Camera, &GlobalTransform)>,
    mut rectangle: Single<(&mut Transform, &mut Mesh2d)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (camera, camera_transform) = q_camera.into_inner();
    let color_blue = Color::srgb(0.56, 0.85, 0.98);
    let (mut rectangle_transform, mut rectangle_mesh) = rectangle.into_inner();

    // in bevy the mouse position is in viewport coordinates, but, we draw our gizmos with world coordinates.
    // bevy gives us the utility function viewport_to_world() to make this conversion simpler

    match window.cursor_position() {
        Some(cursor_position) => {
            let world_position_result = camera
                .viewport_to_world(camera_transform, cursor_position)
                .map(|ray| ray.origin.truncate());
            match world_position_result {
                Ok(world_position) => {
                    gizmos.line_2d(Vec2::new(0.0, 0.0), world_position, color_blue);
                    let cursor_vec_mag = ((world_position.x * world_position.x)
                        + (world_position.y * world_position.y))
                        .sqrt();
                    let max_magnitude =
                        ((WIDTHF / 2.0).squared() + (HEIGHTF / 2.0).squared()).sqrt();
                    let new_rect_length = map(0.0, max_magnitude, 0.0, 1180.0, cursor_vec_mag);
                    rectangle_transform.translation.x =
                        -(WIDTHF / 2.0) + 50.0 + (new_rect_length / 2.0);
                    rectangle_mesh.0 = meshes.add(Rectangle::new(new_rect_length, 50.0));
                }
                Err(_) => {}
            }
        }
        None => {}
    }
}

// primitive utility map function for mapping values from one range to another
fn map(input_min: f32, input_max: f32, output_min: f32, output_max: f32, input_t: f32) -> f32 {
    ((output_max - output_min) / (input_max - input_min)) * (input_t - input_min) + output_min
}
