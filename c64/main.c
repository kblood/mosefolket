/* Mosefolket på C64. Reglerne er de samme som på pc (../rules, oversat til 6502, se rs/); her er skærm, mus og lyd.
   Kræver en REU på mindst 512 KB: den flytter banens jord op på skærmen i hvert trin. */
#include <stdint.h>
#include <string.h>
#include <stdio.h>

typedef uint8_t u8;
typedef uint16_t u16;

/* menuerne bruges sjældent og ligger i blokken ved $9000 (link.ld) */
#define UP __attribute__((section(".high.text"), noinline))
#include "assets.h"
#include "texts.h"

#define P8(a) (*(volatile u8 *)(a))
#define P16(a) (*(volatile u16 *)(a))

/* ---------- reglerne (rs/src/lib.rs) ---------- */
typedef struct { u8 state, x, y, left, count, going, leaf; } Figure;
enum { S_NONE, S_WALK, S_FALL, S_STOP, S_DIG, S_TUNNEL, S_BRIDGE, S_SPLAT, S_CLIMB, S_PLANK, S_STAIRS, S_SLANT, S_WALL,
       S_BLAST, S_JUMP, S_BALLOON };
#define HAPPENED_SKILL 1
#define HAPPENED_HOME 2
#define HAPPENED_SPLAT 4
#define HAPPENED_BLAST 8

void r_reset(u8 level);
void r_step(void);
u8 r_give(u8 i, u8 skill);
void r_autoplay(void);
const u8 *r_ground(void);
void r_figure(u8 i, Figure *out);
u8 r_out(void), r_saved(void), r_total(void), r_need(void), r_over(void), r_won(void), r_happened(void);
u16 r_secs(void);
u8 r_entrance_x(void), r_entrance_y(void), r_goal_x(void), r_goal_y(void);
u8 r_slot_skill(u8 k), r_slot_given(u8 k), r_have(u8 skill);
u8 r_levels(void);

/* ---------- irq.s og sound.s ---------- */
extern volatile u8 frames, pr_in, pr_out, pr_kind[8], pr_x[8], pr_xh[8], pr_y[8], mouse_y;
extern volatile u16 mouse_x;
extern u8 *volatile bsrc;
extern u8 *volatile bdst;
extern volatile u8 bofs, sfx, music_on, want_tune, ntsc;
extern u8 masktab[256];    /* i $C800, se link.ld */
void irq_install(void);
void blit(void);

enum { FX_NONE, FX_SKILL, FX_HOME, FX_SPLAT, FX_WIN };

/* tryk, som pointer.s nummererer dem: 1 venstre, 2 højre, ellers 8 * linje + plads + 3 */
enum {
    P_LEFT = 1, P_RIGHT = 2, P_RETURN = 4, P_CRSR = 5, P_3 = 11, P_4 = 14, P_E = 17, P_5 = 19, P_R = 20, P_6 = 22, P_7 = 27,
    P_DOWN = 10, P_H = 32, P_M = 39, P_L = 45, P_8 = 30, P_1 = 59, P_2 = 62, P_SPACE = 63, P_Q = 65, P_STOP = 66,
};

/* ---------- skærm ---------- */
#define SCREEN_A 0xCC00
#define BITMAP_A 0xE000
#define SCREEN_B 0x8C00
#define BITMAP_B 0xA000
#define SPRITE_A 0xCBC0
#define SPRITE_B 0x8BC0
#define FIELD_H 176
#define GROUND (22 * 320)

#define DIRT 1
#define MOSS 2
#define LIGHT 3

static u8 *buf;            /* bitmappen der tegnes i (skjult) */
static u8 back;            /* 0 = A skjult, 1 = B skjult */
#define rowofs ((u16 *)0xC900)    /* 200 linjer, i den fri RAM efter masktab */

static void reu(u8 cmd, const u8 *c64, u16 addr, u16 len)
{
    P16(0xDF02) = (u16)c64;
    P16(0xDF04) = addr;
    P8(0xDF06) = 0;
    P16(0xDF07) = len;
    P8(0xDF0A) = 0;
    __asm__ volatile("" ::: "memory");   /* oversætteren må ikke flytte skrivninger forbi overførslen */
    P8(0xDF01) = cmd;
    __asm__ volatile("" ::: "memory");
}
#define STASH 0x90 /* C64 -> REU */
#define FETCH 0x91 /* REU -> C64 */

/* mindst 512 KB: bank 0 og bank 4 skal kunne holde hver sin værdi */
static u8 reu_ok(void)
{
    static volatile u8 v;
    u8 bank;
    P8(0xDF02) = 0x55; if (P8(0xDF02) != 0x55) return 0;
    P8(0xDF02) = 0xAA; if (P8(0xDF02) != 0xAA) return 0;
    for (bank = 0; bank <= 4; bank += 4) {
        v = bank + 0x11;
        P16(0xDF02) = (u16)&v; P16(0xDF04) = 0xFFF0; P8(0xDF06) = bank; P16(0xDF07) = 1; P8(0xDF0A) = 0; P8(0xDF01) = STASH;
    }
    for (bank = 0; bank <= 4; bank += 4) {
        v = 0;
        P16(0xDF02) = (u16)&v; P16(0xDF04) = 0xFFF0; P8(0xDF06) = bank; P16(0xDF07) = 1; P8(0xDF0A) = 0; P8(0xDF01) = FETCH;
        if (v != bank + 0x11) return 0;
    }
    return 1;
}

/* som memset, men med et 8-bit indeks: cirka tre gange hurtigere end bibliotekets */
__attribute__((noinline)) static void fill_bytes(u8 *p, u8 v, u16 n)
{
    u8 i, pages = (u8)(n >> 8);
    for (; pages; --pages, p += 256) {
        i = 0;
        do p[i] = v; while (++i);
    }
    for (i = (u8)n; i; ) p[--i] = v;
}

static void pset(u16 x, u8 y, u8 c)
{
    u8 *p;
    u8 sh;
    if (x >= 160 || y >= 200) return;
    p = buf + rowofs[y] + ((x & 0xFC) << 1);
    sh = (u8)((3 - (x & 3)) << 1);
    *p = (u8)((*p & ~(3 << sh)) | (c << sh));
}

/* ---------- tekst ---------- */
static u16 glyph(char c)
{
    static const u16 alpha[26] = {
        025755, 065656, 034443, 065556, 074647, 074644, 034553, 055755, 072227, 011152,
        055655, 044447, 057755, 065555, 025552, 065644, 025563, 065655, 034216, 072222,
        055557, 055552, 055775, 055255, 055222, 071247 };
    static const u16 digit[10] = { 075557, 026227, 061247, 061216, 055711, 074616, 034657, 071222, 075757, 075711 };
    if (c >= 'A' && c <= 'Z') return alpha[c - 'A'];
    if (c >= '0' && c <= '9') return digit[c - '0'];
    switch (c) {
    case '{': return 036767;   /* Æ */
    case '|': return 035756;   /* Ø */
    case '}': return 020275;   /* Å */
    case ':': return 002020;
    case '.': return 000002;
    case '?': return 061202;
    case '+': return 002720;
    case '(': return 024442;
    case ')': return 021112;
    case '/': return 011244;
    case '-': return 000700;
    case '!': return 022202;
    case '<': return 012421;
    case '>': return 042124;
    case ',': return 000024;
    }
    return 0;
}

/* teksterne ligger i REU (irq.s lægger dem derop); én linje ad gangen hentes ned i `line` */
static u8 lang;
static char line[40];

static const char *tx(u16 id)
{
    static u16 offset;
    reu(FETCH, (u8 *)&offset, TEXT_BASE + ((lang ? T_COUNT : 0) + id) * 2, 2);
    reu(FETCH, (u8 *)line, TEXT_BASE + offset, sizeof line);
    return line;
}

/* et tegn fylder en celle; punkterne har farveværdi 3 */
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

static void text(u8 col, u8 row, const char *s)
{
    while (*s) chr(col++, row, *s++);
}

static void centred(u8 row, const char *s)
{
    text((u8)(40 - strlen(s)) / 2, row, s);
}

static void num(u8 col, u8 row, u16 n, u8 digits)
{
    while (digits) { --digits; chr((u8)(col + digits), row, (char)('0' + n % 10)); n /= 10; }
}

static char joined[41];
static u8 length;

static void add(const char *s)
{
    while (*s && length < 40) joined[length++] = *s++;
    joined[length] = 0;
}

static void add_number(u16 n, u8 digits)
{
    u8 i;
    for (i = digits; i; --i) { joined[length + i - 1] = (char)('0' + n % 10); n /= 10; }
    length += digits;
    joined[length] = 0;
}

/* 3 x 5 punkter, forstørret */
static void letter(u16 x, u8 y, char c, u8 w, u8 h, u8 colour)
{
    u16 g = glyph(c);
    u8 r, k, i, j;
    for (r = 0; r < 5; ++r)
        for (k = 0; k < 3; ++k)
            if (g & (0x4000 >> (r * 3 + k)))
                for (j = 0; j < h; ++j)
                    for (i = 0; i < w; ++i) pset(x + k * w + i, (u8)(y + r * h + j), colour);
}

/* ---------- figurer ---------- */
/* de forskudte tegninger: [tegning][retning][forskydning][16], i den fri RAM ved $C000 */
#define shapes (*(u8 (*)[16][2][4][16])0xC000)

static void make_shapes(void)
{
    u8 f, d, s, r, i, c;
    u16 w;
    const char *a;
    for (f = 0; f < 16; ++f) {
        reu(FETCH, (u8 *)line, ART_AT + f * 32, 32);
        for (d = 0; d < 2; ++d)
            for (s = 0; s < 4; ++s)
                for (r = 0; r < 8; ++r) {
                    a = line + r * 4;
                    w = 0;
                    for (i = 0; i < 4; ++i) {
                        c = a[d ? 3 - i : i];
                        c = c == 'g' ? MOSS : c == 'b' ? DIRT : (c == 'e' || c == 'r') ? LIGHT : 0;
                        w = (u16)(w << 2) | c;
                    }
                    w = (u16)(w << 8) >> (s << 1);
                    shapes[f][d][s][r << 1] = (u8)(w >> 8);
                    shapes[f][d][s][(r << 1) + 1] = (u8)w;
                }
    }
}

static void draw(u8 frame, u8 left, u8 x, u8 y)
{
    if (y > FIELD_H - 8 || x > 156) return;
    bsrc = &shapes[frame][left][x & 3][0];
    bdst = buf + rowofs[y & 0xF8] + ((u16)(x & 0xFC) << 1);
    bofs = y & 7;
    blit();
}

/* ---------- tilstand ---------- */
#define PER_RATING 10
static const u8 rating_colour[4] = { 13, 7, 8, 10 };
static u8 done[40];

static u8 level, slot, paused;
static u8 status_dirty, bar_dirty, time_dirty;     /* hvor mange af de to skærme, der mangler at få det nye */
static u8 step_frames = 4;
static u8 time_col;                                /* hvor sekunderne står i statuslinjen */

static u8 count(u8 k)
{
    return r_slot_given(k) ? r_have(r_slot_skill(k)) : 0;
}

/* farverne i en celle: screen-RAM i begge skærme og farve-RAM */
static void colour_cells(u8 col, u8 row, u8 width, u8 rows, u8 screen, u8 third)
{
    u16 o = (u16)row * 40 + col;
    for (; rows; --rows, o += 40) {
        fill_bytes((u8 *)SCREEN_A + o, screen, width);
        fill_bytes((u8 *)SCREEN_B + o, screen, width);
        fill_bytes((u8 *)0xD800 + o, third, width);
    }
}

static void draw_status(void)
{
    u8 i;
    for (i = 0; i < 40; ++i) chr(i, 22, ' ');
    length = 0;
    add(tx(T_SKILLS + r_slot_skill(slot)));
    while (length < 8) add(" ");
    add(tx(T_OUT)); add(" "); add_number(r_out(), 2); add("/"); add_number(r_total(), 2); add(" ");
    add(tx(T_HOME)); add(" "); add_number(r_saved(), 2); add("/"); add_number(r_need(), 2); add(" ");
    add(tx(T_TIME)); add(" ");
    time_col = length;
    add_number(r_secs(), 3);
    text(0, 22, joined);
}

static void draw_icon(u8 c, u8 col, u8 row);

static void draw_bar(void)
{
    u8 k, line_no, n, c;
    fill_bytes(buf + 23 * 320, 0, 2 * 320);
    for (k = 0; k < 8; ++k) {
        if (!r_slot_given(k)) {
            colour_cells((u8)(k * 4), 23, 4, 2, 0x9D, 15);
            continue;
        }
        n = count(k);
        if (k == slot) colour_cells((u8)(k * 4), 23, 4, 2, 0x87, 1);
        else if (!n) colour_cells((u8)(k * 4), 23, 4, 2, 0xBB, 11);
        else colour_cells((u8)(k * 4), 23, 4, 2, 0x9D, 15);
        c = r_slot_skill(k);
        draw_icon(c, (u8)(k * 4), 23);
        if (n > 9) num((u8)(k * 4 + 2), 24, n, 2);
        else num((u8)(k * 4 + 2), 24, n, 1);
    }
    /* knapperne: fyldt med værdi 1 (mørkegrå, gul når der er pause), tegnet med værdi 3 */
    colour_cells(32, 23, 3, 2, paused ? 0x70 : 0xB0, paused ? 0 : 1);
    colour_cells(35, 23, 5, 2, 0xB0, 1);
    fill_bytes(buf + 23 * 320 + 32 * 8, 0x55, 8 * 8);
    fill_bytes(buf + 24 * 320 + 32 * 8, 0x55, 8 * 8);
    for (line_no = 188; line_no < 196; ++line_no) { pset(131, line_no, LIGHT); pset(134, line_no, LIGHT); }
    letter(144 - 1, 189, 'R', 1, 1, LIGHT);
    letter(153, 189, 'B', 1, 1, LIGHT);
}

static void dirty_all(void)
{
    status_dirty = bar_dirty = 2;
}

static void flip(void)
{
    u8 f = frames;
    while (frames == f) ;
    P8(0xDD00) = (P8(0xDD00) & 0xFC) | (back ? 0x01 : 0x00);
    back ^= 1;
    buf = (u8 *)(back ? BITMAP_B : BITMAP_A);
}

static void wait_frames(u8 n)
{
    u8 f;
    for (; n; --n) { f = frames; while (frames == f) ; }
}

/* næste tryk og hvor markøren var; 0 hvis der ikke er flere */
static u16 at_x;
static u8 at_y;

static u8 next_press(void)
{
    u8 i = pr_out, k;
    if (i == pr_in) return 0;
    k = pr_kind[i];
    at_x = pr_x[i] | ((u16)pr_xh[i] << 8);
    at_y = pr_y[i];
    pr_out = (i + 1) & 7;
    if (k == P_M) music_on ^= 1;
    return k;
}

static void forget_presses(void)
{
    pr_out = pr_in;
}

/* figuren under (x, y) i billedets punkter, regnet som på pc */
static u8 under(u8 i, u16 x, u8 y)
{
    Figure f;
    r_figure(i, &f);
    return f.state != S_NONE && (u16)((x >> 1) - f.x + 2) < 8 && (u8)(y - f.y + 3) < 14;
}

static void draw_field(void)
{
    Figure f;
    u8 i, frame, step, beat, x, y, t;
    reu(STASH, r_ground(), 0, GROUND);
    reu(FETCH, buf, 0, GROUND);
    x = r_entrance_x(); y = r_entrance_y();
    draw(F_STUMP1, 0, x, y); draw(F_STUMP2, 0, x, (u8)(y + 8));
    x = r_goal_x(); y = r_goal_y();
    draw(F_LAMP1, 0, x, y); draw(F_LAMP2, 0, x, (u8)(y + 8));
    for (i = 0; i < r_out(); ++i) {
        r_figure(i, &f);
        step = f.x & 1;
        beat = (f.count >> 1) & 1;
        switch (f.state) {
        case S_NONE: continue;
        case S_FALL: frame = f.leaf ? F_LEAF : F_FALL; break;
        case S_BALLOON: frame = F_FALL; break;
        case S_STOP: case S_BLAST: frame = F_STOP; break;
        case S_DIG: case S_SLANT: frame = F_DIG1 + beat; break;
        case S_TUNNEL: frame = f.going ? F_WORK : F_WALK1 + step; break;
        case S_BRIDGE: case S_PLANK: case S_STAIRS: case S_WALL: frame = F_WORK; break;
        case S_SPLAT: frame = F_SPLAT; break;
        case S_CLIMB: frame = F_CLIMB1 + ((f.y >> 1) & 1); break;
        case S_JUMP: frame = F_JUMP; break;
        default: frame = F_WALK1 + step; break;
        }
        draw(frame, f.left, f.x, f.y);
        if (f.state == S_BALLOON && f.y >= 10) {
            x = (u8)(f.x + 2); y = (u8)(f.y - 10);
            for (t = 0; t < 5; ++t) {
                if (t && t < 4) pset((u16)x - 3, (u8)(y + t), LIGHT);
                if (t && t < 4) pset((u16)x + 2, (u8)(y + t), LIGHT);
                if (t == 0 || t == 4) { pset((u16)x - 2, (u8)(y + t), LIGHT); pset((u16)x - 1, (u8)(y + t), LIGHT);
                                        pset(x, (u8)(y + t), LIGHT); pset((u16)x + 1, (u8)(y + t), LIGHT); }
            }
            for (t = 5; t < 10; ++t) pset((u16)x - 1, (u8)(y + t), DIRT);
        }
        if (f.state == S_BLAST && f.y >= 7) letter(f.x, (u8)(f.y - 7), (char)('0' + (f.count + 11) / 12), 1, 1, LIGHT);
    }
}

/* hjørner om den figur, et klik vil ramme */
static void draw_marker(void)
{
    Figure f;
    u8 i, n;
    u16 x = mouse_x;
    u8 y = mouse_y;
    if (y >= FIELD_H || !count(slot)) return;
    n = r_out();
    for (i = 0; i < n; ++i)
        if (under(i, x, y)) {
            r_figure(i, &f);
            pset((u16)f.x - 1, (u8)(f.y - 2), LIGHT); pset((u16)f.x + 4, (u8)(f.y - 2), LIGHT);
            pset((u16)f.x - 1, (u8)(f.y + 9), LIGHT); pset((u16)f.x + 4, (u8)(f.y + 9), LIGHT);
            pset((u16)f.x - 1, (u8)(f.y - 1), LIGHT); pset((u16)f.x + 4, (u8)(f.y - 1), LIGHT);
            return;
        }
}

static void start_level(void)
{
    u8 k;
    r_reset(level);
    want_tune = 1 + level / PER_RATING;
    slot = 0;
    for (k = 0; k < 8; ++k)
        if (count(k)) { slot = k; break; }
    paused = 0;
    dirty_all();
    time_dirty = 0;
    forget_presses();
}

/* ---------- titel og banevalg ---------- */

/* tekst på en fyldt kasse (to linjer høj): teksten har farve-RAM, kassen screen-RAM. `key` står til højre */
static void box_char(u8 col, u8 row, char ch)
{
    u16 g = glyph(ch);
    u8 bits, b, k;
    u8 *p = buf + (u16)row * 320 + (u16)col * 8;
    for (k = 9; k >= 5; --k) {
        bits = (u8)g & 7; g >>= 3;
        b = 0x55;
        if (bits & 4) b |= 0xC0;
        if (bits & 2) b |= 0x30;
        if (bits & 1) b |= 0x0C;
        p[k < 8 ? k : 320 + k - 8] = b;
    }
}

static void box_colour(u8 col, u8 row, u8 width, u8 fill, u8 ink)
{
    colour_cells(col, row, width, 2, (u8)(fill << 4 | 0x0D), ink);
}

static void box(u8 col, u8 row, u8 width, const char *s, u8 fill, u8 ink)
{
    u8 i, n = (u8)strlen(s);
    u8 *p = buf + (u16)row * 320 + (u16)col * 8;
    box_colour(col, row, width, fill, ink);
    fill_bytes(p, 0x55, (u16)width * 8);
    fill_bytes(p + 320, 0x55, (u16)width * 8);
    col += (u8)(width - n) / 2;
    for (i = 0; i < n; ++i) box_char((u8)(col + i), row, s[i]);
}

/* ikonet for en evne, 2 x 2 celler */
static void draw_icon(u8 c, u8 col, u8 row)
{
    u8 y;
    u8 *p;
    reu(FETCH, (u8 *)line, ICONS_AT + c * 32, 32);
    p = buf + (u16)row * 320 + (u16)col * 8;
    for (y = 0; y < 8; ++y, ++p) {
        p[0] = line[y << 1];
        p[8] = line[(y << 1) + 1];
        p[320] = line[16 + (y << 1)];
        p[328] = line[17 + (y << 1)];
    }
}

/* ---------- hjælpen ---------- */
enum { SKILL_PAGE = 3, NSKILL = 16 };
static u8 help_page, help_skill;

/* ikonet på evnesiden under (x, y), eller 0xFF */
static u8 icon_at(u16 x, u8 y)
{
    u8 k;
    if (x < 32 || x >= 288 || y < 24 || y >= 64 || (y >= 40 && y < 48)) return 0xFF;
    k = (u8)((x - 32) >> 5);
    return y >= 48 ? k + 8 : k;
}

UP static void help_screen(void)
{
    u8 i, k, row;
    colour_cells(0, 0, 40, 25, 0x9D, 15);
    fill_bytes(buf, 0, 8000);
    for (i = 0; i < 4; ++i)
        box((u8)(i * 10), 0, 10, tx(T_TABS + i), i == help_page ? 1 : 11, i == help_page ? 0 : 1);
    if (help_page == SKILL_PAGE) {
        for (i = 0; i < NSKILL; ++i) {
            row = i < 8 ? 3 : 6;
            draw_icon(i, (u8)(5 + (i & 7) * 4), row);
            if (i == help_skill) {       /* farverne fra feltlinjen og en streg under */
                colour_cells((u8)(4 + (i & 7) * 4), row, 4, 2, 0x87, 1);
                colour_cells((u8)(4 + (i & 7) * 4), (u8)(row + 2), 4, 1, 0x9D, 1);
                for (k = 0; k < 4; ++k) buf[(u16)(row + 2) * 320 + (u16)(4 + (i & 7) * 4 + k) * 8 + 1] = 0xFF;
            }
        }
        colour_cells(0, 10, 40, 1, 0x9D, 7);
        centred(10, tx(T_SKILLS + help_skill));
        colour_cells(0, 12, 40, 4, 0x9D, 1);
        for (i = 0; i < ABOUT_LINES; ++i) centred((u8)(12 + i), tx(T_ABOUT + help_skill * ABOUT_LINES + i));
        colour_cells(0, 19, 40, 1, 0x9D, 12);
        centred(19, tx(T_SKILL_HINT));
    } else {
        for (i = 0; i < PAGE_LINES; ++i) text(1, (u8)(3 + i), tx(T_PAGES + help_page * PAGE_LINES + i));
    }
    box(15, 23, 10, tx(T_BACK), 11, 1);
    flip();
}

/* vender tilbage, når hjælpen lukkes */
UP static void help(void)
{
    u8 k, i, shown;
#ifdef AUTOTEST
    return;     /* udgaven, der spiller selv, åbner ingen menuer, og har ikke plads til dem sammen med løsningerne */
#endif
    help_page = 0;
    help_screen();
    forget_presses();
    shown = icon_at(mouse_x, mouse_y);
    for (;;) {
        /* på evnesiden viser en markør, der flytter sig hen over et ikon, den evne */
        i = help_page == SKILL_PAGE ? icon_at(mouse_x, mouse_y) : 0xFF;
        if (i != shown) {
            shown = i;
            if (i != 0xFF && i != help_skill) { help_skill = i; help_screen(); }
        }
        k = next_press();
        if (!k) continue;
        if (k == P_LEFT) {
            if (at_y < 16) help_page = (u8)(at_x / 80);
            else if (at_y >= 184 && at_x >= 120 && at_x < 200) return;
            else if (help_page == SKILL_PAGE && icon_at(at_x, at_y) != 0xFF) help_skill = icon_at(at_x, at_y);
            else continue;
        }
        else if (k == P_Q) help_page = (help_page + 3) & 3;
        else if (k == P_E) help_page = (help_page + 1) & 3;
        else if (k == P_CRSR) {
            if (help_page == SKILL_PAGE) help_skill = (help_skill + 1) & 15;
            else help_page = (help_page + 1) & 3;
        }
        else if (k == P_DOWN && help_page == SKILL_PAGE) help_skill = (help_skill + 8) & 15;
        else if (k == P_L) lang ^= 1;
        else if (k == P_RETURN || k == P_STOP || k == P_RIGHT || k == P_SPACE || k == P_H) return;
        else continue;
        help_screen();
    }
}

/* ---------- titel og banevalg ---------- */
static void menu_screen(void)
{
    static const char word[] = "MOSEFOLKET";
    char digits[3];
    u8 i, rating = level / PER_RATING, n = level % PER_RATING;
    colour_cells(0, 0, 40, 25, 0x9D, 15);
    fill_bytes(buf, 0, 8000);
    for (i = 0; i < 10; ++i) letter((u16)(22 + i * 12), 14, word[i], 3, 4, MOSS);
    centred(5, tx(T_SUBTITLE));
    for (i = 0; i < 4; ++i)
        box((u8)(4 + i * 8), 7, 7, tx(T_RATINGS + i), i == rating ? rating_colour[i] : 11, i == rating ? 0 : 1);
    for (i = 0; i < PER_RATING; ++i) {
        digits[0] = (char)('0' + (i + 1) % 10); digits[1] = 0;
        if (i == 9) { digits[0] = '1'; digits[1] = '0'; digits[2] = 0; }
        box((u8)(5 + i * 3), 11, 2, digits, i == n ? 1 : done[rating * PER_RATING + i] ? 9 : 11, i == n ? 0 : 15);
    }
    centred(14, tx(T_LEVELS + level));
    r_reset(level);
    length = 0;
    add(tx(T_RESCUE)); add(" "); add_number(r_need(), r_need() > 9 ? 2 : 1); add(" ");
    add(tx(T_OF)); add(" "); add_number(r_total(), r_total() > 9 ? 2 : 1);
    centred(15, joined);
    centred(17, tx(T_BEGIN));
    for (i = 0; i < 8; ++i) draw(F_WALK1 + (i & 1), 0, (u8)(46 + i * 9), 160);
    draw(F_LAMP1, 0, 122, 152);
    draw(F_LAMP2, 0, 122, 160);
    box(3, 23, 11, tx(music_on ? T_MUSIC_ON : T_MUSIC_OFF), 11, 1);
    box(15, 23, 11, tx(T_LANGUAGE), 11, 1);
    box(27, 23, 11, tx(T_HELP), 11, 1);
    flip();
}

/* vælg bane; vender tilbage, når den skal spilles */
static void menu(void)
{
    u8 k, i, n = r_levels();
    want_tune = 0;
    menu_screen();
    forget_presses();
#ifdef AUTOTEST
    wait_frames(100);
    return;
#endif
    for (;;) {
        k = next_press();
        if (!k) continue;
        if (k == P_LEFT) {
            if (at_y >= 56 && at_y < 72 && at_x >= 32 && at_x < 288)
                level = (u8)((at_x - 32) / 64) * PER_RATING + level % PER_RATING;
            else if (at_y >= 88 && at_y < 104 && at_x >= 40 && at_x < 280) {
                i = (u8)((at_x - 40) / 24);
                if (i == level % PER_RATING) return;       /* et klik på den valgte begynder den */
                level = level / PER_RATING * PER_RATING + i;
            } else if (at_y >= 184) {
                if (at_x >= 24 && at_x < 112) music_on ^= 1;
                else if (at_x >= 120 && at_x < 208) lang ^= 1;
                else if (at_x >= 216 && at_x < 304) help();
                else continue;
            } else
                return;
        }
        else if (k == P_Q) level = level ? level - 1 : n - 1;
        else if (k == P_E || k == P_CRSR) level = (u8)(level + 1) % n;
        else if (k == P_1) level = level % PER_RATING;
        else if (k == P_2) level = PER_RATING + level % PER_RATING;
        else if (k == P_3) level = 2 * PER_RATING + level % PER_RATING;
        else if (k == P_4) level = 3 * PER_RATING + level % PER_RATING;
        else if (k == P_RETURN) return;
        else if (k == P_L) lang ^= 1;
        else if (k == P_H) help();
        else if (k != P_M) continue;
        menu_screen();
    }
}

/* ---------- pausemenuen ---------- */
enum { RESUME, RESTART, TO_LEVELS };
enum { ITEMS = 6 };
static u8 item;

UP static u8 pause_at(u16 x, u8 y)
{
    u8 k;
    if (x < 64 || x >= 256 || y < 32 || y >= 176) return 0xFF;
    k = (u8)(y - 32) / 24;
    return (u8)(y - 32 - k * 24) < 16 ? k : 0xFF;
}

static void item_colour(u8 k, u8 lit)
{
    u8 row = (u8)(4 + k * 3);
    box_colour(8, row, 24, lit ? 1 : 11, lit ? 0 : 1);
    if (!lit) box_colour(30, row, 1, 11, 12);
}

static void highlight(u8 k)
{
    item_colour(item, 0);
    item = k;
    item_colour(item, 1);
}

static void pause_screen(void)
{
    static const u16 labels[ITEMS] = { T_RESUME, T_RESTART, T_PAUSE_MUSIC_ON, T_PAUSE_LANGUAGE, T_PAUSE_HELP, T_LEVELS_BUTTON };
    static const char keys[ITEMS] = { ' ', 'R', 'M', 'L', 'H', ' ' };
    u8 k, row;
    u8 *p;
    colour_cells(0, 0, 40, 22, 0x9D, 15);
    draw_field();
    for (row = 1; row < 22; ++row) fill_bytes(buf + (u16)row * 320 + 7 * 8, 0, 26 * 8);
    /* rammen: øverste og nederste linje og de yderste punkter i siderne */
    for (k = 7; k < 33; ++k) buf[320 + k * 8] = buf[21 * 320 + k * 8 + 7] = 0xFF;
    for (row = 1; row < 22; ++row) {
        p = buf + (u16)row * 320;
        for (k = 0; k < 8; ++k) { p[7 * 8 + k] |= 0xC0; p[32 * 8 + k] |= 0x03; }
    }
    colour_cells(8, 2, 24, 1, 0x9D, 7);
    centred(2, tx(T_PAUSED));
    for (k = 0; k < ITEMS; ++k) {
        row = (u8)(4 + k * 3);
        box(8, row, 24, tx(k == 2 && !music_on ? T_PAUSE_MUSIC_OFF : labels[k]), 11, 1);
        box_char(30, row, keys[k]);
        if (k == item) item_colour(k, 1);
        else box_colour(30, row, 1, 11, 12);
    }
    draw_status();
    draw_bar();
    flip();
}

/* menuen er fremme, til den lukkes; svaret er, hvad der så skal ske */
UP static u8 pause_menu(void)
{
    u8 k, i, shown, choice, result = RESUME;
#ifdef AUTOTEST
    return RESUME;
#endif
    item = 0;
    paused = 1;
    pause_screen();
    forget_presses();
    shown = pause_at(mouse_x, mouse_y);
    for (;;) {
        i = pause_at(mouse_x, mouse_y);
        if (i != shown) {
            shown = i;
            if (i != 0xFF) highlight(i);
        }
        k = next_press();
        if (!k) continue;
        choice = 0xFF;
        if (k == P_LEFT) {
            if (at_y >= 184) {
                i = (u8)(at_x >> 3);
                if (i < 32) slot = i >> 2;
                else if (i < 35) break;
                else if (i < 37) { result = RESTART; break; }
                else { result = TO_LEVELS; break; }
            } else {
                choice = pause_at(at_x, at_y);
                if (choice == 0xFF) continue;
            }
        }
        else if (k == P_RETURN) choice = item;
        else if (k == P_DOWN) { highlight((u8)(item + 1) % ITEMS); continue; }
        else if (k == P_SPACE || k == P_RIGHT || k == P_STOP) break;
        else if (k == P_R) choice = 1;
        else if (k == P_M) ;                       /* next_press har allerede slået om */
        else if (k == P_L) lang ^= 1;
        else if (k == P_H) choice = 4;
        else if (k == P_Q) slot = (slot + 7) & 7;
        else if (k == P_E) slot = (slot + 1) & 7;
        else continue;
        if (choice == 0) break;
        if (choice == 1) { result = RESTART; break; }
        if (choice == 2) music_on ^= 1;
        if (choice == 3) lang ^= 1;
        if (choice == 4) {
            help_skill = r_slot_skill(slot);
            help();
        }
        if (choice == 5) { result = TO_LEVELS; break; }
        pause_screen();
    }
    paused = 0;
    colour_cells(0, 0, 40, 22, 0x9D, 15);
    dirty_all();
    forget_presses();
    return result;
}

/* ---------- spillet ---------- */
enum { TO_MENU, TO_END };

/* menuen, og det der blev valgt i den; 1 = tilbage til banevalg */
static u8 open_menu(void)
{
    u8 r = pause_menu();
    if (r == RESTART) start_level();
    return r == TO_LEVELS;
}

/* ét tryk under spillet; 1 = tilbage til banevalg */
static u8 handle(u8 k)
{
    u8 i, n, chosen = 0xFF;
    switch (k) {
    case P_1: chosen = 0; break;
    case P_2: chosen = 1; break;
    case P_3: chosen = 2; break;
    case P_4: chosen = 3; break;
    case P_5: chosen = 4; break;
    case P_6: chosen = 5; break;
    case P_7: chosen = 6; break;
    case P_8: chosen = 7; break;
    case P_Q: chosen = (slot + 7) & 7; break;
    case P_E: chosen = (slot + 1) & 7; break;
    case P_SPACE: case P_RIGHT: case P_STOP: return open_menu();
    case P_H:
        help_skill = r_slot_skill(slot);
        help();
        return open_menu();
    case P_L: lang ^= 1; dirty_all(); break;
    case P_R: start_level(); break;
    case P_LEFT: case P_RETURN:
        if (at_y >= FIELD_H) {
            if (at_y < 184) break;
            i = (u8)(at_x >> 3);
            if (i < 32) chosen = i >> 2;
            else if (i < 35) return open_menu();
            else if (i < 37) start_level();
            else return 1;
        } else if (count(slot)) {
            n = r_out();
            for (i = 0; i < n; ++i)
                if (under(i, at_x, at_y) && r_give(i, r_slot_skill(slot))) break;
        }
        break;
    }
    if (chosen != 0xFF) { slot = chosen; dirty_all(); }
    return 0;
}

static u8 play(void)
{
    u8 last, k, h, out = 0, saved = 0;
    u16 secs = 0;
    start_level();
    last = frames;
    for (;;) {
        /* højst 12,5 trin i sekundet på PAL, 12 på NTSC */
        while ((u8)(frames - last) < step_frames) ;
        last = frames;
        while ((k = next_press()) != 0)
            if (handle(k)) return TO_MENU;
#ifdef AUTOTEST
        r_autoplay();
#endif
        r_step();
        h = r_happened();
        if (h & (HAPPENED_SPLAT | HAPPENED_BLAST)) sfx = FX_SPLAT;
        else if (h & HAPPENED_HOME) sfx = FX_HOME;
        else if (h & HAPPENED_SKILL) sfx = FX_SKILL;

        if (h & HAPPENED_SKILL) bar_dirty = 2;
        if (r_out() != out || r_saved() != saved) { out = r_out(); saved = r_saved(); status_dirty = 2; }
        if (r_secs() != secs) { secs = r_secs(); time_dirty = 2; }

        draw_field();
        draw_marker();
        if (bar_dirty) { draw_bar(); --bar_dirty; }
        if (status_dirty) { draw_status(); --status_dirty; }
        else if (time_dirty) num(time_col, 22, secs, 3);
        if (time_dirty) --time_dirty;
        flip();
        if (r_over()) return TO_END;
    }
}

/* resultatet oven på banen; svaret er, om banen blev vundet */
static u8 ended(void)
{
    u8 k, row, won = r_won();
    draw_field();
    draw_status();
    draw_bar();
    for (row = 7; row < 14; ++row) fill_bytes(buf + (u16)row * 320 + 6 * 8, 0, 28 * 8);
    if (won) done[level] = 1;
    if (won && level % PER_RATING == PER_RATING - 1) {
        length = 0;
        add(tx(T_RATINGS + level / PER_RATING)); add(" "); add(tx(T_CLEARED));
        centred(8, joined);
    } else
        centred(8, tx(won ? T_WELL_DONE : T_TRY_AGAIN));
    length = 0;
    add(tx(T_HOME)); add(" "); add_number(r_saved(), r_saved() > 9 ? 2 : 1); add(" ");
    add(tx(T_OF)); add(" "); add_number(r_need(), r_need() > 9 ? 2 : 1);
    centred(10, joined);
    centred(12, tx(T_NEXT));
    if (won) sfx = FX_WIN;
    flip();
    wait_frames(25);
    forget_presses();
#ifdef AUTOTEST
    wait_frames(25);
    return won;
#endif
    for (;;) {
        k = next_press();
        if (k == P_LEFT || k == P_RETURN) return won;
        if (k == P_R) return 0;
        if (k == P_STOP) return 2;
    }
}

static void video_init(void)
{
    u8 i;
    fill_bytes((u8 *)BITMAP_A, 0, 8000);
    fill_bytes((u8 *)BITMAP_B, 0, 8000);
    colour_cells(0, 0, 40, 25, 0x9D, 15);
    /* sigtekorn: sprite 0, data i begge VIC-banker */
    fill_bytes((u8 *)SPRITE_A, 0, 64);
    for (i = 0; i < 21; ++i) if (i < 8 || i > 12) P8(SPRITE_A + i * 3 + 1) = 0x10;
    P8(SPRITE_A + 10 * 3) = 0xF8; P8(SPRITE_A + 10 * 3 + 2) = 0x3E;
    memcpy((void *)SPRITE_B, (void *)SPRITE_A, 64);
    P8(SCREEN_A + 0x3F8) = (SPRITE_A & 0x3FFF) >> 6;
    P8(SCREEN_B + 0x3F8) = (SPRITE_B & 0x3FFF) >> 6;
    P8(0xD027) = 1; P8(0xD015) = 1; P8(0xD017) = 0; P8(0xD01D) = 0; P8(0xD01C) = 0;
    P8(0xD020) = 0; P8(0xD021) = 0;
    P8(0xDD02) |= 3;
    P8(0xDD00) = (P8(0xDD00) & 0xFC) | 0x00;   /* vis A (bank 3) */
    P8(0xD011) = 0x3B; P8(0xD016) = 0x18; P8(0xD018) = 0x38;
    back = 1;
    buf = (u8 *)BITMAP_B;
}

int main(void)
{
    u16 i;
    u8 c, level_count;
    if (!reu_ok()) {
        puts("MOSEFOLKET KRAEVER EN REU\nPAA MINDST 512 KB.\n\nMOSEFOLKET NEEDS A 512 KB REU.");
        for (;;) ;
    }
    for (i = 0; i < 200; ++i) rowofs[i] = (i >> 3) * 320 + (i & 7);
    i = 0;
    do {
        c = 0;
        if (!(i & 0xC0)) c |= 0xC0;
        if (!(i & 0x30)) c |= 0x30;
        if (!(i & 0x0C)) c |= 0x0C;
        if (!(i & 0x03)) c |= 0x03;
        masktab[i] = c;
    } while (++i < 256);
    c = P8(0x02A6);                      /* KERNAL: 0 = NTSC, 60 billeder i sekundet */
    __asm__ volatile("sei");
    P8(0x01) = 0x35;                     /* kun I/O: BASIC og KERNAL væk */
    if (!c) { step_frames = 5; ntsc = 1; }
    make_shapes();
    video_init();
    irq_install();
    wait_frames(10);                     /* musens tællere falder til ro, før de bliver troet */
    mouse_x = 160;
    mouse_y = 150;
    forget_presses();
    level_count = r_levels();

#ifdef START
    level = START;
#endif
    for (;;) {
        menu();
        for (;;) {
            if (play() == TO_MENU) break;
            c = ended();
            if (c == 2) break;
#ifdef AUTOTEST
            {
                static u8 results[40];
                results[level] = c ? 'J' : 'N';
                if (level + 1 == level_count) {
                    u8 n, col, row;
                    fill_bytes(buf, 0, 8000);
                    for (n = 0; n < level_count; ++n) {
                        col = (u8)(4 + n / PER_RATING * 9);
                        row = (u8)(6 + n % PER_RATING);
                        if (n % PER_RATING == 0) text(col, 4, tx(T_RATINGS + n / PER_RATING));
                        num(col, row, n + 1, 2);
                        chr((u8)(col + 3), row, (char)results[n]);
                    }
                    colour_cells(0, 0, 40, 25, 0x9D, 15);
                    P8(0xD015) = 0;
                    flip();
                    for (;;) ;
                }
                ++level;
                continue;
            }
#endif
            if (c) {
                if (level + 1 == level_count) { level = 0; break; }
                ++level;
                if (level % PER_RATING == 0) break;     /* en grad er klaret: vis den næste */
            }
        }
    }
}
