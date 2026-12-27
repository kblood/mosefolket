#!/bin/sh
# Bygger Mosefolket til C64: build/mosefolket-bevy.prg. ./build.sh test bygger udgaven, der selv spiller alle baner.
# Kræver llvm-mos (MOS=mappen), docker med rust-mos og bevy-retro ved siden af dette repo (mus og joystick).
set -e
cd "$(dirname "$0")"
MOS=${MOS:-$HOME/tools/llvm-mos}
RETRO=${BEVY_RETRO:-../../bevy-retro}
IMG=mrkits/rust-mos:13f2838f9-334fc98-8f3a80f8
mkdir -p build
out=build/mosefolket-bevy.prg
flags=""
if [ "$1" = test ]; then out=build/mosefolket-bevy-test.prg; flags="-DAUTOTEST"; fi

# reglerne: Rust til 6502. Kernebibliotekets kilder er hentet af ../trial/rust6502/run.sh.
if [ ! -f ../trial/rust6502/build/cargo/fetched ]; then echo "kør først trial/rust6502/run.sh" >&2; exit 1; fi
docker run --rm --network none -u "$(id -u):$(id -g)" -v "$PWD/..:/w" -w /w/c64/rs -e HOME=/tmp \
    -e CARGO_HOME=/w/trial/rust6502/build/cargo -e CARGO_NET_OFFLINE=true "$IMG" sh -ec '
    export PATH=/usr/local/rust-mos/bin:$PATH
    cargo build -q --release --target mos-c64-none -Z build-std=core -Z build-std-features=panic_immediate_abort \
        --target-dir ../build/rust'

python3 gen.py build/assets.h build/tunes.inc
"$MOS/bin/mos-c64-clang" -Oz -mlto-zp=96 -Wall -Wno-char-subscripts $flags -Ibuild -Wa,-I"$RETRO/c64/run" -Wa,-Ibuild -T link.ld -Wl,-Map="${out%.prg}.map" \
    -o "$out" main.c irq.s sound.s build/rust/mos-c64-none/release/libmose_c64.a
echo "$out: $(stat -c %s "$out") bytes"
