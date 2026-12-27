; Musik (stemme 1: melodi, 2: bas, 3: akkorder og trommer) og lydeffekter (stemme 3), kaldt fra raster-afbrydelsen.
; Numrene står i ../tools/music.py; gen.py skriver dem i tunes.inc. Samme afspiller findes i ../front/src/music.rs.
.global music, sfx, music_on, want_tune, ntsc

.section .zp.bss,"aw",@nobits
mp:	.zero 2

.section .data.sound,"aw",@progbits
sfx:	.byte 0
music_on: .byte 1
want_tune: .byte 0
ntsc:	.byte 0
tune:	.byte $ff		; det nummer, der spilles

.section .bss.sound,"aw",@nobits
inited:	.zero 1
speed:	.zero 1
frame:	.zero 1
row:	.zero 1
bar:	.zero 1
count:	.zero 1			; takter i nummeret
bars:	.zero 2
bass:	.zero 2
drums:	.zero 2
lead:	.zero 2			; taktens melodi
croot:	.zero 1
chord:	.zero 3
arp:	.zero 1
lnote:	.zero 1
lage:	.zero 1
lfreq:	.zero 2
drum:	.zero 1
dage:	.zero 1
dlen:	.zero 1
freq:	.zero 2
fxtime:	.zero 1
fxhi:	.zero 1
fxstep:	.zero 1
fxwave:	.zero 1
clock:	.zero 1

.section .text.sound,"ax",@progbits
music:	lda inited
	bne 2f
	inc inited
	ldx #24
	lda #0
1:	sta $d400,x
	dex
	bpl 1b
	lda #$0f
	sta $d418
	lda #$09		; stemme 1: melodi
	sta $d405
	lda #$89
	sta $d406
	lda #$09		; stemme 2: bas
	sta $d40c
	lda #$a8
	sta $d40d
	lda #$50		; stemme 3: akkorder, lavere
	sta $d414
	lda #$04
	sta $d411
2:	lda want_tune
	cmp tune
	beq 3f
	jsr start_tune
3:	jsr effect
	lda music_on
	bne play
	lda #0
	sta $d404
	sta $d40b
	sta lnote
	sta drum
	lda fxtime
	bne 4f
	sta $d412
4:	rts

play:	lda frame
	beq new_row
	jmp voices

new_row:
	lda lead
	sta mp
	lda lead+1
	sta mp+1
	ldy row
	lda (mp),y
	beq do_bass
	cmp #1
	bne 1f
	lda #$40		; slip tonen
	sta $d404
	lda #0
	sta lnote
	beq do_bass
1:	sta lnote
	jsr note_freq
	lda freq
	sta lfreq
	sta $d400
	lda freq+1
	sta lfreq+1
	sta $d401
	lda #0
	sta lage
	lda #$40
	sta $d404
	lda #$41
	sta $d404
do_bass:
	lda bass
	sta mp
	lda bass+1
	sta mp+1
	ldy row
	lda (mp),y
	beq do_drum
	cmp #1
	bne 1f
	lda #$20
	sta $d40b
	bne do_drum
1:	clc			; 36 + grundtone + (celle - 2)
	adc #34
	clc
	adc croot
	jsr note_freq
	lda freq
	sta $d407
	lda freq+1
	sta $d408
	lda #$20
	sta $d40b
	lda #$21
	sta $d40b
do_drum:
	lda drums
	sta mp
	lda drums+1
	sta mp+1
	ldy row
	lda (mp),y
	beq voices
	sta drum
	tax
	lda drum_len-1,x
	sta dlen
	lda #0
	sta dage

voices:
	; melodien svinger lidt, når den holdes
	lda lnote
	beq pulse
	lda lage
	cmp #12
	bcc pulse
	and #7
	tax
	lda lfreq
	sta freq
	lda lfreq+1
	sta freq+1
	lda sway,x
	beq 3f
	bmi 2f
	tay
1:	clc
	lda freq
	adc lfreq+1
	sta freq
	bcc 4f
	inc freq+1
4:	dey
	bne 1b
	beq 3f
2:	tay
5:	sec
	lda freq
	sbc lfreq+1
	sta freq
	bcs 6f
	dec freq+1
6:	iny
	bne 5b
3:	lda freq
	sta $d400
	lda freq+1
	sta $d401
pulse:	inc clock
	lda clock
	lsr
	lsr
	lsr
	lsr
	and #7
	tax
	lda width,x
	sta $d403

	lda fxtime		; effekten har stemme 3
	bne advance
	lda drum
	beq arpeggio
	lda dage
	cmp dlen
	bcs drum_done
	; tonehøjde for dette billede af slaget
	ldx drum
	lda drum_first-1,x
	clc
	adc dage
	tax
	lda drum_hi,x
	sta $d40f
	lda #0
	sta $d40e
	lda dage
	bne advance
	ldx drum
	lda #$f6
	sta $d414
	lda #0
	sta $d412
	lda drum_ctrl-1,x
	sta $d412
	jmp advance
drum_done:
	lda #0
	sta drum
	sta $d412
	lda #$50
	sta $d414
arpeggio:
	ldx arp
	lda chord,x
	jsr note_freq
	lda freq
	sta $d40e
	lda freq+1
	sta $d40f
	lda #$41
	sta $d412
	ldx arp
	inx
	cpx #3
	bne 1f
	ldx #0
1:	stx arp

advance:
	inc lage
	bne 1f
	dec lage		; bliv ved 255
1:	inc dage
	inc frame
	lda frame
	cmp speed
	bcc 3f
	lda #0
	sta frame
	inc row
	lda row
	cmp #16
	bcc 3f
	lda #0
	sta row
	inc bar
	lda bar
	cmp count
	bcc 2f
	lda #0
	sta bar
2:	jsr load_bar
3:	rts

; begynd nummeret want_tune forfra
start_tune:
	lda want_tune
	sta tune
	tax
	lda tune_speed,x
	clc
	adc ntsc		; 60 billeder i sekundet: et billede mere pr. slag
	sta speed
	lda tune_count,x
	sta count
	txa
	asl
	tax
	lda tune_bars,x
	sta bars
	lda tune_bars+1,x
	sta bars+1
	lda tune_bass,x
	sta bass
	lda tune_bass+1,x
	sta bass+1
	lda tune_drums,x
	sta drums
	lda tune_drums+1,x
	sta drums+1
	lda #0
	sta frame
	sta row
	sta bar
	sta lnote
	sta drum
	sta arp
	sta $d404
	sta $d40b

; taktens melodi og akkord
load_bar:
	lda bars
	sta mp
	lda bars+1
	sta mp+1
	lda bar
	asl
	tay
	lda (mp),y
	pha
	iny
	lda (mp),y
	tax
	pla
	asl
	tay
	lda patterns,y
	sta lead
	lda patterns+1,y
	sta lead+1
	lda chord_root,x
	sta croot
	clc
	adc #60
	sta chord
	clc
	adc chord_third,x
	sta chord+1
	lda chord
	clc
	adc #7
	sta chord+2
	rts

; A = MIDI-node: frekvensen til freq. Tabellen er for 84-95; dybere toner halveres.
note_freq:
	ldy #0
1:	cmp #84
	bcs 2f
	adc #12
	iny
	bne 1b
2:	sbc #84
	asl
	tax
	lda note_table,x
	sta freq
	lda note_table+1,x
	sta freq+1
3:	dey
	bmi 4f
	lsr freq+1
	ror freq
	jmp 3b
4:	rts

effect:	ldx sfx
	beq 5f
	lda #0
	sta sfx
	sta $d412
	lda #$f4
	sta $d414
	lda fxlen-1,x
	sta fxtime
	lda fxfreq-1,x
	sta fxhi
	lda fxadd-1,x
	sta fxstep
	lda fxw-1,x
	sta fxwave
5:	lda fxtime
	beq 8f
	dec fxtime
	bne 6f
	lda fxwave
	and #$fe
	sta $d412
	lda #$50
	sta $d414
	rts
6:	lda fxhi
	clc
	adc fxstep
	sta fxhi
	sta $d40f
	lda fxwave
	sta $d412
8:	rts

.section .rodata.sound,"a",@progbits
; evne, hjemme, fald, vundet
fxlen:	.byte 6, 14, 18, 40
fxfreq:	.byte $20, $28, $18, $20
fxadd:	.byte $04, $03, $ff, $02
fxw:	.byte $11, $21, $81, $21
sway:	.byte 0, 1, 2, 1, 0, $ff, $fe, $ff
width:	.byte 8, 9, 10, 11, 11, 10, 9, 8
; stortromme, lilletromme, hihat
drum_len: .byte 6, 5, 2
drum_ctrl: .byte $11, $81, $81
drum_first: .byte 0, 6, 11
drum_hi: .byte $0a, $08, $06, $05, $04, $03, $30, $26, $1e, $18, $12, $c0, $c0

.include "tunes.inc"
