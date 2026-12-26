# Super Calculator handheld: developer guide

Dec 25, 2026 · @Sayed · Updated Dec 26, 2026: the handheld needs no SD card

## Goal and rules

Prove on a PC that 19 calculators run correctly within an ESP32-P4’s limits, then decide whether to buy the board. Hardware work starts only after the buying gate passes.

The target is the Waveshare ESP32-P4-WIFI6-Touch-LCD-7: 720 × 1280 portrait touchscreen, two 400 MHz RISC-V cores, 32 MB PSRAM and 32 MB flash. The calculators and their saves are kept in the flash memory, so the microSD slot stays empty. No soldering is involved.

### The 19 calculators

| Crate | Folder names in the ROM folder |
| --- | --- |
| `ex-machine` | `fx-991cw`, `fx-991ex`, `fx-991dex`, `fx-82decw`, `fx-5800p`, `ti-30x-pro-mathprint` |
| `plus` | `fx-570es-991esplus-2` (fx-991ES PLUS) |
| `vintage` | `hp-35`, `hp-12c`, `hp-15c`, `hp-16c`, `hp-41cx`, `ti-59`, `sr-50a`, `sinclair-scientific` |
| `ti-z80` | `ti-84-plus` |
| `ti-68k` | `ti-89-titanium` |
| `saturn` | `hp-48gx`, `hp-49g` |

Five more run on the PC, web and Raspberry Pi only: `fx-cg50`, `fx-cg100-220`, `fx-9860giii`, `classpad-02.01.7003.0000` and `ti-84-evo`. The Casio graphing models need 42 MB or more, and the ESP32-P4 has 32 MB.

All 24 passed the app’s own calculator tests on a PC on 25 December 2026, using the original `std` crates.

### Rules

1. Finish each step’s check before starting the next step.
2. Never commit a ROM, a save file or a full ROM path. ROMs stay in the local folder.
3. Never change a test to make it pass.
4. Pin exact versions of every ESP32 crate.
5. Write each result, pass or fail, in `docs/results.md` with the date and commit.

## What is already known

**The TI-84 Plus is far too slow today, and the cause is known.** Its timing code uses 64-bit floating point (`f64`). The ESP32-P4 has hardware for 32-bit floats only, so every `f64` operation becomes a slow software routine. Fix this first.

These are early counts from a trial `no_std` build, with real ROMs, in a RISC-V CPU emulator. One ESP32-P4 core can run at most 400 million instructions per second.

| Calculator | Busiest second | Busiest 0.1 s, as a rate | One LCD redraw | Memory | What was run |
| --- | --- | --- | --- | --- | --- |
| TI-84 Plus | 3,472 M | 3,472 M/s | 0.28 M | 2.2 MiB | Start-up, 7 × 8, graph of sin(x) |
| TI-89 Titanium | 659 M | 801 M/s | 2.95 M | 8.5 MiB | First second only |
| fx-991EX | 50 M | 454 M/s | 0.06 M | 0.8 MiB | First second only |
| HP 48GX | 17 M | 88 M/s | 2.70 M | 1.6 MiB | First second only |
| HP-15C | 0.3 M | 0.3 M/s | 1.68 M | 0.3 MiB | First second only |

The last four rows are not worst cases, because no calculation was running. The other 14 models have not been measured. Step 4 replaces this table.

Two more findings to use:

- **Drawing is expensive.** Redrawing the TI-89 screen 60 times a second would cost 177 million instructions by itself. Redraw only when the LCD changes.
- **Opening checks a SHA-256 of the whole ROM.** This cost most of the 66 million instructions for the TI-84 Plus and 263 million for the TI-89 Titanium. On the device, check once when the ROM is copied, not on every open.

## Repositories and ROM folder

Use a separate repo for each device and keep the emulator crates in one place. Copies of the crates would drift apart, and the calculator tests would stop protecting them.

| Repo | Holds | Change it? |
| --- | --- | --- |
| `super-calculator` (private) | Full app with ROMs | No |
| [`super-calculator-lite`](https://github.com/abusayed0206/super-calculator-lite) (public) | App, emulator crates and tests, without ROMs | Yes, on a branch named `no-std` |
| `super-calculator-esp` (new, private) | ESP32-P4 firmware, PC simulator, speed tool | Yes |
| `super-calculator-pi` (new, only if needed) | Raspberry Pi start-up files and image notes | Later |

The new repos use the crates as Git dependencies on `super-calculator-lite`, pinned to one commit. Do not point them at the private repo, because Cargo would download almost 1 GB of ROMs.

```toml
# super-calculator-esp/Cargo.toml
[workspace.dependencies]
ex-machine     = { git = "https://github.com/abusayed0206/super-calculator-lite", rev = "<commit>" }
ti-z80-machine = { git = "https://github.com/abusayed0206/super-calculator-lite", rev = "<commit>" }
# same rev for plus-machine, vintage-machine, ti-68k-machine, saturn-machine, state
```

### Layout of super-calculator-esp

```
super-calculator-esp/
  Cargo.toml            members: calc-core, ui-shared, desktop-sim, asset-pack, xtask
                        exclude: firmware, speed-guest
  calc-core/            no_std: one Calculator trait over all machines, save files
  ui-shared/            no_std: catalog, skin and LCD drawing, touch areas
  desktop-sim/          std: 720 x 1280 window, mouse as finger
  asset-pack/           std: PNG skins to RGB565, key maps to binary
  speed-guest/          no_std RISC-V program that runs one calculator
  xtask/                std: the check commands
  firmware/             esp-hal and Embassy; own Cargo.lock
  models.toml           the 19 ids, families and key scripts
  docs/results.md       results log
```

### Local ROM folder

The owner supplies the ROM and skin files in a local folder. Point every tool at it with one variable, `SUPERCALC_ROMS`. Expected layout:

```
<rom folder>/
  fx-991ex/guest.bin
  fx-991ex/face.png
  ti-84-plus/guest.bin
  ...
```

```powershell
# Windows PowerShell
$env:SUPERCALC_ROMS = "D:\calc-roms"
```

```sh
# Linux or macOS
export SUPERCALC_ROMS="$HOME/calc-roms"
```

If the files are named differently, match them by size and SHA-256 against [`how-to/images.csv`](https://github.com/abusayed0206/super-calculator-lite/blob/main/how-to/images.csv) and copy them into this layout. Files that match no row are modified or unsupported, so ask the owner before using them.

Add this to `.gitignore` in every repo before the first commit:

```
/roms/
guest.bin
*.sav
.env
```

The ROMs belong to the calculator makers. Keep the folder private and do not upload it to CI or cloud storage.

## PC setup

Windows, Linux and macOS can all do the PC work. Install:

- **Rust** through `rustup`, plus the ESP32-P4 target. `espup` is not needed, because this chip uses standard RISC-V Rust.
- **A C compiler:** Visual Studio C++ build tools on Windows, `gcc` or `clang` elsewhere.
- **Unicorn 2.x**, the CPU emulator for the speed tool. `pip install unicorn` includes the library and headers.
- **On Ubuntu:** `libxkbcommon-dev`, `libwayland-dev` and `libx11-dev`.

```sh
rustup target add riscv32imafc-unknown-none-elf
git clone https://github.com/abusayed0206/super-calculator-lite
cd super-calculator-lite
git switch -c no-std
```

Copy the 24 model folders into `super-calculator-lite/roms/`, then check that the unmodified app passes. Do not commit those files, because this repo is public.

```sh
cargo test --release -p super-calculator -- --exact verify::models::fx_991ex
cargo test --release -p super-calculator -- --exact verify::models::ti_84_plus
```

Test names are the folder names with `-` and `.` changed to `_`. Always use `--release`, because debug builds are very slow.

- [ ] All 24 tests pass before any code is changed. This is the baseline.

## Work steps

Steps 1 and 2 happen in `super-calculator-lite`. Steps 3 to 6 happen in `super-calculator-esp`.

### Step 1: make the crates no\_std

Port `state`, `u8-cpu`, `ex-panel`, `ex-machine`, `plus`, `vintage`, `ti-z80`, `ti-68k` and `saturn`. A trial port of all nine compiled for the ESP32-P4 target, so this is known to be possible.

1. Add `#![no_std]` and `extern crate alloc;` to each crate. Import `Vec`, `String`, `Box`, `vec!` and `format!` from `alloc` in each module.
2. Change `std::collections` to `alloc::collections`. Change `std::fmt`, `ops`, `mem` and `time::Duration` to `core`.
3. In `ex-machine`, replace `web_time::Instant` with a time value passed in by the caller.
4. In `ex-panel`, replace `LazyLock` with `spin::Lazy`. In `vintage`, replace `OnceLock` with `spin::Once`.
5. In `vintage/src/draw.rs`, replace `.hypot()` with `libm::hypotf`.
6. Set `default-features = false` on `sha2`.
7. Update the desktop and web app for the new time argument.

**Check**

- [ ] `cargo build --release --target riscv32imafc-unknown-none-elf` succeeds for each of the nine crates.
- [ ] All 24 baseline tests still pass.

### Step 2: remove f64 from the timing code

This is the most important speed fix. Do it before any other optimisation.

**`ti-z80`.** Count time in units of 1/30,000,000 second. One cycle is then exactly 5 units at 6 MHz and 2 units at 15 MHz, so no division or floating point is needed.

```rust
pub const UNITS: u32 = 30_000_000;
const PERIODS: [u32; 4] = [UNITS / 512, UNITS / 227, UNITS / 158, UNITS / 108];

fn unit(&self) -> u32 { if self.fast { 2 } else { 5 } }

pub fn tick(&mut self, cycles: u32) -> u32 {
    let spent = cycles * self.unit();
    self.time += u64::from(spent);
    // `phase`, `period` and the crystal timers become u32 in the same units.
    spent
}
```

Change `hold` and `budget` in `lib.rs` to `i32` in the same units. The real-time clock becomes `(self.time - self.clock_from) / u64::from(UNITS)`.

**`ti-68k` and `saturn`.** Keep `budget` as an `i32` number of cycles. Convert from seconds once per `run` call, not once per instruction.

This design has not been compiled or tested yet. It also changes the saved fields, so existing TI and HP graphing saves may stop loading. Agree with the owner how to handle that before merging.

**Check**

- [ ] Searching these crates for `f64` finds it only at the edge of `run(seconds)`, in tests and in constants.
- [ ] `ti_84_plus`, `ti_89_titanium`, `hp_48gx` and `hp_49g` still pass.
- [ ] The TI clock and key repeat still run at the right speed over five minutes.

Record the commit. This is the `rev` that `super-calculator-esp` pins.

### Step 3: build calc-core

Put one interface over the six machine types, so nothing above it needs to know the calculator family.

```rust
pub type Micros = u64;

pub enum Frame<'a> {
    Mono { w: u16, h: u16, bits: &'a [u8] },
    Rgb565 { w: u16, h: u16, px: &'a [u16] },
}

pub trait Calculator {
    fn key(&mut self, code: u16, down: bool);
    fn run(&mut self, budget: u32, now: Micros) -> Result<u32, String>;
    fn frame(&self) -> Frame<'_>;
    fn idle(&self) -> bool;
    fn save(&mut self) -> Vec<u8>;
    fn load(&mut self, sav: &[u8]) -> Result<(), String>;
}
```

- `plus` works differently: a key press runs until the ROM waits for the next key. Pack its two key bytes into one `u16`, and run it in slices so the screen never freezes.
- Store saves through the `state` crate. Alternate between two save slots per calculator in flash memory, each with a sequence number and a CRC32.
- Borrow the ROM as `&'static [u8]` where possible. TI machines keep a second copy for Reset, which wastes up to 4 MB.

**Check**

- [ ] Each of the 19 opens, calculates 7 × 8 = 56, saves, reloads and shows the same LCD.
- [ ] A save cut in half is rejected, and the older copy loads.

### Step 4: build the speed tool

`speed-guest` is a small RISC-V program that opens one ROM and exposes `open`, `key`, `frame_step` and `draw`. A PC program loads it into Unicorn, calls those functions and counts instructions.

Details that cost time in the trial:

- Link the program at `0x8000_0000` with your own linker script, so no section lands at a low address.
- Set `mstatus` to `0x6000` before the first call, or floating-point instructions fault.
- Count with a block hook written in C or Rust. A per-instruction hook in Python is too slow.
- Do not use the `instret` register for counting in Unicorn.
- Measure in windows of 0.1 second and 1 second of calculator time. Do not count the opening step.
- Wrap the allocator to record peak memory.

Run each calculator through start-up, simple arithmetic, a slow calculation and ten idle seconds. Use these for the slow part:

| Family | Slow calculation |
| --- | --- |
| Casio scientific, TI-30X | A numeric integral of sin(x), and a table of values |
| TI-84 Plus | Graph sin(x), then graph three functions together |
| TI-89 Titanium | Expand (x+1)^20, factor a large number, draw a 3D graph |
| HP 48GX, HP 49G | Plot sin(x), invert a 10 × 10 matrix |
| Vintage | A factorial, and a short program loop where the model has one |

**Check**

| Busiest second | Result |
| --- | --- |
| Up to 130 M instructions | Pass. It still fits if each instruction takes three clock ticks. |
| 130–400 M | Optimise, then measure again |
| Over 400 M | Fail. It cannot run at full speed. |

- [ ] All 19 have a result in `docs/results.md`.
- [ ] A 0.1-second burst above 400 M/s is listed as a short delay, with its length.

If a model fails, profile it before changing code. Try these in order: remove any remaining `f64`, skip idle time instead of stepping through it, then cache a pointer to the current code page.

### Step 5: build the PC simulator

Make the PC behave like the device, using `minifb` for the window.

1. Write `asset-pack`. It scales each `face.png` to fit 720 × 1280, converts it to RGB565 and applies the same scale to the LCD and key rectangles.
2. Draw the catalog, then the skin, then the LCD, into one `[u16]` buffer of 720 × 1280.
3. Treat the mouse as one finger. Highlight a key while it is held.
4. Limit memory to 26 MiB with the `cap` crate as global allocator. That is 32 MiB less two framebuffers, one skin and 48 thumbnails, rounded down.
5. Test the storage code on a flash memory imitated in RAM: erase whole 4 KiB sectors, write only to erased memory, and cut the power in the middle of a save.
6. Redraw only the LCD area and changed keys, and only when they change.

**Check**

- [ ] Every key on all 19 skins sends the right code. Test this automatically at the centre and near each corner of the key.
- [ ] Every key is at least 7 mm wide on the real screen. The screen has about 8.2 pixels per mm, so that is 58 pixels. List any key that is smaller.
- [ ] Opening and closing all 19 in a loop, 100 times, never passes the memory limit.
- [ ] The owner has used the simulator for a day and accepts the layout.

### Step 6: one command for everything

Add `cargo xtask` commands so anyone can repeat the checks. These do not exist yet; they are part of this step.

| Command | Does |
| --- | --- |
| `cargo xtask roms` | Checks that all 19 ROMs and skins exist and that hashes match |
| `cargo xtask test` | Runs the 19 open, calculate, save and reload checks |
| `cargo xtask speed` | Runs step 4 and writes the table |
| `cargo xtask touch` | Runs the key area checks |
| `cargo xtask firmware` | Builds the firmware crate for the ESP32-P4 target |
| `cargo xtask simulate` | Runs all of the above and prints one pass or fail table |

CI has no ROMs, so it runs only the builds, formatting, lints and tests that need no ROM.

- [ ] `cargo xtask simulate` passes on a clean checkout on a second PC.

## Buying gate

The owner decides; the developer supplies the results. A PC cannot prove the real screen, touch, battery or memory speed, so some risk remains even after a full pass.

| Result on the PC | Decision |
| --- | --- |
| All 19 pass speed, memory and touch | Buy the board |
| Only TI or HP graphing models fail after step 2 | Owner chooses: buy for the 15 others, or stop |
| Any Casio scientific or vintage model fails | Do not buy. Fix it first or use another path |

Before ordering:

- [ ] The seller confirms in writing that the chip is **ESP32-P4 revision v3.x**. The Rust library `esp-hal` does not support older chips, and Waveshare has sold both under one product name.
- [ ] The item is the 7-inch **720 × 1280** version, not the 1024 × 600 “7B”.
- [ ] The order includes the case and battery, and the battery capacity is stated.
- [ ] The seller accepts returns. Note the last return date.

## When the board arrives

Run these tests in order, inside the return period. Stop and tell the owner at the first failure.

1. Run `espflash board-info`. The revision must be v3.0 or later.
2. Run Waveshare’s own demo. The picture and touch must work.
3. Light the backlight from Rust (GPIO26), then show colour bars through `esp_hal::mipi_dsi`.
4. Run `app\install.cmd`, which writes the program, ROMs and skins to flash. All 19 calculators must open with no card in the slot.
5. Read touch points, and check all four corners.
6. Run the slowest calculator from step 4 and compare its real speed with the PC estimate.
7. Run the screen, emulator and saves to flash together for one hour. There must be no flicker or underrun.

### Board values

These come from [Waveshare’s example code](https://github.com/waveshareteam/ESP32-P4-WIFI6-Touch-LCD-X). Check them against the current version.

| Part | Value |
| --- | --- |
| Panel | ILI9881C, two lanes, 1,000 Mbps, 80 MHz pixel clock |
| Horizontal | Sync 50, back porch 239, front porch 33 |
| Vertical | Sync 30, back porch 20, front porch 2 |
| Panel power chip | I2C address 0x45, set up before the panel |
| Panel reset and backlight | GPIO27 and GPIO26 |
| Touch I2C | SDA GPIO7, SCL GPIO8; try addresses 0x5D and 0x14 |

### Flash layout

The board starts from flash and has room there for everything, so no card or file system is needed. The PC program `pack` adds the ROMs and skins to the program; [`ui/src/flash.rs`](../ui/src/flash.rs) reads them and holds the saves.

| From | Contents |
| --- | --- |
| 0 | The program |
| `0x210000` | ROMs and skins of all 19 calculators, compressed to 5.8 MB |
| `0x890000` | Saves: two compressed slots per calculator. Installing an update keeps them |
| `0x1000000` | End of the part that is used, 16 of the 32 MB |

### Firmware order

1. **Core split.** Core 0 runs the UI, touch and saves. Core 1 runs only the emulator.
2. **Memory.** Keep two framebuffers, one skin, 48 thumbnails and one open calculator in PSRAM. Keep the CPU state and small guest RAM in internal memory. Run the program from PSRAM too, so that writing a save to flash does not stop the display.
3. **First calculator.** Get `fx-991ex` working from start to finish before adding another.
4. **Then** `plus`, `vintage`, `saturn`, `ti-68k` and `ti-z80`, one family at a time.
5. **Saves.** Save on return to the catalog, after five idle seconds, and on low battery.
6. **Power.** Slow or stop the emulator when `idle()` is true, then dim the screen.

- [ ] All 19 calculate correctly on the device.
- [ ] Pulling the power 20 times during saves never loses both copies.
- [ ] Battery life is measured and written down.

### Missing or experimental Rust support

Status on 25 December 2026, esp-hal 1.3.0. Check again before starting.

| Part | State |
| --- | --- |
| MIPI-DSI, PSRAM, 2D accelerator | Work, but experimental; the API can change |
| ILI9881C panel driver | No crate found; port Waveshare’s setup table |
| Touch | The `gt911` crate accepts only chip ID 911, and this board may differ; write a small polling driver |
| Backlight dimming | Not in esp-hal for this chip; needs register code |

If the Rust display driver blocks progress for more than a week, use Waveshare’s ESP-IDF drivers in C and link `calc-core` and `ui-shared` as a Rust static library.

## Raspberry Pi alternative

Start `super-calculator-pi` only if the owner wants the Casio graphing models, ClassPad or TI-84 Evo in a dedicated device. The existing app should run there with little change, but this has not been tested.

1. Borrow a Raspberry Pi 5 before buying one. Install 64-bit Raspberry Pi OS.
2. Build `super-calculator-lite` on it with `cargo build --release`, and copy in the ROM folder.
3. Run the 24 calculator tests, then time `fx-cg50` and the ClassPad from opening to a finished graph.
4. If the owner accepts the speed, buy the Raspberry Pi Touch Display 2 and a matching case. It is 7 inches and 720 × 1280 portrait.
5. Start the app full screen at boot with a `systemd` service and a single-app Wayland session such as `cage`.
6. Keep only start-up files, settings and build notes in this repo. App changes belong in `super-calculator-lite`.

The official display and case include no battery. Plan for a USB-C power bank or an add-on battery board.

## Reporting and references

After each step, send the owner:

- the commit and the step’s completed checklist
- the updated `docs/results.md`
- anything that failed, with the exact command and output
- any decision needed before the next step

### Open questions for the owner

- [ ] Where is the local ROM folder, and does it use the `<id>/guest.bin` layout?
- [ ] Is it acceptable for old TI and HP graphing saves to stop loading after step 2?
- [ ] Are the TI and HP graphing models essential, or can they be dropped if they stay too slow?
- [ ] Will the finished device be given or sold to anyone? The code is GPL-3.0-or-later, so the source must then be offered too, and the ROMs must not be included.

### References

- [Super Calculator Lite](https://github.com/abusayed0206/super-calculator-lite): crates, tests and `how-to/images.csv`
- [Feasibility report](https://claude.ai/artifact/Hsbh6JDuGG392aa9mifG47): full memory map and hardware comparison; it is private until the owner shares it
- [esp-hal documentation](https://docs.espressif.com/projects/rust/esp-hal/main/index.html) and [source](https://github.com/esp-rs/esp-hal)
- [Waveshare board code](https://github.com/waveshareteam/ESP32-P4-WIFI6-Touch-LCD-X) and [chip revision notes](https://github.com/waveshareteam/ESP32-P4-WIFI6-Touch-LCD-X/blob/main/docs/silicon-revisions.md)
