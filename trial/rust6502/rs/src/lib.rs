//! Reglerne i `../../rules.c`, skrevet i Rust: uden `std`, kun heltal. Samme kilde bygger til PC og 6502.
// På PC bruges std kun, fordi prøveprogrammet skal have et færdigt bibliotek at samle med.
#![cfg_attr(target_arch = "mos", no_std)]

const MAXC: usize = 20;
const FIELD_H: u8 = 176;
const GROUND: usize = 22 * 320;
const DIRT: u8 = 1;
const STONE: u8 = 3;
const NSKILL: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum State {
    None,
    Walk,
    Fall,
    Stop,
    Dig,
    Tunnel,
    Bridge,
    Splat,
}
const SK_STOP: u8 = 3;
const SK_LEAF: u8 = 4;
const SKILL_STATE: [State; 4] = [State::Dig, State::Tunnel, State::Bridge, State::Stop];

struct Area {
    x: u8,
    y: u8,
    w: u8,
    h: u8,
    c: u8,
}
const fn area(x: u8, y: u8, w: u8, h: u8, c: u8) -> Area {
    Area { x, y, w, h, c }
}
struct Level {
    ex: u8,
    ey: u8,
    gx: u8,
    gy: u8,
    total: u8,
    need: u8,
    skills: [u8; NSKILL],
    secs: u16,
    areas: &'static [Area],
}
const WALL_L: Area = area(0, 0, 4, 176, STONE);
const WALL_R: Area = area(156, 0, 4, 176, STONE);
static LEVELS: [Level; 5] = [
    Level { ex: 16, ey: 38, gx: 136, gy: 80, total: 8, need: 6, skills: [2, 0, 0, 1, 0], secs: 120,
        areas: &[WALL_L, WALL_R, area(4, 56, 100, 8, DIRT), area(100, 36, 4, 28, STONE), area(4, 96, 152, 16, DIRT)] },
    Level { ex: 16, ey: 102, gx: 136, gy: 104, total: 8, need: 5, skills: [0, 0, 3, 1, 0], secs: 120,
        areas: &[WALL_L, WALL_R, area(4, 120, 60, 16, DIRT), area(76, 120, 80, 16, DIRT)] },
    Level { ex: 16, ey: 102, gx: 136, gy: 104, total: 8, need: 7, skills: [0, 2, 0, 1, 0], secs: 120,
        areas: &[WALL_L, WALL_R, area(4, 120, 152, 16, DIRT), area(76, 64, 20, 56, DIRT)] },
    Level { ex: 16, ey: 22, gx: 136, gy: 124, total: 6, need: 6, skills: [0, 0, 0, 0, 8], secs: 120,
        areas: &[WALL_L, WALL_R, area(4, 40, 56, 8, DIRT), area(4, 140, 152, 16, DIRT)] },
    Level { ex: 56, ey: 102, gx: 20, gy: 104, total: 8, need: 7, skills: [0, 0, 0, 1, 0], secs: 100,
        areas: &[WALL_L, WALL_R, area(4, 120, 116, 16, DIRT)] },
];

/// Hvor tabellerne ligger. Normalt inde i `World`. Med "flat" ligger hver tabel for sig på en fast adresse, som i C, og resten af
/// koden er den samme.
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
            // Sikkert: én tråd, og kun `World` har en værdi af typen.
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
table!(FBytes, BYTES, [u8; GROUND], [0; GROUND]);
table!(FRows, ROWS, [u16; FIELD_H as usize], [0; FIELD_H as usize]);

/// Banens jord i C64'erens multicolor-orden, to bit pr. punkt.
struct Ground {
    bytes: FBytes,
    rows: FRows,
}

#[inline(always)]
fn at<T: Copy, I: Into<usize>>(a: &[T], i: I) -> T {
    let i = i.into();
    #[cfg(feature = "unchecked")]
    // Sikkert: alle kald holder sig inden for tabellen; prøven sammenligner med C efter hvert trin.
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

impl Ground {
    /// Væg uden for siderne, tomt under bunden.
    fn get(&self, x: u8, y: u8) -> u8 {
        if x >= 160 {
            return 3;
        }
        if y >= FIELD_H {
            return 0;
        }
        let o = at(&self.rows[..], y) + (((x & 0xFC) as u16) << 1);
        (at(&self.bytes[..], o) >> ((3 - (x & 3)) << 1)) & 3
    }
    fn solid(&self, x: u8, y: u8) -> bool {
        self.get(x, y) != 0
    }
    fn support(&self, x: u8, y: u8) -> bool {
        let y = y.wrapping_add(8);
        self.solid(x.wrapping_add(1), y) || self.solid(x.wrapping_add(2), y)
    }
    fn set(&mut self, x: u8, y: u8, c: u8) {
        if x >= 160 || y >= FIELD_H {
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
        for b in areas {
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
struct Folk {
    st: FSt,
    x: FX,
    y: FY,
    left: FLeft,
    fall: FFall,
    cnt: FCnt,
    leaf: FLeaf,
    going: FGoing,
}

struct World {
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
}

impl World {
    fn reset(&mut self, level: u8) {
        let lv = &LEVELS[level as usize];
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
        (self.out, self.saved, self.done, self.stopped, self.sec, self.tick) = (0, 0, 0, 0, 0, 0);
        self.secs = lv.secs;
        self.have = lv.skills;
    }

    fn bench(&mut self, kind: u8) {
        self.reset(2);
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
                f.st[n] = SKILL_STATE[n % 3];
                f.cnt[n] = 1;
            }
        }
    }

    fn turn(&mut self, i: u8) {
        *at_mut(&mut self.folk.left[..], i) ^= 1;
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

    /// Noget at grave i foran figuren? 0 nej, 1 jord, 2 sten.
    fn ahead(&self, i: u8) -> u8 {
        let x = if at(&self.folk.left[..], i) != 0 {
            at(&self.folk.x[..], i).wrapping_sub(1)
        } else {
            at(&self.folk.x[..], i).wrapping_add(3)
        };
        let top = at(&self.folk.y[..], i);
        let mut r = 0;
        for y in top..top.saturating_add(8) {
            let c = self.ground.get(x, y);
            if c == STONE {
                return 2;
            }
            if c != 0 {
                r = 1;
            }
        }
        r
    }

    fn fall_if_unsupported(&mut self, i: u8) {
        if !self.ground.support(at(&self.folk.x[..], i), at(&self.folk.y[..], i)) {
            *at_mut(&mut self.folk.st[..], i) = State::Fall;
            *at_mut(&mut self.folk.fall[..], i) = 0;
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
            State::Walk => self.walk(i),
            State::Fall => {
                let leaf = at(&self.folk.leaf[..], i) != 0;
                for _ in 0..if leaf { 1 } else { 2 } {
                    if self.ground.support(at(&self.folk.x[..], i), at(&self.folk.y[..], i)) {
                        let hard = at(&self.folk.fall[..], i) > 50 && !leaf;
                        *at_mut(&mut self.folk.st[..], i) = if hard { State::Splat } else { State::Walk };
                        *at_mut(&mut self.folk.cnt[..], i) = 12;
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
                    *at_mut(&mut self.folk.st[..], i) = State::None;
                    self.done += 1;
                }
            }
            State::Dig => {
                if self.beat(i) {
                    let x = at(&self.folk.x[..], i);
                    let y = at(&self.folk.y[..], i).wrapping_add(8);
                    for k in 0..4 {
                        if self.ground.get(x.wrapping_add(k), y) == STONE {
                            *at_mut(&mut self.folk.st[..], i) = State::Walk;
                            return;
                        }
                    }
                    for k in 0..4 {
                        self.ground.set(x.wrapping_add(k), y, 0);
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
                    if *g >= 12
                        || x > 154
                        || self.ground.solid(x.wrapping_add(if left { 0 } else { 3 }), y.wrapping_add(1))
                    {
                        *at_mut(&mut self.folk.st[..], i) = State::Walk;
                    }
                }
            }
            State::Splat => {
                let c = at_mut(&mut self.folk.cnt[..], i);
                *c = c.wrapping_sub(1);
                if *c == 0 {
                    *at_mut(&mut self.folk.st[..], i) = State::None;
                    self.done += 1;
                }
            }
            State::None | State::Stop => {}
        }
        let lv = self.lv;
        if !matches!(at(&self.folk.st[..], i), State::None | State::Splat | State::Stop)
            && at(&self.folk.x[..], i).wrapping_add(1).wrapping_sub(lv.gx) < 4
            && at(&self.folk.y[..], i).wrapping_add(7).wrapping_sub(lv.gy) < 17
        {
            *at_mut(&mut self.folk.st[..], i) = State::None;
            self.saved += 1;
            self.done += 1;
        }
    }

    fn tunnel(&mut self, i: u8) {
        let a = self.ahead(i);
        if at(&self.folk.going[..], i) == 0 {
            if a == 1 {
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
            *at_mut(&mut self.folk.st[..], i) = State::Walk;
            return;
        }
        let dig = if left { x.wrapping_sub(1) } else { x.wrapping_add(3) };
        for y in y..y.saturating_add(8) {
            self.ground.set(dig, y, 0);
        }
        *at_mut(&mut self.folk.x[..], i) = if left { x.wrapping_sub(1) } else { x.wrapping_add(1) };
        self.fall_if_unsupported(i);
    }

    fn give(&mut self, i: u8, sk: u8) -> bool {
        let i = i as usize;
        let state = self.folk.st[i];
        if self.have[sk as usize] == 0 || matches!(state, State::None | State::Splat | State::Stop) {
            return false;
        }
        if sk == SK_LEAF {
            if self.folk.leaf[i] != 0 {
                return false;
            }
            self.folk.leaf[i] = 1;
        } else {
            if state == State::Fall {
                return false;
            }
            self.folk.st[i] = SKILL_STATE[sk as usize];
            self.folk.cnt[i] = 0;
            self.folk.going[i] = 0;
        }
        if sk == SK_STOP {
            self.stopped += 1;
        }
        self.have[sk as usize] -= 1;
        true
    }

    fn step(&mut self) {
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

    fn hash(&self) -> u32 {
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
        mix_all(h, &self.have)
    }
}

fn mix(h: u32, b: u8) -> u32 {
    (h << 5).wrapping_add(h).wrapping_add(b as u32)
}
fn mix_all(h: u32, p: &[u8]) -> u32 {
    p.iter().fold(h, |h, &b| mix(h, b))
}

static mut WORLD: World = World {
    ground: Ground { bytes: BYTES, rows: ROWS },
    folk: Folk {
        st: ST,
        x: X,
        y: Y,
        left: LEFT,
        fall: FALL,
        cnt: CNT,
        leaf: LEAF,
        going: GOING,
    },
    have: [0; NSKILL],
    stopped: 0,
    out: 0,
    saved: 0,
    done: 0,
    sec: 0,
    tick: 0,
    secs: 0,
    lv: &LEVELS[0],
};

#[inline(always)]
fn world() -> &'static mut World {
    // Sikkert: der er én tråd, og ingen beholder henvisningen efter kaldet.
    unsafe { &mut *core::ptr::addr_of_mut!(WORLD) }
}

macro_rules! export {
    ($($name:ident($($a:ident: $t:ty),*) $(-> $r:ty)? = |$w:ident| $body:expr;)*) => {
        $(#[no_mangle] pub extern "C" fn $name($($a: $t),*) $(-> $r)? { let $w = world(); $body })*
    };
}
export! {
    r_reset(level: u8) = |w| w.reset(level);
    r_bench(kind: u8) = |w| w.bench(kind);
    r_refill() = |w| w.have = [9; NSKILL];
    r_give(i: u8, sk: u8) -> u8 = |w| w.give(i, sk) as u8;
    r_step() = |w| w.step();
    r_hash() -> u32 = |w| w.hash();
    r_hash_ground() -> u32 = |w| mix_all(5381, &w.ground.bytes[..]);
    r_st(i: u8) -> u8 = |w| w.folk.st[i as usize] as u8;
    r_x(i: u8) -> u8 = |w| w.folk.x[i as usize];
    r_y(i: u8) -> u8 = |w| w.folk.y[i as usize];
    r_left(i: u8) -> u8 = |w| w.folk.left[i as usize];
    r_out() -> u8 = |w| w.out;
    r_saved() -> u8 = |w| w.saved;
    r_need() -> u8 = |w| w.lv.need;
    r_over() -> u8 = |w| ((w.out == w.lv.total && w.done.wrapping_add(w.stopped) == w.out) || w.secs == 0) as u8;
}

#[cfg(target_arch = "mos")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
