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

- Spille det med joystick og tastatur, høre lyden og vurdere, om det er sjovt.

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

- Runde 3: testet på C64 Ultimate (firmware 1.2.1, PAL) over HTTP-API'et: REU-besked, alle 5 baner
  vundet både med testudgaven og med klik i udgivelsesudgaven, pause/R/evnevalg, nederlag,
  slutskærm, musik og 4 lydeffekter optaget fra lydstrømmen. NTSC testet i VICE.
  Rettet: NTSC gik for hurtigt (nu 5 billeder pr. trin, node 11); bundlinjen blev tegnet helt om
  og fik spillet til at hakke (100 trin tog 458 billeder, nu 404).

## Sværhedsgrad (beregnet ud fra spillets egen logik)

- Bane 1 og 3: ét klik, kan gives næsten hele banen. Meget lette.
- Bane 2: BRO skal gives mellem ca. 4 og 11 s.
- Bane 4: hver figur skal have BLAD inden ca. 7 s efter den er kommet ud; 8 BLAD til 6 figurer.
- Bane 5: STOP skal gives mellem ca. 1 og 6 s. Sværest; pause (mellemrum) hjælper.

Tilbage: at et menneske spiller og lytter.
