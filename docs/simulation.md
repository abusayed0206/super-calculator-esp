# Can the board be simulated?

Research and tests of 26 December 2026.

**Yes for behaviour, no for exact speed.** Espressif's own emulator runs our firmware from the
chip's start-up code to a saved calculation on the memory card. No tool found reproduces the exact
timing of the ESP32-P4, so speed remains an estimate until a real board runs this.

## The tools

| Tool | ESP32-P4 | Screen link (MIPI-DSI) | Card slot | Verdict |
|---|---|---|---|---|
| [esp-emu 1.6.0](https://github.com/espressif/esp-emulator), Espressif | yes, revision 3 | yes | yes | **Used here.** Free program, but its source is [not published](https://github.com/espressif/esp-emulator/issues/10) |
| [Espressif's QEMU](https://github.com/espressif/qemu/releases) | "initial support" since November 2026 | no | no | Open source, but no screen, card or touch |
| [esp32sim](https://github.com/mikroverk/esp32sim) | draft | [not yet](https://github.com/mikroverk/esp32sim/issues/215) | yes | Open source; watch it |
| [Wokwi](https://docs.wokwi.com/guides/esp32) | beta | nothing found | nothing found | Not suitable |
| [Renode](https://github.com/renode/renode) | only [a third-party model](https://github.com/kohsh/embr) | nothing found | nothing found | Not suitable |
| `simulator/` in this repository | does not imitate the chip | - | - | For trying the handheld by hand |

## What was tested

`tools/board/` places the parts of the Waveshare board around esp-emu: the panel, its power chip,
the GT911 touch chip and a FAT32 memory card. A script then taps the screen.

The firmware starts through the real ROM and bootloader, finds 32 MB PSRAM, sends the 202 panel
commands, draws at 720 x 1280, follows the taps, and reads and writes the card. This covers code
that no earlier test ran: everything in `firmware/`.

### Two changes for the emulator

esp-hal needs two things that esp-emu 1.6.0 does not have. `tools/board/patch_hal.py` changes a
temporary copy of esp-hal, so **the tested program differs from the one for the board in how
interrupts arrive**:

1. The software interrupt (CLINT) is missing, so the program stops before it starts. This is
   [known and open](https://github.com/espressif/esp-emulator/issues/105).
2. The registers that name the source of an interrupt always read zero, so the program hangs at the
   first interrupt.

### One change in the firmware

The screen stayed empty at first. ESP-IDF
[switches on two clocks](https://github.com/espressif/esp-idf/blob/v6.0/components/esp_hal_dma/esp32p4/include/hal/dw_gdma_ll.h)
for the DMA controller of the display, and esp-hal 1.3.0 only one. The firmware now switches on the
other one itself. Whether a real chip needs it is unknown; it does no harm.

## Speed

esp-emu counts one clock tick per instruction and has no documented model of the caches. To see
what slow memory costs, `speed/memory.c` adds the caches and memories of the chip to the speed test.

It uses delays that others measured on real boards:

- 33 ns for data in the L2 cache, 519 ns for PSRAM ([lichenos](https://github.com/lvschouwen/lichenos-why2025-badge/issues/648))
- 524 to 722 ns for PSRAM with the screen on ([ESP32_P4_Launcher](https://github.com/giltal/ESP32_P4_Launcher/pull/149))

The model assumes 1.2 clock ticks per instruction, 0.56 µs per PSRAM access and one core. It
leaves out the extra load that the screen puts on the PSRAM, and has never been compared with a real
board. Results are in [results.md](results.md).

## What only a real board can show

- the exact speed
- whether the panel lights up with these settings, and its colours and brightness
- whether PSRAM is stable at 250 MHz
- how touch feels, and whether the touch chip reports as expected
- power use, heat, battery and sudden loss of power
- memory cards of different makers
