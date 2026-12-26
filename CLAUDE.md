# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Firmware for a handheld (Waveshare ESP32-P4-WIFI6-Touch-LCD-7) that emulates 19 calculators from their
original ROMs. It has run in Espressif's emulator, never on a real board. `docs/results.md` holds what was
tested and the known gaps; `docs/guide.md` is the original plan, so its file names and steps can differ
from the code.

## Rules

- **Do not build or test on the owner's PC without asking first.** Use GitHub Actions through `tools/ci.sh`.
- **This repository is public.** Never commit a ROM, skin, save or full ROM path. `app/handheld.bin`
  contains the owner's ROMs and must never be published. CI pictures show the makers' artwork, so they
  leave the runner encrypted.
- Never change a test to make it pass.
- Pin exact versions of the ESP32 crates; the drivers used are unstable APIs.
- Record test results, pass or fail, in `docs/results.md` with the date and commit.

## Commands

`tools/ci.sh` (Git Bash; needs `gh`, `cloudflared`, `openssl`, Python and the ROMs) tests the **pushed**
commit of the current branch: commit and push first. It starts the workflow, sends the ROMs encrypted through
a temporary tunnel, waits, and deletes the run. Read `target/ci/summary.txt` and `target/ci/log.txt`
afterwards; pictures are in `target/ci/` and the programs in `app/`. The workflow has no push trigger and
needs those ROMs, so do not start it by hand.

The commands that CI runs, for when a local run is allowed:

```sh
cargo fmt --all --check
cargo clippy --workspace --exclude simulator
cargo clippy -p calc-core -p ui -p checks --all-targets --no-deps
cargo test -p state -p ex-panel -p calc-core -p ui -p checks       # needs no ROMs
cargo test --release -p checks -- --include-ignored                # all 19, needs ROMs
cargo test --release -p checks --test roms -- --include-ignored --exact fx_991ex   # one calculator
cargo build --release --target riscv32imafc-unknown-none-elf -p ui # still no_std?
(cd firmware && cargo build --release)
```

- CI sets `RUSTFLAGS="-D warnings"`. Unset it for `firmware/`, where it would replace the flags in
  `.cargo/config.toml`.
- `firmware/` and `speed/` are outside the workspace, with their own `Cargo.lock`. Commands at the root do
  not cover them, and `cargo fmt --all` does not format them.
- The emulator crates are named `*-machine` (`ti-z80-machine`, `saturn-machine`, ...). Some of their tests
  need ROMs of models that are not used here, so CI skips those by name; see `ci.yml`.
- ROMs are `<id>/guest.bin` and `<id>/face.png` in `SUPERCALC_ROMS`. Without it, `tools/ci.sh` looks in
  `../super-calculator/roms`, but the tests look in `roms/` here. The tests in `crates/`
  ignore the variable and always use `roms/`.

## Architecture

```text
crates/*  ->  calc-core  ->  ui  ->  firmware   (board)
                               ->  simulator  (Windows window)
                               ->  checks     (PC tests, skins, `pack`; the simulator uses its skin code)
          calc-core + ui       ->  speed      (instruction count in QEMU)
```

- **`crates/`**: one emulator per processor family, copied from `super-calculator-lite` and ported to
  `no_std`. A fix has to be carried between the two repositories by hand.
- **`calc-core`**: `Calculator` hides the six machine types behind `key`, `run(micros)`, `picture`, `save`
  and `load`. Time is always passed in, never read from a clock. `models.rs` is the list of calculators,
  with skin geometry and keys.
- **`ui`**: `Shell` is the whole device: menu, touch, drawing, battery level and autosave. The hosts
  supply a `Storage` and call `touch` and `tick`; the firmware adds the battery level and the buttons.
  Behaviour belongs here, not in a host, so that the PC tests cover it.
- **`firmware`**: only what is specific to the board: display, touch chip, buttons, battery and flash access.
- **`checks`**: taps the keys of each skin through the real `Shell`, with the flash memory imitated in RAM
  (`Ram`), including power cuts during a save. Expected results are in `cases.rs`.

Everything below the hosts is `no_std` with `alloc`.

### Flash and saves

There is no SD card. The program, the packed ROMs and skins (`PACK`) and the saves (`SAVES`) have fixed
addresses in `ui/src/flash.rs`. `pack` appends the ROMs and skins to `firmware.bin`, making `handheld.bin`,
which `tools/install.cmd` writes at address 0. It ends before `SAVES`, so an update keeps the saves.

- Each calculator has two slots, written in turn with a sequence number and CRC, so a power cut never loses
  both. The power switch cuts the power without warning; that is why `Shell` saves five seconds after the
  last key.
- A slot's address is the sum of the slot sizes before it in `MODELS`. **Reordering or inserting models, or
  changing `room()`, moves the saves on boards already in use.**
- The `state` crate saves and loads with one `sync` function per type that walks its fields. Changing the
  fields or their order breaks existing saves.
- The firmware runs its code from PSRAM (`ESP_HAL_CONFIG_CODE_IN_PSRAM`); otherwise each flash write would
  stop the display.

### Adding or changing a calculator

Besides `models.rs`, update `models!` in `checks/tests/roms.rs`, `Kind` in `checks/src/cases.rs`, and
`room()` in `ui/src/flash.rs` if its saves are large. `tools/ci.sh` reads the IDs out of `models.rs` with
`sed`, so keep the `model("id", ...)` form. The menu row height depends on the number of models, and
`tools/board/play.py` taps fixed screen positions, so its script changes with the menu.

### Emulated board

The `board` job runs the firmware in `esp-emu` with `tools/board/play.py` acting as the panel, touch chip,
buttons and battery. `patch_hal.py` changes a temporary copy of esp-hal for gaps in that emulator; never
apply it to the real firmware. `docs/simulation.md` says what this can and cannot show. Neither it nor the
simulator says anything about speed; the `speed` job estimates that.
