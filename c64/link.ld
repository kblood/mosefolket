/* Hukommelsen:  $0400-$07FF stak, $0801-$8BBF program og data
                 $8BC0 sigtekornets sprite, $8C00 skærm B, $9000-$9FFF musik og menuer, $A000 bitmap B
                 $C000 de forskudte figurer, $CBC0 sprite, $CC00 skærm A, $E000 bitmap A  */
__basic_zp_start = 0x0002;
__basic_zp_end = 0x0090;

MEMORY {
    ram (rw) : ORIGIN = 0x0801, LENGTH = 0x8BC0 - 0x0801
}

INCLUDE commodore.ld

INPUT(unmap-basic.o)

/* stakken vokser ned fra programmets start, gennem den gamle skærm ved $0400, som ikke bruges */
__stack = 0x0800;
/* to tabeller, som fyldes ved start, i den fri RAM mellem figurerne ($C000) og sigtekornet ($CBC0); $C900 står i main.c */
masktab = 0xC800;

/* musik og menukode ligger i filen efter programmet og kopieres op til $9000, før bss nulstilles (irq.s) */
MEMORY {
    high (rw) : ORIGIN = 0x9000, LENGTH = 0x1000
}
SECTIONS {
    .high : { *(.high .high.*) } >high
} INSERT AFTER .noinit;
/* filen er ram til og med .data og derefter .high; dér ligger den, når programmet starter */
__high_load = LOADADDR(.data) + SIZEOF(.data);
__high_size = SIZEOF(.high);

/* teksterne ligger efter .high i filen; irq.s flytter dem til REU. Adressen her bruges ikke til andet */
MEMORY {
    texts (r) : ORIGIN = 0x20000, LENGTH = 0x4000
}
SECTIONS {
    .reutext : { KEEP(*(.reutext)) } >texts
} INSERT AFTER .high;
__texts_load = __high_load + __high_size;
__texts_size = SIZEOF(.reutext);
ASSERT(__texts_load + __texts_size <= 0xD000, "filen når op i I/O-området")

OUTPUT_FORMAT {
    SHORT(ORIGIN(ram))
    TRIM(ram)
    TRIM(high)
    TRIM(texts)
}
