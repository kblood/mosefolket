# Mosefolket

Originalt puslespil. Små mosefolk kommer ud af en træstub og skal ledes hen til lygten.

Spillet er et Bevy-projekt. Der findes to udgaver:

- **Bevy-udgaven** (`rules/`, `front/`, `game/`): pc gennem [Bevy Retro](https://github.com/kblood/bevy-retro). 16 evner, 10 baner, ikoner.
- **Den gamle C-udgave** (`src/`): Commodore 64 med REU. 5 evner, 5 baner. Den bliver, til Bevy-udgaven kan bygges til C64.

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

Alt kan klares med musen: vælg bane, klik på et felt nederst for at vælge evne, klik på en figur for at give den evnen. Knapperne
nederst til højre er pause, forfra og tilbage til banevalg. Højre museknap holder pause.

Tastatur: 1-8 eller Q/E vælger evne, piletaster og Enter flytter sigtekornet og klikker, mellemrum holder pause, R starter banen
forfra, Esc går tilbage.

Der er ingen lyd endnu.

### Evner

| Evne | |
|---|---|
| GRAV | graver lige ned |
| HUL | graver vandret gennem jord |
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

## C64-udgaven i C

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
