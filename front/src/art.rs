//! Tegninger og skrift. Figurerne er 4 brede punkter gange 8: g mos, e øje, b brun.

pub const WALK1: usize = 0;
pub const FALL: usize = 2;
pub const LEAF: usize = 3;
pub const STOP: usize = 4;
pub const DIG1: usize = 5;
pub const WORK: usize = 7;
pub const SPLAT: usize = 8;
pub const STUMP1: usize = 9;
pub const STUMP2: usize = 10;
pub const LAMP1: usize = 11;
pub const LAMP2: usize = 12;
pub const CLIMB1: usize = 13;
pub const JUMP: usize = 15;

// Fire tegn i bredden, otte rækker. Længden står i typen, så en tegnefejl ikke kan oversættes.
pub const FRAMES: [&[u8; 32]; 16] = [
    b".gg.gggg.geg.ggggggg.gg..bb..b.b",
    b".gg.gggg.geg.ggg.gg.gggg.bb.b.b.",
    b"g..ggggggege.gg..gg..gg..b.bb...",
    b"gggggggg.bb..ge..gg..gg..b.b....",
    b".gg.ggggeggrgggggggg.gg..bb.bbbb",
    b".....gg.gggggegeggggggggb..be..e",
    b".........gg.gggggegeggggggggbe.e",
    b"..e..ggbgge..ggbgggg.gg..bb.b..b",
    b"....................g.g..gg.gggg",
    b".ee.eeeebbbbbbbbb..bb..bb..bb..b",
    b"b..bb..bb..bb..bb..bbbbbbbbbb.bb",
    b".bb.bbbb.ee.eggeeggeeggeeggeegge",
    b"egge.ee.bbbb.bb..bb..bb..bb.bbbb",
    b"..g..ggg.geg.ggg..gg.ggg..b..b..",
    b".gg..gg..gegggg..ggg..gg.ggg....",
    b".gg.gggg.gegggggg.gg..gg.bb.....",
];

/// 3 x 5 punkter, en række er tre bit, øverste række højest.
pub fn glyph(c: char) -> u16 {
    const ALPHA: [u16; 26] = [
        0o25755, 0o65656, 0o34443, 0o65556, 0o74647, 0o74644, 0o34553, 0o55755, 0o72227, 0o11152, 0o55655, 0o44447, 0o57755,
        0o65555, 0o25552, 0o65644, 0o25563, 0o65655, 0o34216, 0o72222, 0o55557, 0o55552, 0o55775, 0o55255, 0o55222, 0o71247,
    ];
    const DIGIT: [u16; 10] = [0o75557, 0o26227, 0o61247, 0o61216, 0o55711, 0o74616, 0o34657, 0o71222, 0o75757, 0o75711];
    match c.to_ascii_uppercase() {
        c @ 'A'..='Z' => ALPHA[c as usize - 'A' as usize],
        c @ '0'..='9' => DIGIT[c as usize - '0' as usize],
        '/' => 0o11244,
        '-' => 0o00700,
        '!' => 0o22202,
        ':' => 0o02020,
        '.' => 0o00002,
        ',' => 0o00024,
        '<' => 0o12421,
        '>' => 0o42124,
        '?' => 0o61202,
        '+' => 0o02720,
        '(' => 0o24442,
        ')' => 0o21112,
        'Æ' => 0o36767,
        'Ø' => 0o35756,
        'Å' => 0o20275,
        _ => 0,
    }
}
