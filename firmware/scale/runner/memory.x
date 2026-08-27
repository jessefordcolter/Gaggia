/* NOTE: 0xE0000 (first byte past FLASH's end below) is used directly by
 * runner/src/persist.rs as a raw NVMC settings page, outside this region on
 * purpose so the linker never places code/data there. Don't grow FLASH's
 * LENGTH into it. The Adafruit bootloader's own reserved flash starts at
 * 0xF4000, so there's headroom either way. */
MEMORY
{
  FLASH : ORIGIN = 0x00001000, LENGTH = 0xDF000
  RAM   : ORIGIN = 0x20000008, LENGTH = 255K
}