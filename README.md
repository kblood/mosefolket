# Mosefolket

Originalt puslespil til Commodore 64. Små mosefolk kommer ud af en træstub og skal ledes hen til
lygten. Kræver en REU på mindst 512 KB.

## Byg og kør

    ./build.sh                 # build/mosefolket.prg (kræver cc65)
    ./build.sh test            # selvkørende udgave, der spiller banerne igennem

Mus og joystick læses af rutinen i bevy-retro (`c64/run/input`). Repoet skal ligge ved siden af
(`../bevy-retro`), eller `BEVY_RETRO` skal pege på det.

VICE: `x64sc -reu -reusize 512 -autostartprgmode 1 build/mosefolket.prg`
C64 Ultimate: slå REU til (mindst 512 KB) og start .prg-filen.

`test/all.sh` bygger og kører alle test. Den kræver VICE, xvfb, xdotool, openbox og python3-pil.

`test/run.sh <prg> <billede.png> [cyklusser] [reu-KB|0]` kører uden vindue (kræver VICE og xvfb;
ROM-mappen sættes med `VICE_ROMS`).

## Styring

Joystick i port 2 eller 1351-mus i port 1 flytter sigtekornet, fyr (eller venstre museknap) giver den
valgte evne til en figur (eller vælger en evne i bunden).
Musen kan styre alt: klik på titelskærmen starter banen, klik på bundlinjen vælger evne, klik på en figur giver den evnen, og klik fortsætter efter en bane. Joystick og tastatur virker også. Taster 1-5 vælger evne, mellemrum holder pause, R starter banen forfra, M slår musikken til og fra.

| Evne | |
|---|---|
| GRAV | graver lige ned |
| HUL  | graver vandret gennem jord |
| BRO  | bygger en trappe på 12 trin |
| STOP | står stille og vender de andre |
| BLAD | falder langsomt og tåler høje fald |

## Baner

Fem baner. De første tre lærer GRAV, BRO og HUL; bane 4 kræver BLAD og bane 5 STOP.
Spillet kører på både PAL og NTSC. Når spillet starter, tegnes banerne og lægges i REU'en; det tager nogle sekunder.
