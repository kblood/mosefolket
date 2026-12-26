//! Hver bane har en løsning, og den spilles her. En bane, ingen kan vinde, falder igennem.
use mose_rules::solutions::{play as moves, MOVES, SOLUTIONS};
use mose_rules::*;

/// Spiller banen til ende og svarer med antal hjemme. Uden `solve` gøres der ingenting.
fn play(level: usize, solve: bool, log: bool) -> (u8, World) {
    let mut w = World::EMPTY;
    w.reset(&LEVELS[level]);
    let mut used = [0; MOVES];
    for t in 0..3000 {
        if solve {
            moves(&mut w, level, &mut used);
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
    for n in 0..SOLUTIONS.len() {
        let (saved, w) = play(n, true, false);
        println!("bane {}: hjem {saved}, skal {}", n + 1, w.level().need);
        if !w.won() {
            println!("--- bane {} {}", n + 1, w.level().name);
            play(n, true, true);
            failed.push(n + 1);
        }
    }
    assert!(failed.is_empty(), "kan ikke vindes: {failed:?}");
}

#[test]
fn no_level_wins_itself() {
    for n in 0..LEVELS.len() {
        let (_, w) = play(n, false, false);
        assert!(!w.won(), "bane {} vindes uden at gøre noget", n + 1);
    }
}
