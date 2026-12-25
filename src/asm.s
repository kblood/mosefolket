; Raster-IRQ (billedtæller, joystick, taster, sigtekorn) og blitter til figurerne.
        .export   _irq_install, _blit
        .export   _frames, _curx, _cury, _fire, _key
        .exportzp _bsrc, _bdst, _bofs
        .import   _masktab

.zeropage
_bsrc:  .res 2
_bdst:  .res 2
_bofs:  .res 1
btmp:   .res 1
brow:   .res 1

.data
_frames: .byte 0
_curx:   .byte 80
_cury:   .byte 100
_fire:   .byte 0
_key:    .byte 0
oldfire: .byte 0
oldkey:  .byte 0

.code
_irq_install:
        sei
        lda #$7f
        sta $dc0d
        sta $dd0d
        lda $dc0d
        lda $dd0d
        lda #<irq
        sta $fffe
        lda #>irq
        sta $ffff
        lda #<nmi
        sta $fffa
        lda #>nmi
        sta $fffb
        lda #251
        sta $d012
        lda $d011
        and #$7f
        sta $d011
        lda #$01
        sta $d01a
        sta $d019
        cli
        rts

nmi:    rti

irq:    pha
        txa
        pha
        tya
        pha
        lda #$01
        sta $d019
        inc _frames
        jsr input
        pla
        tay
        pla
        tax
        pla
        rti

input:  lda #$ff
        sta $dc00
        lda $dc00
        eor #$ff
        tax
        and #$01
        beq @nu
        lda _cury
        sec
        sbc #2
        bcc @nu
        sta _cury
@nu:    txa
        and #$02
        beq @nd
        lda _cury
        cmp #198
        bcs @nd
        adc #2
        sta _cury
@nd:    txa
        and #$04
        beq @nl
        lda _curx
        beq @nl
        dec _curx
@nl:    txa
        and #$08
        beq @nr
        lda _curx
        cmp #159
        bcs @nr
        inc _curx
@nr:    txa
        and #$10
        tay
        beq @fs
        cmp oldfire
        beq @fs
        lda #1
        sta _fire
@fs:    sty oldfire
        ; taster: 1-5, 6 = mellemrum, 7 = R
        ldx #0
        ldy #6
@scan:  lda keycol,y
        sta $dc00
        lda $dc01
        and keyrow,y
        bne @next
        tya
        tax
        inx
@next:  dey
        bpl @scan
        lda #$ff
        sta $dc00
        cpx oldkey
        beq @sp
        stx oldkey
        cpx #0
        beq @sp
        stx _key
@sp:    ; sigtekorn = sprite 0
        lda #0
        sta btmp
        lda _curx
        asl a
        rol btmp
        clc
        adc #13             ; 24 - 11
        sta $d000
        lda btmp
        adc #0
        sta $d010
        lda _cury
        clc
        adc #40             ; 50 - 10
        sta $d001
        rts

keycol: .byte $7f,$7f,$fd,$fd,$fb,$7f,$fb
keyrow: .byte $01,$08,$01,$08,$01,$10,$02

; 8 rækker a 2 bytes fra _bsrc ind i bitmappen ved _bdst (+ _bofs 0-7)
_blit:  lda #0
        sta brow
@row:   ldy brow
        lda (_bsrc),y
        beq @second
        tax
        ldy _bofs
        lda (_bdst),y
        and _masktab,x
        stx btmp
        ora btmp
        sta (_bdst),y
@second:
        ldy brow
        iny
        lda (_bsrc),y
        beq @adv
        tax
        lda _bofs
        clc
        adc #8
        tay
        lda (_bdst),y
        and _masktab,x
        stx btmp
        ora btmp
        sta (_bdst),y
@adv:   inc _bofs
        lda _bofs
        cmp #8
        bne @same
        lda #0
        sta _bofs
        lda _bdst
        clc
        adc #<320
        sta _bdst
        lda _bdst+1
        adc #>320
        sta _bdst+1
@same:  lda brow
        clc
        adc #2
        sta brow
        cmp #16
        bne @row
        rts
