#!/bin/sh
# Bygger build/mosefolket.prg. ./build.sh test bygger den selvkørende testudgave.
set -e
cd "$(dirname "$0")"
mkdir -p build
out=build/mosefolket.prg
flags=""
if [ "$1" = test ]; then out=build/mosefolket-test.prg; flags="-DAUTOTEST"; fi
cl65 -t c64 -C mose.cfg -Oirs -Cl $flags -g -Ln "${out%.prg}.lbl" -m "${out%.prg}.map" -o "$out" src/main.c src/asm.s src/sound.s
rm -f src/*.o
echo "$out: $(stat -c %s "$out") bytes"
