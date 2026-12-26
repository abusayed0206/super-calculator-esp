"""Estimates the speed on the ESP32-P4 with its memory delays, for four ways to set up the chip.

    python3 memory.py <roms> <scripts> <plugin.so>
"""
import concurrent.futures
import pathlib
import re
import struct
import subprocess
import sys
import tempfile

roms, scripts, plugin = map(pathlib.Path, sys.argv[1:4])
ELF = "speed/target/riscv32imafc-unknown-none-elf/release/speed"
SETUPS = ["flash-as-built", "flash-fast", "psram-256K", "psram-512K"]
sections = subprocess.run(["readelf", "-SW", ELF], capture_output=True, text=True, check=True).stdout
start, _, size = re.search(r"\.rodata\s+PROGBITS\s+(\w+)\s+(\w+)\s+(\w+)", sections).groups()
data = int(start, 16) + int(size, 16)


def run(script):
    with tempfile.TemporaryDirectory() as folder:
        load = []
        for name, content, at in (("keys", script.read_bytes().rstrip(b"\n"), "0x81000000"),
                                  ("guest", (roms / script.stem / "guest.bin").read_bytes(), "0x81100000")):
            path = pathlib.Path(folder, name)
            path.write_bytes(struct.pack("<I", len(content)) + content)
            load += ["-device", f"loader,file={path},addr={at},force-raw=on"]
        done = subprocess.run(["qemu-system-riscv32", "-M", "virt", "-cpu", "rv32", "-m", "128M", "-nographic",
                               "-bios", "none", "-icount", "shift=0", "-kernel", ELF, *load,
                               "-plugin", f"{plugin.resolve()},data={data:#x}", "-d", "plugin",
                               "-D", f"{folder}/log"], capture_output=True, text=True, stdin=subprocess.DEVNULL)
        log = pathlib.Path(folder, "log")
        return script.stem, done.returncode, (log.read_text() if log.exists() else "") + done.stdout + done.stderr


with concurrent.futures.ThreadPoolExecutor(4) as pool:
    results = list(pool.map(run, sorted(scripts.glob("*.txt"))))
print("Clock ticks in the busiest second, out of 400 M: after the start / during it")
print("| Calculator | " + " | ".join(SETUPS) + " |")
print("|---|" + "---:|" * len(SETUPS))
failed = False
for name, code, text in results:
    seconds, misses = {}, {}
    for part, setup, second, code_misses, data_misses in re.findall(r"memory (\d) (\S+) (\d+) (\d+) (\d+)", text):
        seconds[setup, int(part)] = int(second)
        misses[setup, int(part)] = int(code_misses), int(data_misses)
    if code or len(seconds) != 16:
        failed = True
        print(f"| {name} | stopped: {text[-300:]!r} |")
        continue
    print(f"| {name} | " + " | ".join(
        f"{max(seconds[s, p] for p in (1, 2, 3)) / 1e6:.0f} / {seconds[s, 0] / 1e6:.0f}" for s in SETUPS) + " |")
sys.exit(failed)
