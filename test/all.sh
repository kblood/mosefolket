#!/bin/sh
# Bygger og kører alle test. Skærmbillederne i build/ skal ses efter: tallene står på skærmen.
set -e
cd "$(dirname "$0")/.."
./build.sh; ./build.sh test
cc="cl65 -t c64 -C mose.cfg -Oirs -Cl"
src="src/main.c src/asm.s src/sound.s"
$cc -DAUTOTEST -DNOMOVES -o build/neg.prg $src 2>/dev/null
$cc -DBENCH -DSTART=2 -o build/bench.prg $src 2>/dev/null
rm -f src/*.o
test/run.sh build/mosefolket-test.prg build/levels.png 800000000   # alle baner: VUNDET J
test/run.sh build/neg.prg build/neg.png 1500000000                 # uden træk: VUNDET N
test/run.sh build/bench.prg build/bench.png 120000000              # 100 trin på højst 500 billeder
test/run.sh build/mosefolket.prg build/noreu.png 15000000 0        # besked om REU
test/run.sh build/mosefolket.prg build/reu256.png 15000000 256     # besked om REU
test/joystick.py
