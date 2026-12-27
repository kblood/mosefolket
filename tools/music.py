#!/usr/bin/env python3
"""Mosefolkets musik, skrevet ét sted. Alle numrene er vores egne.

Kør filen for at skrive front/src/tunes.rs (pc, DOS og Amiga). c64/gen.py henter de samme data til C64.

En takt er 16 slag. I melodien er "." hold tonen, "-" slip den, ellers en node (c4 er midt-c). En akkord pr. takt giver
arpeggioen. Bassen er tal i halvtoner over akkordens grundtone, ens i alle takter. Trommer: k stortromme, s lilletromme,
h hihat.
"""
import pathlib

NAMES = {"c": 0, "c#": 1, "d": 2, "d#": 3, "e": 4, "f": 5, "f#": 6, "g": 7, "g#": 8, "a": 9, "a#": 10, "b": 11}
CHORDS = {
    "Am": (9, 3), "A": (9, 4), "Bb": (10, 4), "B": (11, 4), "C": (0, 4), "D": (2, 4), "Dm": (2, 3), "E": (4, 4),
    "Em": (4, 3), "F": (5, 4), "G": (7, 4),
}
DRUMS = {".": 0, "k": 1, "s": 2, "h": 3}

# navn, billeder pr. slag (PAL), bas, trommer, takter
TUNES = [
    ("Lygten", 7, "0 . . . . . . . 7 . . . . . . .", "k . . . h . . . h . . . h . . .", """
        Am e5 . . . a4 . . . c5 . . . b4 . a4 .
        F  a4 . . . . . . . c5 . . . f5 . e5 .
        C  e5 . . . g4 . . . c5 . d5 . e5 . . .
        G  d5 . . . . . . . b4 . . . - . . .
        Am e5 . . . a5 . . . g5 . . . e5 . . .
        F  f5 . . . e5 . d5 . c5 . . . a4 . . .
        Dm d5 . . . f5 . . . e5 . d5 . c5 . b4 .
        E  b4 . . . . . . . e4 . g#4 . b4 . . .

        Am e5 . . . a4 . . . c5 . . . b4 . a4 .
        F  a4 . . . . . . . c5 . . . f5 . e5 .
        C  e5 . . . g4 . . . c5 . d5 . e5 . . .
        G  d5 . . . . . . . b4 . . . - . . .
        Am e5 . . . a5 . . . g5 . . . e5 . . .
        F  f5 . . . e5 . d5 . c5 . . . a4 . . .
        E  d5 . f5 . e5 . d5 . b4 . . . g#4 . . .
        Am a4 . . . . . . . . . . . - . . .

        C  g4 . c5 . e5 . . . g5 . . . e5 . . .
        F  f5 . . . a5 . . . g5 . f5 . e5 . . .
        G  d5 . g4 . b4 . . . d5 . . . g5 . f5 .
        C  e5 . . . . . . . c5 . . . - . . .
        Am c5 . e5 . a5 . . . b5 . a5 . g5 . e5 .
        Dm f5 . . . d5 . . . a4 . . . d5 . f5 .
        E  e5 . . . g#5 . . . b5 . . . a5 . g#5 .
        E  e5 . . . . . . . . . . . - . . .
    """),
    ("Tuerne", 6, "0 . 12 . 7 . 12 . 0 . 12 . 7 . 12 .", "k . h . s . h . k . h . s . h h", """
        C  c5 . e5 . g5 . e5 . c5 . e5 . g5 - g5 -
        F  a5 . . . f5 . . . c5 . f5 . a5 . . .
        C  g5 . e5 . c5 . e5 . g5 . . . e5 . . .
        G  d5 . . . g4 - b4 - d5 . f5 . e5 . d5 .
        C  c5 . e5 . g5 . e5 . c5 . e5 . g5 - g5 -
        F  a5 . . . c6 . . . a5 . f5 . d5 . . .
        G  b4 . d5 . g5 . d5 . f5 . e5 . d5 . b4 .
        C  c5 . . . g4 . . . c5 . . . - . . .

        Am e5 . . . a5 . g5 . e5 . . . c5 . . .
        Em g5 . . . b5 . . . g5 . e5 . b4 . . .
        F  a5 . g5 . f5 . a5 . c6 . . . a5 . . .
        C  g5 . . . . . e5 . c5 . . . e5 . . .
        Dm f5 . d5 . a4 . d5 . f5 . . . a5 . . .
        G  g5 . . . d5 . . . b4 . d5 . g5 . . .
        C  e5 . g5 . c6 . g5 . e5 . g5 . c5 . . .
        G  d5 . . . f5 . . . g5 . . . - . . .
    """),
    ("Taagen", 7, "0 . . 0 . . 7 . 0 . . 0 . . 10 .", "k . . . h . . . s . . h . . h .", """
        Dm d5 . . f5 . . a5 . . . g5 . f5 . e5 .
        Dm f5 . . . d5 . . . a4 . . . - . . .
        G  b4 . . d5 . . g5 . . . f5 . e5 . d5 .
        Dm d5 . . . . . . . a4 . c5 . d5 . . .
        Dm d5 . . f5 . . a5 . . . c6 . a5 . . .
        C  g5 . . e5 . . c5 . . . e5 . g5 . . .
        G  b5 . . . g5 . . . d5 . . . b4 . d5 .
        Dm d5 . . . . . . . . . . . - . . .

        Bb d5 . f5 . a#5 . . . a5 . f5 . d5 . . .
        F  c5 . f5 . a5 . . . g5 . f5 . c5 . . .
        C  e5 . g5 . c6 . . . b5 . g5 . e5 . . .
        Dm f5 . . . e5 . . . d5 . . . a4 . . .
        Bb a#4 . d5 . f5 . . . a#5 . . . a5 . g5 .
        C  g5 . . . e5 . c5 . g4 . . . c5 . e5 .
        Dm f5 . a5 . d6 . . . c6 . a5 . f5 . . .
        A  e5 . . . c#5 . . . a4 . . . - . . .
    """),
    ("Sumpgas", 6, "0 . 0 . 12 . 0 . 0 . 0 . 10 . 12 .", "k . h . s . h k k . h . s . h h", """
        Em e5 e5 - e5 . g5 . b5 . . a5 . g5 . f#5 .
        Em e5 . . . b4 . e5 . g5 . f#5 . e5 . . .
        C  e5 e5 - e5 . g5 . c6 . . b5 . g5 . e5 .
        D  f#5 . . . d5 . f#5 . a5 . . . f#5 . d5 .
        Em e5 e5 - e5 . g5 . b5 . . d6 . b5 . g5 .
        G  d6 . b5 . g5 . d5 . g5 . . . b5 . . .
        D  a5 . f#5 . d5 . f#5 . a5 . b5 . a5 . f#5 .
        B  b4 . d#5 . f#5 . b5 . a5 . f#5 . d#5 . b4 .

        Am c6 . . . a5 . . . e5 . . . a5 . c6 .
        Em b5 . . . g5 . . . e5 . . . g5 . b5 .
        Am a5 . c6 . e6 . . . d6 . c6 . a5 . . .
        B  b5 . . . . . . . f#5 . . . d#5 . . .
        C  e5 . g5 . c6 . e6 . . . c6 . g5 . . .
        D  f#5 . a5 . d6 . f#6 . . . d6 . a5 . . .
        Em e6 . . . d6 . b5 . g5 . . . f#5 . g5 .
        Em e5 . . . . . . . . . . . - . . .
    """),
    ("Dyndet", 5, "0 0 12 0 0 0 12 0 0 0 12 0 10 0 7 0", "k h h h s h k h k h k h s h h s", """
        Am a4 . c5 . e5 . a5 . g#5 . a5 . e5 . c5 .
        Am a4 . c5 . e5 . a5 . b5 . c6 . b5 . a5 .
        Dm d5 . f5 . a5 . d6 . c#6 . d6 . a5 . f5 .
        Am e5 . . . a5 . . . e5 . c5 . a4 . . .
        F  f5 . a5 . c6 . . . a5 . f5 . c5 . . .
        E  g#5 . b5 . e6 . . . d6 . b5 . g#5 . . .
        Am a5 . . e5 . . c6 . . a5 . . e6 . c6 .
        E  b5 . g#5 . e5 . g#5 . b5 . . . e5 - e5 -

        Dm f5 . . . . . a5 . d6 . . . c6 . a5 .
        G  b5 . . . . . g5 . d5 . . . g5 . b5 .
        C  c6 . . . . . g5 . e5 . . . g5 . c6 .
        F  a5 . . . . . f5 . c5 . . . f5 . a5 .
        Dm d6 . a5 . f5 . d5 . f5 . a5 . d6 . f6 .
        E  e6 . b5 . g#5 . e5 . g#5 . b5 . e6 . g#6 .
        Am a6 . . . e6 . . . c6 . . . a5 . . .
        Am a5 . . . . . . . . . . . - . . .
    """),
]


def note(t):
    """0 hold, 1 slip, ellers MIDI-nummeret."""
    if t == ".":
        return 0
    if t == "-":
        return 1
    return 12 * (int(t[-1]) + 1) + NAMES[t[:-1]]


def data():
    """(akkorder, mønstre, numre) som tal. Et nummer er (navn, fart, takter [(mønster, akkord)], bas, trommer)."""
    chords, patterns, tunes = list(CHORDS), [], []
    for name, speed, bass, drums, bars in TUNES:
        rows = []
        for line in bars.splitlines():
            t = line.split()
            if not t:
                continue
            assert len(t) == 17, (name, line)
            p = tuple(note(x) for x in t[1:])
            if p not in patterns:
                patterns.append(p)
            rows.append((patterns.index(p), chords.index(t[0])))
        b = [0 if x == "." else 1 if x == "-" else int(x) + 2 for x in bass.split()]
        d = [DRUMS[x] for x in drums.split()]
        assert len(b) == 16 and len(d) == 16 and len(rows) <= 128, name
        tunes.append((name, speed, rows, b, d))
    assert len(patterns) <= 256
    return [(r, third) for r, third in (CHORDS[c] for c in chords)], patterns, tunes


def rust():
    chords, patterns, tunes = data()
    out = ["//! Lavet af tools/music.py: ret numrene dér.", "", "pub struct Tune {", "    /// Billeder pr. slag ved 50 i sekundet.", "    pub speed: u8,", "    /// (mønster, akkord) for hver takt.",
           "    pub bars: &'static [(u8, u8)],", "    pub bass: [u8; 16],", "    pub drums: [u8; 16],", "}", "",
           "/// (grundtone 0-11, terts i halvtoner)", "#[rustfmt::skip]",
           f"pub const CHORDS: [(u8, u8); {len(chords)}] = [" + ", ".join(f"({r}, {t})" for r, t in chords) + "];", "",
           "#[rustfmt::skip]", f"pub const PATTERNS: [[u8; 16]; {len(patterns)}] = ["]
    out += ["    [" + ", ".join(map(str, p)) + "]," for p in patterns]
    out += ["];", "", "#[rustfmt::skip]", f"pub const TUNES: [Tune; {len(tunes)}] = ["]
    for name, speed, bars, bass, drums in tunes:
        out.append(f"    // {name}")
        out.append(f"    Tune {{ speed: {speed}, bars: &[" + ", ".join(f"({p}, {c})" for p, c in bars)
                   + f"], bass: {bass}, drums: {drums} }},")
    out.append("];")
    return "\n".join(out) + "\n"


if __name__ == "__main__":
    (pathlib.Path(__file__).resolve().parent.parent / "front/src/tunes.rs").write_text(rust())
    chords, patterns, tunes = data()
    print(f"{len(tunes)} numre, {len(patterns)} takter, " + ", ".join(
        f"{n} {len(b) * 16 * s / 50:.0f} s" for n, s, b, _, _ in tunes))
