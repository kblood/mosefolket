# Prøve: kan Mosefolkets regler skrives i Rust på en C64? (planens fase M2)

26. december 2026. **Ja.** `./run.sh` gentager alt herunder.

`rules.c` er reglerne fra `src/main.c` uden skærm, REU og lyd. `rs/` er spillets Rust-regler (`../../rules`) bag samme grænseflade. `harness.c` driver begge: løser de
fem baner med spillets egen løsning, giver derefter tilfældige evner i 900 trin pr. bane og udskriver kontrolsummer efter hvert trin.

**Samme resultat:** C og Rust, på PC og på simuleret 6502, i seks Rust-opsætninger: alle kontrolsummer er ens, og alle baner vindes.

## Takter pr. trin, 20 figurer (mos-sim)

Et trin har 78.624 takter ved 12,5 trin i sekundet på PAL, og tegningen skal også være der.

| Oversættelse | 20 gående | 20 arbejdende | Værste trin | Reglernes størrelse |
|---|---|---|---|---|
| C, llvm-mos `-Os` | 12.230 | 24.453 | 42.166 | 3,6 KB |
| C, llvm-mos `-O2` | 11.834 | 22.636 | 38.817 | 6,1 KB |
| **Rust** `flat`, `-Os` | 15.207 | 29.135 | 47.842 | 5,5 KB |
| **Rust** `flat`, `-O2` | 13.939 | 25.019 | 43.220 | 7,5 KB |
| Rust med grænsetjek, `-Os` | 17.117 | 42.373 | 75.127 | |
| Samme C med cc65 (dagens compiler) | 36.539 | 92.407 | | 4,6 KB |

Rust mod C med samme indstilling: 1,2 gange så langsom; 1,5 gange så stor med `-Os` og 1,2 med `-O2`. Planens grænse var 1,5.

cc65-tallet er C alene. Det rigtige spil har håndskrevet assembler til terrænopslaget og er hurtigere, end tallet viser.

## Efter udvidelsen til 16 evner

Tallene ovenfor er fra den første prøve med 5 evner og 5 baner. Med 16 evner og 10 baner er resultatet stadig det samme som C for de
fem gamle. Rust `flat`, `-Os`: 14.988 takter for 20 gående, 31.369 for 20 arbejdende, værste trin 52.952. Programmet voksede fra
ca. 10 til 14 KB med prøveprogrammet. De nye evners fart er ikke målt.

## Det, der skulle til

- **Grænsetjek slået fra på 6502** (`unchecked`). Med tjek er Rust op til 1,9 gange så langsom. PC-bygget beholder dem.
- **Hver tabel på sin egen faste adresse** (`flat`). Ellers havner hele tilstanden, også terrænet på 7 KB, i programfilen.
- **Ingen tabeller bygget i løkken.** Min første udgave slog banen op gennem en lille tabel på stakken for hver figur og var
  næsten dobbelt så langsom. Profilen (`mos-sim --profile`) viste det.
- **Kun `staticlib`** som bibliotekstype. Med `rlib` ved siden af slår Cargo link-optimeringen fra, og kernebiblioteket kan ikke
  oversættes.

## Værktøj

`mrkits/rust-mos:13f2838f9-334fc98-8f3a80f8` (Rust 1.87-dev til 6502, sidst opdateret marts 2025) og llvm-mos 23.4.0 til C.
Kernebibliotekets kilder hentes første gang. En undermodul-adresse (`git.musl-libc.org`) svarede ikke, og `run.sh` går uden om den.

## Ikke prøvet

- En rigtig C64. Simulatoren tæller ikke de takter, skærmkredsen tager.
- Resten af spillet. Rust-reglerne kan ikke samles med cc65-kode, så tegning, lyd, mus og REU skal over på llvm-mos. Hvad det
  fylder og koster, er ikke målt. I dag er der ca. 800 bytes fri.
