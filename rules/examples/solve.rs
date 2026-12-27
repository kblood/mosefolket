//! Leder efter løsninger: hvor få træk en bane kan vindes med, og hvor præcist de skal gives.
//!
//! `cargo run --release -p mose-rules --example solve -- 11 12 [--depth 5] [--beam 300] [--check]`
//!
//! `--check` prøver kun de løsninger, der står i `solutions.rs`, og siger, hvor meget slør de har.
use mose_rules::solutions::{play_moves, Dir, Move, MOVES, SOLUTIONS};
use mose_rules::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy)]
struct Step {
    skill: Skill,
    state: State,
    x: u8,
    y: u8,
    left: bool,
    all: bool,
}

impl Step {
    fn to_move(self, slack: u8) -> Move {
        Move {
            skill: self.skill,
            state: self.state,
            x: (self.x.saturating_sub(slack), self.x.saturating_add(slack)),
            y: (self.y.saturating_sub(2), self.y.saturating_add(2)),
            dir: if self.left { Dir::Left } else { Dir::Right },
            times: if self.all { 99 } else { 1 },
        }
    }
}

struct Run {
    saved: u8,
    won: bool,
    secs: u16,
    used: [u8; MOVES],
    score: i64,
    hash: u64,
    deep: u8,
    /// Steder, hvor en figur har været: (falder, x, y, mod venstre).
    seen: Vec<(bool, u8, u8, bool)>,
}

fn run(level: usize, moves: &[Move], collect: bool) -> Run {
    let mut w = World::EMPTY;
    w.reset(&LEVELS[level]);
    let lv = w.level();
    let mut used = [0; MOVES];
    let mut seen = Vec::new();
    let mut marked = vec![false; if collect { 2 * 2 * 160 * 176 } else { 0 }];
    let mut cells = HashSet::new();
    let mut near = 1000i32;
    let mut deep = 0u8;
    let mut level_near = 1000i32;
    for _ in 0..4000 {
        for i in 0..w.out() as usize {
            let f = w.figure(i);
            let falls = match f.state {
                State::Walk => false,
                State::Fall => true,
                State::None => continue,
                _ => {
                    cells.insert((f.x / 4, f.y / 4));
                    continue;
                }
            };
            cells.insert((f.x / 4, f.y / 4));
            deep = deep.max(f.y);
            level_near = level_near.min((f.y as i32 - lv.gy as i32 - 8).abs());
            near = near.min((f.x as i32 + 1 - lv.gx as i32).abs() + (f.y as i32 - lv.gy as i32 - 4).abs());
            if collect && f.x < 160 && f.y < 176 {
                let k = ((falls as usize * 2 + f.left as usize) * 176 + f.y as usize) * 160 + f.x as usize;
                if !marked[k] {
                    marked[k] = true;
                    seen.push((falls, f.x, f.y, f.left));
                }
            }
        }
        play_moves(&mut w, moves, &mut used);
        w.step();
        if w.over() {
            break;
        }
    }
    let alive = (0..w.out() as usize).filter(|&i| w.figure(i).state != State::None).count() as i64;
    let saved = w.saved();
    Run {
        saved,
        won: w.won(),
        secs: w.secs(),
        used,
        score: saved as i64 * 10_000_000 - level_near as i64 * 2000 + cells.len() as i64 * 100 - near as i64 * 10 + alive,
        deep,
        hash: (w.hash_ground() as u64) << 32 | (saved as u64) << 24 | (cells.len() as u64) << 8 | deep as u64,
        seen,
    }
}

fn wins(level: usize, steps: &[Step]) -> bool {
    let moves: Vec<Move> = steps.iter().map(|s| s.to_move(0)).collect();
    run(level, &moves, false).won
}

/// Flytter hvert træk midt i det stykke, hvor banen stadig vindes, og svarer med halve bredder for hvert træk.
fn centre(level: usize, steps: &mut [Step]) -> Vec<u8> {
    let mut half = vec![0; steps.len()];
    for _ in 0..2 {
        for k in 0..steps.len() {
            let at = steps[k].x as i32;
            let edge = |dir: i32, steps: &mut [Step]| {
                let mut far = at;
                for d in 1..=8 {
                    let x = at + dir * d;
                    if !(0..160).contains(&x) {
                        break;
                    }
                    steps[k].x = x as u8;
                    if !wins(level, steps) {
                        break;
                    }
                    far = x;
                }
                steps[k].x = at as u8;
                far
            };
            let (lo, hi) = (edge(-1, steps), edge(1, steps));
            steps[k].x = ((lo + hi) / 2) as u8;
            half[k] = ((hi - lo) / 2) as u8;
            if !wins(level, steps) {
                steps[k].x = at as u8;
                half[k] = 0;
            }
        }
    }
    half
}

fn literal(st: &Step, s: u8) -> String {
    let m = st.to_move(s);
    format!(
        "mv({:?}, {:?}, ({}, {}), ({}, {}), {:?}, {})",
        m.skill, m.state, m.x.0, m.x.1, m.y.0, m.y.1, m.dir, m.times
    )
}

fn solve(level: usize, depth: usize, beam: usize) {
    let lv = &LEVELS[level];
    let start = std::time::Instant::now();
    let mut front: Vec<(Vec<Step>, Run)> = vec![(vec![], run(level, &[], true))];
    if front[0].1.won {
        println!("bane {:2} {}: VINDER SIG SELV", level + 1, lv.name);
        return;
    }
    let mut known = HashSet::new();
    known.insert(front[0].1.hash);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    for d in 1..=depth.min(MOVES) {
        let next = std::sync::atomic::AtomicUsize::new(0);
        let children: Vec<(Vec<Step>, Run)> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..threads)
                .map(|_| {
                    scope.spawn(|| {
                        let mut out = Vec::new();
                        loop {
                            let p = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some((steps, parent)) = front.get(p) else { break };
                            expand(level, steps, parent, &mut out);
                        }
                        out
                    })
                })
                .collect();
            handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        let mut won: Vec<&(Vec<Step>, Run)> = children.iter().filter(|c| c.1.won).collect();
        if !won.is_empty() {
            report(level, d, &mut won, start.elapsed().as_secs_f32());
            return;
        }
        let mut fresh: Vec<(Vec<Step>, Run)> = children.into_iter().filter(|c| known.insert(c.1.hash)).collect();
        fresh.sort_by_key(|c| std::cmp::Reverse(c.1.score));
        // højst nogle få af hver rækkefølge af evner, så ét godt spor ikke fortrænger alle andre
        let mut per: HashMap<String, usize> = HashMap::new();
        let cap = (beam / 8).max(8);
        front = fresh
            .into_iter()
            .filter(|c| {
                let key = c.0.iter().map(|s| format!("{:?}{}{}", s.skill, s.all, s.x / 24)).collect::<String>();
                let n = per.entry(key).or_insert(0);
                *n += 1;
                *n <= cap
            })
            .take(beam)
            .collect();
        for c in &mut front {
            let moves: Vec<Move> = c.0.iter().map(|s| s.to_move(0)).collect();
            c.1 = run(level, &moves, true);
        }
        if let Some((steps, r)) = front.first() {
            let what: Vec<String> = steps.iter().map(|s| format!("{}@{},{}{}", s.skill.name(), s.x, s.y, if s.left { "<" } else { "" })).collect();
            eprintln!("  bane {} dybde {d}: ingen vinder, længst nede y={} ({:.0} s): {}", level + 1, r.deep, start.elapsed().as_secs_f32(), what.join(" "));
        }
    }
    println!("bane {:2} {}: ingen løsning med {depth} træk", level + 1, lv.name);
}

fn expand(level: usize, steps: &[Step], parent: &Run, out: &mut Vec<(Vec<Step>, Run)>) {
    let lv = &LEVELS[level];
    for &(skill, count) in lv.slots.iter().filter(|s| s.1 > 0) {
        let taken: usize = steps.iter().enumerate().filter(|(_, s)| s.skill == skill).map(|(n, _)| parent.used[n] as usize).sum();
        if taken >= count as usize {
            continue;
        }
        let flag = matches!(skill, Skill::Leaf | Skill::Run | Skill::Climb);
        let many = count > 1 && matches!(skill, Skill::Leaf | Skill::Run | Skill::Climb | Skill::Jump | Skill::Balloon | Skill::Turn);
        for &(falls, x, y, left) in &parent.seen {
            if falls && !flag {
                continue;
            }
            // en faldende figur giver det samme hele vejen ned: hver ottende linje er nok
            if falls && y % 8 != 0 {
                continue;
            }
            for all in [false, true] {
                if all && !many {
                    continue;
                }
                let st = Step { skill, state: if falls { State::Fall } else { State::Walk }, x, y, left, all };
                let mut s = steps.to_vec();
                s.push(st);
                let moves: Vec<Move> = s.iter().map(|s| s.to_move(0)).collect();
                let r = run(level, &moves, false);
                // en evne, der graver eller bygger, skal kunne ses på jorden
                let builds = !matches!(skill, Skill::Turn | Skill::Stop | Skill::Leaf | Skill::Climb | Skill::Run | Skill::Jump | Skill::Balloon);
                if r.used[s.len() - 1] > 0 && !(builds && r.hash >> 32 == parent.hash >> 32) {
                    out.push((s, r));
                }
            }
        }
    }
}

fn report(level: usize, d: usize, won: &mut [&(Vec<Step>, Run)], secs: f32) {
    let lv = &LEVELS[level];
    // de forskellige sæt evner, der duer
    let mut sets: HashMap<String, Vec<&(Vec<Step>, Run)>> = HashMap::new();
    for c in won.iter() {
        let mut names: Vec<String> = c.0.iter().map(|s| format!("{}{}", s.skill.name(), if s.all { "*" } else { "" })).collect();
        names.sort();
        sets.entry(names.join("+")).or_default().push(c);
    }
    println!("bane {:2} {}: {d} træk, {} måder ({secs:.0} s)", level + 1, lv.name, won.len());
    let mut sets: Vec<_> = sets.into_iter().collect();
    sets.sort_by_key(|s| std::cmp::Reverse(s.1.len()));
    for (name, mut list) in sets.into_iter().take(5) {
        list.sort_by_key(|c| (c.0.iter().map(|s| s.x as u32).collect::<Vec<_>>(), c.1.secs));
        let (steps, half) = [list.len() / 2, list.len() / 4, list.len() * 3 / 4, 0, list.len() - 1]
            .iter()
            .map(|&k| {
                let mut steps = list[k].0.clone();
                let half = centre(level, &mut steps);
                (steps, half)
            })
            .max_by_key(|t| (t.1.iter().min().copied(), t.1.iter().map(|&h| h as u32).sum::<u32>()))
            .unwrap();
        let moves: Vec<Move> = steps.iter().map(|s| s.to_move(0)).collect();
        let r = run(level, &moves, false);
        println!("    {name}: {} måder, slør {:?}, hjem {}/{}, tid tilbage {}", list.len(), half, r.saved, lv.need, r.secs);
        let lit: Vec<String> = steps.iter().zip(&half).map(|(st, &h)| literal(st, h.min(3))).collect();
        println!("        &[{}],", lit.join(", "));
    }
}

/// Spiller de nævnte træk (`GRAV@64,32<`, `BLAD@16,48*`) og fortæller, hvornår en figur skifter tilstand eller retning.
fn trace(level: usize, list: &str) {
    let steps: Vec<Step> = list
        .split_whitespace()
        .map(|t| {
            let (name, at) = t.split_once('@').expect("EVNE@x,y");
            let (all, left) = (at.ends_with('*'), at.contains('<'));
            let (x, y) = at.trim_end_matches(['*', '<']).split_once(',').unwrap();
            let skill = *SKILLS.iter().find(|s| s.name() == name).expect("ukendt evne");
            Step { skill, state: State::Walk, x: x.parse().unwrap(), y: y.parse().unwrap(), left, all }
        })
        .collect();
    let moves: Vec<Move> = steps.iter().map(|s| s.to_move(0)).collect();
    let mut w = World::EMPTY;
    w.reset(&LEVELS[level]);
    let mut used = [0; MOVES];
    let mut last = [(State::None, false); MAXC];
    for t in 0..4000 {
        play_moves(&mut w, &moves, &mut used);
        w.step();
        for i in 0..w.out() as usize {
            let f = w.figure(i);
            if (f.state, f.left) != last[i] {
                last[i] = (f.state, f.left);
                println!("t{t:4} figur {i} {:?} {},{}{}", f.state, f.x, f.y, if f.left { " <" } else { "" });
            }
        }
        if w.over() {
            break;
        }
    }
    println!("hjem {} brugt {used:?}", w.saved());
    let mut steps = steps;
    if wins(level, &steps) {
        let half = centre(level, &mut steps);
        let moves: Vec<Move> = steps.iter().map(|s| s.to_move(0)).collect();
        let r = run(level, &moves, false);
        println!("vundet med slør {half:?}, hjem {}, tid tilbage {}", r.saved, r.secs);
        let lit: Vec<String> = steps.iter().zip(&half).map(|(st, &h)| literal(st, h.min(3))).collect();
        println!("        &[{}],", lit.join(", "));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut levels, mut depth, mut beam, mut check) = (vec![], 3usize, 200usize, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--depth" => depth = it.next().unwrap().parse().unwrap(),
            "--beam" => beam = it.next().unwrap().parse().unwrap(),
            "--check" => check = true,
            "--trace" => {
                let list = it.next().unwrap();
                return trace(levels[0], list);
            }
            n => {
                let n: usize = n.parse().expect("banenummer");
                levels.push(n - 1);
            }
        }
    }
    if levels.is_empty() {
        levels = (0..LEVELS.len()).collect();
    }
    for l in levels {
        if check {
            let r = run(l, SOLUTIONS[l], false);
            println!("bane {:2} {}: {} hjem {}/{} tid {}", l + 1, LEVELS[l].name, if r.won { "vundet" } else { "TABT" }, r.saved, LEVELS[l].need, r.secs);
        } else {
            solve(l, depth, beam);
        }
    }
}
