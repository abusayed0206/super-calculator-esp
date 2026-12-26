# Build the handheld

**Buy one thing, connect one cable, double-click one file.** No SD card, no soldering, no case.

> [!WARNING]
> The software runs in Espressif's emulator, but nobody has run it on a real board yet. Try
> [every point of the check](#4-check) while you can still return the board.

Facts about the board come from Waveshare's [shop page](https://www.waveshare.com/esp32-p4-wifi6-touch-lcd-7-8-10.1.htm),
its [documentation](https://docs.waveshare.com/ESP32-P4-WIFI6-Touch-LCD-X) and its two schematics,
[main board](https://files.waveshare.com/wiki/ESP32-P4-WIFI6-Touch-LCD-X/ESP32-P4-WIFI6-Touch-LCD-X-Schematic.pdf)
and [adapter board](https://files.waveshare.com/wiki/ESP32-P4-WIFI6-Touch-LCD-X/ESP32-P4-Connect-Adapter-Schematic.pdf),
seen on 26 December 2026.

## 1. Buy

**[Waveshare ESP32-P4-WIFI6-Touch-LCD-7](https://www.waveshare.com/esp32-p4-wifi6-touch-lcd-7-8-10.1.htm?sku=30738)**

| Choose on the page | |
|---|---|
| 3.7V Lithium Batt | **Included** |
| Size | **7inch** |
| It must then say | **SKU 30738**, $85.99 |

Shipping, import tax and customs come on top. Waveshare says DHL takes 3 to 8 working days to Europe, and
that you can return it within 15 days. You also need a **USB-C cable that carries data**; the list of
contents names none.

- The version without battery is SKU 33147, `-EN`, for $80.99. German shops sell that one, for example
  [BerryBase](https://www.berrybase.de/waveshare-esp32-p4-wifi6-touch-lcd-ips-touchdisplay-kapazitiv-wifi-6-bluetooth-5-usb-c-mipi-01a18b92fc1b715e84f47c9a9a1b4485)
  for 89.90 €, not available that day.
- **Not the 7B.** It has 1024 x 600 pixels, and this software does not support it.

### What you get

| | |
|---|---|
| Housing | Finished, 193 x 124 x 15 mm, with glass front and holes for mounting |
| Screen | 7 inch IPS, 720 x 1280, 450 cd/m², ILI9881C |
| Touch | GT9271, 10 fingers |
| Processor | ESP32-P4NRW32X: revision 3, two RISC-V cores, up to 400 MHz |
| Memory | 32 MB PSRAM and 32 MB flash |
| Power | Battery, charger, on/off switch and a light for power and charging |
| Ports | Two USB-C, microSD slot (leave it empty), 40-pin socket on the back |
| Not used by this software | ESP32-C6 for Wi-Fi 6 and Bluetooth, camera, two microphones, speaker, microSD slot |

Waveshare does not say how large the battery is, or whether it is already built in. If it comes separately,
see [Connect the battery](#connect-the-battery).

## 2. Get the files

`tools/ci.sh` puts everything into `app/`. The programs hold no ROMs.

| File | |
|---|---|
| `install.cmd` | Double-click it to install or update |
| `firmware.bin` | The program for the board |
| `pack.exe` | Adds your ROMs and skins to it, as `handheld.bin` |
| `espflash.exe` | [Espressif community's tool](https://github.com/esp-rs/espflash) that writes it to the board |
| `simulator.exe` | The handheld on Windows |

`pack.exe` finds your ROMs like the simulator: in `SUPERCALC_ROMS`, or in a `roms` or `super-calculator/roms`
folder next to or above it. `handheld.bin` **contains your ROMs, so never publish it**.

**No SD card is needed.** All 19 calculators take 5.8 MB of the 32 MB flash memory on the board, and their saves
are kept there too. The software does not read a card if you insert one.

## 3. Install

1. Connect the USB-C port called **USB TO UART** to the PC, and slide the switch to **ON**.
2. Double-click `app\install.cmd`. If it asks for a port, choose the one of the board.
3. Wait for "Ready."

To update later, do the same again. Your saves stay.

If no port appears, install the [CH343 driver](https://www.wch-ic.com/downloads/CH343SER_EXE.html). If it cannot
connect, hold BOOT, press RESET, release BOOT and try again.

## 4. Check

- [ ] The installer names chip revision v3.0 or later.
- [ ] The menu shows 19 calculators, in the right colours, and a battery level.
- [ ] Tapping a name opens that calculator, and keys react where you touch them.
- [ ] `7 x 8` gives 56.
- [ ] Type something, wait seven seconds, slide the switch off and on. It is still there.
- [ ] It runs without the cable, and charges with it.
- [ ] The HP 48GX and TI-89 Titanium are fast enough for you. They are the slowest.

| Problem | Likely reason |
|---|---|
| Nothing at all | Switch is off, or a cable without data |
| Restarts endlessly | Run `app\espflash.exe monitor` and keep the text. A chip of revision 1 does not work |
| Light, but no picture | Panel settings. Keep the text of `espflash monitor` |
| "No calculators" after a tap | `pack.exe` did not run. Install again |
| Picture, but no touch | Look for "no touch controller" in the text |

## Using it

- **Switch off** with the slide switch at any time. A calculator is saved five seconds after the last key,
  and when you go back to the menu. The battery still charges while the switch is off.
- **Battery level:** at the right end of the bar, red from 15 %. It is an estimate from the voltage. While
  charging it reads too high, and without a battery it may show anything.

## Optional: two buttons

They plug into the socket on the back, with jumper wires. No soldering at the board, and no resistors.

| Button | Pin | Does |
|---|---|---|
| Menu | `GPIO46` | Saves the calculator and goes back to the menu |
| Screen | `GPIO47` | Saves and turns the screen light off; pressing it again continues |

Each button goes between its pin and `GND`:

```text
      Waveshare's pin numbers, seen from the back

      1  GPIO48   GND     2
      3  GPIO47   GPIO52  4      GPIO47 ----[ Screen button ]----+
      5  GPIO46   GPIO51  6      GPIO46 ----[ Menu button   ]----+
      7  GND      GPIO50  8      GND    -------------------------+
```

Slide the switch off and unplug USB first. Never connect a button to `5V` or `3V3`.

## Connect the battery

Only if it comes separately, or if you use another one.

1. Unplug USB and slide the switch off.
2. **Measure the polarity with a multimeter.** `BAT + -` is printed next to the socket. Plugs of different
   sellers are wired differently, and a wrong one can destroy the board or start a fire.
3. Another battery must be a 3.7 V lithium battery with protection circuit and at least 3000 mAh, because the
   charger is set to about 1.33 A. The socket is smaller than the common JST-PH plug.
4. Stay near it the first time it charges, and stop if it gets warm: the board does not measure the
   battery's temperature.

## Not there yet

- **Running time** is unknown until someone measures it.
- Whether it is charging: the board only shows that with its light.
- Brightness, sound, Wi-Fi and real sleep.
