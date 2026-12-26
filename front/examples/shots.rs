//! Gemmer skærmbilleder som .ppm, til at se efter. `cargo run -p mose-front --example shots -- MAPPE`
use mose_front::*;
use std::io::Write;

fn save(game: &Game, path: String) {
    let mut p = vec![0; WIDTH * HEIGHT];
    game.draw(&mut p);
    let pal = palette();
    let mut f = std::fs::File::create(path).unwrap();
    write!(f, "P6 {WIDTH} {HEIGHT} 255 ").unwrap();
    for c in p {
        f.write_all(&pal[c as usize]).unwrap();
    }
}

fn main() {
    let dir = std::env::args().nth(1).expect("mappe");
    let mut g = Game::default();
    save(&g, format!("{dir}/menu.ppm"));
    for level in 0..mose_rules::LEVELS.len() {
        g.start(level);
        for _ in 0..90 {
            g.advance(0.08);
        }
        g.point(60, 100);
        save(&g, format!("{dir}/bane{:02}.ppm", level + 1));
    }
}
