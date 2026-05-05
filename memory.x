/* Linker script for the STM32F401B/C */
MEMORY
{
    FLASH : ORIGIN = 0x08000000, LENGTH = 256K

    /* .bss, .data and the heap go in this region */
    RAM : ORIGIN = 0x20000000, LENGTH = 64K

}

/*_stack_start = ORIGIN(RAM) + LENGTH(RAM);*/
/*_stack_end = ORIGIN(CCRAM); */
