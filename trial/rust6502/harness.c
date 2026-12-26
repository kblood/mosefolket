/* Samme prøve mod begge udgaver af reglerne.
   Uden TIMING: løser de fem baner, giver derefter tilfældige evner, og skriver kontrolsummer ud.
   Med TIMING: takter pr. trin på 6502-simulatoren. */
#include <stdio.h>
#include <stdlib.h>
#include "rules.h"

#ifndef TIMING
typedef struct { u8 level, skill, state, xmin, xmax, ymin, every; } Move;
static const Move moves[] = {       /* fra src/main.c: banernes løsning */
    { 0, 0, 1, 44, 52,  0, 0 },
    { 1, 2, 1, 57, 60,  0, 0 },
    { 2, 1, 1, 30, 60,  0, 0 },
    { 3, 4, 2,  0, 159, 40, 1 },
    { 4, 3, 1, 90, 96,  0, 0 },
};

static u8 moved;

static void autoplay(u8 level)
{
    u8 i, m;
    for (m = 0; m < 5; ++m) {
        if (moves[m].level != level || (!moves[m].every && (moved & (1 << m)))) continue;
        for (i = 0; i < r_out(); ++i)
            if (r_st(i) == moves[m].state && (moves[m].state != 1 || !r_left(i)) &&
                r_x(i) >= moves[m].xmin && r_x(i) <= moves[m].xmax && r_y(i) >= moves[m].ymin) {
                if (r_give(i, moves[m].skill)) { moved |= 1 << m; if (!moves[m].every) break; }
            }
    }
}

static u16 seed = 0xACE1;
static u16 rnd(void) { seed ^= seed << 7; seed ^= seed >> 9; seed ^= seed << 8; return seed; }

int main(void)
{
    u8 l;
    u16 n;
    u32 all;
    for (l = 0; l < 5; ++l) {
        r_reset(l); moved = 0; all = 0;
        for (n = 0; n < 1600 && !r_over(); ++n) {
            autoplay(l);
            r_step();
            all = all * 33 + r_hash();
            if ((n & 63) == 0) all = all * 33 + r_hash_ground();
        }
        all = all * 33 + r_hash_ground();
        printf("bane %d: trin %u hjem %d/%d sum %08lx\n", l + 1, n, r_saved(), r_need(), (unsigned long)all);
    }
    for (l = 0; l < 5; ++l) {
        r_reset(l); r_refill(); all = 0;
        for (n = 0; n < 900; ++n) {
            u16 v = rnd();
            if ((v & 7) == 0 && r_out()) r_give((v >> 8) % r_out(), (v >> 3) % 5);
            if (n % 200 == 0) r_refill();
            r_step();
            all = all * 33 + r_hash();
            if ((n & 127) == 0) all = all * 33 + r_hash_ground();
        }
        all = all * 33 + r_hash_ground();
        printf("tilf %d: hjem %d sum %08lx\n", l + 1, r_saved(), (unsigned long)all);
    }
    return 0;
}
#else
static void measure(const char *what, u8 kind, u8 steps)
{
    u8 n;
    unsigned long t, sum = 0, worst = 0;
    r_bench(kind);
    for (n = 0; n < steps; ++n) {
        reset_clock();
        r_step();
        t = clock();
        sum += t;
        if (t > worst) worst = t;
    }
    printf("%s: snit %lu takter, værst %lu\n", what, sum / steps, worst);
}

int main(void)
{
    measure("20 gående", 0, 100);
    measure("20 arbejdende", 1, 24);
    return 0;
}
#endif
