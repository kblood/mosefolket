# Mosefolket — plan

Originalt C64-puslespil: små mosefolk kommer ud af en træstub og skal ledes hen til lygten med
evner. Eget navn, figurer, grafik, baner og musik. Ingen kode, data eller grafik fra andre spil.
Kræver REU på mindst 512 KB.

## Acceptkriterier (loopet stopper, når alle er afkrydset og verificeret)

- [x] `./build.sh` bygger `build/mosefolket.prg` uden fejl
- [x] Uden REU (eller med under 512 KB) viser spillet en tydelig besked
- [x] Baner ligger i REU og hentes med DMA hvert billede (dobbeltbuffer)
- [x] Figurer går, falder, vender, dør ved højt fald og reddes ved lygten
- [x] Fem evner virker: GRAV, HUL, BRO, STOP, BLAD
- [x] Joystick i port 2 og taster 1-5, mellemrum (pause), R (forfra)
- [x] Mindst 5 baner, alle bevist løselige af den automatiske test
- [x] Titelskærm, vundet/tabt og slutskærm
- [x] Egen SID-musik og lydeffekter
- [x] Spilbar hastighed på PAL (mindst 10 logiktrin i sekundet med 20 figurer)
- [x] README med styring og sådan køres det (VICE og C64 Ultimate)

## Kun brugeren kan

- Prøve spillet på den rigtige C64 Ultimate med joystick.

## Teknik

- cc65 (C) + ca65 (blitter, IRQ). llvm-mos er en mulighed, hvis C bliver for langsomt.
- Almindeligt `.prg`, ikke EasyFlash: kassettens RAM på $DF00 støder sammen med REU-registrene.
- VICE-test: `./test/run.sh` (ROM'er hentes fra brugerens VICE-installation, se `VICE_ROMS`).

## Log

- Runde 1: skelet, REU-tjek, tre baner, fem evner kodet. Automatisk test: bane 1-3 vundet (8/8 hjemme).
  GRAV, HUL og BRO er bevist. STOP, BLAD og død ved fald er ikke testet endnu. Uden REU og med
  256 KB vises beskeden. Fejl fundet: indlejret `?:` i cc65 gav BRO tilstanden STOP; nu en tabel.
  Næste: baner der beviser STOP og BLAD (mindst 5 i alt), mål hastighed med 20 figurer, titelskærm,
  musik og lyd.
- Runde 2: bane 4 (BLAD) og 5 (STOP), titel-, vundet-, tabt- og slutskærm, egen melodi og lydeffekter.
  `test/all.sh`: bane 1-5 vundet; uden træk vindes ingen; 100 trin med 20 figurer på 407 billeder
  (12,3 trin/s); joystick og taster 12/12; REU-beskeden vises uden REU og med 256 KB.
  Lydeffekterne er kun kodet, ikke lyttet til. Musikken er bekræftet som signal i en WAV-optagelse.

Alle kriterier er opfyldt i VICE (PAL). Tilbage: prøve på rigtig C64 Ultimate, og at nogen spiller
og lytter. NTSC er ikke testet.
