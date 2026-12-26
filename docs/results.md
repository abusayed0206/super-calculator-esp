# Results

See the [guide](guide.md) for the steps. All of this ran on GitHub's machines on 26 December 2026,
at commit `47a01f6`. **Nothing has run on a real board yet.**

| Step | Result |
|---|---|
| 1. `no_std` port of nine crates | Pass. They build for `riscv32imafc-unknown-none-elf` |
| 2. No `f64` in the timing code | Pass. The clock and timers of the TI-84 Plus stay exact over five minutes |
| 3. `calc-core`, touchscreen layer | Pass. 19 of 19 calculators |
| 4. Speed | 9 pass, 9 fit without a safe margin, 1 is over the limit during its start |
| 5. PC simulator | Works. The owner has yet to use it for a day. See below |
| 6. One command | `tools/ci.sh` |
| Firmware | Runs in Espressif's emulator with all 19 calculators. Never run on a real chip |

## Calculator tests

Each calculator is opened from the menu with a simulated finger. It must calculate correctly, show
an error for a division by zero, keep its memory after closing, fall back to the older save when
the newer one is cut in half, lose nothing when the power is cut six seconds after a key, and survive
every key. The TI-84 Plus, TI-89 Titanium and HP 48GX
also draw a parabola. The tests that came with the emulators pass for these models too.

## Simulator

`app/simulator.exe` was tried on the owner's Windows PC: `7 x 8` on the fx-991EX, a parabola on the
TI-84 Plus, and the fx-991EX still showed its answer after closing and opening it.

- **Memory:** all 19 were opened and closed 100 times within 26 MiB, and round 100 kept no more
  memory than round 10. The limit is a test (`checks/tests/memory.rs`), not part of the simulator.
- **Quick taps:** a tap shorter than 100 ms was lost on the TI-30X Prio. Now a key stays
  down for at least 100 ms, on the board too. All 19 are tested with taps of one frame.
- **Key width:** the guide asks for 7 mm. 13 calculators meet it. A finger may also miss a key by
  2.4 mm and still press the nearest one.

| Calculator | Keys under 7 mm | Narrowest |
|---|---:|---:|
| fx-991CW | 28 of 48 | 6.3 mm |
| fx-810DE CW | 28 of 48 | 5.9 mm |
| fx-991EX / 570EX | 8 of 50 | 6.1 mm |
| fx-991DE X | 2 of 50 | 6.1 mm |
| fx-991ES PLUS / 570ES PLUS | 6 of 50 | 5.6 mm |
| fx-300ES PLUS | 6 of 50 | 5.6 mm |

## Speed

Instructions on an emulated 32-bit RISC-V processor, drawing included. One core of the ESP32-P4
runs at most 400 million per second. Up to 130 million passes even if each instruction takes three
clock ticks. How many ticks they really take, above all with code and data in the slower PSRAM,
is only known once a board runs this.

| Calculator | Busiest second: start | simple | slow | idle | Busiest 0.1 s, as a rate | One redraw | Opening | Peak memory | Result |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| fx-300esplus-2 | 1.1 M | 9.4 M | 49.3 M | 0.2 M | 336.9 M/s | 1.4 M | 21.7 M | 1.1 MiB | pass |
| fx-570es-991esplus-2 | 1.1 M | 9.4 M | 115.4 M | 0.2 M | 1029.1 M/s | 1.1 M | 21.7 M | 1.1 MiB | pass |
| fx-5800p | 22.3 M | 91.7 M | 227.3 M | 4.9 M | 545.8 M/s | 1.2 M | 87.3 M | 1.2 MiB | optimise |
| fx-810de-cw | 16.9 M | 74.4 M | 174.7 M | 2.4 M | 388.7 M/s | 2.5 M | 159.2 M | 1.1 MiB | optimise |
| fx-991cw | 16.8 M | 74.4 M | 176.2 M | 2.4 M | 389.2 M/s | 3.6 M | 176.5 M | 1.1 MiB | optimise |
| fx-991dex-cy251f | 13.3 M | 106.6 M | 266.9 M | 9.3 M | 418.7 M/s | 2.2 M | 51.0 M | 0.9 MiB | optimise |
| fx-991ex | 28.2 M | 35.9 M | 185.1 M | 2.2 M | 261.2 M/s | 2.2 M | 25.1 M | 0.9 MiB | optimise |
| hp-12c | 9.1 M | 22.4 M | 34.1 M | 0.6 M | 210.7 M/s | 10.7 M | 2.0 M | 0.5 MiB | pass |
| hp-15c | 9.2 M | 23.9 M | 13.7 M | 0.6 M | 233.3 M/s | 9.8 M | 3.1 M | 0.6 MiB | pass |
| hp-16c | 9.1 M | 19.6 M | 20.5 M | 0.6 M | 114.7 M/s | 9.1 M | 2.0 M | 0.5 MiB | pass |
| hp-35 | 7.3 M | 7.5 M | 10.8 M | 0.7 M | 80.1 M/s | 7.9 M | 0.5 M | 0.3 MiB | pass |
| hp-41cx | 11.7 M | 15.8 M | 15.2 M | 0.4 M | 104.8 M/s | 8.3 M | 3.8 M | 0.4 MiB | pass |
| hp-48gx | 175.3 M | 144.3 M | 266.2 M | 13.9 M | 283.6 M/s | 5.5 M | 39.1 M | 1.9 MiB | optimise |
| hp-49g | 180.6 M | 107.1 M | 139.2 M | 13.9 M | 278.8 M/s | 7.5 M | 156.3 M | 5.6 MiB | optimise |
| sinclair-scientific | 17.1 M | 33.2 M | 32.6 M | 0.9 M | 323.8 M/s | 16.4 M | 0.1 M | 0.6 MiB | pass |
| ti-30x-prio-mathprint | 55.3 M | 36.0 M | 90.4 M | 13.7 M | 416.3 M/s | 3.1 M | 25.1 M | 0.9 MiB | pass |
| ti-59 | 13.1 M | 13.3 M | 18.5 M | 1.2 M | 169.9 M/s | 10.4 M | 1.2 M | 0.4 MiB | pass |
| ti-84-plus | 166.3 M | 79.9 M | 244.4 M | 6.0 M | 408.6 M/s | 1.8 M | 73.6 M | 2.2 MiB | optimise |
| ti-89-titanium | 478.2 M | 77.4 M | 241.5 M | 11.7 M | 519.6 M/s | 3.1 M | 292.9 M | 8.4 MiB | FAIL |

- **Over 400 million** means slower than the original while busy, not wrong.
- **TI-89 Titanium:** only the start is over the limit. A heavy calculation takes 242 million.
- **TI-84 Plus:** was 3,472 million in the guide, without drawing.
- **fx-991ES PLUS and 300ES PLUS:** they calculate inside the key press, so a long calculation
  freezes the screen for a moment.
- "Peak memory" leaves out the screen (1.8 MB) and the skin (up to 1.7 MB).

### With memory delays

The counts above ignore that memory is slow. This estimate adds it, in millions of clock ticks for
the busiest second, out of 400 million. See [simulation.md](simulation.md) for how, and for what it
leaves out. It has never been compared with a real board.

| Calculator | Use, as built | Start, as built | Use, code in PSRAM and 512 KB cache | Start, same | Result |
|---|---:|---:|---:|---:|---|
| fx-300esplus-2 | 59 | 3 | 59 | 2 | fits |
| fx-570es-991esplus-2 | 139 | 3 | 139 | 2 | fits |
| fx-5800p | 273 | 27 | 273 | 27 | fits |
| fx-810de-cw | 212 | 21 | 210 | 21 | fits |
| fx-991cw | 214 | 22 | 212 | 21 | fits |
| fx-991dex-cy251f | 321 | 19 | 320 | 17 | fits |
| fx-991ex | 223 | 37 | 222 | 35 | fits |
| hp-12c | 66 | 17 | 54 | 14 | fits |
| hp-15c | 44 | 17 | 36 | 14 | fits |
| hp-16c | 40 | 17 | 33 | 14 | fits |
| hp-35 | 18 | 14 | 13 | 12 | fits |
| hp-41cx | 29 | 22 | 20 | 18 | fits |
| hp-48gx | 486 | 238 | 421 | 228 | over |
| hp-49g | 246 | 288 | 215 | 261 | fits |
| sinclair-scientific | 52 | 27 | 48 | 25 | fits |
| ti-30x-prio-mathprint | 109 | 71 | 109 | 69 | fits |
| ti-59 | 28 | 22 | 23 | 19 | fits |
| ti-84-plus | 294 | 201 | 293 | 200 | fits |
| ti-89-titanium | 293 | 576 | 291 | 575 | over at the start |

The busy code mostly fits in the caches, so slow memory adds little for most models. The HP 48GX
depends on it the most.

## Emulated board

The firmware ran for more than three minutes of chip time in Espressif's emulator. It opened, drew and saved
all 19 calculators from the emulated flash memory. After cutting the power seven seconds after the last
key, it started again and the fx-991EX showed exactly the same picture. The battery level and the optional
menu and screen buttons work there too. Two parts of esp-hal had to be changed for the emulator: see
[simulation.md](simulation.md).

## Decisions that differ from the guide

- The emulator crates are copied into this repository. See the [README](../README.md).
- Three models changed after the [research](research/which-calculators-to-keep.md):
  fx-82DE CW to fx-810DE CW, TI-30X Pro to TI-30X Prio, and SR-50A to fx-300ES PLUS.
- QEMU counts the instructions instead of Unicorn.
- No memory card. ROMs, skins and saves are compressed in the flash memory of the board. The code runs from
  PSRAM, so that saving does not stop the display.
- The owner allowed ROMs on GitHub's test machines. They travel encrypted and are deleted there.

## Known gaps

- The skin of the TI-30X Prio says "TI-30X Plus".
- Real sleep and brightness are not written. The screen button only turns the light off.
- The firmware uses one of the two cores.
- The battery level is an estimate from the voltage, and does not show whether it charges.
