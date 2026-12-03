use bevy::prelude::*;

/// Movement speed of a colonist, in pixels per second.
const COLONIST_SPEED: f32 = 250.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bevy Colony".into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.12, 0.14, 0.12)))
        .add_systems(Startup, setup)
        .add_systems(Update, move_colonist)
        .run();
}

/// Marks the entity the player controls.
#[derive(Component)]
struct Colonist;

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    // A placeholder colonist: a coloured square until we have real art.
    commands.spawn((
        Colonist,
        Sprite::from_color(Color::srgb(0.85, 0.65, 0.3), Vec2::splat(32.0)),
        Transform::default(),
    ));
}

/// Moves the colonist with WASD or the arrow keys.
fn move_colonist(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut colonists: Query<&mut Transform, With<Colonist>>,
) {
    let mut direction = Vec2::ZERO;
    if keys.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
        direction.y += 1.0;
    }
    if keys.any_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
        direction.y -= 1.0;
    }
    if keys.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) {
        direction.x -= 1.0;
    }
    if keys.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) {
        direction.x += 1.0;
    }

    let delta = direction.normalize_or_zero() * COLONIST_SPEED * time.delta_secs();
    for mut transform in &mut colonists {
        transform.translation += delta.extend(0.0);
    }
}
