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
