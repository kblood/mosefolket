//! Hver bane har en løsning, og den spilles her. En bane, ingen kan vinde, falder igennem.
use mose_rules::*;
use Skill::{Balloon, Bridge, Climb, Dig, Jump, Leaf, Plank, Slant, Stairs, Stop, Tunnel};
use State::{Fall, Walk};

/// Giv `skill` til den første figur, der er i tilstanden `state` inden for felterne.
struct Move {
    skill: Skill,
    state: State,
    x: (u8, u8),
    y: (u8, u8),
    left: Option<bool>,
    /// Højst så mange figurer.
    times: u8,
}

const fn m(skill: Skill, state: State, x: (u8, u8), times: u8) -> Move {
    Move { skill, state, x, y: (0, 175), left: Some(false), times }
}

fn solutions() -> Vec<Vec<Move>> {
    vec![
        vec![m(Dig, Walk, (44, 52), 1)],
        vec![m(Bridge, Walk, (57, 60), 1)],
        vec![m(Tunnel, Walk, (30, 60), 1)],
        vec![Move { skill: Leaf, state: Fall, x: (0, 159), y: (40, 175), left: None, times: 8 }],
        vec![m(Stop, Walk, (90, 96), 1)],
        vec![m(Climb, Walk, (20, 60), 8)],
        vec![m(Plank, Walk, (54, 58), 1)],
        vec![m(Stairs, Walk, (66, 69), 1)],
        vec![m(Slant, Walk, (60, 70), 1)],
        vec![
            m(Jump, Walk, (44, 48), 12),
            Move { skill: Balloon, state: Walk, x: (86, 92), y: (100, 120), left: Some(false), times: 8 },
        ],
    ]
}

/// Spiller banen til ende og svarer med antal hjemme.
fn play(level: usize, moves: &[Move], log: bool) -> (u8, World) {
    let mut w = World::EMPTY;
    w.reset(&LEVELS[level]);
    let mut used = vec![0; moves.len()];
    for t in 0..3000 {
        for (n, mv) in moves.iter().enumerate() {
            for i in 0..w.out() as usize {
                let f = w.figure(i);
                if used[n] < mv.times
                    && f.state == mv.state
                    && (mv.x.0..=mv.x.1).contains(&f.x)
                    && (mv.y.0..=mv.y.1).contains(&f.y)
                    && mv.left.map_or(true, |l| l == f.left)
                    && w.give(i, mv.skill)
                {
                    used[n] += 1;
                }
            }
        }
        w.step();
        if log && t % 40 == 0 {
            let who: Vec<String> = (0..w.out() as usize)
                .map(|i| w.figure(i))
                .filter(|f| f.state != State::None)
                .map(|f| format!("{:?}@{},{}{}", f.state, f.x, f.y, if f.left { "<" } else { "" }))
                .collect();
            println!("t{t}: hjem {} {}", w.saved(), who.join(" "));
        }
        if w.over() {
            break;
        }
    }
    (w.saved(), w)
}

#[test]
fn every_level_can_be_won() {
    let mut failed = vec![];
    for (n, moves) in solutions().iter().enumerate() {
        let (saved, w) = play(n, moves, false);
        println!("bane {}: hjem {saved}, skal {}", n + 1, w.level().need);
        if !w.won() {
            println!("--- bane {} {}", n + 1, w.level().name);
            play(n, moves, true);
            failed.push(n + 1);
        }
    }
    assert!(failed.is_empty(), "kan ikke vindes: {failed:?}");
    assert_eq!(solutions().len(), LEVELS.len());
}

#[test]
fn no_level_wins_itself() {
    for n in 0..LEVELS.len() {
        let (_, w) = play(n, &[], false);
        assert!(!w.won(), "bane {} vindes uden at gøre noget", n + 1);
    }
}
