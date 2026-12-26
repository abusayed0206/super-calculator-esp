"""The parts of the Waveshare board around the emulated ESP32-P4: panel, panel power chip and
GT911 touch. Plays a script of taps and keeps pictures of the panel.

    python3 play.py <esp-emulator>/tools <port> <folder for pictures>
"""
import argparse
import pathlib
import sys
import time

sys.path.insert(0, sys.argv[1])
from cosim_tcp import wire  # noqa: E402
from cosim_tcp.device import Session  # noqa: E402
from cosim_tcp.devices.dsi_view import DsiView  # noqa: E402
from cosim_tcp.picture import png  # noqa: E402

SCL, SDA, POWER, TOUCH = 8, 7, 0x45, 0x5D
MENU_BUTTON, SCREEN_BUTTON, BATTERY = 46, 47, 20
# Seconds of the chip's time to wait, then what to do: a tap, a button, the name of a
# picture, a battery voltage behind the two resistors, or a power cut.
SCRIPT = [
    (4, "1-menu"),
    (0, (300, 216)), (4, "2-fx-991ex"),
    (0, (167, 919)), (0.4, (457, 1000)), (0.4, (263, 919)), (0.4, (553, 1166)), (1.5, "3-7x8"),
    (0, (60, 28)), (2, "4-menu"),
    (0, (300, 600)), (4, (131, 1229)), (2, (589, 719)), (0.8, (130, 465)), (1, (245, 634)),
    (0.6, (131, 890)), (0.6, (360, 465)), (1, (474, 1059)), (5, "5-ti-84-plot"),
    (0, (60, 28)), (2, (300, 216)), (4, "6-fx-991ex-again"),
    # Screen off and on, then the menu by its button.
    (0, SCREEN_BUTTON), (2, SCREEN_BUTTON), (1, "8-screen-on"), (0, MENU_BUTTON), (1, "9-menu-button"),
    # The power switch, seven seconds after the last key.
    (0, (300, 216)), (4, (263, 919)), (0.4, (457, 1000)), (0.4, (167, 919)), (0.4, (553, 1166)),
    (1.5, "10-8x7"), (7, "power cut"), (5, "11-started-again"), (0, (300, 216)), (4, "12-8x7-again"),
    (0, (60, 28)),
]
# Then every calculator once. Closing it saves it.
for row in range(19):
    SCRIPT += [(2, (300, 56 + 64 * row + 32)), (5, f"all-{row + 1:02}"), (0, (60, 28))]
SCRIPT += [(2, "7-menu"), (0, {"millivolts": 1130}), (12, "13-battery-low")]
PRESS = 0.12


class Board(DsiView):
    name = "board"

    def __init__(self, folder):
        super().__init__(argparse.Namespace(vc=0, commands=False, every=1e9, out=""))
        self.folder = folder
        self.steps = list(SCRIPT)
        self.due = None
        self.finger = self.fresh = None
        self.up = 0
        self.power = []
        self.commands = self.polls = 0
        self.pointer = 0
        self.began = time.monotonic()
        self.shown = {}

    def claims(self):
        return [wire.analog_claim(BATTERY), wire.en_claim(), wire.gpio_claim(1 << MENU_BUTTON | 1 << SCREEN_BUTTON),
                wire.dsi_claim(0), wire.i2c_claim(POWER, SCL, SDA), wire.i2c_claim(TOUCH, SCL, SDA)]

    def dsi(self, event):
        self.commands += event[0] == "command"
        super().dsi(event)

    def i2c(self, t):
        if t.addr == POWER:
            self.power.append(bytes(t.write).hex())
            return True, bytes(t.read_len)
        if len(t.write) >= 2:
            self.pointer = t.write[0] << 8 | t.write[1]
            if self.pointer == 0x814E and len(t.write) > 2:
                self.fresh = False
        if not t.read_len:
            return True, b""
        if self.pointer == 0x8140:
            data = b"911\0"
        elif self.pointer == 0x814E:
            self.polls += 1
            data = bytes([0x80 | (self.finger is not None) if self.fresh else 0])
        elif self.pointer == 0x814F and self.finger:
            (x, y) = self.finger
            data = bytes([0, x & 255, x >> 8, y & 255, y >> 8])
        else:
            data = b""
        return True, data.ljust(t.read_len, b"\0")[:t.read_len]

    def start(self, now):
        self.bus.send(wire.analog_drive(now, BATTERY, 1310))

    def tick(self, now):
        now /= 1e9
        if self.due is None:
            self.due = now + self.steps[0][0]
        if self.finger and now >= self.up:
            self.finger, self.fresh = None, True
            self.due = now + self.steps[0][0]
        if self.finger or now < self.due:
            return
        what = self.steps.pop(0)[1]
        if what == "power cut":
            at = self.bus.now
            self.bus.send(wire.en_drive(at, False))
            self.bus.send(wire.en_drive(at + 300_000_000, True))
        elif isinstance(what, dict):
            self.bus.send(wire.analog_drive(self.bus.now, BATTERY, what["millivolts"]))
        elif isinstance(what, str):
            shown = self.render()
            print(f"{what}: chip {now:.1f} s, PC {time.monotonic() - self.began:.0f} s, "
                  f"frame {self.frame_no}, {self.polls} touch polls", flush=True)
            if shown:
                self.shown[what] = bytes(self.fb)
                (self.folder / f"{what}.png").write_bytes(png(*shown))
        elif isinstance(what, int):
            at = self.bus.now
            self.bus.drive(what, False, at)
            self.bus.drive(what, True, at + int(PRESS * 1e9))
        else:
            self.finger, self.fresh, self.up = what, True, now + PRESS
        if self.steps:
            self.due = now + self.steps[0][0]
        else:
            self.finish()

    def idle(self):
        pass

    def closed(self):
        print(f"panel power: {self.power}; {self.commands} panel commands; "
              f"{self.width}x{self.height}; {len(self.steps)} steps left", flush=True)
        if self.steps:
            self.failure = "the emulator stopped early"
        elif self.shown["6-fx-991ex-again"] != self.shown["3-7x8"]:
            self.failure = "the calculator did not come back as it was"
        elif self.power[4:6] != ["9600", "96ff"] or self.shown["8-screen-on"] != self.shown["3-7x8"]:
            self.failure = "the screen button does not work"
        elif self.shown["9-menu-button"] != self.shown["1-menu"]:
            self.failure = "the menu button does not work"
        elif self.shown["11-started-again"] != self.shown["1-menu"]:
            self.failure = "it did not start again after the power cut"
        elif self.shown["12-8x7-again"] != self.shown["10-8x7"]:
            self.failure = "the power cut lost the calculation"
        elif self.shown["13-battery-low"] == self.shown["7-menu"]:
            self.failure = "the battery level does not change"
        elif not self.shown["1-menu"] == self.shown["4-menu"] == self.shown["7-menu"]:
            self.failure = "the menu looks different"
        elif len({v for k, v in self.shown.items() if k.startswith("all") or k == "1-menu"}) != 20:
            self.failure = "a calculator did not open"


folder = pathlib.Path(sys.argv[3])
folder.mkdir(parents=True, exist_ok=True)
sys.exit("\n".join(Session(int(sys.argv[2]), [Board(folder)]).run()) or None)
