use bevy::{
    prelude::*,
    window::{WindowPlugin, WindowResolution},
};
use noc_01_02_bouncingball_vectors_object::PVec2;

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
    // creating a struct to represent the ball similar to the class object used in the example
    let ball = Ball {
        position: PVec2::new(0.0, 0.0),
        velocity: PVec2::new(2.5, 5.0),
        left_border: LEFT_BORDER,
        right_border: RIGHT_BORDER,
        top_border: TOP_BORDER,
        bottom_border: BOTTOM_BORDER,
    };

    commands.spawn((circle, pink_color, ball_transform, ball));
}

fn update(mut query: Query<(&mut Transform, &mut Ball)>) {
    // we only create one ball so it is safe to unwrap
    let (mut ball_transform, mut ball) = query.single_mut().unwrap();

    // with bevy and the ECS model, in order to encapsulate data like this we end up duplicating information
    // in order to achieve abstraction in this way
    ball.update();
    ball_transform.translation.x = ball.position.x;
    ball_transform.translation.y = ball.position.y;
}

// this goes against the ECS philosophy that bevy uses, however I put this example to match the refactor
// in the source examples
#[derive(Component)]
struct Ball {
    position: PVec2<f32>,
    velocity: PVec2<f32>,
    top_border: f32,
    bottom_border: f32,
    left_border: f32,
    right_border: f32,
}

impl Ball {
    fn update(&mut self) {
        self.position = self.position + self.velocity;

        if self.position.x > self.right_border || self.position.x < self.left_border {
            self.velocity.x = self.velocity.x * -1.0;
        }
        if self.position.y > self.top_border || self.position.y < self.bottom_border {
            self.velocity.y = self.velocity.y * -1.0;
        }
    }
}
