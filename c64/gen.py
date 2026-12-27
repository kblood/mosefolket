#!/usr/bin/env python3
"""Skriver assets.h til C64-programmet ud fra pc-udgavens tegninger: figurerne fra front/src/art.rs og ikonerne fra
front/src/icons.rs (som tools/icons.py laver). Skriver også tunes.inc med musikken og texts.h/texts.inc med teksterne
fra tools/texts.py."""
import pathlib
import re
import sys

root = pathlib.Path(__file__).resolve().parent.parent
art = (root / "front/src/art.rs").read_text()
frames = re.findall(r'^    b"([.gbe r]{32})",$', art, re.M)
names = dict((n, int(v)) for n, v in re.findall(r"pub const (\w+): usize = (\d+);", art))
assert len(frames) == 16, len(frames)

icons = []
for line in (root / "front/src/icons.rs").read_text().splitlines():
    if line.startswith("    [["):
        rows = [[int(v) for v in r.split(",")] for r in re.findall(r"\[([0-3, ]+)\]", line)]
        assert len(rows) == 16 and all(len(r) == 8 for r in rows)
        icons.append([r[h] << 6 | r[h + 1] << 4 | r[h + 2] << 2 | r[h + 3] for r in rows for h in (0, 4)])
assert len(icons) == 16

out = ["/* Lavet af c64/gen.py. Selve tegningerne ligger i REU'en, se texts.h. */"]
out += [f"#define F_{n} {v}" for n, v in names.items()]
pathlib.Path(sys.argv[1]).write_text("\n".join(out) + "\n")

# musikken som assembler til sound.s, fra tools/music.py
sys.path.insert(0, str(root / "tools"))
import music

chords, patterns, tunes = music.data()


def byte_list(values):
    return "\t.byte " + ", ".join(str(v) for v in values)


asm = ["; Lavet af c64/gen.py ud fra tools/music.py.", '.section .high.tunes,"a",@progbits']
# nodetabellen for MIDI 84-95 (PAL)
freqs = [round(440 * 2 ** ((n - 69) / 12) * 16777216 / 985248) for n in range(84, 96)]
asm.append("note_table:\t.short " + ", ".join(map(str, freqs)))
asm += ["chord_root:", byte_list(r for r, _ in chords), "chord_third:", byte_list(t for _, t in chords)]
asm += ["tune_speed:", byte_list(t[1] for t in tunes), "tune_count:", byte_list(len(t[2]) for t in tunes)]
for name, label in (("tune_bars", "bars"), ("tune_bass", "bass"), ("tune_drums", "drum")):
    asm.append(f"{name}:\t.short " + ", ".join(f"{label}{n}" for n in range(len(tunes))))
asm.append("patterns:\t.short " + ", ".join(f"pat{n}" for n in range(len(patterns))))
for n, (_, _, bars, bass, drums) in enumerate(tunes):
    asm += [f"bars{n}:", byte_list(v for bar in bars for v in bar), f"bass{n}:", byte_list(bass), f"drum{n}:", byte_list(drums)]
for n, p in enumerate(patterns):
    asm += [f"pat{n}:", byte_list(p)]
pathlib.Path(sys.argv[2]).write_text("\n".join(asm) + "\n")

# teksterne: en blok, der lægges i REU. Først hver teksts plads for hvert sprog, så teksterne selv.
import texts

texts.check()
ids, names = [[], []], []


def put(name, per_language):
    names.append((name, len(ids[0])))
    for lang, strings in enumerate(per_language):
        ids[lang] += strings


for name, *both in texts.UI:
    put(name, [[s] for s in both])
put("TABS", texts.TABS)
put("RATINGS", texts.RATINGS)
put("SKILLS", [[n for n, _ in skills] for skills in texts.SKILLS])
about_lines = max(len(a) for skills in texts.SKILLS for _, a in skills)
put("ABOUT", [[line for _, a in skills for line in a + [""] * (about_lines - len(a))] for skills in texts.SKILLS])
put("LEVELS", texts.LEVELS)
put("PAGES", [[line for page in (texts.GAME, texts.SCREEN, texts.CONTROLS_C64)
              for line in page[lang] + [""] * (texts.PAGE - len(page[lang]))] for lang in range(2)])

count = len(ids[0])
assert len(ids[1]) == count
# skriften på C64 har Æ, Ø og Å som {, | og }
danish = str.maketrans("ÆØÅ", "{|}")
strings, where = bytearray(), {}
offsets = []
for s in ids[0] + ids[1]:
    if s not in where:
        where[s] = count * 4 + len(strings)
        strings += s.translate(danish).encode("ascii") + b"\0"
    offsets.append(where[s])
blob = b"".join(o.to_bytes(2, "little") for o in offsets) + bytes(strings)
# efter teksterne: figurtegningerne (32 tegn hver) og ikonerne (32 bytes hver)
art_at = len(blob)
blob += "".join(frames).encode("ascii")
icons_at = len(blob)
blob += bytes(v for i in icons for v in i)

header = ["/* Lavet af c64/gen.py. */", "#define TEXT_BASE 0x2000", f"#define T_COUNT {count}",
          f"#define PAGE_LINES {texts.PAGE}", f"#define ABOUT_LINES {about_lines}",
          f"#define ART_AT (TEXT_BASE + {art_at})", f"#define ICONS_AT (TEXT_BASE + {icons_at})"]
header += [f"#define T_{name} {n}" for name, n in names]
out_dir = pathlib.Path(sys.argv[1]).parent
(out_dir / "texts.h").write_text("\n".join(header) + "\n")
inc = ["; Lavet af c64/gen.py ud fra tools/texts.py.", '.section .reutext,"a",@progbits']
inc += [byte_list(blob[n:n + 16]) for n in range(0, len(blob), 16)]
(out_dir / "texts.inc").write_text("\n".join(inc) + "\n")
