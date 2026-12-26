#!/bin/sh
# Bygger og kører alle test. Skærmbillederne i build/ skal ses efter: tallene står på skærmen.
set -e
cd "$(dirname "$0")/.."
./build.sh; ./build.sh test
cc="cl65 -t c64 -C mose.cfg -Oirs -Cl"
R=${BEVY_RETRO:-../bevy-retro}
src="src/main.c src/asm.s src/sound.s $R/c64/run/input/input.s"
$cc -DAUTOTEST -DNOMOVES -o build/neg.prg $src 2>/dev/null
$cc -DBENCH -DSTART=2 -o build/bench.prg $src 2>/dev/null
$cc -DBENCH -DPACE -o build/pace.prg $src 2>/dev/null
rm -f src/*.o $R/c64/run/input/input.o
test/run.sh build/mosefolket-test.prg build/levels.png 800000000   # alle baner: VUNDET J
test/run.sh build/neg.prg build/neg.png 1500000000                 # uden træk: VUNDET N
test/run.sh build/bench.prg build/bench.png 120000000              # 100 trin på højst 500 billeder
test/run.sh build/mosefolket.prg build/noreu.png 15000000 0        # besked om REU
test/run.sh build/mosefolket.prg build/reu256.png 15000000 256     # besked om REU
test/run.sh build/pace.prg build/pace.png 130000000                 # PAL: 100 trin på 404 billeder
VICE_EXTRA=-ntsc test/run.sh build/pace.prg build/pace-ntsc.png 130000000   # NTSC: 505
VICE_EXTRA=-ntsc test/run.sh build/mosefolket-test.prg build/ntsc.png 900000000   # NTSC: VUNDET J
test/joystick.py
test/mouse.py
