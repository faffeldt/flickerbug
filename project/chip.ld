/* A flash image that the ROM of the ESP32-C3 starts without a bootloader ("direct boot", since revision 3).
   The chip shows the same flash twice: at CODE for instructions and at CONST for data.
   The end of the RAM is left out, because the ROM uses it until the firmware runs. */

MEMORY {
    CODE : ORIGIN = 0x42000000, LENGTH = 4M
    CONST : ORIGIN = 0x3C000000, LENGTH = 4M
    RAM : ORIGIN = 0x3FC80000, LENGTH = 320K
}

ENTRY(_start)

SECTIONS {
    .text : AT(0) {
        LONG(0xaedb041d)
        LONG(0xaedb041d)
        KEEP(*(.text.start))
        *(.text .text.*)
        . = ALIGN(16);
        _code_end = .;
    } > CODE

    .rodata ORIGIN(CONST) + (_code_end - ORIGIN(CODE)) : AT(_code_end - ORIGIN(CODE)) {
        *(.rodata .rodata.* .srodata .srodata.*)
        . = ALIGN(16);
        _const_end = .;
    } > CONST

    .data : AT(_const_end - ORIGIN(CONST)) {
        _data_start = .;
        *(.data .data.* .sdata .sdata.*)
        . = ALIGN(4);
        _data_end = .;
    } > RAM
    _data_in_flash = _const_end;
    ASSERT(LOADADDR(.data) + SIZEOF(.data) <= LENGTH(CODE), "section '.data' will not fit in region 'CODE'")

    .bss (NOLOAD) : {
        _bss_start = .;
        *(.bss .bss.* .sbss .sbss.*)
        . = ALIGN(16);
        _bss_end = .;
    } > RAM

    .stack (NOLOAD) : {
        . += 16K;
    } > RAM
    _stack_top = ORIGIN(RAM) + LENGTH(RAM);

    /DISCARD/ : { *(.eh_frame) }
}
