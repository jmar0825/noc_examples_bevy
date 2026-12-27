use bevy::{
    prelude::*,
    window::{PrimaryWindow, WindowResolution},
};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 640;

const WIDTHF: f32 = 1280.0;
const HEIGHTF: f32 = 640.0;

const TOP_LEFT_CORNER: Vec2 = Vec2 {
    x: -WIDTHF / 2.0,
    y: HEIGHTF / 2.0,
};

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
    window: Single<&Window, With<PrimaryWindow>>,
    q_camera: Single<(&Camera, &GlobalTransform)>,
) {
    let (camera, camera_transform) = q_camera.into_inner();
    let pink_color = Color::srgb(1.0, 0.77, 0.82);
    let green_color = Color::srgb(0.2, 0.8, 0.2);

    // We represent the center vector with a line from the top left corner to the origin
    gizmos.line_2d(TOP_LEFT_CORNER, Vec2::new(0.0, 0.0), pink_color);

    // drawing a line representing the vector of the mouse position
    // in the case that the cursor is not in our window, or there was an error mapping the viewport to world space
    // we simply redraw the line to the origin as a placeholder

    // graphically, the subtraction of two vectors can be represented by having both vectors originate from the same point
    // and draw a vector from the tip of the subtrahend to the tip of the minuend
    // this vector is green in the rendering to note the difference
    match window.cursor_position() {
        Some(cursor_position) => {
            let world_position_res = camera
                .viewport_to_world(camera_transform, cursor_position)
                .map(|ray| ray.origin.truncate());
            match world_position_res {
                Ok(world_position) => {
                    gizmos.line_2d(TOP_LEFT_CORNER, world_position, pink_color);
                    gizmos.line_2d(Vec2::new(0.0, 0.0), world_position, green_color);
                }
                Err(_) => {
                    gizmos.line_2d(TOP_LEFT_CORNER, Vec2::new(0.0, 0.0), pink_color);
                }
            }
        }
        None => {
            gizmos.line_2d(TOP_LEFT_CORNER, Vec2::new(0.0, 0.0), pink_color);
        }
    }
    // graphically, the subtraction of two vectors can be represented by having both vectors originate from the same point
    // and draw a vector from the tip of the subtrahend to the tip of the minuend
}
