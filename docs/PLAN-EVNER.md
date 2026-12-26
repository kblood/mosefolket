# Plan: otte evner pr. bane fra en stor pulje

26. december 2026.

**Stand:** Gruppe A (16 evner), 8 felter med ikoner og 10 baner er bygget i Bevy-udgaven på pc. Reglerne i `rules/` giver på 6502
samme forløb som C-udgaven for de fem gamle evner (`trial/rust6502`). Gruppe B-D mangler, og Bevy-udgaven kan endnu ikke bygges
til C64. Afsnittene herunder er forslaget, som det blev skrevet, før noget var bygget.

## Målet

Et spil i stil med Lemmings 2: hver bane giver op til **8 evner**, valgt fra en pulje på **30 eller flere**. Evnerne vises som ikoner.
Alt er vores eget: ingen navne, grafik, baner eller musik fra andre spil.

I dag er der 5 evner, vist som tekst, og de samme pladser i alle baner.

## Skærmen

- **8 felter** nederst, 5 tegn brede: ikon (16 x 16 punkter) og antal. Det valgte felt har lys baggrund.
- **Statuslinjen** viser navnet på den valgte evne, figurer ude, hjemme og tid.
- **Valg:** klik med mus eller joystick, eller tast 1-8. Mellemrum, R og M virker som nu.
- **En bane** er en liste på 8 par: evne og antal.

Udkast til de første 16 ikoner (`tools/icons.py`):

![Ikoner](ikoner.png)

## Puljen

Navnene er arbejdsnavne. Streg og tilføj, som du vil.

**A. Små udvidelser af det, spillet kan i dag (16)**

| Evne | Hvad den gør |
|---|---|
| GRAV, HUL, BRO, STOP, BLAD | findes |
| VEND | vender om |
| LØB | går dobbelt så hurtigt, resten af livet |
| KLATR | klatrer op ad vægge, resten af livet |
| PLAN | bygger en flad bro |
| TRAP | bygger en trappe nedad |
| SKRÅ | graver skråt nedad |
| MUR | rejser en lav mur foran sig |
| STEN | bliver til en stenblok og går tabt |
| BRAG | tæller ned og sprænger et hul; figuren går tabt |
| SPRING | springer i en bue |
| BALLON | stiger til vejrs og driver |

**B. Ny bevægelse (12):** langspring, kravle under lofter, glide ned ad vægge, rutsje, stige, reb, trampolin, svæveflyver,
grave opad, lagt sprængladning, hælde sand, rulle.

**C. Sigt med musen (5):** kastekrog, pile der bliver til trin, kanon, bro i valgfri retning, vifte (musen er vinden).
Det er her, musen for alvor får noget at lave.

**D. Nyt terræn (3):** svømme, tømmerflåde og slukke. De kræver først vand og ild.

I alt 36.

## Teknik

**Plads (målt).** Programmet har omkring 800 bytes fri under `$4000`. Flyttes variablerne til det ubrugte område ved `$4840`, er der
omkring 2 KB. Ikonerne til 16 evner fylder 512 bytes. **Skøn:** gruppe A kan lige netop være der; B-D kræver, at noget af koden
flyttes til RAM'en ved `$E000`.

**Figurer.** Der er plads til 3 tegninger mere (fx klatre, ballon, nedtælling), før de støder ind i C-stakken.

**Baner.** REU-banken til baner har plads til 8. Flere baner får en bank mere.

**Test.** Hver evne får en lille prøveopstilling: en figur sættes et kendt sted, får evnen, og testen aflæser, hvor den endte, og
hvordan terrænet ser ud. Uden den kan en evne gå i stykker, uden at nogen ser det.

## Bevy

Spillet skal være et Bevy-projekt. I dag er det skrevet i C. Skriver vi 30 evner i C nu, skal de skrives igen i Rust bagefter.
Derfor afprøver vi først, om reglerne kan skrives **én gang i Rust** og køre på både pc og C64 (forsøget i bevy-retros
`docs/C64-PLAN.md`, afsnit 3).

## Faser

| | Indhold | Færdig når |
|---|---|---|
| 1 | 8 felter, ikoner, navn i statuslinjen, taster 1-8, baneformat. Kun de 5 evner virker | alle tests grønne; du har set den på skærmen |
| 2 | Forsøg: gang, fald og de 5 evner i Rust på 6502 | tal for størrelse og fart; samme forløb som C-udgaven, trin for trin |
| 3 | Gruppe A, 3-4 evner ad gangen, med nye baner | hver evne har en test; du har spillet banerne |
| 4 | Bevy-udgave på pc med de samme regler | banerne kan spilles på pc |
| 5 | Gruppe B, derefter C og til sidst D | som fase 3 |

Fase 1 er ikke spildt, uanset hvad forsøget viser: ikoner, skærmopdeling og baneformat går igen.

## Det skal du tage stilling til

1. **Rækkefølgen.** Forslaget er 1, 2, 3. Vil du hellere prøve de nye evner med det samme, kan gruppe A skrives i C først. Så bliver
   de skrevet to gange.
2. **Listen.** Er der evner, du savner eller ikke vil have?
3. **Banerne.** Skal de fem nuværende beholdes og have flere evner, eller skal der laves nye til otte evner?
