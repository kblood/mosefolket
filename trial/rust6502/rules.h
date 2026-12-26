/* Mosefolkets regler alene, uden skærm og lyd. Samme grænseflade for C- og Rust-udgaven. */
#ifndef RULES_H
#define RULES_H
#include <stdint.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;

#define MAXC 20

void r_reset(u8 level);             /* bygger terrænet og nulstiller figurerne */
void r_bench(u8 kind);              /* 20 figurer på én gang: 0 gående, 1 blandet arbejde */
void r_refill(void);                /* 9 af hver evne, til prøven med tilfældige valg */
u8 r_give(u8 i, u8 sk);
void r_step(void);                  /* ét trin af spillet */
u32 r_hash(void);                   /* figurer og tællere */
u32 r_hash_ground(void);
u8 r_st(u8 i);
u8 r_x(u8 i);
u8 r_y(u8 i);
u8 r_left(u8 i);
u8 r_out(void);
u8 r_saved(void);
u8 r_need(void);
u8 r_over(void);
#endif
