ENTRY(Reset_Handler)
MEMORY {
  FLASH (rx) : ORIGIN = 0x10000000, LENGTH = 4M
  RAM (rw) : ORIGIN = 0x38000000, LENGTH = 2M
}
PHDRS {
  text PT_LOAD FLAGS(5);
  data PT_LOAD FLAGS(6);
}
__stack_top = ORIGIN(RAM) + LENGTH(RAM);
__stack_limit = __stack_top - 1M;
SECTIONS {
  .text : {
    KEEP(*(.vectors))
    *(.text*) *(.rodata*)
    KEEP(*(.init)) KEEP(*(.fini))
  } > FLASH :text
  .ARM.extab : { *(.ARM.extab*) } > FLASH :text
  .ARM.exidx : {
    __exidx_start = .;
    *(.ARM.exidx*)
    __exidx_end = .;
  } > FLASH :text
  .preinit_array : {
    PROVIDE_HIDDEN(__preinit_array_start = .);
    KEEP(*(.preinit_array))
    PROVIDE_HIDDEN(__preinit_array_end = .);
  } > FLASH :text
  .init_array : {
    PROVIDE_HIDDEN(__init_array_start = .);
    KEEP(*(SORT(.init_array.*))) KEEP(*(.init_array))
    PROVIDE_HIDDEN(__init_array_end = .);
  } > FLASH :text
  .fini_array : {
    PROVIDE_HIDDEN(__fini_array_start = .);
    KEEP(*(SORT(.fini_array.*))) KEEP(*(.fini_array))
    PROVIDE_HIDDEN(__fini_array_end = .);
  } > FLASH :text
  .data : {
    . = ALIGN(8);
    __data_start = .;
    *(.data*)
    . = ALIGN(8);
    __data_end = .;
  } > RAM AT> FLASH :data
  __data_load = LOADADDR(.data);
  .bss (NOLOAD) : {
    . = ALIGN(8);
    __bss_start = .;
    *(.bss*) *(COMMON)
    . = ALIGN(8);
    __bss_end = .;
  } > RAM :data
  end = .;
  _end = .;
  ASSERT(end < __stack_limit, "C test data leaves no heap")
}
