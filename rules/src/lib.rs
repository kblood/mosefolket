//! Mosefolkets regler: figurer, terræn og evner. Kun heltal og ingen `std`, så den samme kilde kan køre på pc og på en 6502.
//!
//! Banen er 160 x 176 punkter, to bit pr. punkt, i C64'erens multicolor-orden. En figur er 4 punkter bred og 8 høj.
//! Et trin er 1/12,5 sekund.
#![no_std]

mod levels;
pub mod solutions;
pub use levels::{Area, Level, LEVELS, PER_RATING, RATINGS};

pub const MAXC: usize = 20;
pub const FIELD_W: u8 = 160;
pub const FIELD_H: u8 = 176;
/// Trin i sekundet på PAL.
pub const STEPS_PER_SECOND_X2: u32 = 25;
const GROUND: usize = 22 * 320;

pub const AIR: u8 = 0;
pub const DIRT: u8 = 1;
pub const MOSS: u8 = 2;
pub const STONE: u8 = 3;

/// Evner pr. bane.
pub const SLOTS: usize = 8;
pub const NSKILL: usize = 16;

/// Evnerne. De fem første er spillets oprindelige, i samme rækkefølge.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Skill {
    Dig,
    Tunnel,
    Bridge,
    Stop,
    Leaf,
    Turn,
    Run,
    Climb,
    Plank,
    Stairs,
    Slant,
    Wall,
    Stone,
    Blast,
    Jump,
    Balloon,
}

pub const SKILLS: [Skill; NSKILL] = [
    Skill::Dig,
    Skill::Tunnel,
    Skill::Bridge,
    Skill::Stop,
    Skill::Leaf,
    Skill::Turn,
    Skill::Run,
    Skill::Climb,
    Skill::Plank,
    Skill::Stairs,
    Skill::Slant,
    Skill::Wall,
    Skill::Stone,
    Skill::Blast,
    Skill::Jump,
    Skill::Balloon,
];

impl Skill {
    pub fn name(self) -> &'static str {
        [
            "GRAV", "HUL", "BRO", "STOP", "BLAD", "VEND", "LOEB", "KLATR", "PLAN", "TRAPPE", "SKRAAT", "MUR", "STEN", "BRAG", "SPRING",
            "BALLON",
        ][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum State {
    None,
    Walk,
    Fall,
    Stop,
    Dig,
    Tunnel,
    Bridge,
    Splat,
    Climb,
    Plank,
    Stairs,
    Slant,
    Wall,
    Blast,
    Jump,
    Balloon,
}

impl State {
    fn airborne(self) -> bool {
        matches!(self, State::Fall | State::Climb | State::Jump | State::Balloon)
    }
}

/// Hvad der er sket i et trin, til lyd og visning.
pub mod happened {
    pub const SKILL: u8 = 1;
    pub const HOME: u8 = 2;
    pub const SPLAT: u8 = 4;
    pub const BLAST: u8 = 8;
}

/// En figur, som visningen ser den.
#[derive(Clone, Copy)]
pub struct Figure {
    pub state: State,
    pub x: u8,
    pub y: u8,
    pub left: bool,
    /// Figurens eget ur: graveslag, nedtælling, skridt i et spring.
    pub count: u8,
    /// Er begyndt på det, evnen går ud på.
    pub going: u8,
    pub leaf: bool,
    pub runs: bool,
    pub climbs: bool,
}

// Hvor tabellerne ligger. Normalt inde i `World`. Med "flat" ligger hver tabel for sig på en fast adresse, og resten af koden er
// den samme.
macro_rules! table {
    ($ty:ident, $place:ident, $t:ty, $zero:expr) => {
        #[cfg(not(feature = "flat"))]
        type $ty = $t;
        #[cfg(not(feature = "flat"))]
        const $place: $ty = $zero;
        #[cfg(feature = "flat")]
        struct $ty;
        #[cfg(feature = "flat")]
        const $place: $ty = $ty;
        #[cfg(feature = "flat")]
        const _: () = {
            static mut HERE: $t = $zero;
            // Sikkert: én tråd, og "flat" bruges kun i et program med én World.
            impl core::ops::Deref for $ty {
                type Target = $t;
                #[inline(always)]
                fn deref(&self) -> &$t {
                    unsafe { &*core::ptr::addr_of!(HERE) }
                }
            }
            impl core::ops::DerefMut for $ty {
                #[inline(always)]
                fn deref_mut(&mut self) -> &mut $t {
                    unsafe { &mut *core::ptr::addr_of_mut!(HERE) }
                }
            }
        };
    };
}
table!(FSt, ST, [State; MAXC], [State::None; MAXC]);
table!(FX, X, [u8; MAXC], [0; MAXC]);
table!(FY, Y, [u8; MAXC], [0; MAXC]);
table!(FLeft, LEFT, [u8; MAXC], [0; MAXC]);
table!(FFall, FALL, [u8; MAXC], [0; MAXC]);
table!(FCnt, CNT, [u8; MAXC], [0; MAXC]);
table!(FLeaf, LEAF, [u8; MAXC], [0; MAXC]);
table!(FGoing, GOING, [u8; MAXC], [0; MAXC]);
table!(FRun, RUN, [u8; MAXC], [0; MAXC]);
table!(FClimb, CLIMB, [u8; MAXC], [0; MAXC]);
table!(FBytes, BYTES, [u8; GROUND], [0; GROUND]);
table!(FRows, ROWS, [u16; FIELD_H as usize], [0; FIELD_H as usize]);

#[inline(always)]
fn at<T: Copy, I: Into<usize>>(a: &[T], i: I) -> T {
    let i = i.into();
    #[cfg(feature = "unchecked")]
    // Sikkert: alle kald holder sig inden for tabellen; pc-bygget har grænsetjek, og prøverne kører begge.
    unsafe {
        *a.get_unchecked(i)
    }
    #[cfg(not(feature = "unchecked"))]
    a[i]
}
#[inline(always)]
fn at_mut<T, I: Into<usize>>(a: &mut [T], i: I) -> &mut T {
    let i = i.into();
    #[cfg(feature = "unchecked")]
    unsafe {
        a.get_unchecked_mut(i)
    }
    #[cfg(not(feature = "unchecked"))]
    &mut a[i]
}

/// Banens jord.
#[cfg_attr(not(feature = "flat"), derive(Clone))]
struct Ground {
    bytes: FBytes,
    rows: FRows,
}

impl Ground {
    /// Væg uden for siderne, tomt under bunden.
    fn get(&self, x: u8, y: u8) -> u8 {
        if x >= FIELD_W {
            return STONE;
        }
        if y >= FIELD_H {
            return AIR;
        }
        let o = at(&self.rows[..], y) + (((x & 0xFC) as u16) << 1);
        (at(&self.bytes[..], o) >> ((3 - (x & 3)) << 1)) & 3
    }
    fn solid(&self, x: u8, y: u8) -> bool {
        self.get(x, y) != AIR
    }
    fn support(&self, x: u8, y: u8) -> bool {
        let y = y.wrapping_add(8);
        self.solid(x.wrapping_add(1), y) || self.solid(x.wrapping_add(2), y)
    }
    fn set(&mut self, x: u8, y: u8, c: u8) {
        if x >= FIELD_W || y >= FIELD_H {
            return;
        }
        let o = at(&self.rows[..], y) + (((x & 0xFC) as u16) << 1);
        let sh = (3 - (x & 3)) << 1;
        let p = at_mut(&mut self.bytes[..], o);
        *p = (*p & !(3 << sh)) | (c << sh);
    }
    fn build(&mut self, areas: &[Area]) {
        const SOIL: [u8; 8] = [0x55, 0x55, 0x51, 0x55, 0x55, 0x15, 0x55, 0x45];
        for (y, row) in self.rows.iter_mut().enumerate() {
            *row = (y >> 3) as u16 * 320 + (y & 7) as u16;
        }
        self.bytes.fill(0);
        for b in levels::WALLS.iter().chain(areas) {
            for y in b.y..b.y + b.h {
                let mut o = self.rows[y as usize] + ((b.x as u16) << 1);
                for k in 0..b.w >> 2 {
                    let v = if b.c == DIRT {
                        if y == b.y {
                            0xAA
                        } else {
                            SOIL[(k.wrapping_mul(3).wrapping_add(y.wrapping_mul(5)) & 7) as usize]
                        }
                    } else if y & 7 == 0 {
                        0x55
                    } else if y & 8 != 0 {
                        0xF7
                    } else {
                        0x7F
                    };
                    self.bytes[o as usize] = v;
                    o += 8;
                }
            }
        }
    }
}

/// Figurerne som ét felt pr. egenskab: det er det, 6502 er god til.
#[cfg_attr(not(feature = "flat"), derive(Clone))]
struct Folk {
    st: FSt,
    x: FX,
    y: FY,
    left: FLeft,
    fall: FFall,
    cnt: FCnt,
    leaf: FLeaf,
    going: FGoing,
    run: FRun,
    climb: FClimb,
}

/// Et spil i gang på én bane.
#[cfg_attr(not(feature = "flat"), derive(Clone))]
pub struct World {
    ground: Ground,
    folk: Folk,
    have: [u8; NSKILL],
    stopped: u8,
    out: u8,
    saved: u8,
    done: u8,
    sec: u8,
    tick: u16,
    secs: u16,
    lv: &'static Level,
    happened: u8,
}

/// Lille spring: ændringen i højden for hvert trin, opad negativ.
const JUMP: [i8; 16] = [-2, -2, -2, -1, -1, -1, 0, 0, 0, 0, 1, 1, 1, 2, 2, 2];

impl World {
    /// En tom verden. Kald `reset`, før den bruges. Den fylder omkring 8 KB.
    pub const EMPTY: World = World {
        ground: Ground { bytes: BYTES, rows: ROWS },
        folk: Folk { st: ST, x: X, y: Y, left: LEFT, fall: FALL, cnt: CNT, leaf: LEAF, going: GOING, run: RUN, climb: CLIMB },
        have: [0; NSKILL],
        stopped: 0,
        out: 0,
        saved: 0,
        done: 0,
        sec: 0,
        tick: 0,
        secs: 0,
        lv: &LEVELS[0],
        happened: 0,
    };

    pub fn reset(&mut self, lv: &'static Level) {
        self.lv = lv;
        self.ground.build(lv.areas);
        let f = &mut self.folk;
        f.st.fill(State::None);
        f.x.fill(0);
        f.y.fill(0);
        f.left.fill(0);
        f.fall.fill(0);
        f.cnt.fill(0);
        f.leaf.fill(0);
        f.going.fill(0);
        f.run.fill(0);
        f.climb.fill(0);
        (self.out, self.saved, self.done, self.stopped, self.sec, self.tick, self.happened) = (0, 0, 0, 0, 0, 0, 0);
        self.secs = lv.secs as u16;
        self.have = [0; NSKILL];
        for &(skill, n) in &lv.slots {
            self.have[skill as usize] += n;
        }
    }

    pub fn level(&self) -> &'static Level {
        self.lv
    }
    pub fn out(&self) -> u8 {
        self.out
    }
    pub fn saved(&self) -> u8 {
        self.saved
    }
    pub fn secs(&self) -> u16 {
        self.secs
    }
    pub fn have(&self, skill: Skill) -> u8 {
        self.have[skill as usize]
    }
    pub fn point(&self, x: u8, y: u8) -> u8 {
        self.ground.get(x, y)
    }
    /// Jorden, som den ligger i C64'erens bitmap.
    pub fn ground(&self) -> &[u8] {
        &self.ground.bytes[..]
    }
    /// Det, der er sket siden sidst.
    pub fn take_happened(&mut self) -> u8 {
        core::mem::take(&mut self.happened)
    }
    pub fn over(&self) -> bool {
        (self.out == self.lv.total && self.done.wrapping_add(self.stopped) == self.out) || self.secs == 0
    }
    pub fn won(&self) -> bool {
        self.saved >= self.lv.need
    }
    pub fn figure(&self, i: usize) -> Figure {
        let f = &self.folk;
        Figure {
            state: f.st[i],
            x: f.x[i],
            y: f.y[i],
            left: f.left[i] != 0,
            count: f.cnt[i],
            going: f.going[i],
            leaf: f.leaf[i] != 0,
            runs: f.run[i] != 0,
            climbs: f.climb[i] != 0,
        }
    }

    /// Alle 20 figurer på én gang: til fartmåling. 0 er gående, 1 er blandet arbejde.
    pub fn bench(&mut self, kind: u8) {
        self.reset(&LEVELS[2]);
        let f = &mut self.folk;
        for n in 0..MAXC {
            f.st[n] = State::Walk;
            f.x[n] = 8 + n as u8 * 7;
            f.y[n] = 112;
            f.left[n] = n as u8 & 1;
        }
        self.out = MAXC as u8;
        if kind != 0 {
            for n in 0..MAXC {
                f.st[n] = [State::Dig, State::Tunnel, State::Bridge][n % 3];
                f.cnt[n] = 1;
            }
        }
    }

    /// Ni af de fem oprindelige evner: til prøven mod C-udgaven.
    pub fn refill(&mut self) {
        for n in &mut self.have[..5] {
            *n = 9;
        }
    }

    /// Kontrolsum af figurer og tællere, regnet som C-udgaven i `trial/rust6502`.
    pub fn hash(&self) -> u32 {
        let f = &self.folk;
        let mut h = 5381u32;
        for &s in f.st.iter() {
            h = mix(h, s as u8);
        }
        for field in [&f.x[..], &f.y[..], &f.left[..], &f.fall[..], &f.cnt[..], &f.leaf[..], &f.going[..]] {
            h = mix_all(h, field);
        }
        for b in [self.stopped, self.out, self.saved, self.done] {
            h = mix(h, b);
        }
        h = mix_all(h, &self.tick.to_le_bytes());
        h = mix_all(h, &self.secs.to_le_bytes());
        mix_all(h, &self.have[..5])
    }
    pub fn hash_ground(&self) -> u32 {
        mix_all(5381, &self.ground.bytes[..])
    }

    /// Giv figur `i` en evne. Falsk, hvis den ikke kan bruge den lige nu; så koster det ikke noget.
    pub fn give(&mut self, i: usize, skill: Skill) -> bool {
        if i >= self.out as usize || self.have[skill as usize] == 0 {
            return false;
        }
        let state = self.folk.st[i];
        if matches!(state, State::None | State::Splat | State::Stop | State::Blast) {
            return false;
        }
        let n = i as u8;
        let start = |w: &mut World, s: State| {
            w.folk.st[i] = s;
            w.folk.cnt[i] = 0;
            w.folk.going[i] = 0;
        };
        match skill {
            Skill::Leaf | Skill::Run | Skill::Climb => {
                let flag = match skill {
                    Skill::Leaf => &mut self.folk.leaf[i],
                    Skill::Run => &mut self.folk.run[i],
                    _ => &mut self.folk.climb[i],
                };
                if *flag != 0 {
                    return false;
                }
                *flag = 1;
            }
            _ if state.airborne() => return false,
            Skill::Turn => {
                if state != State::Walk {
                    return false;
                }
                self.turn(n);
            }
            Skill::Dig => start(self, State::Dig),
            Skill::Tunnel => start(self, State::Tunnel),
            Skill::Bridge => start(self, State::Bridge),
            Skill::Stop => {
                start(self, State::Stop);
                self.stopped += 1;
            }
            Skill::Plank => start(self, State::Plank),
            Skill::Stairs => start(self, State::Stairs),
            Skill::Slant => start(self, State::Slant),
            Skill::Wall => start(self, State::Wall),
            Skill::Jump => start(self, State::Jump),
            Skill::Balloon => start(self, State::Balloon),
            Skill::Blast => {
                start(self, State::Blast);
                self.folk.cnt[i] = 36;
            }
            Skill::Stone => {
                let (x, y) = (self.folk.x[i], self.folk.y[i]);
                for dy in 0..8 {
                    for dx in 0..4 {
                        self.ground.set(x.wrapping_add(dx), y.wrapping_add(dy), STONE);
                    }
                }
                self.gone(n);
            }
        }
        self.have[skill as usize] -= 1;
        self.happened |= happened::SKILL;
        true
    }

    /// Et trin: en ny figur, hvis det er tid, alle figurer, og uret.
    pub fn step(&mut self) {
        let lv = self.lv;
        if self.out < lv.total && self.tick >= 12 && (self.tick - 12) as u8 % 24 == 0 {
            let o = self.out as usize;
            self.folk.st[o] = State::Fall;
            self.folk.x[o] = lv.ex;
            self.folk.y[o] = lv.ey + 6;
            self.folk.left[o] = 0;
            self.folk.fall[o] = 0;
            self.folk.leaf[o] = 0;
            self.out += 1;
        }
        for i in 0..self.out {
            if at(&self.folk.st[..], i) != State::None {
                self.step_one(i);
            }
        }
        self.tick = self.tick.wrapping_add(1);
        self.sec += 1;
        if self.sec == 12 {
            self.sec = 0;
            if self.secs != 0 {
                self.secs -= 1;
            }
        }
    }

    /// Figuren er ude af spillet uden at være nået hjem.
    fn gone(&mut self, i: u8) {
        *at_mut(&mut self.folk.st[..], i) = State::None;
        self.done += 1;
    }

    fn turn(&mut self, i: u8) {
        *at_mut(&mut self.folk.left[..], i) ^= 1;
    }

    fn drop_off(&mut self, i: u8) {
        *at_mut(&mut self.folk.st[..], i) = State::Fall;
        *at_mut(&mut self.folk.fall[..], i) = 0;
    }

    fn become_walker(&mut self, i: u8) {
        *at_mut(&mut self.folk.st[..], i) = State::Walk;
    }

    fn walk(&mut self, i: u8) {
        let x = at(&self.folk.x[..], i);
        let mut y = at(&self.folk.y[..], i);
        let left = at(&self.folk.left[..], i) != 0;
        let nx = if left { x.wrapping_sub(1) } else { x + 1 };
        if nx > 156 {
            return self.turn(i);
        }
        if self.stopped != 0 {
            for j in 0..MAXC as u8 {
                if at(&self.folk.st[..], j) == State::Stop
                    && at(&self.folk.y[..], j).wrapping_sub(y).wrapping_add(6) < 13
                    && (if left {
                        x.wrapping_sub(at(&self.folk.x[..], j)).wrapping_sub(1) < 3
                    } else {
                        at(&self.folk.x[..], j).wrapping_sub(x).wrapping_sub(1) < 3
                    })
                {
                    return self.turn(i);
                }
            }
        }
        let f = nx.wrapping_add(if left { 1 } else { 2 });
        if self.ground.solid(f, y.wrapping_add(7)) {
            let mut h = 1;
            while h <= 4 && self.ground.solid(f, y.wrapping_add(7).wrapping_sub(h)) {
                h += 1;
            }
            if h > 4 {
                if at(&self.folk.climb[..], i) != 0 {
                    *at_mut(&mut self.folk.st[..], i) = State::Climb;
                    return;
                }
                return self.turn(i);
            }
            y = y.wrapping_sub(h);
        }
        *at_mut(&mut self.folk.x[..], i) = nx;
        let mut h = 0;
        while !self.ground.support(nx, y) {
            if h == 3 {
                *at_mut(&mut self.folk.st[..], i) = State::Fall;
                *at_mut(&mut self.folk.fall[..], i) = h;
                break;
            }
            h += 1;
            y = y.wrapping_add(1);
        }
        *at_mut(&mut self.folk.y[..], i) = y;
    }

    /// Op ad en væg, et punkt ad gangen, og ind over kanten.
    fn climb(&mut self, i: u8) {
        let x = at(&self.folk.x[..], i);
        let y = at(&self.folk.y[..], i);
        let left = at(&self.folk.left[..], i) != 0;
        let nx = if left { x.wrapping_sub(1) } else { x.wrapping_add(1) };
        let front = nx.wrapping_add(if left { 1 } else { 2 });
        if nx <= 156 && !self.ground.solid(front, y.wrapping_add(7)) {
            *at_mut(&mut self.folk.x[..], i) = nx;
            return self.become_walker(i);
        }
        // loft, skærmens top eller banens side
        if y == 0 || nx > 156 || self.ground.solid(x.wrapping_add(1), y - 1) || self.ground.solid(x.wrapping_add(2), y - 1) {
            self.turn(i);
            return self.drop_off(i);
        }
        *at_mut(&mut self.folk.y[..], i) = y - 1;
    }

    /// Noget at grave i foran figuren? 0 nej, 1 jord, 2 sten.
    fn ahead(&self, i: u8) -> u8 {
        let x = if at(&self.folk.left[..], i) != 0 {
            at(&self.folk.x[..], i).wrapping_sub(1)
        } else {
            at(&self.folk.x[..], i).wrapping_add(3)
        };
        let top = at(&self.folk.y[..], i);
        if self.stony(x, top, 1, 8) {
            return 2;
        }
        let mut r = 0;
        for y in top..top.saturating_add(8) {
            let c = self.ground.get(x, y);
            if c == STONE {
                return 2;
            }
            if c != AIR {
                r = 1;
            }
        }
        r
    }

    fn fall_if_unsupported(&mut self, i: u8) {
        if !self.ground.support(at(&self.folk.x[..], i), at(&self.folk.y[..], i)) {
            self.drop_off(i);
        }
    }

    /// Tæller figurens ur op. Sandt hvert andet trin.
    fn beat(&mut self, i: u8) -> bool {
        let c = at_mut(&mut self.folk.cnt[..], i);
        *c = c.wrapping_add(1);
        *c & 1 == 0
    }

    fn step_one(&mut self, i: u8) {
        match at(&self.folk.st[..], i) {
            State::Walk => {
                self.walk(i);
                if at(&self.folk.run[..], i) != 0 && at(&self.folk.st[..], i) == State::Walk {
                    self.walk(i);
                }
            }
            State::Fall => {
                let leaf = at(&self.folk.leaf[..], i) != 0;
                for _ in 0..if leaf { 1 } else { 2 } {
                    if self.ground.support(at(&self.folk.x[..], i), at(&self.folk.y[..], i)) {
                        let hard = at(&self.folk.fall[..], i) > 50 && !leaf;
                        *at_mut(&mut self.folk.st[..], i) = if hard { State::Splat } else { State::Walk };
                        *at_mut(&mut self.folk.cnt[..], i) = 12;
                        if hard {
                            self.happened |= happened::SPLAT;
                        }
                        return;
                    }
                    let y = at_mut(&mut self.folk.y[..], i);
                    *y = y.wrapping_add(1);
                    let f = at_mut(&mut self.folk.fall[..], i);
                    if *f < 250 {
                        *f += 1;
                    }
                }
                if at(&self.folk.y[..], i) >= FIELD_H - 8 {
                    self.gone(i);
                }
            }
            State::Dig => {
                if self.beat(i) {
                    let x = at(&self.folk.x[..], i);
                    let y = at(&self.folk.y[..], i).wrapping_add(8);
                    if self.stony(x, y, 4, 1) {
                        return self.become_walker(i);
                    }
                    for k in 0..4 {
                        if self.ground.get(x.wrapping_add(k), y) == STONE {
                            return self.become_walker(i);
                        }
                    }
                    for k in 0..4 {
                        self.ground.set(x.wrapping_add(k), y, AIR);
                    }
                    let fy = at_mut(&mut self.folk.y[..], i);
                    *fy = fy.wrapping_add(1);
                    self.fall_if_unsupported(i);
                }
            }
            State::Tunnel => self.tunnel(i),
            State::Bridge => {
                if self.beat(i) {
                    let left = at(&self.folk.left[..], i) != 0;
                    let fx = at(&self.folk.x[..], i);
                    let x = if left { fx.wrapping_sub(2) } else { fx.wrapping_add(2) };
                    let y = at(&self.folk.y[..], i).wrapping_add(7);
                    for k in 0..4 {
                        if !self.ground.solid(x.wrapping_add(k), y) {
                            self.ground.set(x.wrapping_add(k), y, DIRT);
                        }
                    }
                    *at_mut(&mut self.folk.x[..], i) = x;
                    let fy = at_mut(&mut self.folk.y[..], i);
                    *fy = fy.wrapping_sub(1);
                    let y = *fy;
                    let g = at_mut(&mut self.folk.going[..], i);
                    *g = g.wrapping_add(1);
                    if *g >= 12 || x > 154 || self.ground.solid(x.wrapping_add(if left { 0 } else { 3 }), y.wrapping_add(1)) {
                        self.become_walker(i);
                    }
                }
            }
            State::Plank | State::Stairs => {
                if self.beat(i) {
                    self.lay(i);
                }
            }
            State::Slant => {
                if self.beat(i) {
                    self.slant(i);
                }
            }
            State::Wall => {
                if self.beat(i) {
                    self.raise(i);
                }
            }
            State::Climb => self.climb(i),
            State::Jump => self.jump(i),
            State::Balloon => self.balloon(i),
            State::Blast => self.blast(i),
            State::Splat => {
                let c = at_mut(&mut self.folk.cnt[..], i);
                *c = c.wrapping_sub(1);
                if *c == 0 {
                    self.gone(i);
                }
            }
            State::None | State::Stop => {}
        }
        let lv = self.lv;
        if !matches!(at(&self.folk.st[..], i), State::None | State::Splat | State::Stop | State::Blast)
            && at(&self.folk.x[..], i).wrapping_add(1).wrapping_sub(lv.gx) < 4
            && at(&self.folk.y[..], i).wrapping_add(7).wrapping_sub(lv.gy) < 17
        {
            *at_mut(&mut self.folk.st[..], i) = State::None;
            self.saved += 1;
            self.done += 1;
            self.happened |= happened::HOME;
        }
    }

    fn tunnel(&mut self, i: u8) {
        let a = self.ahead(i);
        if at(&self.folk.going[..], i) == 0 {
            // Mod venstre går figuren én søjle ind i væggen, før den vender (se `walk`). Den søjle skal også væk.
            if at(&self.folk.left[..], i) != 0 && self.clear_own_column(i) {
                *at_mut(&mut self.folk.going[..], i) = 1;
            } else if a == 1 {
                *at_mut(&mut self.folk.going[..], i) = 1;
            } else {
                self.walk(i);
                if at(&self.folk.st[..], i) != State::Fall {
                    *at_mut(&mut self.folk.st[..], i) = State::Tunnel;
                }
                return;
            }
        }
        if !self.beat(i) {
            return;
        }
        let left = at(&self.folk.left[..], i) != 0;
        let x = at(&self.folk.x[..], i);
        let y = at(&self.folk.y[..], i);
        let beyond = if left { x.wrapping_sub(2) } else { x.wrapping_add(4) };
        if a == 2 || (a == 0 && !self.ground.solid(beyond, y.wrapping_add(4))) {
            return self.become_walker(i);
        }
        let dig = if left { x.wrapping_sub(1) } else { x.wrapping_add(3) };
        for y in y..y.saturating_add(8) {
            self.ground.set(dig, y, AIR);
        }
        *at_mut(&mut self.folk.x[..], i) = if left { x.wrapping_sub(1) } else { x.wrapping_add(1) };
        self.fall_if_unsupported(i);
    }

    /// Grav jorden væk i figurens venstre søjle. Sandt, hvis der var noget. Sten bliver stående.
    fn clear_own_column(&mut self, i: u8) -> bool {
        let x = at(&self.folk.x[..], i);
        let top = at(&self.folk.y[..], i);
        if self.stony(x, top, 1, 8) {
            return false;
        }
        let mut dirt = false;
        for y in top..top.saturating_add(8) {
            match self.ground.get(x, y) {
                AIR => {}
                STONE => return false,
                _ => dirt = true,
            }
        }
        if dirt {
            for y in top..top.saturating_add(8) {
                self.ground.set(x, y, AIR);
            }
        }
        dirt
    }

    /// Et stykke flad bro eller trappe nedad.
    fn lay(&mut self, i: u8) {
        let down = at(&self.folk.st[..], i) == State::Stairs;
        let left = at(&self.folk.left[..], i) != 0;
        let fx = at(&self.folk.x[..], i);
        let x = if left { fx.wrapping_sub(2) } else { fx.wrapping_add(2) };
        let mut y = at(&self.folk.y[..], i);
        if x > 154 {
            return self.become_walker(i);
        }
        let row = y.wrapping_add(if down { 9 } else { 8 });
        for k in 0..4 {
            if !self.ground.solid(x.wrapping_add(k), row) {
                self.ground.set(x.wrapping_add(k), row, DIRT);
            }
        }
        *at_mut(&mut self.folk.x[..], i) = x;
        if down {
            y = y.wrapping_add(1);
            *at_mut(&mut self.folk.y[..], i) = y;
        }
        let g = at_mut(&mut self.folk.going[..], i);
        *g += 1;
        let front = x.wrapping_add(if left { 0 } else { 3 });
        // færdig: nok stykker, en væg foran, eller fast grund længere fremme
        let landed = down && self.ground.solid(front.wrapping_add(if left { 255 } else { 1 }), row);
        if at(&self.folk.going[..], i) >= 16 || self.ground.solid(front, y.wrapping_add(4)) || landed {
            self.become_walker(i);
        }
    }

    /// Et skridt skråt nedad gennem jorden.
    fn slant(&mut self, i: u8) {
        let left = at(&self.folk.left[..], i) != 0;
        let x = at(&self.folk.x[..], i);
        let y = at(&self.folk.y[..], i);
        let nx = if left { x.wrapping_sub(1) } else { x.wrapping_add(1) };
        let ny = y.wrapping_add(1);
        if nx > 156 || ny >= FIELD_H - 8 || self.stony(nx, y, 4, 9) {
            return self.become_walker(i);
        }
        for dy in 0..9 {
            for dx in 0..4 {
                if self.ground.get(nx.wrapping_add(dx), y.wrapping_add(dy)) == STONE {
                    return self.become_walker(i);
                }
            }
        }
        for dy in 0..9 {
            for dx in 0..4 {
                self.ground.set(nx.wrapping_add(dx), y.wrapping_add(dy), AIR);
            }
        }
        *at_mut(&mut self.folk.x[..], i) = nx;
        *at_mut(&mut self.folk.y[..], i) = ny;
        self.fall_if_unsupported(i);
    }

    /// En mur foran figuren, en række ad gangen nedefra.
    fn raise(&mut self, i: u8) {
        let left = at(&self.folk.left[..], i) != 0;
        let x = at(&self.folk.x[..], i);
        let y = at(&self.folk.y[..], i);
        let wx = if left { x.wrapping_sub(2) } else { x.wrapping_add(4) };
        let row = y.wrapping_add(7).wrapping_sub(at(&self.folk.going[..], i));
        for dx in 0..2 {
            if !self.ground.solid(wx.wrapping_add(dx), row) {
                self.ground.set(wx.wrapping_add(dx), row, DIRT);
            }
        }
        let g = at_mut(&mut self.folk.going[..], i);
        *g += 1;
        if *g >= 10 {
            self.turn(i);
            self.become_walker(i);
        }
    }

    fn jump(&mut self, i: u8) {
        let n = at(&self.folk.cnt[..], i) as usize;
        if n >= JUMP.len() {
            return self.drop_off(i);
        }
        let dy = JUMP[n];
        let left = at(&self.folk.left[..], i) != 0;
        let x = at(&self.folk.x[..], i);
        let y = at(&self.folk.y[..], i);
        let nx = if left { x.wrapping_sub(1) } else { x.wrapping_add(1) };
        let ny = y.saturating_add_signed(dy);
        let front = nx.wrapping_add(if left { 1 } else { 2 });
        if nx > 156 || self.ground.solid(front, ny) || self.ground.solid(front, ny.wrapping_add(3)) || self.ground.solid(front, ny.wrapping_add(7)) {
            self.turn(i);
            return self.drop_off(i);
        }
        *at_mut(&mut self.folk.x[..], i) = nx;
        *at_mut(&mut self.folk.y[..], i) = ny;
        *at_mut(&mut self.folk.cnt[..], i) += 1;
        if dy > 0 && self.ground.support(nx, ny) {
            self.become_walker(i);
        }
    }

    fn balloon(&mut self, i: u8) {
        let n = at(&self.folk.cnt[..], i);
        let x = at(&self.folk.x[..], i);
        let y = at(&self.folk.y[..], i);
        // ballonen brister efter 72 trin eller mod et loft, og så daler figuren som under et blad
        if n >= 72 || y == 0 || self.ground.solid(x.wrapping_add(1), y - 1) || self.ground.solid(x.wrapping_add(2), y - 1) {
            *at_mut(&mut self.folk.leaf[..], i) = 1;
            return self.drop_off(i);
        }
        *at_mut(&mut self.folk.cnt[..], i) = n + 1;
        *at_mut(&mut self.folk.y[..], i) = y - 1;
        if n & 1 == 0 {
            let left = at(&self.folk.left[..], i) != 0;
            let nx = if left { x.wrapping_sub(1) } else { x.wrapping_add(1) };
            let front = nx.wrapping_add(if left { 1 } else { 2 });
            if nx > 156 || self.ground.solid(front, y.wrapping_add(3)) {
                self.turn(i);
            } else {
                *at_mut(&mut self.folk.x[..], i) = nx;
            }
        }
    }

    /// Rører feltet en af banens stenkasser? Stenens fuger har jordens farve, så farven alene er ikke nok til at vide det.
    /// Klodser, som evnen Sten sætter, har kun stenfarven og fanges af farven.
    fn stony(&self, x: u8, y: u8, w: u8, h: u8) -> bool {
        // Siderne (WALLS) er kun uden for det gravbare, hvis x rammer dem. Løkken er skrevet ud: den fylder mindst på 6502.
        if x < 4 || x as u16 + w as u16 > 156 {
            return true;
        }
        for a in self.lv.areas {
            // feltet og kassen rører hinanden; alle tal holder sig under 256
            if a.c == STONE && x < a.x + a.w && x + w > a.x && y < a.y.wrapping_add(a.h) && y.wrapping_add(h) > a.y {
                return true;
            }
        }
        false
    }

    /// Sten: en klods, nogen har sat, eller banens sten. Dens fuger har jordens farve, så farven alene er ikke nok.
    fn rock(&self, x: u8, y: u8) -> bool {
        self.ground.get(x, y) == STONE
            || levels::WALLS
                .iter()
                .chain(self.lv.areas)
                .any(|a| a.c == STONE && x.wrapping_sub(a.x) < a.w && y.wrapping_sub(a.y) < a.h)
    }

    /// Tæller ned; til sidst forsvinder figuren og al jord omkring den. Sten bliver.
    fn blast(&mut self, i: u8) {
        let x = at(&self.folk.x[..], i);
        let mut y = at(&self.folk.y[..], i);
        if !self.ground.support(x, y) {
            y += 1;
            if y >= FIELD_H - 8 {
                return self.gone(i);
            }
            *at_mut(&mut self.folk.y[..], i) = y;
        }
        let c = at_mut(&mut self.folk.cnt[..], i);
        *c -= 1;
        if *c != 0 {
            return;
        }
        const R: i16 = 9;
        let (cx, cy) = (x as i16 + 2, y as i16 + 4);
        for dy in -R..=R {
            for dx in -R..=R {
                let (px, py) = (cx + dx, cy + dy);
                if dx * dx + dy * dy <= R * R && (0..160).contains(&px) && (0..176).contains(&py) && !self.rock(px as u8, py as u8) {
                    self.ground.set(px as u8, py as u8, AIR);
                }
            }
        }
        self.happened |= happened::BLAST;
        self.gone(i);
    }
}

fn mix(h: u32, b: u8) -> u32 {
    (h << 5).wrapping_add(h).wrapping_add(b as u32)
}
pub fn mix_all(h: u32, p: &[u8]) -> u32 {
    p.iter().fold(h, |h, &b| mix(h, b))
}
