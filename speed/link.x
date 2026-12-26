/* QEMU's "virt" machine: RAM starts at 0x80000000. The ROM and the key script are loaded above
   the program by tools/speed.py. */
ENTRY(_start)
MEMORY { RAM : ORIGIN = 0x80000000, LENGTH = 16M }
SECTIONS {
  .text : { KEEP(*(.init)) *(.text .text.*) } > RAM
  .rodata : { *(.rodata .rodata.* .srodata .srodata.*) } > RAM
  .data : { *(.data .data.* .sdata .sdata.*) } > RAM
  .bss (NOLOAD) : ALIGN(4) { *(.bss .bss.* .sbss .sbss.* COMMON) } > RAM
  /DISCARD/ : { *(.eh_frame*) }
}
