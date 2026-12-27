//! Mosefolket i Bevy, gennem Bevy Retro. Billedet tegnes af `mose-front` i 320 x 200 farvenumre og lægges på et `Canvas`; her
//! læses mus og taster, og tiden går.
//!
//! `mosefolket [BANE]` starter direkte på en bane. `--frames N --picture fil.ppm` gemmer et billede og slutter.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::{
    input::mouse::AccumulatedMouseScroll,
    prelude::*,
    sound::{Beep, Sound, Tone, Wave},
    window::{CursorOptions, PrimaryWindow},
};
use mose_front::{
    happened,
    music::{Player, Wave as MusicWave},
    palette, Game, Press, Screen, HEIGHT, WIDTH, WON,
};

#[derive(Resource)]
struct Play {
    game: Game,
    /// Hvor markøren er, når den styres med piletasterne.
    keys_at: Vec2,
}

/// Musikken går 50 billeder i sekundet, uanset hvor tit der tegnes.
#[derive(Resource, Default)]
struct Music {
    player: Player,
    time: f32,
}

fn main() -> AppExit {
    let mut game = Game::default();
    if let Some(level) = std::env::args().nth(1).and_then(|a| a.parse::<usize>().ok()) {
        game.start(level.saturating_sub(1));
    }
    let mut canvas = Canvas::new(WIDTH as u16, HEIGHT as u16);
    canvas.palette = palette();
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(canvas)
        .insert_resource(Play { game, keys_at: Vec2::new(160.0, 150.0) })
        .add_systems(Startup, hide_pointer)
        .init_resource::<Music>()
        .add_systems(Update, (input, tick, sounds, paint).chain())
        .run()
}

/// Spillet tegner selv sigtekornet.
fn hide_pointer(mut pointer: Single<&mut CursorOptions, With<PrimaryWindow>>) {
    pointer.visible = false;
}

fn input(
    mut play: ResMut<Play>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    wheel: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    mut moved: MessageReader<CursorMoved>,
    mut exit: MessageWriter<AppExit>,
) {
    let size = Vec2::new(WIDTH as f32, HEIGHT as f32);
    // Musen flytter kun markøren, når den selv bliver flyttet, så piletasterne også kan bruges.
    if let Some(m) = moved.read().last() {
        play.keys_at = m.position.clamp(Vec2::ZERO, size - 1.0);
    }
    // i menuerne flytter piletasterne valget, ikke markøren
    if play.game.screen != Screen::Menu && !play.game.paused && play.game.help.is_none() {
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
        (KeyCode::ArrowUp, Press::Up),
        (KeyCode::ArrowDown, Press::Down),
        (KeyCode::Enter, Press::Start),
        (KeyCode::KeyM, Press::Music),
        (KeyCode::KeyL, Press::Language),
        (KeyCode::KeyH, Press::Help),
    ] {
        if keys.just_pressed(key) {
            play.game.press(press);
        }
    }
    if keys.just_pressed(KeyCode::Escape) {
        if play.game.screen == Screen::Menu && play.game.help.is_none() {
            exit.write(AppExit::Success);
        } else {
            play.game.press(Press::Back);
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

fn sounds(mut play: ResMut<Play>, mut music: ResMut<Music>, mut sound: ResMut<Sound>, time: Res<Time>) {
    let music = &mut *music;
    music.player.choose(play.game.tune());
    music.time = (music.time + time.delta_secs()).min(0.1);
    let mut voices = None;
    while music.time >= 0.02 {
        music.time -= 0.02;
        voices = Some(music.player.tick());
    }
    if let Some(voices) = voices {
        for (n, voice) in voices.into_iter().enumerate() {
            let tone = voice.filter(|_| play.game.music_on).map(|v| Tone {
                hz: v.hz,
                volume: v.volume,
                wave: match v.wave {
                    MusicWave::Square => Wave::Square,
                    MusicWave::Soft => Wave::Soft,
                    MusicWave::Saw => Wave::Saw,
                    MusicWave::Noise => Wave::Noise,
                },
            });
            sound.hold(n as u8, tone);
        }
    }
    // effekterne har den fjerde stemme for sig selv
    let events = play.game.take_events();
    let beep = |wave, from_hz, to_hz, seconds| Beep { wave, from_hz, to_hz, volume: 0.8, seconds };
    let effect = if events & WON != 0 {
        Some(beep(Wave::Square, 400.0, 1600.0, 0.7))
    } else if events & (happened::SPLAT | happened::BLAST) != 0 {
        Some(beep(Wave::Noise, 2000.0, 400.0, 0.3))
    } else if events & happened::HOME != 0 {
        Some(beep(Wave::Soft, 700.0, 1400.0, 0.25))
    } else if events & happened::SKILL != 0 {
        Some(beep(Wave::Square, 500.0, 700.0, 0.1))
    } else {
        None
    };
    if let Some(effect) = effect {
        sound.play(3, effect);
    }
}

fn paint(play: Res<Play>, mut canvas: ResMut<Canvas>) {
    play.game.draw(canvas.pixels_mut());
}
