.syntax unified
.thumb
.section .vectors, "a"
.word __stack_top
.word Reset_Handler
.rept 14
.word Fault_Handler
.endr

.section .text.Reset_Handler, "ax"
.global Reset_Handler
.thumb_func
Reset_Handler:
  ldr r0, =0xe000ed88
  ldr r1, =0x00f00000
  str r1, [r0]
  dsb
  isb
  ldr r0, =__data_load
  ldr r1, =__data_start
  ldr r2, =__data_end
1:
  cmp r1, r2
  bhs 2f
  ldr r3, [r0], #4
  str r3, [r1], #4
  b 1b
2:
  ldr r1, =__bss_start
  ldr r2, =__bss_end
  movs r3, #0
3:
  cmp r1, r2
  bhs 4f
  str r3, [r1], #4
  b 3b
4:
  ldr r0, =__heap_limit
  ldr r1, =__stack_limit
  str r1, [r0]
  bl initialise_monitor_handles
  bl __libc_init_array
  bl main
  bl exit
  b Fault_Handler

.section .text.Fault_Handler, "ax"
.thumb_func
Fault_Handler:
  movs r0, #4
  ldr r1, =fault_message
  bkpt #0xab
  movs r0, #0x20
  ldr r1, =fault_exit
  bkpt #0xab
  b .

.global _init
.global _fini
.thumb_func
_init:
  bx lr
.thumb_func
_fini:
  bx lr

.section .rodata
fault_message:
.asciz "Cortex-M33 exception\n"
.align 2
fault_exit:
.word 0x20026, 1

.section .note.GNU-stack, "", %progbits
