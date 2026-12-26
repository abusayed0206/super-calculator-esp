"""Shows where the firmware is: samples pc and ra of the first core through the debug port.

    python3 where.py <port> <firmware.elf>
"""
import socket
import subprocess
import sys
import time

s = socket.create_connection(("127.0.0.1", int(sys.argv[1])))
s.settimeout(20)


def reply():
    data = b""
    while True:
        data += s.recv(4096)
        start = data.find(b"$")
        if start >= 0 and data.find(b"#", start) >= 0 and len(data) >= data.find(b"#", start) + 3:
            s.sendall(b"+")
            return data[start + 1:data.find(b"#", start)].decode()


def ask(text, wait=True):
    s.sendall(b"$%s#%02x" % (text.encode(), sum(text.encode()) & 255))
    return reply() if wait else None


print("status", ask("?"))
main = subprocess.run(["llvm-symbolizer", "-e", sys.argv[2], "0x4008318e"], capture_output=True, text=True).stdout
print("interrupted at", " < ".join(main.split("\n")[:12]))
for name, at, count in (
    ("interrupt status", 0x500D6200, 12), ("map of 24 DMA, 86 DSI bridge", 0x500D6060, 1), ("", 0x500D6158, 1),
    ("clocks", 0x500E6014, 4), ("resets", 0x500E60C0, 4),
    ("DMA id, cfg, enable", 0x50081000, 8), ("DMA status", 0x50081030, 4),
    ("DMA channel", 0x50081100, 12), ("DMA channel status", 0x50081180, 8),
    ("DSI bridge interrupts", 0x500A0850, 4), ("card interrupts", 0x50083040, 4),
):
    raw = ask(f"m{at:x},{count * 4:x}")
    try:
        data = bytes.fromhex(raw)
        print(f"{name:28} {at:#x}", *(f"{int.from_bytes(data[i:i + 4], 'little'):08x}" for i in range(0, len(data), 4)))
    except ValueError:
        print(name, hex(at), raw)
for _ in range(6):
    regs = ask("g")
    word = lambda n: int.from_bytes(bytes.fromhex(regs[n * 8:n * 8 + 8]), "little")  # noqa: E731
    for name, at in ("pc", word(32)), ("ra", word(1)):
        out = subprocess.run(["llvm-symbolizer", "-e", sys.argv[2], hex(at)], capture_output=True, text=True)
        print(name, hex(at), " < ".join(out.stdout.split("\n")[:8]))
    ask("c", wait=False)
    time.sleep(0.3)
    s.sendall(b"\x03")
    reply()
ask("c", wait=False)
