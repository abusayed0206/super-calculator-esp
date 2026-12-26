# Super Calculator ESP

Handheld version of [Super Calculator](https://github.com/abusayed0206/super-calculator-lite)
for the Waveshare ESP32-P4-WIFI6-Touch-LCD-7: 19 calculators on a 720 x 1280 touchscreen.

| Path | Contents |
|---|---|
| `calc-core/` | One interface over all emulators, the model list and the save format |
| `ui/` | Menu, skins, display and touch. The firmware and the PC tests share it |
| `checks/` | PC tests with real ROMs, and the conversion of skins |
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

ROMs never belong in this repository. Point `SUPERCALC_ROMS` at a folder that holds
`<id>/guest.bin` and `<id>/face.png`, then run

```sh
cargo test --release -p checks -- --include-ignored
```

Pictures of the device screen go to `target/screens`.

## Origin of the emulators

`crates/` was copied from super-calculator-lite at commit `457a3ec`. The guide planned a shared
Git dependency instead. The copies keep the released desktop app and its saves unchanged, but a
fix in one repository has to be carried to the other by hand.

Changes here: `no_std`, and whole-number timing in `ti-z80`, `ti-68k`, `saturn` and `vintage`.
Saves are not compatible with the desktop app.

GPL-3.0-or-later, like the original. Credits are in the README of super-calculator-lite.
