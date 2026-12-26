//! Tegning i farvenumre. Banen er 160 brede punkter, hver to billedpunkter.
use crate::{art, icons, Game, Screen, BAR_Y, BUTTON_W, BUTTON_X, HEIGHT, SLOT_W, STATUS_Y, WIDTH};
use mose_rules::{State, LEVELS, SLOTS};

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
        let art = art::FRAMES[frame].as_bytes();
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
    match game.screen {
        Screen::Menu => menu(&mut c, game),
        Screen::Playing | Screen::Ended => play(&mut c, game),
    }
    cursor(&mut c, game);
}

fn menu(c: &mut Canvas, game: &Game) {
    c.big(24, "MOSEFOLKET", VALUES[2]);
    c.centred(56, "FOER MOSEFOLKET HJEM TIL LYGTEN", LIGHT);
    c.centred(84, &format!("BANE {} AF {}", game.level + 1, LEVELS.len()), GREY);
    c.centred(94, LEVELS[game.level].name, WHITE);
    c.text(28, 94, "<<", YELLOW);
    c.text(276, 94, ">>", YELLOW);
    c.centred(128, "KLIK FOR AT BEGYNDE", YELLOW);
    for n in 0..8 {
        c.figure(art::WALK1 + n % 2, false, 46 + n as i32 * 9, 150);
    }
    c.figure(art::LAMP1, false, 122, 142);
    c.figure(art::LAMP2, false, 122, 150);
    c.centred(176, "MUS ELLER PILE OG ENTER", GREY);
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

    let name = game.skill(game.slot).name();
    let status = format!("{:<7} UDE {:02}/{:02} HJEM {:02}/{:02} TID {:03}", name, w.out(), lv.total, w.saved(), lv.need, w.secs());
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
        c.centred(4, "PAUSE", YELLOW);
    }
    if game.screen == Screen::Ended {
        c.fill(48, 60, 224, 52, BLACK);
        c.frame(48, 60, 224, 52, LIGHT);
        c.centred(70, if w.won() { "GODT GAAET!" } else { "PROEV IGEN" }, if w.won() { VALUES[2] } else { ORANGE });
        c.centred(84, &format!("HJEM {} AF {}", w.saved(), lv.need), WHITE);
        c.centred(98, "KLIK FOR AT GAA VIDERE", YELLOW);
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
