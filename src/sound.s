; Egen lille melodi (stemme 1+2) og lydeffekter (stemme 3). Kaldes fra raster-IRQ.
        .export   music, _sfx, _music_on, _note_len

.data
_sfx:      .byte 0
_music_on: .byte 1
_note_len: .byte 9          ; billeder pr. node (NTSC: 11)
tempo:     .byte 1
pos:       .byte 0
fxtime:    .byte 0
fxhi:      .byte 0
fxstep:    .byte 0
fxwave:    .byte 0
inited:    .byte 0

.code
music:  lda inited
        bne @run
        inc inited
        ldx #24
        lda #0
@clr:   sta $d400,x
        dex
        bpl @clr
        lda #$0c
        sta $d418
        lda #$09        ; stemme 1: kort anslag
        sta $d405
        lda #$40
        sta $d406
        lda #$00
        sta $d402
        lda #$08
        sta $d403
        lda #$0a        ; stemme 2: bas
        sta $d40c
        lda #$50
        sta $d40d
        lda #$00
        sta $d413
        lda #$f4
        sta $d414
@run:   jsr effect
        lda _music_on
        beq @done
        dec tempo
        bne @done
        lda _note_len
        sta tempo
        ldx pos
        lda mel_hi,x
        beq @bass
        lda #$40
        sta $d404
        lda mel_lo,x
        sta $d400
        lda mel_hi,x
        sta $d401
        lda #$41
        sta $d404
@bass:  lda bas_hi,x
        beq @next
        lda #$10
        sta $d40b
        lda bas_lo,x
        sta $d407
        lda bas_hi,x
        sta $d408
        lda #$11
        sta $d40b
@next:  inx
        txa
        and #31
        sta pos
@done:  rts

effect: ldx _sfx
        beq @play
        lda #0
        sta _sfx
        sta $d412
        lda fxlen-1,x
        sta fxtime
        lda fxfreq-1,x
        sta fxhi
        lda fxadd-1,x
        sta fxstep
        lda fxw-1,x
        sta fxwave
@play:  lda fxtime
        beq @out
        dec fxtime
        bne @tone
        lda fxwave
        and #$fe
        sta $d412
        rts
@tone:  lda fxhi
        clc
        adc fxstep
        sta fxhi
        sta $d40f
        lda fxwave
        sta $d412
@out:   rts

; evne, hjemme, fald, vundet
fxlen:  .byte 6, 14, 18, 40
fxfreq: .byte $20, $28, $18, $20
fxadd:  .byte $04, $03, $ff, $02
fxw:    .byte $11, $21, $81, $21

.rodata
mel_lo: .byte <5613,<0,<7493,<8410,<8910,<0,<8410,<7493,<6675,<0,<5613,<0,<7493,<0,<0,<0,<8910,<0,<10001,<11226,<13350,<0,<11226,<10001,<8910,<0,<8410,<6675,<7493,<0,<0,<0
mel_hi: .byte >5613,>0,>7493,>8410,>8910,>0,>8410,>7493,>6675,>0,>5613,>0,>7493,>0,>0,>0,>8910,>0,>10001,>11226,>13350,>0,>11226,>10001,>8910,>0,>8410,>6675,>7493,>0,>0,>0
bas_lo: .byte <1873,<0,<2807,<0,<1873,<0,<2807,<0,<1669,<0,<2500,<0,<1873,<0,<2807,<0,<2228,<0,<3338,<0,<2228,<0,<3338,<0,<1669,<0,<2500,<0,<1873,<0,<1873,<0
bas_hi: .byte >1873,>0,>2807,>0,>1873,>0,>2807,>0,>1669,>0,>2500,>0,>1873,>0,>2807,>0,>2228,>0,>3338,>0,>2228,>0,>3338,>0,>1669,>0,>2500,>0,>1873,>0,>1873,>0
