//! Tegning i farvenumre. Banen er 160 brede punkter, hver to billedpunkter.
use crate::{art, icons, Game, Screen};
use crate::{BACK_X, FOOT_STEP, FOOT_W, FOOT_X, FOOT_Y, GRID_X, GRID_Y, PAUSE_STEP, PAUSE_W, PAUSE_X, PAUSE_Y, SKILL_PAGE, TAB_W};
use crate::{BAR_Y, BUTTON_W, BUTTON_X, HEIGHT, PICK_W, PICK_X, PICK_Y, RATING_W, RATING_X, RATING_Y, SLOT_W, STATUS_Y, WIDTH};
use mose_rules::{State, LEVELS, PER_RATING, SLOTS};

const BLACK: u8 = 0;
const WHITE: u8 = 1;
const RED: u8 = 2;
const YELLOW: u8 = 7;
const ORANGE: u8 = 8;
const DARK: u8 = 11;
const GREY: u8 = 12;
const LIGHT: u8 = 15;
/// De fire farveværdier i jord og figurer: luft, brun, mos, lysegrå.
const VALUES: [u8; 4] = [BLACK, 9, 13, LIGHT];
/// En farve pr. sværhedsgrad.
const RATING_COLOUR: [u8; 4] = [13, 7, 8, 10];

struct Canvas<'a>(&'a mut [u8]);

impl Canvas<'_> {
    fn dot(&mut self, x: i32, y: i32, c: u8) {
        if (0..WIDTH as i32).contains(&x) && (0..HEIGHT as i32).contains(&y) {
            self.0[y as usize * WIDTH + x as usize] = c;
        }
    }
    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for py in y..y + h {
            for px in x..x + w {
                self.dot(px, py, c);
            }
        }
    }
    fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        self.fill(x, y, w, 1, c);
        self.fill(x, y + h - 1, w, 1, c);
        self.fill(x, y, 1, h, c);
        self.fill(x + w - 1, y, 1, h, c);
    }
    /// Skrift med brede punkter: 8 billedpunkter pr. tegn, 5 linjer høj.
    fn text(&mut self, x: i32, y: i32, s: &str, c: u8) {
        for (n, ch) in s.chars().enumerate() {
            let g = art::glyph(ch);
            for row in 0..5 {
                for col in 0..3 {
                    if g & (0x4000 >> (row * 3 + col)) != 0 {
                        self.fill(x + n as i32 * 8 + col * 2, y + row, 2, 1, c);
                    }
                }
            }
        }
    }
    fn centred(&mut self, y: i32, s: &str, c: u8) {
        self.text((WIDTH as i32 - s.chars().count() as i32 * 8 + 2) / 2, y, s, c);
    }
    /// En knap, 16 høj, med teksten midt i.
    fn button(&mut self, x: i32, y: i32, w: i32, s: &str, fill: u8, ink: u8) {
        self.fill(x, y, w, 16, fill);
        self.text(x + (w - s.chars().count() as i32 * 8 + 2) / 2, y + 5, s, ink);
    }
    /// Tekst i tre gange størrelsen, til titlen.
    fn big(&mut self, y: i32, s: &str, c: u8) {
        let mut x = (WIDTH as i32 - s.len() as i32 * 24 + 6) / 2;
        for ch in s.chars() {
            let g = art::glyph(ch);
            for row in 0..5 {
                for col in 0..3 {
                    if g & (0x4000 >> (row * 3 + col)) != 0 {
                        self.fill(x + col * 6, y + row * 4, 6, 4, c);
                    }
                }
            }
            x += 24;
        }
    }
    /// En figur med øverste venstre hjørne i banens (x, y).
    fn figure(&mut self, frame: usize, left: bool, x: i32, y: i32) {
        let art = art::FRAMES[frame];
        for row in 0..8 {
            for col in 0..4 {
                let c = art[row * 4 + if left { 3 - col } else { col }];
                let colour = match c {
                    b'g' => VALUES[2],
                    b'b' => VALUES[1],
                    b'e' | b'r' => VALUES[3],
                    _ => continue,
                };
                self.fill((x + col as i32) * 2, y + row as i32, 2, 1, colour);
            }
        }
    }
    fn icon(&mut self, n: usize, x: i32, y: i32, grey: bool) {
        for (row, values) in icons::ICONS[n].iter().enumerate() {
            for (col, &v) in values.iter().enumerate() {
                if v != 0 {
                    self.fill(x + col as i32 * 2, y + row as i32, 2, 1, if grey { DARK } else { VALUES[v as usize] });
                }
            }
        }
    }
}

pub fn all(game: &Game, pixels: &mut [u8]) {
    let mut c = Canvas(pixels);
    c.fill(0, 0, WIDTH as i32, HEIGHT as i32, BLACK);
    match (game.help, game.screen) {
        (Some(page), _) => help(&mut c, game, page),
        (None, Screen::Menu) => menu(&mut c, game),
        (None, _) => play(&mut c, game),
    }
    cursor(&mut c, game);
}

fn menu(c: &mut Canvas, game: &Game) {
    let (rating, n) = game.rating();
    let t = game.texts();
    c.big(14, "MOSEFOLKET", VALUES[2]);
    c.centred(42, t.subtitle, LIGHT);
    for (k, name) in t.ratings.iter().enumerate() {
        let x = RATING_X + k as i32 * RATING_W;
        let lit = k == rating;
        c.button(x + 2, RATING_Y, RATING_W - 4, name, if lit { RATING_COLOUR[k] } else { DARK }, if lit { BLACK } else { WHITE });
    }
    for k in 0..PER_RATING {
        let x = PICK_X + k as i32 * PICK_W;
        let done = game.done[rating * PER_RATING + k];
        c.fill(x + 1, PICK_Y, PICK_W - 2, 16, if done { VALUES[1] } else { DARK });
        if k == n {
            c.frame(x + 1, PICK_Y, PICK_W - 2, 16, WHITE);
        }
        let label = (k + 1).to_string();
        c.text(x + (PICK_W - label.len() as i32 * 8 + 2) / 2, PICK_Y + 5, &label, if k == n { WHITE } else { LIGHT });
    }
    c.centred(110, t.levels[game.level], WHITE);
    c.centred(122, &format!("{} {} {} {}", t.rescue, LEVELS[game.level].need, t.of, LEVELS[game.level].total), GREY);
    c.centred(138, t.begin, YELLOW);
    for k in 0..8 {
        c.figure(art::WALK1 + k % 2, false, 46 + k as i32 * 9, 160);
    }
    c.figure(art::LAMP1, false, 122, 152);
    c.figure(art::LAMP2, false, 122, 160);
    let music = if game.music_on { t.music_on } else { t.music_off };
    for (k, label) in [music, t.language, t.help].iter().enumerate() {
        c.button(FOOT_X + k as i32 * FOOT_STEP, FOOT_Y, FOOT_W, label, DARK, WHITE);
    }
}

fn help(c: &mut Canvas, game: &Game, page: usize) {
    let t = game.texts();
    for (k, name) in t.tabs.iter().enumerate() {
        let lit = k == page;
        c.button(k as i32 * TAB_W, 0, TAB_W - 8, name, if lit { WHITE } else { DARK }, if lit { BLACK } else { WHITE });
    }
    if page == SKILL_PAGE {
        for k in 0..16 {
            let (x, y) = (GRID_X + (k % 8) as i32 * SLOT_W, GRID_Y + (k / 8) as i32 * PAUSE_STEP);
            if k == game.help_skill {
                c.fill(x, y, SLOT_W - 1, 16, DARK);
                c.frame(x, y, SLOT_W - 1, 16, WHITE);
            }
            c.icon(k, x + 8, y, false);
        }
        c.centred(80, t.skills[game.help_skill], YELLOW);
        for (n, line) in t.about[game.help_skill].iter().enumerate() {
            c.centred(96 + n as i32 * 8, line, WHITE);
        }
        c.centred(152, t.skill_hint, GREY);
    } else {
        for (n, line) in t.pages[page].iter().enumerate() {
            c.text(8, 24 + n as i32 * 8, line, LIGHT);
        }
    }
    c.button(BACK_X, FOOT_Y, FOOT_W, t.back, DARK, WHITE);
}

fn pause_menu(c: &mut Canvas, game: &Game) {
    let t = game.texts();
    c.fill(56, 8, 208, 168, BLACK);
    c.frame(56, 8, 208, 168, LIGHT);
    c.centred(17, t.paused, YELLOW);
    let lines = [
        (t.resume, ""),
        (t.restart, "R"),
        (if game.music_on { t.pause_music_on } else { t.pause_music_off }, "M"),
        (t.pause_language, "L"),
        (t.pause_help, "H"),
        (t.levels_button, ""),
    ];
    for (k, (label, key)) in lines.iter().enumerate() {
        let y = PAUSE_Y + k as i32 * PAUSE_STEP;
        let lit = k == game.item;
        c.button(PAUSE_X, y, PAUSE_W, label, if lit { WHITE } else { DARK }, if lit { BLACK } else { WHITE });
        c.text(PAUSE_X + PAUSE_W - 10, y + 5, key, if lit { BLACK } else { GREY });
    }
}

fn play(c: &mut Canvas, game: &Game) {
    let w = &game.world;
    for y in 0..176u8 {
        for x in 0..160u8 {
            let v = w.point(x, y);
            if v != 0 {
                c.fill(x as i32 * 2, y as i32, 2, 1, VALUES[v as usize]);
            }
        }
    }
    let lv = w.level();
    c.figure(art::STUMP1, false, lv.ex as i32, lv.ey as i32);
    c.figure(art::STUMP2, false, lv.ex as i32, lv.ey as i32 + 8);
    c.figure(art::LAMP1, false, lv.gx as i32, lv.gy as i32);
    c.figure(art::LAMP2, false, lv.gx as i32, lv.gy as i32 + 8);
    for i in 0..w.out() as usize {
        let f = w.figure(i);
        let (x, y) = (f.x as i32, f.y as i32);
        let step = (f.x & 1) as usize;
        let beat = (f.count >> 1 & 1) as usize;
        let frame = match f.state {
            State::None => continue,
            State::Fall => {
                if f.leaf {
                    art::LEAF
                } else {
                    art::FALL
                }
            }
            State::Stop => art::STOP,
            State::Dig | State::Slant => art::DIG1 + beat,
            State::Tunnel => {
                if f.going != 0 {
                    art::WORK
                } else {
                    art::WALK1 + step
                }
            }
            State::Bridge | State::Plank | State::Stairs | State::Wall => art::WORK,
            State::Splat => art::SPLAT,
            State::Climb => art::CLIMB1 + (f.y & 2) as usize / 2,
            State::Jump => art::JUMP,
            State::Balloon => art::FALL,
            State::Blast => art::STOP,
            State::Walk => art::WALK1 + step,
        };
        c.figure(frame, f.left, x, y);
        if f.state == State::Balloon {
            let bx = x * 2 + 4;
            c.fill(bx - 3, y - 11, 6, 1, RED);
            c.fill(bx - 5, y - 10, 10, 5, RED);
            c.fill(bx - 3, y - 5, 6, 1, RED);
            c.fill(bx - 1, y - 4, 1, 4, LIGHT);
            c.dot(bx - 2, y - 9, WHITE);
        }
        if f.state == State::Blast {
            c.text(x * 2 + 1, y - 7, &((f.count as u32 + 11) / 12).to_string(), ORANGE);
        }
    }

    // felterne under markøren, så man kan se, hvem et klik rammer
    if game.cursor.1 < STATUS_Y {
        if let Some(i) = game.under_cursor().next() {
            let f = w.figure(i);
            c.frame(f.x as i32 * 2 - 2, f.y as i32 - 2, 12, 12, WHITE);
        }
    }

    let t = game.texts();
    let name = t.skills[game.skill(game.slot) as usize];
    let status = format!(
        "{:<7} {} {:02}/{:02} {} {:02}/{:02} {} {:03}",
        name, t.out, w.out(), lv.total, t.home, w.saved(), lv.need, t.time, w.secs()
    );
    c.text(2, STATUS_Y + 2, &status, LIGHT);

    for k in 0..SLOTS {
        let x = k as i32 * SLOT_W;
        let count = game.count(k);
        let used = lv.slots[k].1 != 0;
        if k == game.slot {
            c.fill(x, BAR_Y, SLOT_W - 1, 16, DARK);
            c.frame(x, BAR_Y, SLOT_W - 1, 16, WHITE);
        }
        if used {
            c.icon(game.skill(k) as usize, x, BAR_Y, count == 0 && k != game.slot);
            c.text(x + 17, BAR_Y + 6, &format!("{count}"), if count == 0 { GREY } else { YELLOW });
        }
    }
    for (n, label) in ["=", "R", "B"].iter().enumerate() {
        let x = BUTTON_X + n as i32 * BUTTON_W;
        let lit = n == 0 && game.paused;
        c.fill(x + 1, BAR_Y, BUTTON_W - 2, 16, if lit { YELLOW } else { DARK });
        let colour = if lit { BLACK } else { WHITE };
        if n == 0 {
            c.fill(x + 6, BAR_Y + 4, 3, 8, colour);
            c.fill(x + 12, BAR_Y + 4, 3, 8, colour);
        } else {
            c.text(x + 8, BAR_Y + 5, label, colour);
        }
    }

    if game.paused {
        pause_menu(c, game);
    }
    if game.screen == Screen::Ended {
        c.fill(48, 60, 224, 52, BLACK);
        c.frame(48, 60, 224, 52, LIGHT);
        let (rating, n) = game.rating();
        let title = match (w.won(), n + 1 == PER_RATING) {
            (true, true) => format!("{} {}", t.ratings[rating], t.cleared),
            (true, false) => t.well_done.to_string(),
            (false, _) => t.try_again.to_string(),
        };
        c.centred(70, &title, if w.won() { VALUES[2] } else { ORANGE });
        c.centred(84, &format!("{} {} {} {}", t.home, w.saved(), t.of, lv.need), WHITE);
        c.centred(98, t.next, YELLOW);
    }
}

fn cursor(c: &mut Canvas, game: &Game) {
    let (x, y) = game.cursor;
    for d in 3..7 {
        c.dot(x - d, y, WHITE);
        c.dot(x + d, y, WHITE);
        c.dot(x, y - d, WHITE);
        c.dot(x, y + d, WHITE);
    }
    c.dot(x, y, WHITE);
}
