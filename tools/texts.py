#!/usr/bin/env python3
"""Alt, hvad spillet skriver på skærmen, på dansk og engelsk. Skrevet ét sted.

Kør filen for at skrive front/src/text.rs (pc, DOS og Amiga). c64/gen.py henter de samme data til C64.

Skriften har A-Å, tal og tegnene i PUNCTUATION. En linje må højst være WIDTH tegn.
"""
import pathlib

WIDTH = 38
PUNCTUATION = " /-!:.,<>?+()"
LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZÆØÅ0123456789"
# hjælpens brødtekst står fra linje 3 til 21
PAGE = 19

# Enkelte tekster: navn, dansk, engelsk.
UI = [
    ("SUBTITLE", "FØR MOSEFOLKET HJEM TIL LYGTEN", "LEAD THE MARSH FOLK TO THE LANTERN"),
    ("RESCUE", "REDNING", "RESCUE"),
    ("OF", "AF", "OF"),
    ("BEGIN", "KLIK FOR AT BEGYNDE", "CLICK TO BEGIN"),
    ("MUSIC_ON", "MUSIK TIL", "MUSIC ON"),
    ("MUSIC_OFF", "MUSIK FRA", "MUSIC OFF"),
    ("LANGUAGE", "DANSK", "ENGLISH"),
    ("HELP", "HJÆLP", "HELP"),
    ("OUT", "UDE", "OUT"),
    ("HOME", "HJEM", "HOME"),
    ("TIME", "TID", "TIME"),
    ("PAUSED", "PAUSE", "PAUSED"),
    # pausemenuen: seks knapper i denne rækkefølge
    ("RESUME", "FORTSÆT", "RESUME"),
    ("RESTART", "BANEN FORFRA", "RESTART LEVEL"),
    ("PAUSE_MUSIC_ON", "MUSIK: TIL", "MUSIC: ON"),
    ("PAUSE_MUSIC_OFF", "MUSIK: FRA", "MUSIC: OFF"),
    ("PAUSE_LANGUAGE", "SPROG: DANSK", "LANGUAGE: ENGLISH"),
    ("PAUSE_HELP", "HJÆLP", "HELP"),
    ("LEVELS_BUTTON", "TIL BANEVALG", "LEVEL SELECT"),
    ("CLEARED", "KLARET!", "COMPLETE!"),
    ("WELL_DONE", "GODT GÅET!", "WELL DONE!"),
    ("TRY_AGAIN", "PRØV IGEN", "TRY AGAIN"),
    ("NEXT", "KLIK FOR AT GÅ VIDERE", "CLICK TO CONTINUE"),
    ("BACK", "TILBAGE", "BACK"),
    ("SKILL_HINT", "PEG PÅ EN EVNE FOR AT LÆSE OM DEN", "POINT AT A SKILL TO READ ABOUT IT"),
]

TABS = [("SPILLET", "SKÆRMEN", "STYRING", "EVNER"), ("THE GAME", "SCREEN", "CONTROLS", "SKILLS")]
RATINGS = [("TUE", "MOSE", "SUMP", "DYND"), ("TUFT", "BOG", "SWAMP", "MIRE")]

# Evnerne i reglernes rækkefølge (Skill): navn (højst 7 tegn) og forklaring (højst 4 linjer).
SKILLS = [
    [
        ("GRAV", ["GRAVER LIGE NED, TIL DER IKKE ER MERE", "JORD UNDER FIGUREN. STOPPER PÅ STEN."]),
        ("HUL", ["GÅR HEN TIL DEN NÆSTE VÆG OG GRAVER", "SIG VANDRET IGENNEM DEN.", "STOPPER VED STEN."]),
        ("BRO", ["BYGGER EN BRO SKRÅT OPAD I DEN", "RETNING, FIGUREN GÅR. TOLV TRIN."]),
        ("STOP", ["BLIVER STÅENDE OG FÅR DE ANDRE TIL", "AT VENDE OM. KAN IKKE FÅ ANDRE", "EVNER BAGEFTER."]),
        ("BLAD", ["ET BLAD SOM FALDSKÆRM. FIGUREN DALER", "LANGSOMT OG TÅLER ALLE FALD, RESTEN", "AF BANEN."]),
        ("VEND", ["VENDER EN GÅENDE FIGUR OM."]),
        ("LØB", ["FIGUREN LØBER DOBBELT SÅ HURTIGT", "RESTEN AF BANEN."]),
        ("KLATR", ["KLATRER OP AD DE VÆGGE, DEN MØDER,", "RESTEN AF BANEN."]),
        ("PLAN", ["LÆGGER EN FLAD BRO LIGE UD, OP TIL", "SEKSTEN STYKKER."]),
        ("TRAPPE", ["BYGGER EN TRAPPE NEDAD, TIL DEN NÅR", "FAST GRUND."]),
        ("SKRÅT", ["GRAVER SKRÅT NEDAD GENNEM JORDEN.", "STOPPER VED STEN."]),
        ("MUR", ["REJSER EN MUR FORAN SIG OG GÅR", "DEREFTER DEN ANDEN VEJ."]),
        ("STEN", ["FIGUREN BLIVER SELV TIL EN STEN, DER", "IKKE KAN GRAVES VÆK. DEN KOMMER", "ALDRIG HJEM."]),
        ("BRAG", ["TÆLLER NED FRA TRE OG SPRÆNGER AL", "JORD OMKRING SIG. STEN BLIVER STÅENDE,", "OG FIGUREN FORSVINDER."]),
        ("SPRING", ["ET LILLE SPRING FREM, OVER ET HUL", "ELLER OP PÅ EN LAV KANT."]),
        ("BALLON", ["STIGER TIL VEJRS I NOGLE SEKUNDER OG", "DALER SÅ NED SOM MED ET BLAD."]),
    ],
    [
        ("DIG", ["DIGS STRAIGHT DOWN UNTIL THERE IS NO", "MORE EARTH BELOW. STOPS AT STONE."]),
        ("TUNNEL", ["WALKS TO THE NEXT WALL AND DIGS", "LEVEL THROUGH IT.", "STOPS AT STONE."]),
        ("BRIDGE", ["BUILDS A BRIDGE SLANTING UPWARDS THE", "WAY THE FIGURE IS WALKING.", "TWELVE STEPS."]),
        ("STOP", ["STANDS STILL AND TURNS THE OTHERS", "AROUND. CANNOT BE GIVEN ANOTHER", "SKILL AFTERWARDS."]),
        ("LEAF", ["A LEAF FOR A PARACHUTE. THE FIGURE", "DRIFTS DOWN AND SURVIVES ANY FALL,", "FOR THE REST OF THE LEVEL."]),
        ("TURN", ["TURNS A WALKING FIGURE AROUND."]),
        ("RUN", ["THE FIGURE RUNS TWICE AS FAST FOR", "THE REST OF THE LEVEL."]),
        ("CLIMB", ["CLIMBS THE WALLS IT MEETS, FOR THE", "REST OF THE LEVEL."]),
        ("PLANK", ["LAYS A FLAT BRIDGE STRAIGHT AHEAD,", "UP TO SIXTEEN PIECES."]),
        ("STAIRS", ["BUILDS STAIRS DOWNWARDS UNTIL THEY", "REACH SOLID GROUND."]),
        ("SLOPE", ["DIGS DOWN AT A SLANT THROUGH THE", "EARTH. STOPS AT STONE."]),
        ("WALL", ["RAISES A WALL IN FRONT OF ITSELF AND", "THEN WALKS THE OTHER WAY."]),
        ("STONE", ["THE FIGURE TURNS INTO A STONE THAT", "CANNOT BE DUG AWAY. IT NEVER GETS", "HOME."]),
        ("BANG", ["COUNTS DOWN FROM THREE AND BLOWS AWAY", "THE EARTH AROUND IT. STONE STAYS, AND", "THE FIGURE IS GONE."]),
        ("JUMP", ["A SHORT LEAP FORWARD, ACROSS A HOLE", "OR UP ON A LOW LEDGE."]),
        ("BALLOON", ["RISES FOR A FEW SECONDS AND THEN", "DRIFTS DOWN AS IF ON A LEAF."]),
    ],
]

# Banernes navne i samme rækkefølge som i rules/src/levels.rs.
LEVELS = [
    [
        "NED GENNEM MOSSET", "OVER KLØFTEN", "IGENNEM", "SOM ET BLAD", "DEN ANDEN VEJ", "OP OG OVER", "PLANKEN UD",
        "TRIN FOR TRIN", "GENNEM BAKKEN", "HOP OVER HULLET",
        "TIL VEJRS", "TO SKOTTER", "NED OG OVER", "OP PÅ HYLDEN", "BRO OG HUL", "TO ETAGER NED", "TILBAGE IGEN",
        "PLANK OG SPADE", "HUL I LOFTET", "KLATR OG BYG",
        "TRE FORHINDRINGER", "ZIGZAG", "TO TRAPPER", "OVER OG UNDER", "MOSEHULLERNE", "BALLONFART", "NED AD SKRÆNTEN",
        "STEN FOR STEN", "BLADFALD", "MUREN OG BROEN",
        "DEN LANGE VEJ", "FIRE HULLER", "TÅRNET", "KÆLDEREN", "MOD STRØMMEN", "VÆG TIL VÆG", "DET SIDSTE MOS",
        "ALT I BRUG", "MOSEKONENS GÅRD", "MOSENS HJERTE",
    ],
    [
        "DOWN THROUGH THE MOSS", "ACROSS THE GORGE", "STRAIGHT THROUGH", "LIKE A LEAF", "THE OTHER WAY", "UP AND OVER",
        "OUT ON THE PLANK", "STEP BY STEP", "THROUGH THE HILL", "HOP THE GAP",
        "UP IN THE AIR", "TWO BARRIERS", "DOWN AND ACROSS", "UP ON THE SHELF", "BRIDGE AND TUNNEL", "TWO FLOORS DOWN",
        "BACK AGAIN", "PLANK AND SPADE", "HOLE IN THE CEILING", "CLIMB AND BUILD",
        "THREE OBSTACLES", "ZIGZAG", "TWO STAIRCASES", "OVER AND UNDER", "THE BOG HOLES", "BALLOON RIDE",
        "DOWN THE BANK", "STONE BY STONE", "FALLING LEAVES", "THE WALL AND THE BRIDGE",
        "THE LONG WAY", "FOUR HOLES", "THE TOWER", "THE CELLAR", "AGAINST THE FLOW", "WALL TO WALL", "THE LAST MOSS",
        "EVERYTHING AT ONCE", "YARD OF THE BOG WIFE", "HEART OF THE BOG",
    ],
]

# Hjælpens sider. Styringen er ikke den samme på pc og C64.
GAME = [
    [
        "MOSEFOLKET KOMMER UD AF STUBBEN OG",
        "GÅR LIGE UD, TIL DE MØDER EN VÆG.",
        "SÅ VENDER DE OM.",
        "",
        "GIV DEM EVNER, SÅ NOK AF DEM NÅR HJEM",
        "TIL LYGTEN, FØR TIDEN ER GÅET.",
        "",
        "VÆLG EN EVNE NEDERST OG KLIK PÅ EN",
        "FIGUR. HVER BANE GIVER KUN ET BESTEMT",
        "ANTAL AF HVER EVNE.",
        "",
        "ET FALD FRA FOR HØJT OPPE DRÆBER.",
        "STEN KAN IKKE GRAVES VÆK.",
        "",
        "DER ER FIRE GRADER MED TI BANER HVER.",
    ],
    [
        "THE MARSH FOLK COME OUT OF THE STUMP",
        "AND WALK UNTIL THEY MEET A WALL.",
        "THEN THEY TURN AROUND.",
        "",
        "GIVE THEM SKILLS SO THAT ENOUGH OF",
        "THEM REACH THE LANTERN IN TIME.",
        "",
        "PICK A SKILL AT THE BOTTOM AND CLICK",
        "A FIGURE. EACH LEVEL GIVES ONLY A",
        "CERTAIN NUMBER OF EACH SKILL.",
        "",
        "A FALL FROM TOO HIGH IS DEADLY.",
        "STONE CANNOT BE DUG AWAY.",
        "",
        "FOUR RATINGS WITH TEN LEVELS EACH.",
    ],
]
SCREEN = [
    [
        "DE KOMMER UD AF STUBBEN.",
        "LYGTEN ER HJEMME.",
        "",
        "LINJEN UNDER BANEN:",
        " FØRST DEN VALGTE EVNES NAVN",
        " UDE   HVOR MANGE DER ER KOMMET UD",
        " HJEM  REDDET / HVOR MANGE DER SKAL",
        " TID   SEKUNDER TILBAGE",
        "",
        "NEDERST: OTTE FELTER MED EVNER, OG",
        "HVOR MANGE DER ER TILBAGE AF HVER.",
        "",
        "KNAPPERNE TIL HØJRE:",
        " II    PAUSE OG MENU",
        " R     BANEN FORFRA",
        " B     TILBAGE TIL BANEVALG",
        "",
        "RAMMEN OM EN FIGUR VISER, HVEM ET",
        "KLIK RAMMER.",
    ],
    [
        "THEY COME OUT OF THE STUMP.",
        "THE LANTERN IS HOME.",
        "",
        "THE LINE BELOW THE LEVEL:",
        " FIRST THE NAME OF THE CHOSEN SKILL",
        " OUT   HOW MANY HAVE COME OUT",
        " HOME  SAVED / HOW MANY ARE NEEDED",
        " TIME  SECONDS LEFT",
        "",
        "AT THE BOTTOM: EIGHT SKILL SLOTS AND",
        "HOW MANY YOU HAVE LEFT OF EACH.",
        "",
        "THE BUTTONS TO THE RIGHT:",
        " II    PAUSE AND MENU",
        " R     RESTART THE LEVEL",
        " B     BACK TO LEVEL SELECT",
        "",
        "THE FRAME AROUND A FIGURE SHOWS WHO",
        "A CLICK WILL HIT.",
    ],
]
CONTROLS_PC = [
    [
        "MUS",
        " VENSTRE KNAP    VÆLG, GIV EVNE",
        " HØJRE KNAP      PAUSE OG MENU",
        " HJULET          SKIFT EVNE",
        "",
        "TASTER",
        " 1-8 ELLER Q/E   VÆLG EVNE",
        " PILETASTER      FLYT MARKØREN",
        " ENTER           KLIK",
        " MELLEMRUM, P    PAUSE OG MENU",
        " ESC             MENU, TILBAGE",
        " R               BANEN FORFRA",
        " M               MUSIK TIL OG FRA",
        " L               SKIFT SPROG",
        " H               HJÆLP",
    ],
    [
        "MOUSE",
        " LEFT BUTTON     CHOOSE, GIVE SKILL",
        " RIGHT BUTTON    PAUSE AND MENU",
        " WHEEL           CHANGE SKILL",
        "",
        "KEYS",
        " 1-8 OR Q/E      CHOOSE SKILL",
        " ARROW KEYS      MOVE THE POINTER",
        " ENTER           CLICK",
        " SPACE, P        PAUSE AND MENU",
        " ESC             MENU, BACK",
        " R               RESTART THE LEVEL",
        " M               MUSIC ON AND OFF",
        " L               CHANGE LANGUAGE",
        " H               HELP",
    ],
]
CONTROLS_C64 = [
    [
        "MUS I PORT 1, JOYSTICK I PORT 2",
        " VENSTRE, KORT TRYK   KLIK",
        " HØJRE, LANGT TRYK    PAUSE OG MENU",
        "",
        "TASTER",
        " 1-8 ELLER Q/E   VÆLG EVNE",
        " RETURN          KLIK",
        " MELLEMRUM       PAUSE OG MENU",
        " RUN/STOP        MENU, TILBAGE",
        " R               BANEN FORFRA",
        " M               MUSIK TIL OG FRA",
        " L               SKIFT SPROG",
        " H               HJÆLP",
    ],
    [
        "MOUSE IN PORT 1, JOYSTICK IN PORT 2",
        " LEFT, SHORT PRESS    CLICK",
        " RIGHT, LONG PRESS    PAUSE AND MENU",
        "",
        "KEYS",
        " 1-8 OR Q/E      CHOOSE SKILL",
        " RETURN          CLICK",
        " SPACE           PAUSE AND MENU",
        " RUN/STOP        MENU, BACK",
        " R               RESTART THE LEVEL",
        " M               MUSIC ON AND OFF",
        " L               CHANGE LANGUAGE",
        " H               HELP",
    ],
]
LANGUAGES = ["Danish", "English"]


def check():
    """Alle tekster har kun tegn, skriften kan, og er ikke for lange."""
    def ok(s, limit=WIDTH):
        assert len(s) <= limit, f"for lang: {s!r}"
        assert set(s) <= set(LETTERS + PUNCTUATION), f"tegn, skriften ikke har: {s!r}"

    for name, *both in UI:
        for s in both:
            ok(s, 24 if name.startswith(("PAUSE", "RESUME", "RESTART", "LEVELS_")) else WIDTH)
    for lang in range(2):
        for s in TABS[lang]:
            ok(s, 9)
        for s in RATINGS[lang]:
            ok(s, 7)
        assert len(SKILLS[lang]) == 16 and len(LEVELS[lang]) == 40
        for name, about in SKILLS[lang]:
            ok(name, 7)
            assert len(about) <= 4, name
            for s in about:
                ok(s)
        for s in LEVELS[lang]:
            ok(s, 31)
        for page in (GAME, SCREEN, CONTROLS_PC, CONTROLS_C64):
            assert len(page[lang]) <= PAGE
            for s in page[lang]:
                ok(s)


def rust():
    check()

    def q(s):
        return '"' + s + '"'

    def array(items, indent="        "):
        return "[\n" + "".join(f"{indent}{q(s)},\n" for s in items) + indent[4:] + "]"

    out = ["// Lavet af tools/texts.py - ret der.", ""]
    out += ["#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]", "pub enum Lang {", "    #[default]"]
    out += [f"    {name}," for name in LANGUAGES] + ["}", ""]
    out.append("/// Alt, der står på skærmen, på ét sprog.")
    out.append("pub struct Texts {")
    out += [f"    pub {name.lower()}: &'static str," for name, *_ in UI]
    out += [
        "    pub tabs: [&'static str; 4],",
        "    pub ratings: [&'static str; 4],",
        "    pub skills: [&'static str; 16],",
        "    pub about: [&'static [&'static str]; 16],",
        "    pub levels: [&'static str; 40],",
        "    /// Hjælpens tre sider med brødtekst: spillet, skærmen og styringen.",
        "    pub pages: [&'static [&'static str]; 3],",
        "}",
        "",
        f"pub static TEXTS: [Texts; {len(LANGUAGES)}] = [",
    ]
    for lang in range(len(LANGUAGES)):
        out.append("    Texts {")
        out += [f"        {name.lower()}: {q(both[lang])}," for name, *both in UI]
        out.append("        tabs: [" + ", ".join(map(q, TABS[lang])) + "],")
        out.append("        ratings: [" + ", ".join(map(q, RATINGS[lang])) + "],")
        out.append("        skills: [" + ", ".join(q(n) for n, _ in SKILLS[lang]) + "],")
        out.append("        about: [")
        out += ["            &[" + ", ".join(map(q, about)) + "]," for _, about in SKILLS[lang]]
        out.append("        ],")
        out.append("        levels: " + array(LEVELS[lang], "            ") + ",")
        out.append("        pages: [")
        for page in (GAME, SCREEN, CONTROLS_PC):
            out.append("            &" + array(page[lang], "                ") + ",")
        out.append("        ],")
        out.append("    },")
    out.append("];")
    return "\n".join(out) + "\n"


if __name__ == "__main__":
    root = pathlib.Path(__file__).resolve().parent.parent
    (root / "front/src/text.rs").write_text(rust())
