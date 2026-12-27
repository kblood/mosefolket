/* Reglerne fra src/main.c, løftet ud uden skærm, REU og lyd. */
#include <string.h>
#include "rules.h"

#define FIELD_H 176
#define GROUND (22 * 320)
#define DIRT 1
#define STONE 3
enum { S_NONE, S_WALK, S_FALL, S_STOP, S_DIG, S_TUN, S_BRIDGE, S_SPLAT, S_HOME };
enum { SK_DIG, SK_TUN, SK_BRIDGE, SK_STOP, SK_LEAF, NSKILL };

typedef struct { u8 x, y, w, h, c; } Box;
typedef struct { u8 ex, ey, gx, gy, total, need; u8 skills[NSKILL]; u16 secs; const Box *box; } Level;

#define WALLS {0, 0, 4, 176, STONE}, {156, 0, 4, 176, STONE}
static const Box box1[] = { WALLS, {4, 56, 100, 8, DIRT}, {100, 36, 4, 28, STONE}, {4, 96, 152, 16, DIRT}, {0,0,0,0,0} };
static const Box box2[] = { WALLS, {4, 120, 60, 16, DIRT}, {76, 120, 80, 16, DIRT}, {0,0,0,0,0} };
static const Box box3[] = { WALLS, {4, 120, 152, 16, DIRT}, {76, 64, 20, 56, DIRT}, {0,0,0,0,0} };
static const Box box4[] = { WALLS, {4, 40, 56, 8, DIRT}, {4, 140, 152, 16, DIRT}, {0,0,0,0,0} };
static const Box box5[] = { WALLS, {4, 120, 116, 16, DIRT}, {0,0,0,0,0} };
static const Level levels[] = {
    { 16, 38, 136, 80, 8, 6, {2, 0, 0, 1, 0}, 120, box1 },
    { 16, 102, 136, 104, 8, 5, {0, 0, 3, 1, 0}, 120, box2 },
    { 16, 102, 136, 104, 8, 7, {0, 2, 0, 1, 0}, 120, box3 },
    { 16, 22, 136, 124, 6, 6, {0, 0, 0, 0, 8}, 120, box4 },
    { 56, 102, 20, 104, 8, 7, {0, 0, 0, 1, 0}, 100, box5 },
};

static u8 ground[GROUND];
static u16 rowofs[FIELD_H];
static u8 st[MAXC], cx[MAXC], cy[MAXC], lft[MAXC], fall[MAXC], cnt[MAXC], leaf[MAXC], going[MAXC];
static u8 stopped, have[NSKILL], out, saved, done, sec;
static u16 tick, secs;
static const Level *lv;

/* pixel i banen: væg uden for siderne (også negative x, ombrudt), tomt under bunden */
static u8 get(u8 x, u8 y)
{
    u8 v;
    if (x >= 160) return 3;
    if (y >= FIELD_H) return 0;
    v = ground[rowofs[y] + ((u16)(x & 0xFC) << 1)];
    return (u8)(v >> ((3 - (x & 3)) << 1)) & 3;
}

static void terrain(u8 x, u8 y, u8 c)
{
    u8 *p, sh;
    if (x >= 160 || y >= FIELD_H) return;
    p = ground + rowofs[y] + ((u16)(x & 0xFC) << 1);
    sh = (u8)((3 - (x & 3)) << 1);
    *p = (u8)((*p & ~(3 << sh)) | (c << sh));
}

#define SOLID(x, y) (get((u8)(x), (u8)(y)) != 0)
static u8 support(u8 x, u8 y) { return get((u8)(x + 1), (u8)(y + 8)) || get((u8)(x + 2), (u8)(y + 8)); }

static void turn(u8 i) { lft[i] ^= 1; }

static void walk(u8 i)
{
    u8 x = cx[i], y = cy[i], nx, f, h, j;
    nx = lft[i] ? x - 1 : x + 1;
    if (nx > 156) { turn(i); return; }
    if (stopped) for (j = 0; j < MAXC; ++j)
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

/* rører feltet en af banens stenkasser? Stenens fuger har jordens farve */
static u8 stony(u8 x, u8 y, u8 w, u8 h)
{
    const Box *b;
    for (b = lv->box; b->w; ++b)
        if (b->c == STONE && x < b->x + b->w && x + w > b->x && y < b->y + b->h && y + h > b->y) return 1;
    return 0;
}

/* jorden væk i figurens venstre søjle; sandt, hvis der var noget */
static u8 clear_own_column(u8 i)
{
    u8 x = cx[i], y, dirt = 0, c;
    if (stony(x, cy[i], 1, 8)) return 0;
    for (y = cy[i]; y < cy[i] + 8; ++y) {
        c = get(x, y);
        if (c == STONE) return 0;
        if (c) dirt = 1;
    }
    if (dirt) for (y = cy[i]; y < cy[i] + 8; ++y) terrain(x, y, 0);
    return dirt;
}

static u8 ahead(u8 i)
{
    u8 x = lft[i] ? cx[i] - 1 : cx[i] + 3, y, r = 0, c;
    if (stony(x, cy[i], 1, 8)) return 2;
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
        if (stony(cx[i], y, 4, 1)) { st[i] = S_WALK; return; }
        for (k = 0; k < 4; ++k) if (get(cx[i] + k, y) == STONE) { st[i] = S_WALK; return; }
        for (k = 0; k < 4; ++k) terrain(cx[i] + k, y, 0);
        ++cy[i];
        if (!support(cx[i], cy[i])) { st[i] = S_FALL; fall[i] = 0; }
        break;
    case S_TUN:
        a = ahead(i);
        if (!going[i]) {
            if ((lft[i] && clear_own_column(i)) || a == 1) going[i] = 1;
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
        st[i] = S_NONE; ++saved; ++done;
    }
}

static const u8 skill_state[] = { S_DIG, S_TUN, S_BRIDGE, S_STOP };

u8 r_give(u8 i, u8 sk)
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
    return 1;
}

static void build(const Box *b)
{
    static const u8 soil[8] = { 0x55, 0x55, 0x51, 0x55, 0x55, 0x15, 0x55, 0x45 };
    u8 y, k, n, v, *p;
    memset(ground, 0, sizeof ground);
    for (; b->w; ++b) {
        n = b->w >> 2;
        for (y = b->y; y < b->y + b->h; ++y) {
            p = ground + rowofs[y] + ((u16)b->x << 1);
            for (k = 0; k < n; ++k, p += 8) {
                if (b->c == DIRT) v = y == b->y ? 0xAA : soil[(u8)(k * 3 + y * 5) & 7];
                else v = !(y & 7) ? 0x55 : (y & 8) ? 0xF7 : 0x7F;
                *p = v;
            }
        }
    }
}

void r_reset(u8 level)
{
    u8 y;
    for (y = 0; y < FIELD_H; ++y) rowofs[y] = (u16)(y >> 3) * 320 + (y & 7);
    lv = &levels[level];
    build(lv->box);
    memset(st, 0, sizeof st); memset(cx, 0, sizeof cx); memset(cy, 0, sizeof cy);
    memset(lft, 0, sizeof lft); memset(fall, 0, sizeof fall); memset(cnt, 0, sizeof cnt);
    memset(leaf, 0, sizeof leaf); memset(going, 0, sizeof going);
    out = saved = done = stopped = sec = 0;
    tick = 0;
    secs = lv->secs;
    memcpy(have, lv->skills, NSKILL);
}

void r_bench(u8 kind)
{
    u8 n;
    r_reset(2);                                 /* bane 3: gulv i y 120 */
    for (n = 0; n < MAXC; ++n) {
        st[n] = S_WALK; cx[n] = 8 + n * 7; cy[n] = 112; lft[n] = n & 1;
    }
    out = MAXC;
    if (kind) for (n = 0; n < MAXC; ++n) {
        st[n] = skill_state[n % 3];             /* grav, hul, bro */
        cnt[n] = 1;
    }
}

void r_refill(void) { memset(have, 9, NSKILL); }

void r_step(void)
{
    u8 i;
    if (out < lv->total && tick >= 12 && (u8)(tick - 12) % 24 == 0) {
        st[out] = S_FALL; cx[out] = lv->ex; cy[out] = lv->ey + 6;
        lft[out] = fall[out] = leaf[out] = 0;
        ++out;
    }
    for (i = 0; i < out; ++i)
        if (st[i]) step(i);
    ++tick;
    if (++sec == 12) { sec = 0; if (secs) --secs; }
}

static u32 mix(u32 h, u8 b) { return (h << 5) + h + b; }
static u32 mixn(u32 h, const u8 *p, u16 n) { while (n--) h = mix(h, *p++); return h; }

u32 r_hash(void)
{
    u32 h = 5381;
    h = mixn(h, st, MAXC); h = mixn(h, cx, MAXC); h = mixn(h, cy, MAXC); h = mixn(h, lft, MAXC);
    h = mixn(h, fall, MAXC); h = mixn(h, cnt, MAXC); h = mixn(h, leaf, MAXC); h = mixn(h, going, MAXC);
    h = mix(h, stopped); h = mix(h, out); h = mix(h, saved); h = mix(h, done);
    h = mix(h, (u8)tick); h = mix(h, (u8)(tick >> 8)); h = mix(h, (u8)secs); h = mix(h, (u8)(secs >> 8));
    return mixn(h, have, NSKILL);
}

u32 r_hash_ground(void) { return mixn(5381, ground, GROUND); }
u8 r_st(u8 i) { return st[i]; }
u8 r_x(u8 i) { return cx[i]; }
u8 r_y(u8 i) { return cy[i]; }
u8 r_left(u8 i) { return lft[i]; }
u8 r_out(void) { return out; }
u8 r_saved(void) { return saved; }
u8 r_need(void) { return lv->need; }
u8 r_over(void) { return (out == lv->total && (u8)(done + stopped) == out) || !secs; }
