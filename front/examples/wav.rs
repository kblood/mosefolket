//! Skriver hvert musiknummer som .wav, til at lytte til. `cargo run --release -p mose-front --example wav -- MAPPE`
use mose_front::music::{Player, Wave};
use std::io::Write;

const RATE: u32 = 44_100;
const NAMES: [&str; 5] = ["lygten", "tuerne", "taagen", "sumpgas", "dyndet"];
const SECONDS: [u32; 5] = [54, 31, 36, 31, 26];

fn main() {
    let dir = std::env::args().nth(1).expect("mappe");
    for (n, name) in NAMES.iter().enumerate() {
        let mut player = Player::default();
        player.choose(n);
        let (mut samples, mut phase, mut noise, mut held) = (Vec::new(), [0f32; 3], 0xace1u16, [0f32; 3]);
        for _ in 0..SECONDS[n] * 50 {
            let voices = player.tick();
            for _ in 0..RATE / 50 {
                let mut sum = 0.0;
                for (k, v) in voices.iter().enumerate() {
                    let Some(v) = v else { continue };
                    phase[k] += v.hz as f32 / RATE as f32;
                    let turned = phase[k] >= 1.0;
                    phase[k] -= phase[k].floor();
                    let p = phase[k];
                    let value = match v.wave {
                        Wave::Square => {
                            if p < 0.5 {
                                0.6
                            } else {
                                -0.6
                            }
                        }
                        Wave::Soft => 4.0 * (p - 0.5).abs() - 1.0,
                        Wave::Saw => 2.0 * p - 1.0,
                        Wave::Noise => {
                            if turned {
                                let bit = (noise ^ (noise >> 2) ^ (noise >> 3) ^ (noise >> 5)) & 1;
                                noise = (noise >> 1) | (bit << 15);
                                held[k] = noise as f32 / 32_768.0 - 1.0;
                            }
                            held[k]
                        }
                    };
                    sum += value * v.volume as f32 / 63.0;
                }
                samples.push((sum * 0.22 * 32_767.0) as i16);
            }
        }
        let mut f = std::io::BufWriter::new(std::fs::File::create(format!("{dir}/{name}.wav")).unwrap());
        let bytes = samples.len() as u32 * 2;
        f.write_all(b"RIFF").unwrap();
        f.write_all(&(36 + bytes).to_le_bytes()).unwrap();
        f.write_all(b"WAVEfmt ").unwrap();
        for part in [&16u32.to_le_bytes()[..], &[1, 0, 1, 0], &RATE.to_le_bytes(), &(RATE * 2).to_le_bytes(), &[2, 0, 16, 0], b"data", &bytes.to_le_bytes()] {
            f.write_all(part).unwrap();
        }
        for s in samples {
            f.write_all(&s.to_le_bytes()).unwrap();
        }
    }
}
