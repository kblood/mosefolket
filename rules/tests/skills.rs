//! De evner, ingen banes løsning bruger, og de regler, der gælder alle evner.
use mose_rules::{Area, Level, Skill, State, World, DIRT, SLOTS, STONE};

const ALL: [(Skill, u8); SLOTS] = [
    (Skill::Turn, 2),
    (Skill::Run, 2),
    (Skill::Stop, 2),
    (Skill::Wall, 2),
    (Skill::Stone, 2),
    (Skill::Blast, 2),
    (Skill::Leaf, 2),
    (Skill::Dig, 2),
];

/// Ét gulv fra væg til væg, stubben til venstre og lygten uden for rækkevidde.
static FLAT: Level = Level {
    name: "PRØVE",
    ex: 16,
    ey: 102,
    gx: 136,
    gy: 8,
    total: 3,
    need: 1,
    slots: ALL,
    secs: 100,
    areas: &[
        Area { x: 0, y: 0, w: 4, h: 176, c: STONE },
        Area { x: 156, y: 0, w: 4, h: 176, c: STONE },
        Area { x: 4, y: 120, w: 152, h: 16, c: DIRT },
    ],
};

/// En verden, hvor den første figur går.
fn walker() -> Box<World> {
    let mut w = Box::new(World::EMPTY);
    w.reset(&FLAT);
    while w.out() == 0 || w.figure(0).state != State::Walk {
        w.step();
    }
    w
}

fn steps(w: &mut World, n: usize) {
    for _ in 0..n {
        w.step();
    }
}

#[test]
fn a_skill_is_only_used_up_when_it_is_taken() {
    let mut w = Box::new(World::EMPTY);
    w.reset(&FLAT);
    assert!(!w.give(0, Skill::Turn), "ingen er ude endnu");
    while w.out() == 0 {
        w.step();
    }
    assert_eq!(w.figure(0).state, State::Fall);
    assert!(!w.give(0, Skill::Wall), "en faldende kan ikke bygge");
    assert_eq!(w.have(Skill::Wall), 2);
    assert!(w.give(0, Skill::Leaf), "men kan få et blad");
    assert!(!w.give(0, Skill::Leaf), "kun ét");
    assert_eq!(w.have(Skill::Leaf), 1);
    assert!(!w.give(0, Skill::Jump), "banen giver ingen spring");
}

#[test]
fn turn() {
    let mut w = walker();
    let before = w.figure(0);
    assert!(w.give(0, Skill::Turn));
    assert_eq!(w.figure(0).left, !before.left);
    steps(&mut w, 4);
    assert_eq!(w.figure(0).x, before.x - 4);
}

#[test]
fn run_is_twice_as_fast() {
    let mut w = walker();
    let x = w.figure(0).x;
    assert!(w.give(0, Skill::Run));
    steps(&mut w, 10);
    assert_eq!(w.figure(0).x, x + 20);
}

#[test]
fn stop_turns_the_others() {
    let mut w = walker();
    steps(&mut w, 8);
    assert!(w.give(0, Skill::Stop));
    let at = w.figure(0).x;
    for _ in 0..200 {
        w.step();
        for i in 1..w.out() as usize {
            assert!(w.figure(i).x < at, "figur {i} kom forbi");
        }
    }
    assert_eq!((w.figure(0).state, w.figure(0).x), (State::Stop, at));
}

#[test]
fn wall_is_built_and_turns_the_builder() {
    let mut w = walker();
    let f = w.figure(0);
    assert!(w.give(0, Skill::Wall));
    steps(&mut w, 40);
    for dy in 0..10 {
        assert_ne!(w.point(f.x + 4, f.y + 7 - dy), 0, "række {dy}");
    }
    assert_eq!(w.figure(0).state, State::Walk);
    assert!(w.figure(0).x < f.x, "bygmesteren går tilbage");
}

#[test]
fn stone_leaves_a_block_that_cannot_be_dug() {
    let mut w = walker();
    steps(&mut w, 10);
    let f = w.figure(0);
    assert!(w.give(0, Skill::Stone));
    assert_eq!(w.figure(0).state, State::None);
    assert_eq!((w.point(f.x, f.y), w.point(f.x + 3, f.y + 7)), (STONE, STONE));
    // den næste kan ikke komme forbi
    for _ in 0..100 {
        w.step();
        if w.out() > 1 && w.figure(1).state != State::None {
            assert!(w.figure(1).x < f.x + 4);
        }
    }
}

#[test]
fn blast_counts_down_and_leaves_a_hole() {
    let mut w = walker();
    assert!(w.give(0, Skill::Turn));
    while w.figure(0).x > 7 {
        w.step();
    }
    let f = w.figure(0);
    assert_eq!(w.point(f.x + 1, f.y + 9), DIRT);
    let wall = |w: &World| (0..176).flat_map(|y| (0..4).map(move |x| (x, y))).map(|(x, y)| w.point(x, y)).collect::<Vec<_>>();
    let before = wall(&w);
    assert!(w.give(0, Skill::Blast));
    assert!(!w.give(0, Skill::Turn), "der er ikke noget at gøre");
    steps(&mut w, 35);
    assert_eq!(w.figure(0).state, State::Blast);
    w.step();
    assert_eq!(w.figure(0).state, State::None);
    assert_eq!(w.point(f.x + 1, f.y + 9), 0);
    assert!(before == wall(&w), "væggens sten og fuger bliver stående");
}
