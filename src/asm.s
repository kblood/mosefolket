; Raster-IRQ (billedtæller, joystick, taster, sigtekorn) og blitter til figurerne.
        .export   _irq_install, _blit, _getpix
        .exportzp _gx, _gy
        .import   _buf, _rowlo, _rowhi
        .export   _frames, _curx, _cury, _fire, _key
        .exportzp _bsrc, _bdst, _bofs
        .import   _masktab, music
        ; mus i port 1 og joystick i port 2: fra bevy-retro, c64/run/input
        .import   _ri_init, _ri_poll, _ri_select, _ri_x, _ri_y, _ri_buttons, _ri_pressed, _ri_joy

.zeropage
_bsrc:  .res 2
_bdst:  .res 2
_bofs:  .res 1
btmp:   .res 1
brow:   .res 1
_gx:    .res 1
_gy:    .res 1
gptr:   .res 2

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
        jsr _ri_init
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
        jsr music
        pla
        tay
        pla
        tax
        pla
        rti

input:  ; markøren ind i inputrutinen: den regner i 320 x 200, spillet i 160 brede punkter
        lda _ri_x
        and #1
        sta btmp
        lda #0
        sta _ri_x+1
        lda _curx
        asl a
        rol _ri_x+1
        ora btmp
        sta _ri_x
        lda _cury
        sta _ri_y
        jsr _ri_poll
        lda _ri_x+1
        lsr a
        lda _ri_x
        ror a
        sta _curx
        lda _ri_y
        cmp #199
        bcc @iny
        lda #198
@iny:   sta _cury
        lda _ri_pressed     ; nyt tryk på venstre museknap
        and #$10
        beq @nm
        lda #1
        sta _fire
@nm:    lda #0
        sta _ri_pressed
        lda _ri_joy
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
        ; taster: 1-5, 6 = mellemrum, 7 = R, 8 = M
        ldx #0
        lda _ri_buttons     ; museknapperne deler linjer med tastaturet
        bne @done
        ldy #7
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
@done:  jsr _ri_select      ; sidst: port 1 vælges til næste billedes aflæsning af musen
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

keycol: .byte $7f,$7f,$fd,$fd,$fb,$7f,$fb,$ef   ; 1-5, mellemrum, R, M
keyrow: .byte $01,$08,$01,$08,$01,$10,$02,$10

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

; pixelværdi 0-3 ved (_gx,_gy) i den skjulte bitmap (sidealigneret)
_getpix:
        lda _gx
        cmp #160
        bcs @wall
        ldy _gy
        cpy #176
        bcs @empty
        and #$fc
        asl a
        tax
        lda #0
        rol a
        sta gptr+1
        txa
        clc
        adc _rowlo,y
        sta gptr
        lda gptr+1
        adc _rowhi,y
        adc _buf+1
        sta gptr+1
        lda _gx
        and #3
        tax
        ldy #0
        lda (gptr),y
@sh:    cpx #3
        bcs @done
        lsr a
        lsr a
        inx
        bne @sh
@done:  and #3
        ldx #0
        rts
@wall:  lda #3
        ldx #0
        rts
@empty: lda #0
        tax
        rts
