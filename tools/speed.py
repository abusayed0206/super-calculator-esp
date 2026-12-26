"""Runs every key script on an emulated RISC-V processor and prints the speed table.

One ESP32-P4 core runs at most 400 million instructions per second. Up to 130 million passes even
if each takes three clock ticks.
"""
import concurrent.futures
import pathlib
import struct
import subprocess
import sys
import tempfile

roms, scripts = map(pathlib.Path, sys.argv[1:3])
ELF = "speed/target/riscv32imafc-unknown-none-elf/release/speed"
LIMIT = 1500


def loaded(folder, name, data):
    path = pathlib.Path(folder, name)
    path.write_bytes(struct.pack("<I", len(data)) + data)
    return path


def run(script):
    with tempfile.TemporaryDirectory() as folder:
        guest = loaded(folder, "guest", (roms / script.stem / "guest.bin").read_bytes())
        keys = loaded(folder, "keys", script.read_bytes().rstrip(b"\n"))
        command = ["qemu-system-riscv32", "-M", "virt", "-cpu", "rv32", "-m", "128M", "-nographic",
                   "-bios", "none", "-icount", "shift=0", "-kernel", ELF,
                   "-device", f"loader,file={keys},addr=0x81000000,force-raw=on",
                   "-device", f"loader,file={guest},addr=0x81100000,force-raw=on"]
        try:
            done = subprocess.run(command, capture_output=True, text=True, timeout=LIMIT,
                                  stdin=subprocess.DEVNULL)
            return script.stem, done.returncode, done.stdout + done.stderr
        except subprocess.TimeoutExpired as e:
            return script.stem, -1, (e.stdout or b"").decode() + "timeout"


def verdict(second):
    return "pass" if second <= 130e6 else "optimise" if second <= 400e6 else "FAIL"


with concurrent.futures.ThreadPoolExecutor(4) as pool:
    results = list(pool.map(run, sorted(scripts.glob("*.txt"))))
print("| Calculator | Busiest second: start | simple | slow | idle | Busiest 0.1 s, as a rate "
      "| One redraw | Opening | Peak memory | Result |")
print("|---|---:|---:|---:|---:|---:|---:|---:|---:|---|")
failed = False
for name, code, text in results:
    parts, opening, peak = {}, 0, 0
    for line in text.splitlines():
        f = line.split()
        if f[:1] == ["part"]:
            parts[f[1]] = [int(v) for v in f[2:]]
        elif f[:1] == ["open"]:
            opening = int(f[1])
        elif f[:1] == ["end"]:
            peak = int(f[1])
    if code or len(parts) != 4:
        failed = True
        print(f"| {name} | stopped: {text[-300:]!r} |")
        continue
    m = lambda v: f"{v / 1e6:.1f} M"
    seconds = [parts[p][2] for p in ("start", "simple", "slow", "idle")]
    tenth = max(p[1] for p in parts.values()) * 10
    draw = max(p[3] for p in parts.values())
    print(f"| {name} | " + " | ".join(m(s) for s in seconds)
          + f" | {m(tenth)}/s | {m(draw)} | {m(opening)} | {peak / 2**20:.1f} MiB"
          + f" | {verdict(max(seconds))} |")
sys.exit(failed)
