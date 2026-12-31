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
        .init_gizmo_group::<ThickGizmo>()
        .init_gizmo_group::<ThinGizmo>()
        .add_systems(
            Startup,
            (setup, set_thick_gizmo_config, set_thin_gizmo_config),
        )
        .add_systems(Update, update)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn update(
    mut gizmos: Gizmos,
    mut thick_gizmos: Gizmos<ThickGizmo>,
    q_camera: Single<(&Camera, &GlobalTransform)>,
    window: Single<&Window>,
) {
    let (camera, camera_transform) = q_camera.into_inner();
    let color_pink = Color::srgb(1.0, 0.82, 0.77);
    let color_yellow = Color::srgb(0.9, 0.9, 0.58);

    match window.cursor_position() {
        Some(cursor_position) => {
            let world_position_result = camera
                .viewport_to_world(camera_transform, cursor_position)
                .map(|ray| ray.origin.truncate());

            match world_position_result {
                Ok(world_position) => {
                    gizmos.line_2d(Vec2::new(0.0, 0.0), world_position, color_pink);
                    // for Example sake we will compute the norm using the formula described in the book directly on a 2-D vector
                    let vector_to_norm = world_position.clone();
                    let vector_mag = ((vector_to_norm.x as f32).squared()
                        + (vector_to_norm.y as f32).squared())
                    .sqrt();
                    let norm_vector = (1.0 / vector_mag) * vector_to_norm;

                    // note that since the magnitude of a normalized vector is by definition 1,
                    //you will barely see it given the size and nature of bevy's world space
                    thick_gizmos.line_2d(Vec2::new(0.0, 0.0), norm_vector, color_yellow);
                }
                Err(_) => {}
            }
        }
        None => {}
    }
}

fn set_thick_gizmo_config(mut config_store: ResMut<GizmoConfigStore>) {
    let (config, _) = config_store.config_mut::<ThickGizmo>();

    config.line.width = 10.0;
}

fn set_thin_gizmo_config(mut config_store: ResMut<GizmoConfigStore>) {
    let (config, _) = config_store.config_mut::<ThinGizmo>();

    config.line.width = 5.0;
}

#[derive(Default, Reflect, GizmoConfigGroup)]
struct ThickGizmo {}

#[derive(Default, Reflect, GizmoConfigGroup)]
struct ThinGizmo {}
