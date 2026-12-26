#!/bin/sh
# Rust mod C på 6502. Kræver llvm-mos (MOS=mappen) og docker. Resultaterne står i README.md.
set -e
cd "$(dirname "$0")"
MOS=${MOS:-$HOME/tools/llvm-mos}
IMG=mrkits/rust-mos:13f2838f9-334fc98-8f3a80f8
mkdir -p build

# C på PC giver facit
gcc -O2 -Wall -Wextra -o build/c.pc harness.c rules.c
build/c.pc > build/facit.txt
cat build/facit.txt

# Rust på PC
(cd rs && cargo build -q --release --target-dir ../build/pc)
gcc -O2 -o build/rs.pc harness.c build/pc/release/librules.a
build/rs.pc | diff - build/facit.txt && echo "Rust på PC: som facit"

# C på 6502
for flags in -Os -O2; do
    "$MOS/bin/mos-sim-clang" $flags -flto -o build/c$flags.sim harness.c rules.c
    "$MOS/bin/mos-sim" build/c$flags.sim | diff - build/facit.txt && echo "C $flags på 6502: som facit"
    "$MOS/bin/mos-sim-clang" $flags -flto -DTIMING -o build/c$flags.time harness.c rules.c
done

# Kernebibliotekets kilder hentes én gang (kun download). Alt andet i beholderen sker uden net.
fetch() {
    docker run --rm -u "$(id -u):$(id -g)" -v "$PWD/build/cargo:/cargo" -e HOME=/tmp -e CARGO_HOME=/cargo -e CARGO_NET_GIT_FETCH_WITH_CLI=true -e RUSTC=/usr/local/rust-mos/bin/rustc "$IMG" \
        timeout 600 /usr/local/rust-mos/bin/cargo fetch -q --locked --manifest-path /usr/local/rust-mos/lib/rustlib/src/rust/library/Cargo.toml
}
mkdir -p build/cargo
if [ ! -f build/cargo/fetched ]; then
    # compiler-builtins har som undermodul test-kilder fra git.musl-libc.org, som ikke altid svarer. De bruges ikke til at bygge,
    # så udtjekningen mærkes som færdig uden dem, og resten hentes bagefter.
    fetch || {
        for c in build/cargo/git/checkouts/compiler-builtins-*/*; do [ -f "$c/libm/src/lib.rs" ] && touch "$c/.cargo-ok"; done
        fetch
    }
    touch build/cargo/fetched
fi

# Rust på 6502: oversættes og samles i beholderen
for v in s:s: s-unchecked:s:unchecked 2-unchecked:2:unchecked flat:s:unchecked,flat flat-2:2:unchecked,flat flat-checked:s:flat; do
    name=${v%%:*}; rest=${v#*:}; opt=${rest%%:*}; feat=${rest#*:}
    docker run --rm --network none -u "$(id -u):$(id -g)" -v "$PWD/../..:/w" -w /w/trial/rust6502/rs -e HOME=/tmp -e CARGO_HOME=/w/trial/rust6502/build/cargo -e CARGO_NET_OFFLINE=true \
        -e CARGO_PROFILE_RELEASE_OPT_LEVEL="$opt" "$IMG" sh -ec "
        export PATH=/usr/local/rust-mos/bin:\$PATH
        cargo build -q --release --target mos-sim-none -Z build-std=core -Z build-std-features=panic_immediate_abort \
            --features '$feat' --target-dir ../build/mos-$name
        lib=../build/mos-$name/mos-sim-none/release/librules.a
        mos-sim-clang -Os -o ../build/rs-$name.sim ../harness.c \$lib
        mos-sim-clang -Os -DTIMING -o ../build/rs-$name.time ../harness.c \$lib"
    "$MOS/bin/mos-sim" build/rs-$name.sim | diff - build/facit.txt && echo "Rust $name på 6502: som facit"
done

echo
for t in c-Os c-O2 rs-s rs-s-unchecked rs-2-unchecked rs-flat rs-flat-2 rs-flat-checked; do
    f=build/$t.time
    # reglernes kode og faste tabeller: alt, der ikke er prøveprogrammet, C-biblioteket eller variabler
    size=$("$MOS/bin/llvm-size" "$f.elf" 2>/dev/null | awk 'NR==2 {print $1}')
    echo "$t: program $size bytes"
    "$MOS/bin/mos-sim" "$f" | sed 's/^/    /'
done
