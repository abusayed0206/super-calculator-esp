# Super Calculator ESP

Handheld version of [Super Calculator](https://github.com/abusayed0206/super-calculator-lite)
for the Waveshare ESP32-P4-WIFI6-Touch-LCD-7: 19 calculators on a 720 x 1280 touchscreen.

| Path | Contents |
|---|---|
| `calc-core/` | One interface over all emulators, the model list and the save format |
| `ui/` | Menu, skins, display and touch. The firmware and the PC tests share it |
| `checks/` | PC tests with real ROMs, and the conversion of skins |
| `simulator/` | The handheld in a Windows window, with the mouse as the finger |
| `firmware/` | The program for the board. It runs in an emulator, but never ran on a real board |
| `tools/board/` | The emulated board that the tests use: [what it can and cannot show](docs/simulation.md) |
| `speed/` | Counts instructions on an emulated RISC-V processor |
| `crates/` | Emulators, ported to `no_std` |
| `docs/` | [Developer guide](docs/guide.md), [results](docs/results.md) and [research](docs/research/which-calculators-to-keep.md) |

## Calculators

One version of each. A slash joins two names that differ only in the solar cell.

- **Casio:** fx-991CW, fx-810DE CW, fx-991EX / 570EX, fx-991DE X, fx-991ES PLUS / 570ES PLUS,
  fx-300ES PLUS, fx-5800P
- **TI:** TI-30X Prio MathPrint, TI-84 Plus, TI-89 Titanium, TI-59
- **HP:** HP 48GX, HP 49G, HP-41CX, HP-12C, HP-15C, HP-16C, HP-35
- **Sinclair:** Scientific

## Tests

ROMs never belong in this repository. `SUPERCALC_ROMS` names a folder that holds `<id>/guest.bin`
and `<id>/face.png`; without it, `../super-calculator/roms` is used.

```sh
tools/ci.sh
```

builds and tests the pushed commit on GitHub: the firmware, the 19 calculators and their speed. The
ROMs go there encrypted through a temporary Cloudflare tunnel, and the run is deleted afterwards.
The log and pictures of the device screen come back to `target/ci`, and the simulator to `app/`. It needs `gh`, `cloudflared`,
`openssl` and Python.

On a PC: `cargo test --release -p checks -- --include-ignored`

## Simulator

`app/simulator.exe` runs the menu, drawing, touch and calculators of the firmware. It finds the
ROMs in `SUPERCALC_ROMS`, or in a `roms` or `super-calculator/roms` folder next to or above it.

- Click to touch. Drag the edge of the window to change its size.
- "< Menu" and closing the window both save. Saves are in `app/saves`; delete a calculator's folder
  there to reset it.
- A crash is written to `app/errors.txt`.
- A PC is much faster than the board, so this says nothing about speed.

## On the board

1. Format a microSD card as FAT32 and write its files:
   `cargo run --release -p checks --bin card -- <card folder>`
2. In `firmware/`, with [espflash](https://github.com/esp-rs/espflash) installed: `cargo run --release`

Needs Rust 1.100 or later and an ESP32-P4 of revision 3.0 or later.

## Origin of the emulators

`crates/` was copied from super-calculator-lite at commit `457a3ec`. The guide planned a shared
Git dependency instead. The copies keep the released desktop app and its saves unchanged, but a
fix in one repository has to be carried to the other by hand.

Changes here: `no_std`, and whole-number timing in `ti-z80`, `ti-68k`, `saturn` and `vintage`.
Saves are not compatible with the desktop app.

GPL-3.0-or-later, like the original. Credits are in the README of super-calculator-lite.
