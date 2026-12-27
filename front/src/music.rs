//! Spiller numrene i `tunes`: tre stemmer (melodi, bas og akkorder med trommer), ét billede ad gangen ved 50 i sekundet.
//! C64'eren har sin egen udgave af samme afspiller i `c64/sound.s`.
use crate::tunes::{CHORDS, PATTERNS, TUNES};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wave {
    Square,
    Soft,
    Saw,
    Noise,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Voice {
    pub hz: u16,
    /// 0 til 63.
    pub volume: u8,
    pub wave: Wave,
}

fn hz(note: u8) -> f32 {
    440.0 * 2f32.powf((note as f32 - 69.0) / 12.0)
}

#[derive(Default)]
pub struct Player {
    tune: usize,
    bar: usize,
    row: usize,
    frame: u8,
    /// Node og antal billeder siden den begyndte.
    lead: Option<(u8, u32)>,
    bass: Option<(u8, u32)>,
    /// Slags og billeder siden slaget.
    drum: Option<(u8, u32)>,
    arp: usize,
}

impl Player {
    pub fn tune(&self) -> usize {
        self.tune
    }

    /// Begynd forfra, hvis det er et andet nummer.
    pub fn choose(&mut self, tune: usize) {
        if tune != self.tune {
            *self = Player { tune, ..Player::default() };
        }
    }

    /// Et billede frem: melodi, bas og den tredje stemme.
    pub fn tick(&mut self) -> [Option<Voice>; 3] {
        let tune = &TUNES[self.tune];
        let (pattern, chord) = tune.bars[self.bar];
        let (root, third) = CHORDS[chord as usize];
        if self.frame == 0 {
            match PATTERNS[pattern as usize][self.row] {
                0 => {}
                1 => self.lead = None,
                n => self.lead = Some((n, 0)),
            }
            match tune.bass[self.row] {
                0 => {}
                1 => self.bass = None,
                n => self.bass = Some((36 + root + n - 2, 0)),
            }
            if tune.drums[self.row] != 0 {
                self.drum = Some((tune.drums[self.row], 0));
            }
        }

        let lead = self.lead.map(|(n, age)| {
            // lidt svingning, når tonen holdes
            let sway = if age >= 12 { [0.0, 1.0, 2.0, 1.0, 0.0, -1.0, -2.0, -1.0][age as usize % 8] * 0.003 } else { 0.0 };
            Voice { hz: (hz(n) * (1.0 + sway)) as u16, volume: 40u32.saturating_sub(age).max(26) as u8, wave: Wave::Square }
        });
        let bass = self.bass.map(|(n, age)| Voice { hz: hz(n) as u16, volume: 48u32.saturating_sub(age * 2).max(24) as u8, wave: Wave::Saw });
        let third_voice = match self.drum {
            Some((1, age)) if age < 6 => Some(Voice { hz: [150, 115, 90, 70, 55, 45][age as usize], volume: 56 - age as u8 * 6, wave: Wave::Soft }),
            Some((2, age)) if age < 5 => Some(Voice { hz: 3000 - age as u16 * 250, volume: 34 - age as u8 * 6, wave: Wave::Noise }),
            Some((3, age)) if age < 2 => Some(Voice { hz: 9000, volume: 16 - age as u8 * 8, wave: Wave::Noise }),
            _ => {
                self.drum = None;
                let note = 60 + root + [0, third, 7][self.arp % 3];
                self.arp += 1;
                Some(Voice { hz: hz(note) as u16, volume: 11, wave: Wave::Square })
            }
        };

        for v in [&mut self.lead, &mut self.bass, &mut self.drum].into_iter().flatten() {
            v.1 += 1;
        }
        self.frame += 1;
        if self.frame >= tune.speed {
            self.frame = 0;
            self.row += 1;
            if self.row == 16 {
                self.row = 0;
                self.bar = (self.bar + 1) % tune.bars.len();
            }
        }
        [lead, bass, third_voice]
    }
}
