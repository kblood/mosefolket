# Mosefolket

Originalt puslespil. Små mosefolk kommer ud af en træstub og skal ledes hen til lygten.

Spillet er et Bevy-projekt. Der findes to udgaver:

- **Bevy-udgaven** (`rules/`, `front/`, `game/`): pc, DOS og Amiga gennem [Bevy Retro](https://github.com/kblood/bevy-retro). 16 evner, 40 baner i fire sværhedsgrader, ikoner, musik, hjælp og dansk eller engelsk.
- **C64 med de nye regler** (`c64/`): samme `rules/` oversat til 6502, med egen skærm i C.
- **Den gamle C-udgave** (`src/`): Commodore 64 med REU. 5 evner, 5 baner.

## Bevy-udgaven

Kræver Rust 1.99 eller nyere og repoet `bevy-retro` ved siden af dette (`../bevy-retro`).

    cargo run --release -p mosefolket          # titelskærmen
    cargo run --release -p mosefolket -- 6     # direkte til bane 6
    cargo test                                 # regler, baner og styring

DOS (kræver også `rust-dos` ved siden af): kør i `game/`

    cargo run --release --manifest-path ../../bevy-retro/tools/retro/Cargo.toml -- build dos

Programmet lander i `game/retro/dos/MOSEFOLK.EXE`. Det er prøvet i DOSBox Staging, hvor det tegner samme billede som på pc; mus og
fart på en rigtig maskine er ikke prøvet.

Amiga (kræver `rust-amiga` ved siden af og dens engangsopsætning): kør i `game/`

    cargo run --release --manifest-path ../../bevy-retro/tools/retro/Cargo.toml -- build amiga

Programmet lander i `game/retro/amiga/mosefolket` og er bygget til 68040 eller bedre med regneenhed. Titelbilledet er det samme som
på pc i emulatoren vamos; det er ikke prøvet på en rigtig Amiga.

| Mappe | Indhold |
|---|---|
| `rules/` | Figurer, terræn, evner og baner. Kun heltal, ingen `std`, ingen Bevy. Samme kilde bygger til pc og 6502. |
| `front/` | Tegner hele skærmen i 320 x 200 farvenumre og tolker klik og taster. Ingen Bevy. |
| `game/` | Bevy (gennem Bevy Retro): mus, tastatur, tid og billedet på et `Canvas`. |

### Styring

Alt kan klares med musen: vælg grad og bane (et klik på den valgte bane begynder den), klik på et felt nederst for at vælge evne,
klik på en figur for at give den evnen. Knapperne nederst til højre er pause, forfra og tilbage til banevalg. Højre museknap holder
pause. Nederst på titelskærmen er der knapper til musik, sprog og hjælp.

Pause (knappen `II`, højre museknap, mellemrum, P eller Esc) stopper tiden og åbner en menu: fortsæt, banen forfra, musik til og
fra, sprog, hjælp og banevalg. Hjælpen har fire sider: spillet, skærmen, styringen og evnerne, hvor man peger på et ikon for at få
evnen forklaret.

Tastatur: 1-8 eller Q/E vælger evne, piletaster og Enter flytter sigtekornet og klikker, R starter banen forfra, M slår musikken
til og fra, L skifter sprog, H åbner hjælpen, Esc går tilbage. I menuerne vælger piletasterne og Enter. Ved banevalget vælger pil
op og ned grad, venstre og højre bane, og Esc lukker spillet. Sproget huskes ikke, når spillet lukkes.

### Sværhedsgrader

| Grad | Baner | Træk, der mindst skal til |
|---|---|---|
| TUE | 1-10 | 1 |
| MOSE | 11-20 | 2 |
| SUMP | 21-30 | 3 |
| DYND | 31-40 | 4-5 |

Tallene er de korteste løsninger, søgeprogrammet har fundet; det prøver ikke alle muligheder, så en kortere kan findes. Et træk er
én evne givet til én figur (BLAD, KLATR, SPRING og BALLON tæller én gang, selv om alle skal have den). Vundne baner vises ved
banevalget, så længe spillet kører; de gemmes ikke.

### Nye baner

Banerne står i `rules/src/levels.rs` og deres løsninger i `rules/src/solutions.rs`.

    cargo run --release -p mose-rules --example solve -- 12            # led efter løsninger til bane 12
    cargo run --release -p mose-rules --example solve -- 12 --trace "GRAV@64,32 HUL@45,72<"   # følg nogle træk

### Tekster

Alt, der står på skærmen, står på begge sprog i `tools/texts.py`. Kør den for at opdatere `front/src/text.rs`; C64-bygget henter
selv de samme data. Filen tjekker, at linjerne ikke er for lange, og at skriften har alle tegnene.

### Musik

Fem numre, et til titlen og et pr. grad, skrevet i `tools/music.py`. Kør den for at opdatere `front/src/tunes.rs`; C64-bygget
henter selv de samme data. `cargo run --release -p mose-front --example wav -- MAPPE` skriver numrene som lydfiler. På pc kræver
lyden den udgave af Bevy Retro, der har lyd på pc (`crates/pc/src/audio.rs`); uden den er pc-udgaven stum.

### Evner

| Evne | |
|---|---|
| GRAV | graver lige ned |
| HUL | graver vandret gennem jord, ikke sten |
| BRO | bygger en trappe op |
| STOP | står stille og vender de andre |
| BLAD | falder langsomt og tåler høje fald |
| VEND | vender om |
| LOEB | går dobbelt så hurtigt, resten af banen |
| KLATR | klatrer op ad vægge, resten af banen |
| PLAN | bygger en flad bro |
| TRAPPE | bygger en trappe ned |
| SKRAAT | graver skråt nedad |
| MUR | rejser en lav mur og vender om |
| STEN | bliver til en stenklods og går tabt |
| BRAG | tæller ned og sprænger et hul; figuren går tabt, sten bliver stående |
| SPRING | springer i en lille bue |
| BALLON | stiger til vejrs, til ballonen brister |

## C64 med 16 evner og 40 baner

    c64/build.sh               # c64/build/mosefolket-bevy.prg
    c64/build.sh test          # spiller selv alle 40 baner og viser, hvilke der blev vundet
    c64/test_mouse.py          # prøver musen i VICE (xvfb, openbox, xdotool)

Kræver llvm-mos, docker med `mrkits/rust-mos` (kør `trial/rust6502/run.sh` én gang først) og `bevy-retro` ved siden af. Programmet
kræver en REU på mindst 512 KB. Mus i port 1 eller joystick i port 2 (kort tryk vælger, langt holder pause). Taster 1-8 vælger
evne, Q og E skifter, mellemrum eller RUN/STOP åbner pausemenuen, R begynder forfra, M slår lyden til og fra, L skifter sprog og H
åbner hjælpen. Ved banevalget vælger tasterne 1-4 grad og Q/E bane.

## Den gamle C64-udgave

    ./build.sh                 # build/mosefolket.prg (kræver cc65)
    ./build.sh test            # selvkørende udgave, der spiller banerne igennem

Mus og joystick læses af rutinen i bevy-retro (`c64/run/input`). Repoet skal ligge ved siden af
(`../bevy-retro`), eller `BEVY_RETRO` skal pege på det.

VICE: `x64sc -reu -reusize 512 -autostartprgmode 1 build/mosefolket.prg`
C64 Ultimate: slå REU til (mindst 512 KB) og start .prg-filen.

`test/all.sh` bygger og kører alle test. Den kræver VICE, xvfb, xdotool, openbox og python3-pil.

`test/run.sh <prg> <billede.png> [cyklusser] [reu-KB|0]` kører uden vindue (kræver VICE og xvfb;
ROM-mappen sættes med `VICE_ROMS`).

Styring: joystick i port 2 eller 1351-mus i port 1. Taster 1-5 vælger evne, mellemrum holder pause, R starter banen forfra, M slår
musikken til og fra. De fem evner er GRAV, HUL, BRO, STOP og BLAD. Spillet kører på både PAL og NTSC.
