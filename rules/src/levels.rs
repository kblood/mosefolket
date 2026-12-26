//! Banerne. Alle er vores egne. Jorden er kasser; x og bredde går op i 4.
use crate::Skill::{self, *};
use crate::{DIRT, SLOTS, STONE};

pub struct Area {
    pub x: u8,
    pub y: u8,
    pub w: u8,
    pub h: u8,
    pub c: u8,
}
const fn dirt(x: u8, y: u8, w: u8, h: u8) -> Area {
    Area { x, y, w, h, c: DIRT }
}
const fn stone(x: u8, y: u8, w: u8, h: u8) -> Area {
    Area { x, y, w, h, c: STONE }
}

pub struct Level {
    pub name: &'static str,
    /// Stubben, figurerne kommer ud af.
    pub ex: u8,
    pub ey: u8,
    /// Lygten, de skal hjem til.
    pub gx: u8,
    pub gy: u8,
    pub total: u8,
    pub need: u8,
    pub slots: [(Skill, u8); SLOTS],
    pub secs: u16,
    pub areas: &'static [Area],
}

const WALL_L: Area = stone(0, 0, 4, 176);
const WALL_R: Area = stone(156, 0, 4, 176);

/// Otte pladser ud fra dem, banen nævner; resten står tomme.
const fn slots<const N: usize>(given: [(Skill, u8); N]) -> [(Skill, u8); SLOTS] {
    let fill = [Dig, Tunnel, Bridge, Stop, Leaf, Turn, Run, Climb, Plank, Stairs, Slant, Wall, Stone, Blast, Jump, Balloon];
    let mut out = [(Dig, 0); SLOTS];
    let mut n = 0;
    while n < N {
        out[n] = given[n];
        n += 1;
    }
    let mut k = 0;
    while n < SLOTS {
        let mut used = false;
        let mut j = 0;
        while j < N {
            used |= given[j].0 as u8 == fill[k] as u8;
            j += 1;
        }
        if !used {
            out[n] = (fill[k], 0);
            n += 1;
        }
        k += 1;
    }
    out
}

pub static LEVELS: [Level; 10] = [
    Level {
        name: "NED GENNEM MOSSET",
        ex: 16, ey: 38, gx: 136, gy: 80, total: 8, need: 6, secs: 120,
        slots: slots([(Dig, 2), (Stop, 1)]),
        areas: &[WALL_L, WALL_R, dirt(4, 56, 100, 8), stone(100, 36, 4, 28), dirt(4, 96, 152, 16)],
    },
    Level {
        name: "OVER KLOEFTEN",
        ex: 16, ey: 102, gx: 136, gy: 104, total: 8, need: 5, secs: 120,
        slots: slots([(Bridge, 3), (Stop, 1)]),
        areas: &[WALL_L, WALL_R, dirt(4, 120, 60, 16), dirt(76, 120, 80, 16)],
    },
    Level {
        name: "IGENNEM",
        ex: 16, ey: 102, gx: 136, gy: 104, total: 8, need: 7, secs: 120,
        slots: slots([(Tunnel, 2), (Stop, 1)]),
        areas: &[WALL_L, WALL_R, dirt(4, 120, 152, 16), dirt(76, 64, 20, 56)],
    },
    Level {
        name: "SOM ET BLAD",
        ex: 16, ey: 22, gx: 136, gy: 124, total: 6, need: 6, secs: 120,
        slots: slots([(Leaf, 8)]),
        areas: &[WALL_L, WALL_R, dirt(4, 40, 56, 8), dirt(4, 140, 152, 16)],
    },
    Level {
        name: "DEN ANDEN VEJ",
        ex: 56, ey: 102, gx: 20, gy: 104, total: 8, need: 7, secs: 100,
        slots: slots([(Stop, 1), (Turn, 0)]),
        areas: &[WALL_L, WALL_R, dirt(4, 120, 116, 16)],
    },
    // Stenstolpen er for høj at gå op på.
    Level {
        name: "OP OG OVER",
        ex: 16, ey: 102, gx: 136, gy: 104, total: 8, need: 6, secs: 100,
        slots: slots([(Climb, 8), (Run, 8)]),
        areas: &[WALL_L, WALL_R, dirt(4, 120, 152, 16), stone(80, 88, 4, 32)],
    },
    // En kløft, der skal have en flad bro.
    Level {
        name: "PLANKEN UD",
        ex: 16, ey: 70, gx: 136, gy: 72, total: 8, need: 7, secs: 120,
        slots: slots([(Plank, 3), (Stop, 1), (Turn, 4), (Wall, 2)]),
        areas: &[WALL_L, WALL_R, dirt(4, 88, 56, 8), dirt(84, 88, 72, 8), dirt(4, 160, 152, 16)],
    },
    // For langt ned at falde; trappen tager toppen af faldet.
    Level {
        name: "TRIN FOR TRIN",
        ex: 16, ey: 38, gx: 136, gy: 104, total: 8, need: 5, secs: 120,
        slots: slots([(Stairs, 3), (Leaf, 2), (Stop, 1), (Turn, 4)]),
        areas: &[WALL_L, WALL_R, dirt(4, 56, 68, 8), dirt(4, 120, 152, 16)],
    },
    // En tyk klods mellem to etager: skråt ned gennem den, eller spræng.
    Level {
        name: "GENNEM BAKKEN",
        ex: 16, ey: 46, gx: 136, gy: 104, total: 8, need: 5, secs: 120,
        slots: slots([(Slant, 3), (Blast, 4), (Stone, 2), (Turn, 4), (Stop, 1)]),
        areas: &[WALL_L, WALL_R, dirt(4, 64, 152, 32), dirt(4, 120, 152, 16)],
    },
    // Et hul at springe over, og en hylde kun ballonen når.
    Level {
        name: "TIL VEJRS",
        ex: 16, ey: 102, gx: 136, gy: 40, total: 8, need: 5, secs: 150,
        slots: slots([(Jump, 12), (Balloon, 8), (Stop, 1), (Turn, 2)]),
        areas: &[WALL_L, WALL_R, dirt(4, 120, 48, 16), dirt(60, 120, 96, 16), dirt(120, 56, 36, 8)],
    },
];
