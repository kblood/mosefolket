//! Banerne. Alle er vores egne. Jorden er kasser; x og bredde går op i 4. Stubben står med foden 18 over sit gulv og lygten 16.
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
    pub secs: u8,
    pub areas: &'static [Area],
}

/// Sværhedsgraderne, lettest først. Hver har `PER_RATING` baner, i rækkefølge i `LEVELS`.
pub const RATINGS: [&str; 4] = ["TUE", "MOSE", "SUMP", "DYND"];
pub const PER_RATING: usize = 10;

/// Siderne er altid sten; resten er banens eget.
pub(crate) const WALLS: [Area; 2] = [stone(0, 0, 4, 176), stone(156, 0, 4, 176)];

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

#[allow(clippy::too_many_arguments)]
const fn level(
    name: &'static str,
    stump: (u8, u8),
    lamp: (u8, u8),
    total: u8,
    need: u8,
    secs: u8,
    slots: [(Skill, u8); SLOTS],
    areas: &'static [Area],
) -> Level {
    Level { name, ex: stump.0, ey: stump.1 - 18, gx: lamp.0, gy: lamp.1 - 16, total, need, secs, slots, areas }
}

#[rustfmt::skip]
pub static LEVELS: [Level; RATINGS.len() * PER_RATING] = [
    // ---------- TUE ----------
    level("NED GENNEM MOSSET", (16, 56), (136, 96), 8, 6, 120, slots([(Dig, 2), (Stop, 1)]),
        &[dirt(4, 56, 100, 8), stone(100, 36, 4, 28), dirt(4, 96, 152, 16)]),
    level("OVER KLOEFTEN", (16, 120), (136, 120), 8, 5, 120, slots([(Bridge, 3), (Stop, 1)]),
        &[dirt(4, 120, 60, 16), dirt(76, 120, 80, 16)]),
    level("IGENNEM", (16, 120), (136, 120), 8, 7, 120, slots([(Tunnel, 2), (Stop, 1)]),
        &[dirt(4, 120, 152, 16), dirt(76, 64, 20, 56)]),
    level("SOM ET BLAD", (16, 40), (136, 140), 6, 6, 120, slots([(Leaf, 8)]),
        &[dirt(4, 40, 56, 8), dirt(4, 140, 152, 16)]),
    level("DEN ANDEN VEJ", (56, 120), (20, 120), 8, 7, 100, slots([(Stop, 1), (Turn, 0)]),
        &[dirt(4, 120, 116, 16)]),
    level("OP OG OVER", (16, 120), (136, 120), 8, 6, 100, slots([(Climb, 8), (Run, 8)]),
        &[dirt(4, 120, 152, 16), stone(80, 88, 4, 32)]),
    level("PLANKEN UD", (16, 88), (136, 88), 8, 7, 120, slots([(Plank, 3), (Stop, 1), (Turn, 4), (Wall, 2)]),
        &[dirt(4, 88, 56, 8), dirt(84, 88, 72, 8), dirt(4, 160, 152, 16)]),
    level("TRIN FOR TRIN", (16, 56), (136, 112), 8, 5, 120, slots([(Stairs, 3), (Leaf, 2), (Stop, 1), (Turn, 4)]),
        &[dirt(4, 56, 68, 8), dirt(4, 112, 152, 16)]),
    level("GENNEM BAKKEN", (16, 64), (136, 120), 8, 5, 120, slots([(Slant, 3), (Blast, 4), (Stone, 2), (Turn, 4), (Stop, 1)]),
        &[dirt(4, 64, 152, 32), dirt(4, 120, 152, 16)]),
    level("HOP OVER HULLET", (16, 104), (136, 104), 6, 4, 120, slots([(Jump, 10), (Stop, 1)]),
        &[dirt(4, 104, 60, 8), dirt(72, 104, 84, 8)]),
    // ---------- MOSE ----------
    level("TIL VEJRS", (16, 120), (136, 56), 8, 5, 150, slots([(Jump, 12), (Balloon, 8), (Stop, 1), (Turn, 2)]),
        &[dirt(4, 120, 48, 16), dirt(60, 120, 96, 16), dirt(120, 56, 36, 8)]),
    level("TO SKOTTER", (16, 120), (136, 120), 8, 7, 120, slots([(Tunnel, 2), (Stop, 1)]),
        &[dirt(4, 120, 152, 8), dirt(52, 80, 12, 40), dirt(104, 80, 12, 40)]),
    level("NED OG OVER", (16, 56), (140, 96), 8, 5, 130, slots([(Dig, 2), (Bridge, 2), (Stop, 1)]),
        &[dirt(4, 56, 96, 8), stone(100, 32, 4, 32), dirt(4, 96, 104, 8), dirt(124, 96, 32, 8)]),
    level("OP PAA HYLDEN", (16, 120), (140, 96), 8, 6, 120, slots([(Bridge, 3), (Stop, 1)]),
        &[dirt(4, 120, 152, 8), dirt(104, 96, 52, 24)]),
    level("BRO OG HUL", (16, 104), (140, 104), 8, 5, 130, slots([(Bridge, 2), (Tunnel, 2), (Stop, 1)]),
        &[dirt(4, 104, 44, 8), dirt(64, 104, 92, 8), dirt(104, 64, 12, 40)]),
    level("TO ETAGER NED", (16, 40), (136, 136), 8, 6, 140, slots([(Dig, 3), (Stop, 1)]),
        &[dirt(4, 40, 96, 8), stone(100, 16, 4, 32), dirt(4, 88, 152, 8), dirt(4, 136, 152, 8)]),
    level("TILBAGE IGEN", (68, 104), (12, 104), 8, 5, 130, slots([(Turn, 2), (Stop, 1), (Bridge, 2), (Wall, 1)]),
        &[dirt(4, 104, 32, 8), dirt(52, 104, 52, 8)]),
    level("PLANK OG SPADE", (16, 56), (140, 104), 8, 6, 140, slots([(Plank, 2), (Dig, 2), (Stop, 1)]),
        &[dirt(4, 56, 44, 8), dirt(72, 56, 40, 8), stone(112, 32, 4, 32), dirt(76, 104, 80, 8)]),
    level("HUL I LOFTET", (16, 64), (140, 112), 8, 5, 150, slots([(Blast, 2), (Plank, 2), (Stop, 1)]),
        &[dirt(4, 64, 100, 8), stone(104, 40, 4, 32), dirt(4, 112, 60, 8), dirt(88, 112, 68, 8)]),
    level("KLATR OG BYG", (16, 120), (140, 120), 8, 6, 140, slots([(Climb, 8), (Bridge, 2)]),
        &[dirt(4, 120, 92, 8), dirt(112, 120, 44, 8), stone(56, 88, 4, 32)]),
    // ---------- SUMP ----------
    level("TRE FORHINDRINGER", (16, 120), (144, 108), 8, 5, 150, slots([(Bridge, 2), (Tunnel, 1), (Stop, 1)]),
        &[dirt(4, 120, 40, 8), dirt(60, 120, 96, 8), dirt(80, 80, 12, 40), dirt(120, 108, 36, 12)]),
    level("ZIGZAG", (16, 40), (136, 136), 8, 6, 160, slots([(Dig, 2), (Tunnel, 1)]),
        &[stone(4, 40, 68, 8), dirt(72, 40, 20, 8), stone(92, 40, 8, 8), stone(100, 16, 4, 32), stone(4, 88, 4, 8), dirt(8, 88, 20, 8), stone(28, 88, 128, 8), dirt(44, 56, 12, 32), stone(4, 136, 152, 8)]),
    level("TO TRAPPER", (12, 40), (88, 168), 8, 5, 170, slots([(Stairs, 3), (Tunnel, 1), (Stop, 1)]),
        &[dirt(4, 40, 44, 8), dirt(40, 104, 68, 8), dirt(80, 168, 76, 8), dirt(112, 136, 8, 32)]),
    level("OVER OG UNDER", (16, 72), (140, 120), 8, 6, 160, slots([(Climb, 8), (Dig, 1), (Tunnel, 1)]),
        &[stone(4, 72, 72, 8), dirt(76, 72, 20, 8), stone(96, 72, 8, 8), stone(104, 48, 4, 32), stone(52, 40, 4, 32), stone(4, 120, 152, 8), dirt(112, 88, 8, 32)]),
    level("MOSEHULLERNE", (8, 96), (144, 96), 8, 4, 150, slots([(Bridge, 1), (Plank, 1), (Jump, 10)]),
        &[dirt(4, 96, 24, 8), dirt(44, 96, 32, 8), dirt(100, 96, 20, 8), dirt(132, 96, 24, 8)]),
    level("BALLONFART", (12, 144), (144, 80), 8, 5, 170, slots([(Bridge, 2), (Balloon, 8), (Tunnel, 1)]),
        &[dirt(4, 144, 40, 8), dirt(60, 144, 68, 8), stone(124, 88, 4, 64), dirt(108, 80, 48, 8), dirt(132, 48, 8, 32)]),
    level("NED AD SKRAENTEN", (16, 48), (144, 136), 8, 5, 160, slots([(Slant, 1), (Bridge, 1), (Tunnel, 1)]),
        &[dirt(4, 48, 24, 8), dirt(28, 48, 48, 40), dirt(4, 136, 84, 8), dirt(104, 136, 52, 8), dirt(124, 104, 8, 32)]),
    level("STEN FOR STEN", (80, 120), (12, 120), 10, 7, 160, slots([(Stone, 1), (Bridge, 1), (Tunnel, 1)]),
        &[dirt(4, 120, 36, 8), dirt(56, 120, 68, 8), dirt(24, 88, 8, 32)]),
    level("BLADFALD", (16, 32), (144, 144), 8, 6, 160, slots([(Leaf, 8), (Tunnel, 1), (Plank, 1)]),
        &[dirt(4, 32, 44, 8), dirt(4, 144, 84, 8), dirt(112, 144, 44, 8), dirt(64, 104, 8, 40)]),
    level("MUREN OG BROEN", (72, 72), (12, 120), 8, 5, 170, slots([(Dig, 1), (Bridge, 1), (Tunnel, 1), (Stop, 1)]),
        &[stone(36, 72, 60, 8), dirt(96, 72, 16, 8), stone(112, 72, 12, 8), stone(36, 40, 4, 32), stone(124, 40, 4, 32), stone(4, 120, 56, 8), stone(76, 120, 80, 8), dirt(36, 88, 8, 32)]),
    // ---------- DYND ----------
    level("DEN LANGE VEJ", (16, 40), (140, 136), 10, 8, 180, slots([(Dig, 2), (Tunnel, 2)]),
        &[stone(4, 40, 84, 8), dirt(88, 40, 20, 8), stone(108, 40, 12, 8), stone(120, 16, 4, 32), dirt(56, 8, 12, 32), stone(4, 88, 4, 8), dirt(8, 88, 20, 8), stone(28, 88, 128, 8), dirt(72, 56, 12, 32), stone(4, 136, 152, 8)]),
    level("FIRE HULLER", (8, 112), (146, 112), 10, 7, 160, slots([(Bridge, 2), (Plank, 2)]),
        &[dirt(4, 112, 20, 8), dirt(40, 112, 16, 8), dirt(80, 112, 16, 8), dirt(112, 112, 12, 8), dirt(148, 112, 8, 8)]),
    level("TAARNET", (16, 160), (144, 112), 8, 6, 190, slots([(Bridge, 4), (Tunnel, 1), (Stop, 1)]),
        &[stone(4, 160, 152, 8), stone(64, 136, 92, 24), stone(120, 112, 36, 24), dirt(132, 80, 8, 32)]),
    level("KAELDEREN", (16, 40), (12, 168), 10, 6, 200, slots([(Dig, 2), (Slant, 1), (Tunnel, 1), (Bridge, 1)]),
        &[stone(4, 40, 48, 8), dirt(52, 40, 20, 8), stone(72, 40, 4, 8), stone(76, 16, 4, 32), stone(4, 80, 4, 8), dirt(8, 80, 16, 8), stone(24, 80, 104, 8), stone(128, 56, 4, 32), dirt(32, 48, 8, 32), stone(4, 124, 112, 8), dirt(116, 124, 32, 8), stone(148, 124, 8, 8), stone(4, 168, 84, 8), stone(104, 168, 52, 8)]),
    level("MOD STROEMMEN", (76, 72), (96, 120), 10, 6, 200, slots([(Wall, 1), (Plank, 2), (Dig, 1), (Tunnel, 1), (Stop, 1)]),
        &[stone(4, 72, 4, 8), dirt(8, 72, 16, 8), stone(24, 72, 16, 8), stone(64, 72, 56, 8), stone(4, 120, 44, 8), stone(72, 120, 32, 8), dirt(84, 88, 8, 32)]),
    level("VAEG TIL VAEG", (8, 152), (144, 52), 8, 5, 210, slots([(Climb, 8), (Bridge, 2), (Tunnel, 2), (Stop, 1)]),
        &[stone(4, 152, 40, 8), dirt(24, 120, 8, 32), stone(44, 64, 40, 88), stone(100, 64, 56, 88), stone(136, 52, 20, 12), dirt(112, 32, 8, 32)]),
    level("DET SIDSTE MOS", (16, 48), (144, 132), 10, 7, 210, slots([(Dig, 2), (Tunnel, 1), (Bridge, 2), (Stop, 1)]),
        &[stone(4, 48, 84, 8), dirt(88, 48, 16, 8), stone(104, 48, 8, 8), stone(112, 16, 4, 32), stone(4, 96, 8, 8), dirt(12, 96, 20, 8), stone(32, 96, 124, 8), dirt(64, 64, 8, 32), stone(4, 144, 68, 8), stone(88, 144, 68, 8), stone(132, 132, 24, 12)]),
    level("ALT I BRUG", (16, 56), (144, 92), 10, 6, 200, slots([(Dig, 1), (Jump, 12), (Bridge, 2), (Tunnel, 1), (Stop, 1)]),
        &[stone(4, 56, 28, 8), dirt(32, 56, 20, 8), stone(52, 56, 8, 8), stone(60, 32, 4, 32), stone(4, 104, 52, 8), stone(68, 104, 88, 8), stone(112, 92, 44, 12), dirt(128, 60, 8, 32)]),
    level("MOSEKONENS GAARD", (16, 56), (140, 152), 10, 7, 210, slots([(Climb, 10), (Dig, 2), (Tunnel, 1), (Plank, 1), (Stop, 1)]),
        &[stone(4, 56, 92, 8), dirt(96, 56, 16, 8), stone(112, 56, 44, 8), stone(56, 24, 4, 32), stone(4, 104, 4, 8), dirt(8, 104, 16, 8), stone(24, 104, 132, 8), dirt(60, 72, 8, 32), stone(4, 152, 60, 8), stone(88, 152, 68, 8)]),
    level("MOSENS HJERTE", (16, 168), (64, 96), 10, 6, 220, slots([(Tunnel, 2), (Plank, 1), (Bridge, 1), (Balloon, 10), (Stop, 1)]),
        &[stone(4, 168, 68, 8), stone(88, 168, 68, 8), stone(112, 156, 44, 12), dirt(40, 136, 8, 32), stone(64, 96, 44, 8), dirt(84, 64, 8, 32)]),
];
