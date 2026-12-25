/* Mosefolket - originalt puslespil til C64 med REU. */
#include <conio.h>
#include <string.h>

typedef unsigned char u8;
typedef unsigned int u16;
typedef signed char s8;

#define P8(a) (*(volatile u8 *)(a))
#define P16(a) (*(volatile u16 *)(a))

/* asm.s */
extern u8 *bsrc; extern u8 *bdst; extern u8 bofs;
#pragma zpsym("bsrc")
#pragma zpsym("bdst")
#pragma zpsym("bofs")
extern volatile u8 frames, curx, cury, fire, key, mbtn;
void irq_install(void);
extern volatile u8 sfx, music_on, note_len;
static u8 step_frames = 4;   /* billeder pr. logiktrin */

enum { FX_NONE, FX_SKILL, FX_HOME, FX_SPLAT, FX_WIN };
void blit(void);

u8 masktab[256];

/* ---------- REU ---------- */
#define STASH 0x90 /* C64 -> REU */
#define FETCH 0x91 /* REU -> C64 */

static void reu(u8 cmd, u16 c64, u16 addr, u8 bank, u16 len)
{
    P16(0xDF02) = c64;
    P16(0xDF04) = addr;
    P8(0xDF06) = bank;
    P16(0xDF07) = len;
    P8(0xDF0A) = 0;
    P8(0xDF01) = cmd;
}

/* mindst 512 KB: bank 0 og bank 4 skal kunne holde hver sin værdi */
static u8 reu_ok(void)
{
    static u8 v;
    P8(0xDF02) = 0x55; if (P8(0xDF02) != 0x55) return 0;
    P8(0xDF02) = 0xAA; if (P8(0xDF02) != 0xAA) return 0;
    v = 0x11; reu(STASH, (u16)&v, 0xFFF0, 0, 1);
    v = 0x22; reu(STASH, (u16)&v, 0xFFF0, 4, 1);
    v = 0;    reu(FETCH, (u16)&v, 0xFFF0, 0, 1);
    if (v != 0x11) return 0;
    v = 0;    reu(FETCH, (u16)&v, 0xFFF0, 4, 1);
    return v == 0x22;
}

/* ---------- skærm ---------- */
#define SCREEN_A 0x4000
#define BITMAP_A 0x6000
#define SCREEN_B 0x8000
#define BITMAP_B 0xA000
#define FIELD_H 176
#define HUD_OFS (22 * 320)
#define HUD_LEN (3 * 320)

#define DIRT 1
#define MOSS 2
#define STONE 3

u8 *buf;                  /* bitmappen der tegnes i (skjult) */
static u8 back;           /* 0 = A skjult, 1 = B skjult */
static u16 rowofs[200];
u8 rowlo[200], rowhi[200];

static void pset(u8 x, u8 y, u8 c)
{
    u8 *p = buf + rowofs[y] + ((u16)(x & 0xFC) << 1);
    u8 sh = (u8)((3 - (x & 3)) << 1);
    *p = (u8)((*p & ~(3 << sh)) | (c << sh));
}

/* pixel i banen: væg uden for siderne (også negative x, ombrudt), tomt under bunden */
extern u8 gx, gy;
#pragma zpsym("gx")
#pragma zpsym("gy")
u8 getpix(void);
#define get(x, y) (gx = (x), gy = (y), getpix())

/* sæt pixel i banen: i den skjulte bitmap og i REU'ens arbejdskopi */
static void terrain(u8 x, u8 y, u8 c)
{
    u16 o;
    if (x >= 160 || y >= FIELD_H) return;
    pset(x, y, c);
    o = rowofs[y] + ((u16)(x & 0xFC) << 1);
    reu(STASH, (u16)(buf + o), o, 0, 1);
}

/* ---------- tekst ---------- */
static const u16 alpha[26] = {
    025755, 065656, 034443, 065556, 074647, 074644, 034553, 055755, 072227, 011152,
    055655, 044447, 057755, 065555, 025552, 065644, 025563, 065655, 034216, 072222,
    055557, 055552, 055775, 055255, 055222, 071247 };
static const u16 digit[10] = {
    075557, 026227, 061247, 061216, 055711, 074616, 034657, 071222, 075757, 075711 };

static u16 glyph(char c)
{
    if (c >= 'a' && c <= 'z') return alpha[c - 'a'];
    if (c >= 'A' && c <= 'Z') return alpha[c - 'A'];
    if (c >= '0' && c <= '9') return digit[c - '0'];
    if (c == '/') return 011244;
    if (c == '-') return 000700;
    if (c == '!') return 022202;
    if (c == '^') return 000007;
    return 0;
}

static void chr(u8 col, u8 row, char c)
{
    u16 g = glyph(c);
    u8 i, bits, b;
    u8 *p = buf + (u16)row * 320 + (u16)col * 8;
    p[0] = 0; p[6] = 0; p[7] = 0;
    for (i = 5; i; --i) {
        bits = (u8)g & 7; g >>= 3;
        b = 0;
        if (bits & 4) b |= 0xC0;
        if (bits & 2) b |= 0x30;
        if (bits & 1) b |= 0x0C;
        p[i] = b;
    }
}

/* skrift i tredobbelt størrelse, til titlen */
static void big(u8 x, u8 y, const char *s, u8 colour)
{
    u8 r, k, i, j;
    u16 g;
    for (; *s; ++s, x += 12) {
        g = glyph(*s);
        for (r = 0; r < 5; ++r)
            for (k = 0; k < 3; ++k)
                if (g & (0x4000 >> (r * 3 + k)))
                    for (j = 0; j < 4; ++j)
                        for (i = 0; i < 3; ++i) pset(x + k * 3 + i, y + r * 4 + j, colour);
    }
}

static void text(u8 col, u8 row, const char *s)
{
    while (*s) chr(col++, row, *s++);
}

static void num(u8 col, u8 row, u16 n, u8 digits)
{
    while (digits) { --digits; chr(col + digits, row, (char)('0' + n % 10)); n /= 10; }
}

/* ---------- figurer ---------- */
enum { F_WALK1, F_WALK2, F_FALL, F_LEAF, F_STOP, F_DIG1, F_DIG2, F_WORK, F_SPLAT,
       F_STUMP1, F_STUMP2, F_LAMP1, F_LAMP2, NFRAMES };

/* 4 brede multicolor-pixels x 8: g mos, e øje, b brun */
static const char *const art[NFRAMES] = {
    ".gg." "gggg" ".geg" ".ggg" "gggg" ".gg." ".bb." ".b.b",
    ".gg." "gggg" ".geg" ".ggg" ".gg." "gggg" ".bb." "b.b.",
    "g..g" "gggg" "gege" ".gg." ".gg." ".gg." ".b.b" "b...",
    "gggg" "gggg" ".bb." ".ge." ".gg." ".gg." ".b.b" "....",
    ".gg." "gggg" "eggr" "gggg" "gggg" ".gg." ".bb." "bbbb",
    "...." ".gg." "gggg" "gege" "gggg" "gggg" "b..b" "e..e",
    "...." "...." ".gg." "gggg" "gege" "gggg" "gggg" "be.e",
    "..e." ".ggb" "gge." ".ggb" "gggg" ".gg." ".bb." "b..b",
    "...." "...." "...." "...." "...." "g.g." ".gg." "gggg",
    ".ee." "eeee" "bbbb" "bbbb" "b..b" "b..b" "b..b" "b..b",
    "b..b" "b..b" "b..b" "b..b" "b..b" "bbbb" "bbbb" "b.bb",
    ".bb." "bbbb" ".ee." "egge" "egge" "egge" "egge" "egge",
    "egge" ".ee." "bbbb" ".bb." ".bb." ".bb." ".bb." "bbbb",
};

/* ligger i den ledige RAM under C-stakken: $C000-$C7FF */
#define shapes (*(u8 (*)[NFRAMES][2][4][16])0xC000)

static void make_shapes(void)
{
    u8 f, d, s, r, i, c;
    u16 w;
    const char *a;
    for (f = 0; f < NFRAMES; ++f)
        for (d = 0; d < 2; ++d)
            for (s = 0; s < 4; ++s)
                for (r = 0; r < 8; ++r) {
                    a = art[f] + r * 4;
                    w = 0;
                    for (i = 0; i < 4; ++i) {
                        c = a[d ? 3 - i : i];
                        c = c == 'g' ? MOSS : c == 'b' ? DIRT : (c == 'e' || c == 'r') ? STONE : 0;
                        w = (w << 2) | c;
                    }
                    w = (w << 8) >> (s << 1);
                    shapes[f][d][s][r << 1] = (u8)(w >> 8);
                    shapes[f][d][s][(r << 1) + 1] = (u8)w;
                }
}

static u8 *framelo[NFRAMES * 2];
static u8 df, dx, dy;          /* parametre uden om cc65's softwarestak */

static void draw_fast(void)
{
    if (dy > FIELD_H - 8 || dx > 156) return;
    bsrc = framelo[df] + ((dx & 3) << 4);
    bdst = buf + rowofs[dy & 0xF8] + ((u16)(dx & 0xFC) << 1);
    bofs = dy & 7;
    blit();
}
#define draw(f, left, x, y) (df = (u8)(((f) << 1) | (left)), dx = (x), dy = (y), draw_fast())

/* ---------- baner ---------- */
enum { SK_DIG, SK_TUN, SK_BRIDGE, SK_STOP, SK_LEAF, NSKILL };
static const char *const skname[NSKILL] = { "GRAV", "HUL ", "BRO ", "STOP", "BLAD" };

typedef struct { u8 x, y, w, h, c; } Box;
typedef struct {
    u8 ex, ey, gx, gy;          /* stub (øverste venstre), lygte (øverste venstre) */
    u8 total, need;
    u8 skills[NSKILL];
    u16 secs;
    const Box *box;             /* afsluttes med w = 0 */
} Level;

#define WALLS {0, 0, 4, 176, STONE}, {156, 0, 4, 176, STONE}
static const Box box1[] = { WALLS,
    {4, 56, 100, 8, DIRT}, {100, 36, 4, 28, STONE}, {4, 96, 152, 16, DIRT}, {0,0,0,0,0} };
static const Box box2[] = { WALLS,
    {4, 120, 60, 16, DIRT}, {76, 120, 80, 16, DIRT}, {0,0,0,0,0} };
static const Box box3[] = { WALLS,
    {4, 120, 152, 16, DIRT}, {76, 64, 20, 56, DIRT}, {0,0,0,0,0} };

static const Box box4[] = { WALLS,
    {4, 40, 56, 8, DIRT}, {4, 140, 152, 16, DIRT}, {0,0,0,0,0} };
static const Box box5[] = { WALLS,
    {4, 120, 116, 16, DIRT}, {0,0,0,0,0} };

static const Level levels[] = {
    { 16, 38, 136, 80, 8, 6, {2, 0, 0, 1, 0}, 120, box1 },
    { 16, 102, 136, 104, 8, 5, {0, 0, 3, 1, 0}, 120, box2 },
    { 16, 102, 136, 104, 8, 7, {0, 2, 0, 1, 0}, 120, box3 },
    { 16, 22, 136, 124, 6, 6, {0, 0, 0, 0, 8}, 120, box4 },
    { 56, 102, 20, 104, 8, 7, {0, 0, 0, 1, 0}, 100, box5 },
};
#define NLEVEL (sizeof levels / sizeof levels[0])

/* tegn alle baner én gang og gem dem i REU bank 1.
   Kasserne ligger altid på 4-pixels grænser, så der skrives en byte ad gangen. */
static const u8 soil[8] = { 0x55, 0x55, 0x51, 0x55, 0x55, 0x15, 0x55, 0x45 };

static void make_table(void)
{
    u8 n;
    for (n = 0; n < NFRAMES * 2; ++n) framelo[n] = shapes[n >> 1][n & 1][0];
}

static void build_levels(void)
{
    u8 l, y, k, n, v;
    u8 *p;
    const Box *b;
    for (l = 0; l < NLEVEL; ++l) {
        memset(buf, 0, 8000);
        for (b = levels[l].box; b->w; ++b) {
            n = b->w >> 2;
            for (y = b->y; y < b->y + b->h; ++y) {
                p = buf + rowofs[y] + ((u16)b->x << 1);
                for (k = 0; k < n; ++k, p += 8) {
                    if (b->c == DIRT)
                        v = y == b->y ? 0xAA : soil[(u8)(k * 3 + y * 5) & 7];
                    else
                        v = !(y & 7) ? 0x55 : (y & 8) ? 0xF7 : 0x7F;
                    *p = v;
                }
            }
        }
        reu(STASH, (u16)buf, (u16)l * 8000, 1, 8000);
    }
}

/* ---------- spillet ---------- */
enum { S_NONE, S_WALK, S_FALL, S_STOP, S_DIG, S_TUN, S_BRIDGE, S_SPLAT, S_HOME };
#define MAXC 20
static u8 st[MAXC], cx[MAXC], cy[MAXC], lft[MAXC], fall[MAXC], cnt[MAXC], leaf[MAXC], going[MAXC];
static u8 stopped, timeflip;
u8 skill, level, paused, have[NSKILL];
u8 out;
static u8 saved, done, hudflip;
static u16 tick, secs;
static const Level *lv;

#define SOLID(x, y) (get((u8)(x), (u8)(y)) != 0)
#define support(x, y) (gx = (u8)((x) + 1), gy = (u8)((y) + 8), getpix() || (++gx, getpix()))

static void turn(u8 i) { lft[i] ^= 1; }

static void walk(u8 i)
{
    u8 x = cx[i], y = cy[i], nx, f, h, j;
    nx = lft[i] ? x - 1 : x + 1;
    if (nx > 156) { turn(i); return; }
    if (stopped) for (j = 0; j < MAXC; ++j)   /* stoppere vender de andre */
        if (st[j] == S_STOP && (u8)(cy[j] - y + 6) < 13 &&
            (lft[i] ? (u8)(x - cx[j] - 1) < 3 : (u8)(cx[j] - x - 1) < 3)) { turn(i); return; }
    f = lft[i] ? nx + 1 : nx + 2;
    if (SOLID(f, y + 7)) {
        for (h = 1; h <= 4; ++h) if (!SOLID(f, y + 7 - h)) break;
        if (h > 4) { turn(i); return; }
        y -= h;
    }
    cx[i] = nx;
    for (h = 0; !support(nx, y); ++h, ++y)
        if (h == 3) { st[i] = S_FALL; fall[i] = h; break; }
    cy[i] = y;
}

static u8 ahead(u8 i)    /* noget at grave i foran figuren? 0 nej, 1 jord, 2 sten */
{
    u8 x = lft[i] ? cx[i] - 1 : cx[i] + 3, y, r = 0, c;
    for (y = cy[i]; y < cy[i] + 8; ++y) {
        c = get(x, y);
        if (c == STONE) return 2;
        if (c) r = 1;
    }
    return r;
}

static void step(u8 i)
{
    u8 k, x, y, a;
    switch (st[i]) {
    case S_WALK: walk(i); break;
    case S_FALL:
        for (k = leaf[i] ? 1 : 2; k; --k) {
            if (support(cx[i], cy[i])) {
                st[i] = (fall[i] > 50 && !leaf[i]) ? S_SPLAT : S_WALK;
                cnt[i] = 12;
                if (st[i] == S_SPLAT) sfx = FX_SPLAT;
                return;
            }
            ++cy[i];
            if (fall[i] < 250) ++fall[i];
        }
        if (cy[i] >= FIELD_H - 8) { st[i] = S_NONE; ++done; }
        break;
    case S_DIG:
        if (++cnt[i] & 1) break;
        y = cy[i] + 8;
        for (k = 0; k < 4; ++k) if (get(cx[i] + k, y) == STONE) { st[i] = S_WALK; return; }
        for (k = 0; k < 4; ++k) terrain(cx[i] + k, y, 0);
        ++cy[i];
        if (!support(cx[i], cy[i])) { st[i] = S_FALL; fall[i] = 0; }
        break;
    case S_TUN:
        a = ahead(i);
        if (!going[i]) {
            if (a == 1) going[i] = 1;
            else { walk(i); if (st[i] == S_FALL) break; st[i] = S_TUN; break; }
        }
        if (++cnt[i] & 1) break;
        if (a == 2 || (a == 0 && !SOLID((u8)(lft[i] ? cx[i] - 2 : cx[i] + 4), cy[i] + 4))) {
            st[i] = S_WALK; break;
        }
        x = lft[i] ? cx[i] - 1 : cx[i] + 3;
        for (y = cy[i]; y < cy[i] + 8; ++y) terrain(x, y, 0);
        cx[i] = lft[i] ? cx[i] - 1 : cx[i] + 1;
        if (!support(cx[i], cy[i])) { st[i] = S_FALL; fall[i] = 0; }
        break;
    case S_BRIDGE:
        if (++cnt[i] & 1) break;
        x = lft[i] ? cx[i] - 2 : cx[i] + 2;
        y = cy[i] + 7;
        for (k = 0; k < 4; ++k) if (!get(x + k, y)) terrain(x + k, y, DIRT);
        cx[i] = x;
        --cy[i];
        if (++going[i] >= 12 || cx[i] > 154 || SOLID(cx[i] + (lft[i] ? 0 : 3), cy[i] + 1)) st[i] = S_WALK;
        break;
    case S_SPLAT:
        if (!--cnt[i]) { st[i] = S_NONE; ++done; }
        break;
    }
    if (st[i] != S_NONE && st[i] != S_SPLAT && st[i] != S_STOP &&
        (u8)(cx[i] + 1 - lv->gx) < 4 && (u8)(cy[i] + 7 - lv->gy) < 17) {
        st[i] = S_NONE; ++saved; ++done; sfx = FX_HOME;
    }
}

static const u8 skill_state[] = { S_DIG, S_TUN, S_BRIDGE, S_STOP };

static u8 give(u8 i, u8 sk)
{
    if (!have[sk] || st[i] == S_NONE || st[i] == S_SPLAT || st[i] == S_STOP) return 0;
    if (sk == SK_LEAF) {
        if (leaf[i]) return 0;
        leaf[i] = 1;
    } else {
        if (st[i] == S_FALL) return 0;
        st[i] = skill_state[sk];
        cnt[i] = 0; going[i] = 0;
    }
    if (sk == SK_STOP) ++stopped;
    --have[sk];
    sfx = FX_SKILL;
    return 1;
}

/* bundlinjen tegnes helt ved banestart; derefter kun de felter, der har ændret sig,
   ellers koster det flere billeder og spillet hakker */
static u8 shown_skill, shown_out, shown_saved, shown_have[NSKILL];

static void keep(u8 col, u8 row, u8 n)      /* gem n tegn i REU'ens arbejdskopi */
{
    u16 o = (u16)row * 320 + (u16)col * 8;
    reu(STASH, (u16)(buf + o), o, 0, (u16)n * 8);
}

static void hud_update(void)
{
    u8 k;
    for (k = 0; k < NSKILL; ++k) {
        if (have[k] != shown_have[k]) {
            shown_have[k] = have[k];
            num(k * 8 + 5, 22, have[k], 1); keep(k * 8 + 5, 22, 1);
        }
    }
    if (skill != shown_skill) {
        text(shown_skill * 8, 23, "      "); keep(shown_skill * 8, 23, 6);
        text(skill * 8, 23, "^^^^^^");       keep(skill * 8, 23, 6);
        shown_skill = skill;
    }
    if (out != shown_out)     { shown_out = out;     num(12, 24, out, 2);   keep(12, 24, 2); }
    if (saved != shown_saved) { shown_saved = saved; num(25, 24, saved, 2); keep(25, 24, 2); }
}

static void hud(void)
{
    u8 k;
    for (k = 0; k < NSKILL; ++k) {
        text(k * 8, 22, skname[k]);
        num(k * 8 + 5, 22, have[k], 1);
        shown_have[k] = have[k];
        text(k * 8, 23, k == skill ? "^^^^^^  " : "        ");
    }
    text(0, 24, "BANE    UDE   /     HJEM   /    TID     ");
    num(5, 24, level + 1, 1);
    num(12, 24, out, 2);    num(15, 24, lv->total, 2);
    num(25, 24, saved, 2);  num(28, 24, lv->need, 2);
    num(36, 24, secs, 3);
    shown_skill = skill; shown_out = out; shown_saved = saved;
    reu(STASH, (u16)(buf + HUD_OFS), HUD_OFS, 0, HUD_LEN);
}

static void start_level(void)
{
    lv = &levels[level];
    reu(FETCH, (u16)buf, (u16)level * 8000, 1, 8000);
    reu(STASH, (u16)buf, 0, 0, 8000);
    memset(st, 0, sizeof st);
    out = saved = done = stopped = skill = paused = 0;
    tick = 0;
    secs = lv->secs;
    memcpy(have, lv->skills, NSKILL);
    while (skill < NSKILL - 1 && !have[skill]) ++skill;
    fire = key = 0;
    hud();
    hudflip = 0;
}

static void flip(void)
{
    u8 f = frames;
    while (frames == f) ;
    P8(0xDD00) = (P8(0xDD00) & 0xFC) | (back ? 0x01 : 0x02);
    back ^= 1;
    buf = (u8 *)(back ? BITMAP_B : BITMAP_A);
}

static void pause_frames(u8 n)
{
    u8 f;
    for (; n; --n) { f = frames; while (frames == f) ; }
}

/* vent på fyr eller en tast; testudgaven venter kun to sekunder */
static void wait_fire(void)
{
    fire = key = 0;
#ifdef AUTOTEST
    pause_frames(100);
#else
    while (!fire && !key) ;
    fire = key = 0;
#endif
}

static void message(const char *s)
{
    reu(FETCH, (u16)buf, 0, 0, 8000);
    text((u8)(40 - strlen(s)) / 2, 8, s);
    text(16, 11, "TRYK FYR");
    P8(0xD015) = 0;            /* sigtekornet væk fra teksten */
    flip();
    pause_frames(25);
    wait_fire();
    P8(0xD015) = 1;
}

static void title(const char *top, const char *a, const char *b)
{
    u8 i;
    memset(buf, 0, 8000);
    big((u8)(160 - strlen(top) * 12) / 2, 24, top, MOSS);
    text((u8)(40 - strlen(a)) / 2, 8, a);
    text((u8)(40 - strlen(b)) / 2, 10, b);
    for (i = 0; i < 8; ++i) draw(F_WALK1 + (i & 1), 0, 30 + i * 13, 120);
    draw(F_LAMP1, 0, 140, 112); draw(F_LAMP2, 0, 140, 120);
    text(16, 20, "TRYK FYR");
    P8(0xD015) = 0;
    flip();
    pause_frames(25);
    wait_fire();
    P8(0xD015) = 1;
}

#ifdef AUTOTEST
/* banens løsning: giv evnen til den første figur, der passer */
typedef struct { u8 level, skill, state, xmin, xmax, ymin, every; } Move;
static const Move moves[] = {
    { 0, SK_DIG,    S_WALK, 44, 52,  0, 0 },
    { 1, SK_BRIDGE, S_WALK, 57, 60,  0, 0 },
    { 2, SK_TUN,    S_WALK, 30, 60,  0, 0 },
    { 3, SK_LEAF,   S_FALL,  0, 159, 40, 1 },
    { 4, SK_STOP,   S_WALK, 90, 96,  0, 0 },
};
static u8 moved;
static u8 res[8], rs[8], ro[8];
static void autoplay(void)
{
    u8 i, m;
#ifdef NOMOVES
    return;
#endif
    for (m = 0; m < sizeof moves / sizeof moves[0]; ++m) {
        if (moves[m].level != level || (!moves[m].every && (moved & (1 << m)))) continue;
        for (i = 0; i < out; ++i)
            if (st[i] == moves[m].state && (moves[m].state != S_WALK || !lft[i]) &&
                cx[i] >= moves[m].xmin && cx[i] <= moves[m].xmax && cy[i] >= moves[m].ymin) {
                if (give(i, moves[m].skill)) { moved |= 1 << m; hudflip = 1; if (!moves[m].every) break; }
            }
    }
}
#endif

/* 1351-mus i port 1: positionen står i SID's POT-registre ($D419 X, $D41A Y),
   venstre knap er fyr-linjen på port 1 ($DC01 bit 4, lav når trykket).
   Uden mus driver registrene (målt på C64 Ultimate), så musen slås først til ved et klik. */
#ifdef MOUSEFAKE     /* test: musens tæller og knap styres fra RAM i stedet for SID og port 1 */
#define MOUSE_X   0xCF00
#define MOUSE_Y   0xCF01
#define MOUSE_BTN 0xCF02
#else
#define MOUSE_X   0xD419
#define MOUSE_Y   0xD41A
#define MOUSE_BTN 0xD41A /* ikke brugt, se mbtn */
#endif

static void mouse(void)
{
    static u8 mx, my, mfire, mon;
#ifdef MOUSEFAKE
    u8 b = P8(MOUSE_BTN) & 0x10;
#else
    u8 b = mbtn;
#endif
    u8 nx = P8(MOUSE_X), ny = P8(MOUSE_Y);
    signed char dx, dy;
    int x, y;
    if (!b && !mon) mon = 1;      /* første klik på port 1 slår musen til */
    if (!mon) {                   /* uden mus driver registrene, så der styres ikke */
        mx = nx;
        my = ny;
        mfire = 0;
        return;
    }
    dx = (signed char)(u8)(nx - mx);
    dy = (signed char)(u8)(ny - my);
    mx = nx;
    my = ny;
    if (dx > 6) dx = 6;
    if (dx < -6) dx = -6;
    if (dy > 6) dy = 6;
    if (dy < -6) dy = -6;
    x = curx + dx;
    y = cury + dy;
    if (x < 0) x = 0;
    if (x > 159) x = 159;
    if (y < 0) y = 0;
    if (y > 198) y = 198;
    curx = x;
    cury = y;
    if (!b && !mfire) fire = 1;   /* nyt tryk på knappen */
    mfire = !b;
}

static void input(void)
{
    u8 i, k = key;
    mouse();
    if (k) {
        key = 0;
        if (k <= NSKILL) skill = k - 1;
        else if (k == 6) paused ^= 1;
        else if (k == 8) {
            music_on ^= 1;
            if (!music_on) {            /* stop stemme 1 og 2 med det samme */
                P8(0xD404) = 0;
                P8(0xD40B) = 0;
            }
        }
        else start_level();
        hudflip = 1;
    }
    if (fire) {
        fire = 0;
        if (cury >= FIELD_H) {
            skill = curx / 32;
        } else {
            for (i = 0; i < MAXC; ++i)
                if ((u8)(curx - cx[i] + 2) < 8 && (u8)(cury - cy[i] + 3) < 14 && give(i, skill)) break;
        }
        hudflip = 1;
    }
}

static u8 frame_of(u8 i)
{
    switch (st[i]) {
    case S_FALL:   return leaf[i] ? F_LEAF : F_FALL;
    case S_STOP:   return F_STOP;
    case S_DIG:    return (cnt[i] & 2) ? F_DIG1 : F_DIG2;
    case S_TUN:    return going[i] ? F_WORK : F_WALK1 + (cx[i] & 1);
    case S_BRIDGE: return F_WORK;
    case S_SPLAT:  return F_SPLAT;
    default:       return F_WALK1 + (cx[i] & 1);
    }
}

static void play(void)
{
    u8 i, last, sec = 0;
    start_level();
#if defined(BENCH) && !defined(PACE)
    {
        u8 n;
        for (n = 0; n < MAXC; ++n) {
            st[n] = S_WALK; cx[n] = 8 + n * 7; cy[n] = 112; lft[n] = n & 1; leaf[n] = 0;
        }
        out = MAXC;
    }
#endif
    last = frames;
    for (;;) {
        /* højst 12,5 trin i sekundet på PAL, 12 på NTSC */
#ifdef BENCH
        {
            static u16 total; static u8 runs;
#ifdef PACE              /* mål med fartloftet slået til */
            while ((u8)(frames - last) < step_frames) ;
#endif
            total += (u8)(frames - last);
            last = frames;
            if (++runs == 101) {
                reu(FETCH, (u16)buf, 0, 0, 8000);
                text(6, 8, "100 TRIN I      BILLEDER");
                num(17, 8, total, 5);
                flip();
                for (;;) ;
            }
        }
#else
        while ((u8)(frames - last) < step_frames) ;
        last = frames;
#endif

        reu(FETCH, (u16)buf, 0, 0, 8000);      /* ren bane fra REU */
        input();
#ifdef AUTOTEST
        autoplay();
#endif
        if (!paused) {
            if (out < lv->total && tick >= 12 && (u8)(tick - 12) % 24 == 0) {
                st[out] = S_FALL; cx[out] = lv->ex; cy[out] = lv->ey + 6;
                lft[out] = fall[out] = leaf[out] = 0;
                ++out; hudflip = 1;
            }
            for (i = 0; i < out; ++i)
                if (st[i]) {
                    u8 s = saved, d = done;
                    step(i);
                    if (s != saved || d != done) hudflip = 1;
                }
            ++tick;
            if (++sec == 12) { sec = 0; if (secs) --secs; timeflip = 1; }
        }
        if (hudflip) {
            hud_update();
            hudflip = 0;
        }
        if (timeflip) {          /* kun tiden: tre tegn, ikke hele bundlinjen */
            num(36, 24, secs, 3);
            reu(STASH, (u16)(buf + 24 * 320 + 36 * 8), 24 * 320 + 36 * 8, 0, 24);
            timeflip = 0;
        }
        draw(F_STUMP1, 0, lv->ex, lv->ey);      draw(F_STUMP2, 0, lv->ex, lv->ey + 8);
        draw(F_LAMP1, 0, lv->gx, lv->gy);       draw(F_LAMP2, 0, lv->gx, lv->gy + 8);
        for (i = 0; i < out; ++i)
            if (st[i]) draw(frame_of(i), lft[i], cx[i], cy[i]);
#ifdef DEBUG
        for (i = 0; i < 8; ++i) {
            text(0, i, "S  X    Y    L  G  M ");
            num(1, i, st[i], 1); num(4, i, cx[i], 3); num(9, i, cy[i], 3);
            num(14, i, lft[i], 1); num(17, i, going[i], 2); num(21, i, moved, 2);
        }
#endif
        flip();

        if ((out == lv->total && (u8)(done + stopped) == out) || !secs) return;
    }
}

static void video_init(void)
{
    u16 i;
    memset((void *)SCREEN_A, 0x9D, 1000);
    memset((void *)SCREEN_B, 0x9D, 1000);
    memset((void *)0xD800, 0x0F, 1000);
    memset((void *)BITMAP_A, 0, 8000);
    memset((void *)BITMAP_B, 0, 8000);
    /* sigtekorn: sprite 0, data i begge VIC-banker */
    memset((void *)0x4800, 0, 64);
    for (i = 0; i < 21; ++i) if (i < 8 || i > 12) P8(0x4800 + i * 3 + 1) = 0x10;
    P8(0x4800 + 10 * 3) = 0xF8; P8(0x4800 + 10 * 3 + 2) = 0x3E;
    memcpy((void *)0x8800, (void *)0x4800, 64);
    P8(SCREEN_A + 0x3F8) = 0x20;
    P8(SCREEN_B + 0x3F8) = 0x20;
    P8(0xD027) = 1; P8(0xD015) = 1; P8(0xD017) = 0; P8(0xD01D) = 0; P8(0xD01C) = 0;
    P8(0xD020) = 0; P8(0xD021) = 0;
    P8(0xDD00) = (P8(0xDD00) & 0xFC) | 0x02;   /* vis A */
    P8(0xD011) = 0x3B; P8(0xD016) = 0x18; P8(0xD018) = 0x08;
    back = 1;
    buf = (u8 *)BITMAP_B;
}

int main(void)
{
    u16 i;
    u8 c;
    if (!reu_ok()) {
        clrscr();
        cputs("MOSEFOLKET KRAEVER EN REU\r\nPAA MINDST 512 KB.\r\n");
        for (;;) ;
    }
    clrscr();
    cputs("MOSEFOLKET GOER KLAR...\r\n");
    for (i = 0; i < 200; ++i) { rowofs[i] = (i >> 3) * 320 + (i & 7); rowlo[i] = (u8)rowofs[i]; rowhi[i] = rowofs[i] >> 8; }
    i = 0;
    do {
        c = 0;
        if (!(i & 0xC0)) c |= 0xC0;
        if (!(i & 0x30)) c |= 0x30;
        if (!(i & 0x0C)) c |= 0x0C;
        if (!(i & 0x03)) c |= 0x03;
        masktab[i] = c;
    } while (++i < 256);
    make_shapes();
    make_table();

    buf = (u8 *)BITMAP_B;
    build_levels();

    if (!P8(0x02A6)) {              /* KERNAL: 0 = NTSC, 60 billeder i sekundet */
        step_frames = 5;
        note_len = 11;
    }

    __asm__("sei");
    P8(0x01) = 0x35;                /* kun I/O: BASIC og KERNAL væk */
    video_init();
    irq_install();
#ifdef SCREEN                  /* kun til test: vis én skærm og bliv der */
    start_level();
    if (SCREEN == 1) message("GODT GAAET!");
    else if (SCREEN == 2) message("PROEV IGEN");
    else title("HJEMME", "ALLE BANER ER KLARET", "TAK FOR HJAELPEN");
    for (;;) ;
#endif
#ifndef BENCH
    title("MOSEFOLKET", "FOER MOSEFOLKET HJEM TIL LYGTEN", "JOYSTICK PORT 2 ELLER MUS PORT 1");
#endif
#ifdef START
    level = START;
#endif

    for (;;) {
        play();
        if (saved >= lv->need) {
            sfx = FX_WIN;
            message("GODT GAAET!");
#ifdef AUTOTEST
            res[level] = 'J'; rs[level] = saved; ro[level] = out;
#endif
            ++level;
        } else {
            message("PROEV IGEN");
#ifdef AUTOTEST
            res[level] = 'N'; rs[level] = saved; ro[level] = out;
            ++level;
#endif
        }
        if (level == NLEVEL) {
#ifdef AUTOTEST
            reu(FETCH, (u16)buf, 0, 0, 8000);
            {
                u8 n;
                for (n = 0; n < NLEVEL; ++n) {
                    text(8, 3 + n, "BANE    HJEM    UDE     VUNDET");
                    num(13, 3 + n, n + 1, 2); num(21, 3 + n, rs[n], 2); num(28, 3 + n, ro[n], 2);
                    chr(39, 3 + n, (char)res[n]);
                }
            }
            flip();
            for (;;) ;
#else
            title("HJEMME", "ALLE BANER ER KLARET", "TAK FOR HJAELPEN");
            level = 0;
#endif
        }
    }
}
