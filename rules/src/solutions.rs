//! En løsning til hver bane: til prøverne på pc og til C64-udgavens selvkørende test. Fundet og finjusteret med
//! `cargo run --release -p mose-rules --example solve`.
use crate::{Skill, State, World, LEVELS};
use Dir::{Left, Right};
use Skill::{Balloon, Blast, Bridge, Climb, Dig, Jump, Leaf, Plank, Slant, Stairs, Stone, Stop, Tunnel, Wall};
use State::{Fall, Walk};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    Any,
    Right,
    Left,
}

/// Giv `skill` til den første figur, der er i tilstanden `state` inden for felterne.
pub struct Move {
    pub skill: Skill,
    pub state: State,
    pub x: (u8, u8),
    pub y: (u8, u8),
    /// Kun figurer på vej den vej.
    pub dir: Dir,
    /// Højst så mange figurer.
    pub times: u8,
}

const fn mv(skill: Skill, state: State, x: (u8, u8), y: (u8, u8), dir: Dir, times: u8) -> Move {
    Move { skill, state, x, y, dir, times }
}

/// Flest træk i en bane.
pub const MOVES: usize = 6;

#[rustfmt::skip]
pub static SOLUTIONS: [&[Move]; LEVELS.len()] = [
    // 1 NED GENNEM MOSSET
    &[mv(Dig, Walk, (70, 76), (46, 50), Right, 1)],
    // 2 OVER KLOEFTEN
    &[mv(Bridge, Walk, (52, 58), (110, 114), Right, 1)],
    // 3 IGENNEM
    &[mv(Tunnel, Walk, (53, 59), (110, 114), Left, 1)],
    // 4 SOM ET BLAD
    &[mv(Leaf, Walk, (45, 51), (30, 34), Right, 99)],
    // 5 DEN ANDEN VEJ
    &[mv(Stop, Walk, (100, 106), (110, 114), Right, 1)],
    // 6 OP OG OVER
    &[mv(Climb, Walk, (56, 62), (110, 114), Right, 99)],
    // 7 PLANKEN UD
    &[mv(Plank, Walk, (49, 55), (78, 82), Right, 1)],
    // 8 TRIN FOR TRIN
    &[mv(Stairs, Walk, (66, 70), (46, 50), Right, 1)],
    // 9 GENNEM BAKKEN
    &[mv(Slant, Walk, (105, 111), (54, 58), Left, 1)],
    // 10 HOP OVER HULLET
    &[mv(Jump, Walk, (55, 61), (94, 98), Right, 99)],
    // 11 TIL VEJRS
    &[mv(Jump, Walk, (43, 49), (110, 114), Right, 99), mv(Balloon, Walk, (82, 88), (110, 114), Right, 99)],
    // 12 TO SKOTTER
    &[mv(Tunnel, Walk, (13, 19), (110, 114), Right, 1), mv(Tunnel, Walk, (74, 80), (110, 114), Left, 1)],
    // 13 NED OG OVER
    &[mv(Dig, Walk, (70, 76), (46, 50), Left, 1), mv(Bridge, Walk, (97, 103), (86, 90), Right, 1)],
    // 14 OP PAA HYLDEN
    &[mv(Bridge, Walk, (56, 62), (110, 114), Right, 1), mv(Bridge, Walk, (77, 83), (100, 104), Right, 1)],
    // 15 BRO OG HUL
    &[mv(Bridge, Walk, (37, 43), (94, 98), Right, 1), mv(Tunnel, Walk, (85, 91), (94, 98), Right, 1)],
    // 16 TO ETAGER NED
    &[mv(Dig, Walk, (70, 76), (30, 34), Right, 1), mv(Dig, Walk, (98, 104), (78, 82), Left, 1)],
    // 17 TILBAGE IGEN
    &[mv(Wall, Walk, (90, 96), (94, 98), Right, 1), mv(Bridge, Walk, (52, 58), (94, 98), Left, 1)],
    // 18 PLANK OG SPADE
    &[mv(Plank, Walk, (37, 43), (46, 50), Right, 1), mv(Dig, Walk, (93, 99), (46, 50), Right, 1)],
    // 19 HUL I LOFTET
    &[mv(Blast, Walk, (91, 97), (54, 58), Right, 1), mv(Blast, Walk, (91, 97), (54, 58), Right, 1)],
    // 20 KLATR OG BYG
    &[mv(Climb, Fall, (16, 16), (110, 114), Right, 99), mv(Bridge, Walk, (85, 91), (110, 114), Right, 1)],
    // 21 TRE FORHINDRINGER
    &[mv(Bridge, Walk, (33, 39), (110, 114), Right, 1), mv(Tunnel, Walk, (67, 73), (110, 114), Right, 1), mv(Bridge, Walk, (94, 100), (110, 114), Right, 1)],
    // 22 ZIGZAG
    &[mv(Dig, Walk, (77, 83), (30, 34), Left, 1), mv(Tunnel, Walk, (77, 83), (78, 82), Left, 1), mv(Dig, Walk, (11, 17), (78, 82), Left, 1)],
    // 23 TO TRAPPER
    &[mv(Stairs, Walk, (42, 46), (30, 34), Right, 1), mv(Stairs, Walk, (102, 106), (94, 98), Right, 1), mv(Tunnel, Walk, (134, 140), (158, 162), Left, 1)],
    // 24 OVER OG UNDER
    &[mv(Climb, Fall, (16, 16), (62, 66), Right, 99), mv(Dig, Walk, (81, 87), (62, 66), Right, 1), mv(Tunnel, Walk, (54, 60), (110, 114), Right, 1)],
    // 25 MOSEHULLERNE
    &[mv(Bridge, Walk, (17, 23), (86, 90), Right, 1), mv(Plank, Walk, (65, 71), (86, 90), Right, 1), mv(Jump, Walk, (114, 118), (86, 90), Right, 99)],
    // 26 BALLONFART
    &[mv(Bridge, Walk, (33, 39), (134, 138), Right, 1), mv(Balloon, Walk, (69, 75), (134, 138), Right, 1), mv(Tunnel, Walk, (111, 117), (70, 74), Right, 1), mv(Balloon, Walk, (70, 76), (134, 138), Right, 99)],
    // 27 NED AD SKRAENTEN
    &[mv(Slant, Walk, (26, 32), (38, 42), Right, 1), mv(Bridge, Walk, (77, 83), (126, 130), Right, 1), mv(Tunnel, Walk, (112, 118), (126, 130), Right, 1)],
    // 28 STEN FOR STEN
    &[mv(Stone, Walk, (113, 119), (110, 114), Right, 1), mv(Bridge, Walk, (61, 65), (110, 114), Left, 1), mv(Tunnel, Walk, (32, 36), (110, 114), Left, 1)],
    // 29 BLADFALD
    &[mv(Leaf, Fall, (13, 19), (22, 26), Right, 1), mv(Tunnel, Walk, (6, 12), (134, 138), Right, 1), mv(Leaf, Walk, (19, 25), (22, 26), Right, 99), mv(Plank, Walk, (77, 83), (134, 138), Right, 1)],
    // 30 MUREN OG BROEN
    &[mv(Dig, Walk, (99, 105), (62, 66), Left, 1), mv(Bridge, Walk, (77, 83), (110, 114), Left, 1), mv(Tunnel, Walk, (45, 51), (110, 114), Left, 1)],
    // 31 DEN LANGE VEJ
    &[mv(Tunnel, Walk, (13, 19), (30, 34), Right, 1), mv(Dig, Walk, (93, 99), (30, 34), Left, 1), mv(Tunnel, Walk, (93, 99), (78, 82), Left, 1), mv(Dig, Walk, (13, 19), (78, 82), Left, 1)],
    // 32 FIRE HULLER
    &[mv(Plank, Walk, (13, 19), (102, 106), Right, 1), mv(Bridge, Walk, (50, 54), (102, 106), Right, 1), mv(Plank, Walk, (75, 77), (90, 94), Right, 1), mv(Bridge, Walk, (118, 122), (102, 106), Right, 1)],
    // 33 TAARNET
    &[mv(Bridge, Walk, (18, 24), (150, 154), Right, 1), mv(Bridge, Walk, (40, 46), (138, 142), Right, 1), mv(Bridge, Walk, (69, 75), (126, 130), Right, 1), mv(Bridge, Walk, (91, 97), (114, 118), Right, 1), mv(Tunnel, Walk, (119, 125), (102, 106), Right, 1)],
    // 34 KAELDEREN
    &[mv(Dig, Walk, (58, 64), (30, 34), Right, 1), mv(Tunnel, Walk, (44, 50), (70, 74), Left, 1), mv(Dig, Walk, (11, 17), (70, 74), Left, 1), mv(Slant, Walk, (125, 131), (114, 118), Right, 1), mv(Bridge, Walk, (104, 110), (158, 162), Left, 1)],
    // 35 MOD STROEMMEN
    &[mv(Wall, Walk, (102, 108), (62, 66), Right, 1), mv(Plank, Walk, (65, 71), (62, 66), Left, 1), mv(Dig, Walk, (11, 17), (62, 66), Left, 1), mv(Plank, Walk, (37, 43), (110, 114), Right, 1), mv(Tunnel, Walk, (71, 77), (110, 114), Right, 1)],
    // 36 VAEG TIL VAEG
    &[mv(Tunnel, Walk, (11, 17), (142, 146), Right, 1), mv(Climb, Fall, (8, 8), (142, 146), Right, 99), mv(Bridge, Walk, (72, 78), (54, 58), Right, 1), mv(Tunnel, Walk, (102, 108), (54, 58), Right, 1)],
    // 37 DET SIDSTE MOS
    &[mv(Dig, Walk, (91, 97), (38, 42), Right, 1), mv(Tunnel, Walk, (97, 103), (86, 90), Right, 1), mv(Dig, Walk, (19, 25), (86, 90), Left, 1), mv(Bridge, Walk, (61, 67), (134, 138), Right, 1), mv(Bridge, Walk, (106, 112), (134, 138), Right, 1)],
    // 38 ALT I BRUG
    &[mv(Dig, Walk, (37, 43), (46, 50), Left, 1), mv(Jump, Walk, (50, 54), (94, 98), Right, 99), mv(Bridge, Walk, (81, 87), (94, 98), Left, 1), mv(Jump, Walk, (57, 63), (82, 86), Left, 99), mv(Bridge, Walk, (86, 92), (94, 98), Right, 1), mv(Tunnel, Walk, (117, 123), (80, 84), Right, 1)],
    // 39 MOSEKONENS GAARD
    &[mv(Climb, Fall, (13, 19), (46, 50), Right, 1), mv(Dig, Walk, (99, 105), (46, 50), Left, 1), mv(Dig, Walk, (11, 17), (94, 98), Left, 1), mv(Plank, Walk, (53, 59), (142, 146), Right, 1), mv(Climb, Walk, (21, 27), (46, 50), Left, 99)],
    // 40 MOSENS HJERTE
    &[mv(Tunnel, Walk, (27, 33), (158, 162), Right, 1), mv(Plank, Walk, (60, 66), (158, 162), Right, 1), mv(Bridge, Walk, (86, 92), (158, 162), Right, 1), mv(Balloon, Walk, (135, 141), (146, 150), Left, 99), mv(Tunnel, Walk, (94, 100), (86, 90), Left, 1)],
];

/// Gør de træk, der kan gøres lige nu. `used` husker, hvor mange gange hvert træk er brugt.
pub fn play(w: &mut World, level: usize, used: &mut [u8; MOVES]) {
    play_moves(w, SOLUTIONS[level], used);
}

/// Som `play`, med en anden liste af træk: til den, der leder efter løsninger.
pub fn play_moves(w: &mut World, moves: &[Move], used: &mut [u8; MOVES]) {
    for (n, mv) in moves.iter().enumerate() {
        for i in 0..w.out() as usize {
            let f = w.figure(i);
            if used[n] < mv.times
                && f.state == mv.state
                && f.x >= mv.x.0
                && f.x <= mv.x.1
                && f.y >= mv.y.0
                && f.y <= mv.y.1
                && mv.dir != if f.left { Dir::Right } else { Dir::Left }
                && w.give(i, mv.skill)
            {
                used[n] += 1;
            }
        }
    }
}
