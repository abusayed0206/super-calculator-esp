# Build the handheld

What to buy, how to connect it, and how to put the software on it.

> [!WARNING]
> The software runs in Espressif's emulator, but nobody has run it on a real board yet. Buy the board
> first, try it over USB, and get the rest only when it works. Online shops in the EU normally
> give you 14 days to return it.

Facts about the board come from Waveshare's [documentation](https://docs.waveshare.com/ESP32-P4-WIFI6-Touch-LCD-X)
and its two schematics, [main board](https://files.waveshare.com/wiki/ESP32-P4-WIFI6-Touch-LCD-X/ESP32-P4-WIFI6-Touch-LCD-X-Schematic.pdf)
and [adapter board](https://files.waveshare.com/wiki/ESP32-P4-WIFI6-Touch-LCD-X/ESP32-P4-Connect-Adapter-Schematic.pdf).
Prices are from 26 December 2026.

## 1. What to buy

| Part | Which one | Price | Needed |
|---|---|---:|---|
| Board | **Waveshare ESP32-P4-WIFI6-Touch-LCD-7**, 720 x 1280 | about 90 to 102 € | yes |
| Memory card | microSD, 8 to 32 GB, from a known maker | about 5 to 10 € | yes |
| Cable | USB-C that carries data, not only power | - | yes |
| Battery | LiPo, 3.7 V, **3000 mAh or more**, with protection circuit | about 10 € | for use without a cable |
| Buttons | 2 push buttons that close while pressed, and 3 jumper wires | about 5 € | no |
| Case | 3D print, see below | - | no |

### The right board

- The name must end in **LCD-7**, with **720 x 1280** pixels. Article number 30738 or 33147 (`-EN`).
- **Not the 7B.** It looks the same but has 1024 x 600 pixels, and this software does not support it.
- The chip must be revision 3, called **ESP32-P4NRW32X**. Without the X it is
  [revision 1](https://documentation.espressif.com/esp32-p4_datasheet_en.pdf), and the software does not
  start. Waveshare's own page names the X chip, but BerryBase's page does not, so ask before you order:

  > Is the chip on this board an ESP32-P4NRW32X, revision 3.x?

| Shop | Price | Seen on 26 December 2026 |
|---|---:|---|
| [BerryBase](https://www.berrybase.de/waveshare-esp32-p4-wifi6-touch-lcd-ips-touchdisplay-kapazitiv-wifi-6-bluetooth-5-usb-c-mipi-01a18b92fc1b715e84f47c9a9a1b4485) | 89.90 € | not available |
| [Eckstein](https://eckstein-shop.de/waveshare-esp32-p4-wifi6-touch-lcd-7-hmi-touchdisplay) | 101.90 € plus shipping | from a search result; stock not checked |
| [Waveshare](https://www.waveshare.com/esp32-p4-wifi6-touch-lcd-7-8-10.1.htm) | $75 to $89 for all sizes, with or without battery | shipping, duty and tax are extra |

### The battery

The charger on the board is set to about 1.33 A, so a small battery would be charged too fast.
Use at least 3000 mAh. The socket has two pins 1.25 mm apart (Waveshare says 1.2 mm), which is
**smaller than the common JST-PH plug**.

- **Easiest:** order the board from Waveshare with its battery, so that the plug and the polarity match.
- **Or:** a protected cell such as the [EREMIT 4000 mAh](https://www.eremit.de/p/eremit-3-7v-4-000mah-high-cap)
  (9.90 €, 90 x 60 x 6 mm). It has a JST-PH plug, so its wires must be joined to the short battery cable
  that comes with the board. The page does not give the highest charge current; ask for at least 1.4 A.

### The case

[Case by 777anton](https://www.thingiverse.com/thing:7433861) (CC BY-SA) is made for the LCD-7, for a wall
or desk. No case with room for a battery was found for this exact board. Many models online are for
the 7B. Waveshare offers [3D files of the board](https://files.waveshare.com/wiki/ESP32-P4-WIFI6-Touch-LCD-X/3D.zip)
to design one. The threads on the back are M2.5, 4 mm deep.

## 2. Switches

### Power switch: already there

The board has a slide switch. It cuts the power completely, and the battery still charges while it
is off. **You do not need to add one.**

Switching off needs no preparation: a calculator is saved five seconds after the last key, when you go
back to the menu, and when you turn the screen off.

If the case hides the switch, a larger one can be soldered to it. On the adapter board, the switch `SW2`
connects `SYS_EN` to `GND` when it is on. Wire the new switch to the same two contacts and leave the
original one off. Do not put a switch into the battery wire instead: then the battery would not charge
while it is off.

### Two extra buttons: optional

| Button | Pin | Does |
|---|---|---|
| Menu | `IO46` | Saves the calculator and goes back to the menu |
| Screen | `IO47` | Saves and turns the screen light off; pressing it again continues |

Each button goes between its pin and `GND`. No resistors are needed. The names are printed next to the
40-pin header:

```text
      40-pin header, end next to the camera sockets

      IO48   GND
      IO47   IO52      IO47 ----[ Screen button ]----+
      IO46   IO51      IO46 ----[ Menu button   ]----+
      GND    IO50      GND  -------------------------+
```

Disconnect USB and the battery first. Never connect a button to `5V` or `3V3`. Without buttons,
nothing changes.

The screen button does not switch the board off, so the battery still empties. Use the slide switch
for the night.

## 3. Prepare the memory card

You need your own ROM folder: `<id>/guest.bin` and `<id>/face.png` for each calculator.

1. Format the card as **FAT32**. Windows does this for cards up to 32 GB. This deletes everything on it.
2. Write the files. Replace `E:\` with the letter of your card:

   ```powershell
   $env:SUPERCALC_ROMS = "D:\path\to\roms"; .\app\card.exe E:\
   ```

3. The card now holds one folder per calculator. Put it into the slot on the back.

## 4. Put the software on the board

`tools/ci.sh` puts three files into `app/`: `firmware.bin` for the board, `card.exe` for the memory card
and `simulator.exe` for Windows. None of them contains a ROM.

1. Leave the battery disconnected.
2. Connect the USB-C port called **USB TO UART** to the PC, and slide the power switch on.
3. Open [Espressif's web flasher](https://espressif.github.io/esptool-js/) in Chrome or Edge, press
   Connect and choose the serial port.
4. Choose `firmware.bin`, set the address to `0x0`, and press Program.
5. Press RESET on the board.

If no serial port appears, install the [CH343 driver](https://www.wch-ic.com/downloads/CH343SER_EXE.html). If
the connection fails, hold BOOT, press RESET, release BOOT and try again.

With [espflash](https://github.com/esp-rs/espflash/releases) it is one command:

```powershell
espflash write-bin --chip esp32p4 0x0 app\firmware.bin
```

## 5. First start

Work through this over USB, **before** you buy a battery.

- [ ] The connection log says chip revision v3.0 or later.
- [ ] After about two seconds, the menu shows 19 calculators in the right colours.
- [ ] Tapping a name opens that calculator, and keys react where you touch them.
- [ ] `7 x 8` gives 56.
- [ ] Type something, wait five seconds, slide the switch off and on. It is still there.
- [ ] The HP 48GX and TI-89 Titanium are fast enough for you. They are the slowest.

| Problem | Likely reason |
|---|---|
| Nothing at all | Power switch, or a cable without data. Look at the log: `espflash monitor` |
| "invalid chip revision" or an endless restart | Chip of revision 1: return the board |
| Light, but no picture | Panel settings. Keep the log |
| Menu, but "No memory card" | Card not FAT32, or not pushed in. Restart after inserting it |
| "guest.bin: ..." after a tap | The files are missing on the card |
| Picture, but no touch | Look for "no touch controller" in the log |

## 6. Connect the battery

Only when everything above works.

1. Unplug USB and slide the switch off.
2. **Measure the polarity with a multimeter.** `BAT + -` is printed next to the socket. Plugs of different
   sellers are wired differently, and a wrong one can destroy the board or start a fire.
3. Plug it in, slide the switch on, and check that it starts without USB.
4. Connect USB. The light shows that it charges. Stay near it the first time and stop if the battery gets
   warm: the board does not measure the battery's temperature.

Do not press, bend or pierce the battery, and leave a millimetre or two of space around it in the case.

## Not there yet

- **Battery level.** The board can measure it on `GPIO20`, but the software does not show it. The board
  and the battery's own circuit switch off when it is empty.
- **Running time** is unknown until someone measures it.
- Brightness, sound, Wi-Fi and real sleep.
