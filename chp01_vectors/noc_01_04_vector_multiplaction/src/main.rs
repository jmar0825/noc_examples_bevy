use bevy::{prelude::*, window::WindowResolution};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 640;

const WIDTHF: f32 = 1280.0;
const HEIGHTF: f32 = 640.0;

const TOP_LEFT_CORNER: Vec2 = Vec2 {
    x: -WIDTHF / 2.0,
    y: HEIGHTF / 2.0,
};
const ORIGIN: Vec2 = Vec2 { x: 0.0, y: 0.0 };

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
    mut gizmos: Gizmos,
    window: Single<&Window>,
    camera_bundle: Single<(&Camera, &GlobalTransform)>,
) {
    let (camera, camera_transform) = camera_bundle.into_inner();
    let pink_color = Color::srgb(1.0, 0.77, 0.82);
    let green_color = Color::srgb(0.2, 0.8, 0.2);

    match window.cursor_position() {
        Some(cursor_position) => {
            let world_position_res = camera
                .viewport_to_world(camera_transform, cursor_position)
                .map(|ray| ray.origin.truncate());
            match world_position_res {
                Ok(world_position) => {
                    gizmos.line_2d(ORIGIN, world_position, pink_color);
                    gizmos.line_2d(ORIGIN, 0.5 * world_position, green_color);
                }
                Err(_) => {}
            }
        }
        None => {}
    }
}
