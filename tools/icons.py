#!/usr/bin/env python3
"""Tegner evnernes ikoner: 8 brede multicolor-punkter gange 16 linjer. Skriver src/icons.h (kør den efter en ændring).
. baggrund, g mos, b jord, e lysegråt. Rækkefølgen er den samme som SK_-numrene i src/main.c."""
import os

ICONS = {
 "GRAV": "........ ..gggg.. ..geeg.. ...gg... .gggggg. ...gg... ..g..g.. bbg..gbb bbb..bbb bbb..bbb bbb..bbb bbb..bbb bbb..bbb bbbg.bbb bbggggbb bbbggbbb",
 "HUL":  "bbbbbbbb bbbbbbbb bbbbbbbb ........ ..gg..b. .geg..bb ..gg...b .ggggg.b ggg....b .ggg..bb .gg...b. .g.g..bb g..g..bb ........ bbbbbbbb bbbbbbbb",
 "BRO":  "........ ..gg.... ..geg... ..gg.... .ggggg.. ..gg.... ..g.g... ......bb ......bb ....bbbb ....bbbb ..bbbbbb ..bbbbbb bbbbbbbb bbbbbbbb ........",
 "STOP": "........ ..gggg.. ..egge.. ..gggg.. ...gg... e.gggg.e eggggggg ggggggge g.gggg.g ..gggg.. ..g..g.. ..g..g.. .gg..gg. ........ bbbbbbbb bbbbbbbb",
 "BLAD": "...gg... .gggggg. gggggggg gg.bb.gg ...bb... ...bb... ..gggg.. .g.gg.g. ...gg... ..gggg.. ..gggg.. ..g..g.. .g....g. ........ ........ ........",
 "PLAN": "........ ........ ..gg.... ..geg... ..gg.... .gggg... g.gg.g.. ..gg.... ..gg.... .g..g... .g..g... bbbbbbbb eeeeeeee bbbbbbbb ........ ........",
 "TRAP": "..gg.... ..geg... .gggg... ..gg.... ..g.g... bb...... bb...... bbbb.... bbbb.... bbbbbb.. bbbbbb.. ......bb ......bb ........ ........ ........",
 "SKRAA":"bb...... .bb..... ..bb.... gg..bb.. geg..... gg...... ggggee.. .gg.ee.. .gg...e. g..g.... ......bb bbbb..bb bbbbb..b bbbbbb.. bbbbbbb. bbbbbbbb",
 "KLATR":"......bb ...ggebb ...gggbb ....g.bb ..ggggbb ....g.bb ....ggbb ...gg.bb ...g.gbb ..g...bb ......bb ....e.bb ...eeebb ..e.e.bb ....e.bb ......bb",
 "SPRING":"........ ....gg.. ....geg. ....gg.. ..ggggg. .g.gg... ...gg... ..g..gg. .g...... ........ .e...... .ee..... bbe..... bbbb..bb bbbb..bb bbbb..bb",
 "BALLON":"..eeee.. .eeeeee. eeeeeeee eegeeeee eeeeeeee .eeeeee. ..eeee.. ...ee... ...b.... ....b... ...gg... ..gegg.. .g.gg.g. ...gg... ..g..g.. ........",
 "BRAG": "......e. .....e.e ....b.e. ...b.... ..gggg.. .gggggg. gggggggg ggegggeg gggggggg ggggeggg gggggggg .gggggg. ..gggg.. ........ b..bb..b .bb..bb.",
 "VEND": "........ ...gg... ..ggg... .ggggggg ggggggg. .gggg.g. ..ggg.gg ...gg.gg ......gg .gg...gg .ggg.ggg .gggggg. .ggggg.. .gggg... .ggggg.. ........",
 "LOEB": "........ .....gg. .....geg e....gg. ....gg.. ee.gggg. ..g.gg.g ....gg.. e..gg.g. ..gg..g. .gg...g. g.....gg g....... ........ bbbbbbbb ........",
 "MUR":  "......bb ......bb ..gg..ee ..geg.bb ..gg..bb .ggggebb ..gg..ee ..gg..bb ..gg..bb ..g.g.bb ..g.g.ee .gg.ggbb ......bb ......bb bbbbbbbb bbbbbbbb",
 "STEN": "........ ..eeee.. .eeeeee. eeeeeeee eee..eee eeeeeeee e.eeee.e ee....ee eeeeeeee eeeeeeee eee.eeee eeeeeeee eeeeeeee .eeeeee. bbbbbbbb bbbbbbbb",
}
VALUE = {".": 0, "b": 1, "g": 2, "e": 3}

out = ["/* Lavet af tools/icons.py - ret der. 32 bytes pr. ikon: 16 linjer a 2 bytes. */",
       f"static const u8 icon[{len(ICONS)}][32] = {{"]
for name, art in ICONS.items():
    rows = art.split()
    assert len(rows) == 16 and all(len(r) == 8 for r in rows), name
    data = []
    for r in rows:
        for half in (r[:4], r[4:]):
            v = 0
            for c in half:
                v = v << 2 | VALUE[c]
            data.append(v)
    out.append("    { " + ",".join(f"0x{v:02X}" for v in data) + " }, /* " + name + " */")
out.append("};")
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src", "icons.h"), "w").write("\n".join(out) + "\n")

# Til Rust: i samme rækkefølge som `Skill` i rules/src/lib.rs
SKILLS = "GRAV HUL BRO STOP BLAD VEND LOEB KLATR PLAN TRAP SKRAA MUR STEN BRAG SPRING BALLON".split()
assert sorted(SKILLS) == sorted(ICONS)
rs = ["// Lavet af tools/icons.py - ret der. 16 linjer a 8 brede punkter, farveværdi 0-3.",
      f"pub const ICONS: [[[u8; 8]; 16]; {len(SKILLS)}] = ["]
for name in SKILLS:
    rows = ", ".join("[" + ", ".join(str(VALUE[c]) for c in r) + "]" for r in ICONS[name].split())
    rs.append(f"    [{rows}], // {name}")
rs.append("];")
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "front", "src", "icons.rs"), "w").write("\n".join(rs) + "\n")

if os.environ.get("SHEET"):                       # et billede til at se dem efter
    from PIL import Image, ImageDraw
    colour = {0: (0, 0, 0), 1: (67, 57, 0), 2: (154, 210, 132), 3: (149, 149, 149)}
    img = Image.new("RGB", (8 * 90, 2 * 100), (60, 0, 60))
    d = ImageDraw.Draw(img)
    for i, (name, art) in enumerate(ICONS.items()):
        x, y = i % 8 * 90 + 13, i // 8 * 100 + 6
        for ry, r in enumerate(art.split()):
            for rx, c in enumerate(r):
                d.rectangle([x + rx * 8, y + ry * 4, x + rx * 8 + 7, y + ry * 4 + 3], fill=colour[VALUE[c]])
        d.text((x, y + 68), name, fill=(255, 255, 255))
    img.save(os.environ["SHEET"])
