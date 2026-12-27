; Raster-afbrydelsen (billedtæller, mus, joystick, taster, sigtekorn, musik) og tegningen af figurer.
; Mus, joystick og taster læses af bevy-retro, c64/run/input/pointer.s.

SCROLLS = 0

.global irq_install, blit
.global frames, pr_in, pr_out, pr_kind, pr_x, pr_xh, pr_y, mouse_x, mouse_y
.global bsrc, bdst, bofs, masktab
.global music

.section .zp.bss,"aw",@nobits
bsrc:	.zero 2
bdst:	.zero 2
bofs:	.zero 1
btmp:	.zero 1
brow:	.zero 1

.section .bss.irq,"aw",@nobits
frames:	.zero 1
pot_x:	.zero 1
pot_y:	.zero 1
mouse_x: .zero 2
mouse_y: .zero 1
buttons: .zero 1
keep:	.zero 1
stick:	.zero 1
push:	.zero 1
fire:	.zero 1
held_key: .zero 1
high_old: .zero 1
high_new: .zero 1
pr_in:	.zero 1
pr_out:	.zero 1
pr_kind: .zero 8
pr_x:	.zero 8
pr_xh:	.zero 8
pr_y:	.zero 8

; Teksterne ligger sidst i filen. De flyttes op i REU ($002000), før noget skrives hen over dem. Uden en REU sker der intet,
; og programmet siger fra kort efter. Dernæst kopieres .high; hele sider, for området over $9000 er vores eget.
.section .init.150,"ax",@progbits
	lda #mos16lo(__texts_load)
	sta $df02
	lda #mos16hi(__texts_load)
	sta $df03
	lda #$00
	sta $df04
	sta $df06
	sta $df0a
	lda #$20
	sta $df05
	lda #mos16lo(__texts_size)
	sta $df07
	lda #mos16hi(__texts_size)
	sta $df08
	lda #$90
	sta $df01
	ldx #mos16hi(__high_size+255)
	ldy #0
1:	lda __high_load,y
	sta $9000,y
	iny
	bne 1b
	inc 1b+2
	inc 1b+5
	dex
	bne 1b

.section .text.irq,"ax",@progbits
irq_install:
	sei
	lda #$7f
	sta $dc0d
	sta $dd0d
	lda $dc0d
	lda $dd0d
	lda #0
	sta $dc03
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

nmi:	rti

irq:	pha
	txa
	pha
	tya
	pha
	lda #$01
	sta $d019
	inc frames
	jsr input
	jsr cross
	jsr music
	pla
	tay
	pla
	tax
	pla
	rti

; sigtekornet er sprite 0
cross:	lda #0
	sta keep
	lda mouse_x
	clc
	adc #13			; 24 - 11
	sta $d000
	lda mouse_x+1
	adc #0
	sta $d010
	lda mouse_y
	clc
	adc #40			; 50 - 10
	sta $d001
	rts

.include "input/pointer.s"

.include "texts.inc"

; 8 rækker a 2 bytes fra bsrc ind i bitmappen ved bdst (+ bofs 0-7)
.section .text.blit,"ax",@progbits
blit:	lda #0
	sta brow
1:	ldy brow
	lda (bsrc),y
	beq 2f
	tax
	ldy bofs
	lda (bdst),y
	and masktab,x
	stx btmp
	ora btmp
	sta (bdst),y
2:	ldy brow
	iny
	lda (bsrc),y
	beq 3f
	tax
	lda bofs
	clc
	adc #8
	tay
	lda (bdst),y
	and masktab,x
	stx btmp
	ora btmp
	sta (bdst),y
3:	inc bofs
	lda bofs
	cmp #8
	bne 4f
	lda #0
	sta bofs
	lda bdst
	clc
	adc #64			; 320
	sta bdst
	lda bdst+1
	adc #1
	sta bdst+1
4:	lda brow
	clc
	adc #2
	sta brow
	cmp #16
	bne 1b
	rts
