//! En løsning til hver bane: til prøverne på pc og til C64-udgavens selvkørende test.
use crate::{Skill, State, World, LEVELS};
use Skill::{Balloon, Bridge, Climb, Dig, Jump, Leaf, Plank, Slant, Stairs, Stop, Tunnel};
use State::{Fall, Walk};

/// Giv `skill` til den første figur, der er i tilstanden `state` inden for felterne.
pub struct Move {
    pub skill: Skill,
    pub state: State,
    pub x: (u8, u8),
    pub y: (u8, u8),
    /// Kun figurer på vej mod højre.
    pub right: bool,
    /// Højst så mange figurer.
    pub times: u8,
}

const fn m(skill: Skill, state: State, x: (u8, u8), times: u8) -> Move {
    Move { skill, state, x, y: (0, 175), right: true, times }
}

/// Flest træk i en bane.
pub const MOVES: usize = 2;

pub static SOLUTIONS: [&[Move]; LEVELS.len()] = [
    &[m(Dig, Walk, (44, 52), 1)],
    &[m(Bridge, Walk, (57, 60), 1)],
    &[m(Tunnel, Walk, (30, 60), 1)],
    &[Move { skill: Leaf, state: Fall, x: (0, 159), y: (40, 175), right: false, times: 8 }],
    &[m(Stop, Walk, (90, 96), 1)],
    &[m(Climb, Walk, (20, 60), 8)],
    &[m(Plank, Walk, (54, 58), 1)],
    &[m(Stairs, Walk, (66, 69), 1)],
    &[m(Slant, Walk, (60, 70), 1)],
    &[m(Jump, Walk, (44, 48), 12), Move { skill: Balloon, state: Walk, x: (86, 92), y: (100, 120), right: true, times: 8 }],
];

/// Gør de træk, der kan gøres lige nu. `used` husker, hvor mange gange hvert træk er brugt.
pub fn play(w: &mut World, level: usize, used: &mut [u8; MOVES]) {
    for (n, mv) in SOLUTIONS[level].iter().enumerate() {
        for i in 0..w.out() as usize {
            let f = w.figure(i);
            if used[n] < mv.times
                && f.state == mv.state
                && f.x >= mv.x.0
                && f.x <= mv.x.1
                && f.y >= mv.y.0
                && f.y <= mv.y.1
                && !(mv.right && f.left)
                && w.give(i, mv.skill)
            {
                used[n] += 1;
            }
        }
    }
}
