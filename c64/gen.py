#!/usr/bin/env python3
"""Skriver assets.h til C64-programmet ud fra pc-udgavens tegninger: figurerne fra front/src/art.rs og ikonerne fra
front/src/icons.rs (som tools/icons.py laver)."""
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

out = ["/* Lavet af c64/gen.py. */"]
out += [f"#define F_{n} {v}" for n, v in names.items()]
out.append(f"static const char *const art[{len(frames)}] = {{")
out += [f'    "{f}",' for f in frames]
out.append("};")
out.append(f"static const u8 icon[{len(icons)}][32] = {{")
out += ["    {" + ",".join(f"0x{v:02X}" for v in i) + "}," for i in icons]
out.append("};")
pathlib.Path(sys.argv[1]).write_text("\n".join(out) + "\n")
