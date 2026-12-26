//! Mosefolkets skærm og styring. Alt tegnes i 320 x 200 farvenumre, i samme form som en gammel maskines skærm. Her er ingen Bevy:
//! programmet, der viser billedet og læser mus og taster, ligger i `game`.

mod art;
mod draw;
mod icons;

use mose_rules::{Skill, State, World, LEVELS, SLOTS};

pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 200;
/// Statuslinjen og felterne ligger under banen.
pub const STATUS_Y: i32 = 176;
pub const BAR_Y: i32 = 184;
pub const SLOT_W: i32 = 32;
/// Tre knapper til højre for de otte felter: pause, forfra, baner.
pub const BUTTON_X: i32 = SLOT_W * SLOTS as i32;
pub const BUTTON_W: i32 = 21;
const STEP: f32 = 0.08;

/// De seksten farver, som en C64 har. Resten af farvetabellen er sort.
pub fn palette() -> [[u8; 3]; 256] {
    const C64: [u32; 16] = [
        0x000000, 0xffffff, 0x813338, 0x75cec8, 0x8e3c97, 0x56ac4d, 0x2e2c9b, 0xedf171, 0x8e5029, 0x553800, 0xc46c71, 0x4a4a4a,
        0x7b7b7b, 0xa9ff9f, 0x706deb, 0xb2b2b2,
    ];
    let mut p = [[0; 3]; 256];
    for (n, c) in C64.iter().enumerate() {
        p[n] = [(c >> 16) as u8, (c >> 8) as u8, *c as u8];
    }
    p
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Press {
    /// Felt 0-7.
    Slot(usize),
    /// Feltet til venstre eller højre for det valgte.
    SlotBy(i32),
    Pause,
    Restart,
    Menu,
    /// Museknappen eller skydeknappen, der hvor markøren står.
    Click,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Menu,
    Playing,
    Ended,
}

pub struct Game {
    pub world: Box<World>,
    pub screen: Screen,
    pub level: usize,
    pub slot: usize,
    pub paused: bool,
    /// Markøren i billedets punkter.
    pub cursor: (i32, i32),
    time: f32,
}

impl Default for Game {
    fn default() -> Game {
        let mut g = Game {
            world: Box::new(World::EMPTY),
            screen: Screen::Menu,
            level: 0,
            slot: 0,
            paused: false,
            cursor: (160, 150),
            time: 0.0,
        };
        g.world.reset(&LEVELS[0]);
        g
    }
}

impl Game {
    pub fn start(&mut self, level: usize) {
        self.level = level % LEVELS.len();
        self.world.reset(&LEVELS[self.level]);
        self.slot = (0..SLOTS).find(|&k| self.count(k) > 0).unwrap_or(0);
        self.paused = false;
        self.screen = Screen::Playing;
        self.time = 0.0;
    }

    pub fn skill(&self, slot: usize) -> Skill {
        self.world.level().slots[slot].0
    }

    /// Hvor mange der er tilbage i feltet.
    pub fn count(&self, slot: usize) -> u8 {
        let (skill, given) = self.world.level().slots[slot];
        if given == 0 {
            0
        } else {
            self.world.have(skill)
        }
    }

    pub fn point(&mut self, x: i32, y: i32) {
        self.cursor = (x.clamp(0, WIDTH as i32 - 1), y.clamp(0, HEIGHT as i32 - 1));
    }

    /// Figurerne under markøren: samme felt som i C-udgaven.
    fn under_cursor(&self) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = (self.cursor.0 / 2, self.cursor.1);
        (0..self.world.out() as usize).filter(move |&i| {
            let f = self.world.figure(i);
            f.state != State::None && (0..8).contains(&(x - f.x as i32 + 2)) && (0..14).contains(&(y - f.y as i32 + 3))
        })
    }

    pub fn press(&mut self, press: Press) {
        match self.screen {
            Screen::Menu => match press {
                Press::Left => self.level = (self.level + LEVELS.len() - 1) % LEVELS.len(),
                Press::Right => self.level = (self.level + 1) % LEVELS.len(),
                Press::Click => {
                    let (x, y) = self.cursor;
                    if (88..104).contains(&y) && x < 64 {
                        self.press(Press::Left);
                    } else if (88..104).contains(&y) && x >= 256 {
                        self.press(Press::Right);
                    } else {
                        self.start(self.level);
                    }
                }
                _ => {}
            },
            Screen::Ended => {
                if matches!(press, Press::Click) {
                    if self.world.won() {
                        self.start(self.level + 1);
                    } else {
                        self.start(self.level);
                    }
                } else if press == Press::Restart {
                    self.start(self.level);
                } else if press == Press::Menu {
                    self.screen = Screen::Menu;
                }
            }
            Screen::Playing => match press {
                Press::Slot(k) if k < SLOTS => self.slot = k,
                Press::SlotBy(d) => self.slot = (self.slot as i32 + d).rem_euclid(SLOTS as i32) as usize,
                Press::Pause => self.paused = !self.paused,
                Press::Restart => self.start(self.level),
                Press::Menu => self.screen = Screen::Menu,
                Press::Click => {
                    let (x, y) = self.cursor;
                    if y >= STATUS_Y {
                        if x < BUTTON_X {
                            if y >= BAR_Y {
                                self.slot = (x / SLOT_W) as usize;
                            }
                        } else if y >= BAR_Y {
                            self.press([Press::Pause, Press::Restart, Press::Menu][((x - BUTTON_X) / BUTTON_W).min(2) as usize]);
                        }
                    } else if self.count(self.slot) > 0 {
                        let skill = self.skill(self.slot);
                        let under: Vec<usize> = self.under_cursor().collect();
                        for i in under {
                            if self.world.give(i, skill) {
                                break;
                            }
                        }
                    }
                }
                _ => {}
            },
        }
    }

    /// Lad tiden gå. Spillet går i faste trin på 12,5 i sekundet, uanset hvor tit der tegnes.
    pub fn advance(&mut self, seconds: f32) {
        if self.screen != Screen::Playing || self.paused {
            return;
        }
        self.time += seconds.min(0.25);
        while self.time >= STEP && self.screen == Screen::Playing {
            self.time -= STEP;
            self.world.step();
            if self.world.over() {
                self.screen = Screen::Ended;
            }
        }
    }

    /// Tegn hele billedet.
    pub fn draw(&self, pixels: &mut [u8]) {
        draw::all(self, pixels);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(g: &mut Game, x: i32, y: i32) {
        g.point(x, y);
        g.press(Press::Click);
    }

    /// Hele vejen gennem bane 1 kun med mus: start, vælg, giv, vind, videre.
    #[test]
    fn mouse_alone_plays_a_level() {
        let mut g = Game::default();
        click(&mut g, 160, 150);
        assert_eq!(g.screen, Screen::Playing);
        click(&mut g, SLOT_W + 4, BAR_Y + 4);
        assert_eq!(g.skill(g.slot), Skill::Stop);
        click(&mut g, 4, BAR_Y + 4);
        assert_eq!(g.skill(g.slot), Skill::Dig);
        let mut given = false;
        for _ in 0..4000 {
            g.advance(STEP);
            if !given {
                for i in 0..g.world.out() as usize {
                    let f = g.world.figure(i);
                    if f.state == State::Walk && !f.left && (44..=52).contains(&f.x) {
                        click(&mut g, f.x as i32 * 2 + 3, f.y as i32 + 4);
                        given = g.world.have(Skill::Dig) == 1;
                        break;
                    }
                }
            }
            if g.screen == Screen::Ended {
                break;
            }
        }
        assert!(given && g.world.won(), "hjem {}", g.world.saved());
        click(&mut g, 160, 100);
        assert_eq!((g.screen, g.level), (Screen::Playing, 1));
    }

    #[test]
    fn buttons_pause_restart_and_go_back() {
        let mut g = Game::default();
        g.start(0);
        click(&mut g, BUTTON_X + 2, BAR_Y + 4);
        assert!(g.paused);
        let before = g.world.secs();
        for _ in 0..100 {
            g.advance(STEP);
        }
        assert_eq!(g.world.secs(), before);
        click(&mut g, BUTTON_X + BUTTON_W + 2, BAR_Y + 4);
        assert!(!g.paused);
        click(&mut g, BUTTON_X + 2 * BUTTON_W + 2, BAR_Y + 4);
        assert_eq!(g.screen, Screen::Menu);
    }

    /// Spil hver banes løsning og tegn efter hvert eneste trin, så alle stillinger bliver tegnet.
    #[test]
    fn every_level_draws_while_it_is_played() {
        let mut g = Game::default();
        let mut p = vec![0; WIDTH * HEIGHT];
        for l in 0..LEVELS.len() {
            g.start(l);
            let mut used = [0; mose_rules::solutions::MOVES];
            while g.screen == Screen::Playing {
                mose_rules::solutions::play(&mut g.world, l, &mut used);
                g.advance(STEP);
                g.draw(&mut p);
            }
            assert!(g.world.won(), "bane {}", l + 1);
        }
    }

    #[test]
    fn every_screen_draws() {
        let mut g = Game::default();
        let mut p = vec![0; WIDTH * HEIGHT];
        g.draw(&mut p);
        for l in 0..LEVELS.len() {
            g.start(l);
            for _ in 0..200 {
                g.advance(STEP);
            }
            g.draw(&mut p);
        }
        g.screen = Screen::Ended;
        g.draw(&mut p);
    }
}
