<div align="center">

<img src="docs/media/logo.png" width="112" alt="">

# Super Calculator ESP

**Nineteen classic and modern calculators in one handheld with a 7 inch touchscreen.**

[![Licence: GPL-3.0-or-later](https://img.shields.io/badge/licence-GPL--3.0--or--later-blue)](LICENSE)
[![Chip: ESP32-P4](https://img.shields.io/badge/chip-ESP32--P4_rev_3-e7352c)](docs/build.md#what-you-get)
[![Rust: no_std](https://img.shields.io/badge/Rust-no__std-b7410e)](firmware)

**[Website: super-calculator.sayed.app](https://super-calculator.sayed.app/#handheld)** · [Desktop and browser version](https://github.com/abusayed0206/super-calculator-lite)

[Calculators](#calculators) · [Build one](#build-one) · [Try it on Windows](#simulator) · [Tests](#tests) · [Documents](#documents)

<img src="docs/media/preview.webp" width="820" alt="The handheld's screen three times: the menu with 19 calculators, the Casio fx-991EX showing 7 times 8 equals 56, and the TI-84 Plus showing a parabola">

*Drawn by the real firmware on an emulated board*

</div>

Super Calculator ESP turns a Waveshare ESP32-P4 board into a collection of calculators from Casio,
Texas Instruments, HP and Sinclair that fits in your hands. It emulates the processor of each one, so it runs the original
software: the same menus, the same answers and the same quirks.

- **Touch the real keypad.** Every calculator fills the 720 x 1280 screen with its own keys.
- **It remembers.** Each calculator saves itself five seconds after the last key, so you can simply
  switch the power off.
- **No SD card.** All calculators and saves are in the board's own flash memory, and the bar shows the
  battery level.
- **Written in Rust** without an operating system.

> [!IMPORTANT]
> **It has not run on a real board yet**, only in Espressif's emulator. And this repository contains no
> calculator software: you have to supply a ROM image for each calculator yourself.
> [How to get one](https://github.com/abusayed0206/super-calculator-lite#about-the-roms)

| fx-991CW | TI-89 Titanium | HP 48GX | TI-59 | Sinclair Scientific |
|:---:|:---:|:---:|:---:|:---:|
| <img src="docs/media/fx-991cw.webp" width="150" alt="Casio fx-991CW with a calculation"> | <img src="docs/media/ti-89-titanium.webp" width="150" alt="TI-89 Titanium showing a parabola"> | <img src="docs/media/hp-48gx.webp" width="150" alt="HP 48GX showing a parabola"> | <img src="docs/media/ti-59.webp" width="150" alt="TI-59 with its red LED display"> | <img src="docs/media/sinclair-scientific.webp" width="150" alt="Sinclair Scientific with its red LED display"> |

## Calculators

One version of each. A slash joins two names that differ only in the solar cell.

- **Casio:** fx-991CW, fx-810DE CW, fx-991EX / 570EX, fx-991DE X, fx-991ES PLUS / 570ES PLUS,
  fx-300ES PLUS, fx-5800P
- **TI:** TI-30X Prio MathPrint, TI-84 Plus, TI-89 Titanium, TI-59
- **HP:** HP 48GX, HP 49G, HP-41CX, HP-12C, HP-15C, HP-16C, HP-35
- **Sinclair:** Scientific

## Build one

**Buy one thing, connect one cable, double-click one file.** You need no SD card, no soldering and
no case. **[The build guide](docs/build.md)** has every step.

1. Buy the **[Waveshare ESP32-P4-WIFI6-Touch-LCD-7](https://www.waveshare.com/esp32-p4-wifi6-touch-lcd-7-8-10.1.htm?sku=30738)**
   with battery, SKU 30738, $85.99 plus shipping and tax. It is a finished tablet with battery, charger and
   power switch.
2. Connect it to the PC by USB.
3. Double-click `app\install.cmd`.

## Simulator

`app/simulator.exe` runs the menu, drawing, touch and calculators of the firmware. It finds the
ROMs in `SUPERCALC_ROMS`, or in a `roms` or `super-calculator/roms` folder next to or above it.

- Click to touch. Drag the edge of the window to change its size.
- "< Menu" and closing the window both save. Saves are in `app/saves`; delete a calculator's folder
  there to reset it.
- A crash is written to `app/errors.txt`.
- A PC is much faster than the board, so this says nothing about speed.

## Tests

ROMs never belong in this repository. `SUPERCALC_ROMS` names a folder that holds `<id>/guest.bin`
and `<id>/face.png`; without it, `../super-calculator/roms` is used.

```sh
tools/ci.sh
```

builds and tests the pushed commit on GitHub: the 19 calculators, their speed, and the firmware on an
emulated board. The ROMs go there encrypted through a temporary Cloudflare tunnel, and the run is
deleted afterwards. It needs `gh`, `cloudflared`, `openssl` and Python. This comes back:

| Folder | Files |
|---|---|
| `app/` | `install.cmd` and what it needs for the board, and `simulator.exe` for Windows |
| `target/ci/` | The log, and pictures of the PC tests and the emulated board |

## Documents

| Document | About |
|---|---|
| [Build guide](docs/build.md) | Buying, wiring and setting up the handheld |
| [Results](docs/results.md) | What was tested, speed and known gaps |
| [Can the board be simulated?](docs/simulation.md) | What the emulated board can and cannot show |
| [Which calculators to keep](docs/research/which-calculators-to-keep.md) | Why these 19 |
| [Developer guide](docs/guide.md) | The original plan, updated for storage without an SD card |

## What is in this repository

| Path | Contents |
|---|---|
| `calc-core/` | One interface over all emulators, the model list and the save format |
| `ui/` | Menu, skins, display, touch and storage. The firmware and the PC tests share it |
| `checks/` | PC tests with real ROMs, and the conversion of skins |
| `simulator/` | The handheld in a Windows window, with the mouse as the finger |
| `firmware/` | The program for the board. It runs in an emulator, but never ran on a real board |
| `tools/board/` | The emulated board that the tests use: [what it can and cannot show](docs/simulation.md) |
| `speed/` | Counts instructions on an emulated RISC-V processor |
| `crates/` | Emulators, ported to `no_std` |
| `docs/` | The documents above |

## Origin of the emulators

`crates/` was copied from super-calculator-lite at commit `457a3ec`. The guide planned a shared
Git dependency instead. The copies keep the released desktop app and its saves unchanged, but a
fix in one repository has to be carried to the other by hand.

Changes here: `no_std`, and whole-number timing in `ti-z80`, `ti-68k`, `saturn` and `vintage`.
Saves are not compatible with the desktop app.

GPL-3.0-or-later, like the original. Credits are in the README of super-calculator-lite.

This is an independent project. It is not affiliated with or endorsed by Casio, HP, Texas Instruments,
Sinclair, Waveshare or Espressif. Product names, logos and the calculator designs in the pictures belong to
their owners and are shown only to say which calculators the handheld emulates. If something here belongs to
you and should not be here, please open an issue.
