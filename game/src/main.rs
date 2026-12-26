//! Mosefolket i Bevy. Billedet tegnes af `mose-front` i 320 x 200 farvenumre; her læses mus og taster, tiden går, og billedet
//! lægges op i vinduet.
//!
//! `mosefolket [BANE]` starter direkte på en bane. `MOSE_SHOT=fil.png` gemmer et skærmbillede efter lidt tid og slutter.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::{
    asset::RenderAssetUsages,
    input::mouse::AccumulatedMouseScroll,
    prelude::*,
    render::{
        render_resource::{Extent3d, TextureDimension, TextureFormat},
        view::screenshot::{save_to_disk, Screenshot},
    },
    window::{CursorOptions, PrimaryWindow},
};
use mose_front::{palette, Game, Press, Screen, HEIGHT, WIDTH};

#[derive(Resource)]
struct Play {
    game: Game,
    picture: Handle<Image>,
    indices: Vec<u8>,
    /// Hvor markøren er, når den styres med piletasterne.
    keys_at: Vec2,
}

fn main() -> AppExit {
    App::new()
        .add_plugins(
            DefaultPlugins.set(ImagePlugin::default_nearest()).set(WindowPlugin {
                primary_window: Some(Window { title: "Mosefolket".into(), resolution: (960, 600).into(), ..default() }),
                primary_cursor_options: Some(CursorOptions { visible: false, ..default() }),
                ..default()
            }),
        )
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, setup)
        .add_systems(Update, (input, tick, paint, shot).chain())
        .run()
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let size = Extent3d { width: WIDTH as u32, height: HEIGHT as u32, depth_or_array_layers: 1 };
    let picture = images.add(Image::new_fill(size, TextureDimension::D2, &[0, 0, 0, 255], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default()));
    commands.spawn(Camera2d);
    commands.spawn(Sprite::from_image(picture.clone()));
    let mut game = Game::default();
    if let Some(level) = std::env::args().nth(1).and_then(|a| a.parse::<usize>().ok()) {
        game.start(level.saturating_sub(1));
    }
    commands.insert_resource(Play { game, picture, indices: vec![0; WIDTH * HEIGHT], keys_at: Vec2::new(160.0, 150.0) });
}

/// Hele gange forstørrelse, så punkterne bliver lige store.
fn scale(window: &Window) -> f32 {
    let physical = (window.physical_width() / WIDTH as u32).min(window.physical_height() / HEIGHT as u32).max(1);
    physical as f32 / window.scale_factor()
}

fn input(
    mut play: ResMut<Play>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    wheel: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut moved: MessageReader<CursorMoved>,
    mut exit: MessageWriter<AppExit>,
) {
    let size = Vec2::new(WIDTH as f32, HEIGHT as f32);
    let s = scale(&window);
    let corner = (window.size() - size * s) / 2.0;
    // Musen flytter kun markøren, når den selv bliver flyttet, så piletasterne også kan bruges.
    if let Some(m) = moved.read().last() {
        play.keys_at = ((m.position - corner) / s).clamp(Vec2::ZERO, size - 1.0);
    }
    if play.game.screen != Screen::Menu {
        let mut way = Vec2::ZERO;
        for (key, step) in [(KeyCode::ArrowLeft, Vec2::NEG_X), (KeyCode::ArrowRight, Vec2::X), (KeyCode::ArrowUp, Vec2::NEG_Y), (KeyCode::ArrowDown, Vec2::Y)] {
            if keys.pressed(key) {
                way += step;
            }
        }
        play.keys_at = (play.keys_at + way * 100.0 * time.delta_secs()).clamp(Vec2::ZERO, size - 1.0);
    }
    let at = play.keys_at;
    play.game.point(at.x as i32, at.y as i32);

    const DIGITS: [KeyCode; 8] =
        [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8];
    for (n, key) in DIGITS.into_iter().enumerate() {
        if keys.just_pressed(key) {
            play.game.press(Press::Slot(n));
        }
    }
    for (key, press) in [
        (KeyCode::Space, Press::Pause),
        (KeyCode::KeyP, Press::Pause),
        (KeyCode::KeyR, Press::Restart),
        (KeyCode::KeyQ, Press::SlotBy(-1)),
        (KeyCode::KeyE, Press::SlotBy(1)),
        (KeyCode::ArrowLeft, Press::Left),
        (KeyCode::ArrowRight, Press::Right),
        (KeyCode::Enter, Press::Click),
    ] {
        if keys.just_pressed(key) {
            play.game.press(press);
        }
    }
    if keys.just_pressed(KeyCode::Escape) {
        if play.game.screen == Screen::Menu {
            exit.write(AppExit::Success);
        } else {
            play.game.press(Press::Menu);
        }
    }
    if buttons.just_pressed(MouseButton::Left) {
        play.game.press(Press::Click);
    }
    if buttons.just_pressed(MouseButton::Right) {
        play.game.press(Press::Pause);
    }
    if wheel.delta.y != 0.0 {
        play.game.press(Press::SlotBy(if wheel.delta.y > 0.0 { -1 } else { 1 }));
    }
}

fn tick(mut play: ResMut<Play>, time: Res<Time>) {
    play.game.advance(time.delta_secs());
}

fn paint(
    mut play: ResMut<Play>,
    mut images: ResMut<Assets<Image>>,
    mut sprite: Single<&mut Sprite>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    sprite.custom_size = Some(Vec2::new(WIDTH as f32, HEIGHT as f32) * scale(&window));
    let Play { game, picture, indices, .. } = &mut *play;
    game.draw(indices);
    let colours = palette();
    if let Some(mut image) = images.get_mut(&*picture) {
        if let Some(data) = image.data.as_mut() {
            for (out, &n) in data.chunks_exact_mut(4).zip(indices.iter()) {
                out[..3].copy_from_slice(&colours[n as usize]);
            }
        }
    }
}

/// Til at prøve spillet uden en skærm at se på.
fn shot(mut commands: Commands, mut frames: Local<u32>, mut exit: MessageWriter<AppExit>) {
    let Ok(path) = std::env::var("MOSE_SHOT") else { return };
    *frames += 1;
    if *frames == 120 {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    } else if *frames == 180 {
        exit.write(AppExit::Success);
    }
}
