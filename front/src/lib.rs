//! Mosefolkets skærm og styring. Alt tegnes i 320 x 200 farvenumre, i samme form som en gammel maskines skærm. Her er ingen Bevy:
//! programmet, der viser billedet og læser mus og taster, ligger i `game`.

mod art;
mod draw;
mod icons;
pub mod music;
mod text;
mod tunes;

use mose_rules::{Skill, State, World, LEVELS, PER_RATING, RATINGS, SLOTS};

pub use mose_rules::happened;
pub use text::Lang;
use text::{Texts, TEXTS};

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
/// Banevalget: fire grader og derunder ti baner.
pub const RATING_Y: i32 = 60;
pub const RATING_X: i32 = 32;
pub const RATING_W: i32 = 64;
pub const PICK_Y: i32 = 84;
pub const PICK_X: i32 = 40;
pub const PICK_W: i32 = 24;
/// Knapperne nederst: musik, sprog og hjælp på titlen, tilbage i hjælpen.
pub const FOOT_Y: i32 = 184;
pub const FOOT_X: i32 = 24;
pub const FOOT_W: i32 = 80;
pub const FOOT_STEP: i32 = 96;
pub const BACK_X: i32 = 120;
/// Pausemenuen.
pub const PAUSE_X: i32 = 64;
pub const PAUSE_W: i32 = 192;
pub const PAUSE_Y: i32 = 32;
pub const PAUSE_STEP: i32 = 24;
pub const PAUSE_ITEMS: usize = 6;
/// Hjælpens faner og evnesidens ikoner: to rækker a otte.
pub const TAB_W: i32 = 80;
pub const SKILL_PAGE: usize = 3;
pub const GRID_X: i32 = 32;
pub const GRID_Y: i32 = 24;
/// Ud over det, reglerne fortæller: banen blev vundet.
pub const WON: u8 = 16;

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
    /// Enter: begynd den valgte bane, ellers et klik.
    Start,
    Left,
    Right,
    Up,
    Down,
    Music,
    Language,
    Help,
    /// Esc: ud af hjælpen, ind i eller ud af pausemenuen.
    Back,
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
    /// Pausemenuen er fremme.
    pub paused: bool,
    /// Den valgte linje i pausemenuen.
    pub item: usize,
    /// Den side af hjælpen, der er fremme.
    pub help: Option<usize>,
    /// Evnen, hjælpen forklarer.
    pub help_skill: usize,
    pub lang: Lang,
    /// Markøren i billedets punkter.
    pub cursor: (i32, i32),
    pub music_on: bool,
    /// Vundne baner, så længe programmet kører.
    pub done: [bool; LEVELS.len()],
    time: f32,
    events: u8,
}

impl Default for Game {
    fn default() -> Game {
        let mut g = Game {
            world: Box::new(World::EMPTY),
            screen: Screen::Menu,
            level: 0,
            slot: 0,
            paused: false,
            item: 0,
            help: None,
            help_skill: 0,
            lang: Lang::Danish,
            cursor: (160, 140),
            music_on: true,
            done: [false; LEVELS.len()],
            time: 0.0,
            events: 0,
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

    /// Sværhedsgraden (0-3) og banens nummer i den (0-9).
    pub fn rating(&self) -> (usize, usize) {
        (self.level / PER_RATING, self.level % PER_RATING)
    }

    /// Hvilket nummer, der skal spilles: titlen ved banevalget, ellers gradens.
    pub fn tune(&self) -> usize {
        match self.screen {
            Screen::Menu => 0,
            _ => 1 + self.rating().0,
        }
    }

    /// Det, der er sket siden sidst: `happened`-flagene og `WON`.
    pub fn take_events(&mut self) -> u8 {
        core::mem::take(&mut self.events)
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

    pub(crate) fn texts(&self) -> &'static Texts {
        &TEXTS[self.lang as usize]
    }

    pub fn point(&mut self, x: i32, y: i32) {
        let at = (x.clamp(0, WIDTH as i32 - 1), y.clamp(0, HEIGHT as i32 - 1));
        // kun en markør, der flytter sig, peger noget ud; ellers ville den overtrumfe tasterne
        if at == self.cursor {
            return;
        }
        self.cursor = at;
        if self.help == Some(SKILL_PAGE) {
            self.help_skill = self.icon_at().unwrap_or(self.help_skill);
        } else if self.help.is_none() && self.paused {
            self.item = self.pause_at().unwrap_or(self.item);
        }
    }

    /// Linjen i pausemenuen under markøren.
    fn pause_at(&self) -> Option<usize> {
        let (x, y) = (self.cursor.0 - PAUSE_X, self.cursor.1 - PAUSE_Y);
        ((0..PAUSE_W).contains(&x) && y >= 0 && y % PAUSE_STEP < 16 && (y / PAUSE_STEP) < PAUSE_ITEMS as i32)
            .then(|| (y / PAUSE_STEP) as usize)
    }

    /// Ikonet på hjælpens evneside under markøren.
    fn icon_at(&self) -> Option<usize> {
        let (x, y) = (self.cursor.0 - GRID_X, self.cursor.1 - GRID_Y);
        ((0..8 * SLOT_W).contains(&x) && y >= 0 && y < 2 * PAUSE_STEP && y % PAUSE_STEP < 16)
            .then(|| (y / PAUSE_STEP * 8 + x / SLOT_W) as usize)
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
        match press {
            Press::Music => self.music_on = !self.music_on,
            Press::Language => {
                self.lang = match self.lang {
                    Lang::Danish => Lang::English,
                    Lang::English => Lang::Danish,
                }
            }
            _ if self.help.is_some() => self.press_help(press),
            Press::Help => {
                self.help = Some(0);
                if self.screen != Screen::Menu {
                    self.help_skill = self.skill(self.slot) as usize;
                }
            }
            _ if self.screen == Screen::Playing && self.paused => self.press_pause(press),
            _ => self.press_screen(press),
        }
    }

    fn press_help(&mut self, press: Press) {
        const PAGES: usize = 4;
        const SKILLS: usize = 16;
        let page = self.help.unwrap_or(0);
        let turn = |by: usize| Some((page + by) % PAGES);
        match press {
            Press::Back | Press::Menu | Press::Pause | Press::Help | Press::Start => self.help = None,
            Press::SlotBy(d) => self.help = turn(d.rem_euclid(PAGES as i32) as usize),
            Press::Left if page == SKILL_PAGE => self.help_skill = (self.help_skill + SKILLS - 1) % SKILLS,
            Press::Right if page == SKILL_PAGE => self.help_skill = (self.help_skill + 1) % SKILLS,
            Press::Up | Press::Down if page == SKILL_PAGE => self.help_skill = (self.help_skill + 8) % SKILLS,
            Press::Left => self.help = turn(PAGES - 1),
            Press::Right => self.help = turn(1),
            Press::Click => {
                let (x, y) = self.cursor;
                if y < 16 {
                    self.help = Some((x / TAB_W) as usize);
                } else if y >= FOOT_Y && (BACK_X..BACK_X + FOOT_W).contains(&x) {
                    self.help = None;
                } else if page == SKILL_PAGE {
                    self.help_skill = self.icon_at().unwrap_or(self.help_skill);
                }
            }
            _ => {}
        }
    }

    fn press_pause(&mut self, press: Press) {
        match press {
            Press::Pause | Press::Back => self.paused = false,
            Press::Up => self.item = (self.item + PAUSE_ITEMS - 1) % PAUSE_ITEMS,
            Press::Down => self.item = (self.item + 1) % PAUSE_ITEMS,
            Press::Start => self.choose(self.item),
            Press::Click => match self.pause_at() {
                Some(item) => self.choose(item),
                // feltlinjen under menuen virker stadig
                None if self.cursor.1 >= BAR_Y => self.press_screen(press),
                None => {}
            },
            _ => self.press_screen(press),
        }
    }

    /// En linje i pausemenuen.
    fn choose(&mut self, item: usize) {
        match item {
            0 => self.paused = false,
            1 => self.start(self.level),
            2 => self.press(Press::Music),
            3 => self.press(Press::Language),
            4 => self.press(Press::Help),
            _ => self.press_screen(Press::Menu),
        }
    }

    fn press_screen(&mut self, press: Press) {
        match self.screen {
            Screen::Menu => {
                let ratings = RATINGS.len();
                let (rating, n) = self.rating();
                match press {
                    Press::Left => self.level = (self.level + LEVELS.len() - 1) % LEVELS.len(),
                    Press::Right => self.level = (self.level + 1) % LEVELS.len(),
                    Press::Up => self.level = (rating + ratings - 1) % ratings * PER_RATING + n,
                    Press::Down => self.level = (rating + 1) % ratings * PER_RATING + n,
                    Press::Start => self.start(self.level),
                    Press::Click => {
                        let (x, y) = self.cursor;
                        let (r, p) = ((x - RATING_X).div_euclid(RATING_W), (x - PICK_X).div_euclid(PICK_W));
                        if (RATING_Y..RATING_Y + 16).contains(&y) && (0..ratings as i32).contains(&r) {
                            self.level = r as usize * PER_RATING + n;
                        } else if (PICK_Y..PICK_Y + 16).contains(&y) && (0..PER_RATING as i32).contains(&p) {
                            // et klik på den valgte bane begynder den
                            if p as usize == n {
                                self.start(self.level);
                            } else {
                                self.level = rating * PER_RATING + p as usize;
                            }
                        } else if y >= FOOT_Y {
                            let (k, inside) = ((x - FOOT_X).div_euclid(FOOT_STEP), (x - FOOT_X).rem_euclid(FOOT_STEP) < FOOT_W);
                            if inside && (0..3).contains(&k) {
                                self.press([Press::Music, Press::Language, Press::Help][k as usize]);
                            }
                        } else {
                            self.start(self.level);
                        }
                    }
                    _ => {}
                }
            }
            Screen::Ended => {
                if matches!(press, Press::Click | Press::Start) {
                    if !self.world.won() {
                        self.start(self.level);
                    } else if self.rating().1 == PER_RATING - 1 {
                        // graden er klaret: vis den næste
                        self.level = (self.level + 1) % LEVELS.len();
                        self.screen = Screen::Menu;
                    } else {
                        self.start(self.level + 1);
                    }
                } else if press == Press::Restart {
                    self.start(self.level);
                } else if matches!(press, Press::Menu | Press::Back) {
                    self.screen = Screen::Menu;
                }
            }
            Screen::Playing => match press {
                Press::Slot(k) if k < SLOTS => self.slot = k,
                Press::SlotBy(d) => self.slot = (self.slot as i32 + d).rem_euclid(SLOTS as i32) as usize,
                Press::Pause | Press::Back => {
                    self.paused = !self.paused;
                    self.item = 0;
                }
                Press::Restart => self.start(self.level),
                Press::Menu => {
                    self.screen = Screen::Menu;
                    self.paused = false;
                }
                Press::Click | Press::Start => {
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
        if self.screen != Screen::Playing || self.paused || self.help.is_some() {
            return;
        }
        self.time += seconds.min(0.25);
        while self.time >= STEP && self.screen == Screen::Playing {
            self.time -= STEP;
            self.world.step();
            self.events |= self.world.take_happened();
            if self.world.over() {
                self.screen = Screen::Ended;
                if self.world.won() {
                    self.done[self.level] = true;
                    self.events |= WON;
                }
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

    /// Alle 40 baner kan vælges med musen.
    #[test]
    fn mouse_reaches_every_level() {
        let mut g = Game::default();
        for l in 0..LEVELS.len() {
            g.screen = Screen::Menu;
            click(&mut g, RATING_X + (l / PER_RATING) as i32 * RATING_W + 4, RATING_Y + 4);
            let pick = PICK_X + (l % PER_RATING) as i32 * PICK_W + 4;
            click(&mut g, pick, PICK_Y + 4);
            if g.screen == Screen::Menu {
                click(&mut g, pick, PICK_Y + 4);
            }
            assert_eq!((g.screen, g.level), (Screen::Playing, l));
            assert_eq!(g.tune(), 1 + l / PER_RATING);
        }
    }

    #[test]
    fn every_tune_plays_through() {
        let mut p = music::Player::default();
        for n in 0..tunes::TUNES.len() {
            p.choose(n);
            let t = &tunes::TUNES[n];
            let mut heard = [false; 3];
            for _ in 0..t.bars.len() * 16 * t.speed as usize + 100 {
                for (k, v) in p.tick().into_iter().enumerate() {
                    heard[k] |= v.is_some();
                }
            }
            assert_eq!(heard, [true; 3], "nummer {n}");
        }
    }

    /// Hele vejen gennem bane 1 kun med mus: start, vælg, giv, vind, videre.
    #[test]
    fn mouse_alone_plays_a_level() {
        let mut g = Game::default();
        click(&mut g, 160, 140);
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

    fn pause_line(g: &mut Game, item: i32) {
        click(g, PAUSE_X + 4, PAUSE_Y + item * PAUSE_STEP + 4);
    }

    #[test]
    fn pause_menu_with_mouse() {
        let mut g = Game::default();
        g.start(0);
        g.press(Press::Back);
        assert!(g.paused);
        pause_line(&mut g, 2);
        assert!(!g.music_on && g.paused);
        pause_line(&mut g, 3);
        assert_eq!((g.lang, g.paused), (Lang::English, true));
        pause_line(&mut g, 4);
        assert_eq!(g.help, Some(0));
        // tiden står stille, og hjælpen lukker tilbage til menuen
        let before = g.world.secs();
        for _ in 0..100 {
            g.advance(STEP);
        }
        assert_eq!(g.world.secs(), before);
        click(&mut g, BACK_X + 4, FOOT_Y + 4);
        assert_eq!((g.help, g.paused), (None, true));
        // et klik ved siden af menuen giver ingen evner og lukker den ikke
        click(&mut g, 4, 100);
        assert!(g.paused);
        pause_line(&mut g, 0);
        assert!(!g.paused);
        g.press(Press::Pause);
        pause_line(&mut g, 5);
        assert_eq!((g.screen, g.paused), (Screen::Menu, false));
    }

    #[test]
    fn pause_menu_with_keys() {
        let mut g = Game::default();
        g.start(0);
        g.press(Press::Pause);
        g.press(Press::Up);
        assert_eq!(g.item, PAUSE_ITEMS - 1);
        g.press(Press::Down);
        g.press(Press::Down);
        g.press(Press::Down);
        g.press(Press::Start);
        assert!(!g.music_on);
        g.press(Press::Back);
        assert!(!g.paused);
    }

    #[test]
    fn help_explains_every_skill_and_is_reached_from_the_title() {
        let mut g = Game::default();
        click(&mut g, FOOT_X + 2 * FOOT_STEP + 4, FOOT_Y + 4);
        assert_eq!((g.help, g.screen), (Some(0), Screen::Menu));
        click(&mut g, SKILL_PAGE as i32 * TAB_W + 4, 4);
        assert_eq!(g.help, Some(SKILL_PAGE));
        for k in 0..16 {
            g.point(GRID_X + (k % 8) * SLOT_W + 12, GRID_Y + (k / 8) * PAUSE_STEP + 8);
            assert_eq!(g.help_skill, k as usize);
        }
        g.press(Press::Right);
        assert_eq!(g.help_skill, 0);
        g.press(Press::Down);
        assert_eq!(g.help_skill, 8);
        g.press(Press::Back);
        assert_eq!(g.help, None);
        click(&mut g, FOOT_X + FOOT_STEP + 4, FOOT_Y + 4);
        assert_eq!((g.lang, g.screen), (Lang::English, Screen::Menu));
    }

    /// Alt, der kan komme på skærmen, kan tegnes på begge sprog, og de danske banenavne er reglernes.
    #[test]
    fn both_languages_draw_everywhere() {
        let mut p = vec![0; WIDTH * HEIGHT];
        let mut g = Game::default();
        for lang in [Lang::Danish, Lang::English] {
            g.lang = lang;
            for page in 0..4 {
                g.help = Some(page);
                for k in 0..16 {
                    g.help_skill = k;
                    g.draw(&mut p);
                }
            }
            g.help = None;
            for l in 0..LEVELS.len() {
                g.screen = Screen::Menu;
                g.level = l;
                g.draw(&mut p);
                g.start(l);
                g.paused = true;
                g.draw(&mut p);
                g.screen = Screen::Ended;
                g.draw(&mut p);
            }
        }
        for (name, level) in TEXTS[0].levels.iter().zip(LEVELS.iter()) {
            assert_eq!(name.replace('Æ', "AE").replace('Ø', "OE").replace('Å', "AA"), level.name);
        }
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
