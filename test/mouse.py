#!/usr/bin/env python3
"""Styrer spillet i VICE med rigtige tastetryk (taltastatur = joystick i port 2) og aflæser hukommelsen."""
import os, socket, struct, subprocess, sys, time

ROMS = os.environ.get("VICE_ROMS", "/mnt/gamesNTFS/Games/Emulator/C64/SDL2VICE-3.9-win64/C64")
with socket.socket() as _p:        # en ledig port, så en gammel VICE aldrig aflæses ved en fejl
    _p.bind(("127.0.0.1", 0))
    PORT = _p.getsockname()[1]
UP, DOWN, LEFT, RIGHT, FIRE = 1, 2, 4, 8, 16
labels = {}
for line in open("build/mousefake.lbl"):
    _, addr, name = line.split()
    labels[name.lstrip(".")] = int(addr, 16)

DISPLAY = ":97"
xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1024x768x24"], stderr=subprocess.DEVNULL)
time.sleep(1)
env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11"}
env.pop("WAYLAND_DISPLAY", None)
wm = subprocess.Popen(["openbox"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
time.sleep(1)
vice = subprocess.Popen(["x64sc", "-default", "-sounddev", "dummy",
    "-kernal", ROMS + "/kernal-901227-03.bin", "-basic", ROMS + "/basic-901226-01.bin",
    "-chargen", ROMS + "/chargen-901225-01.bin", "-reu", "-reusize", "512", "-autostartprgmode", "1", "-joydev2", "1",
    "-binarymonitor", "-binarymonitoraddress", f"ip4://127.0.0.1:{PORT}",
    "-autostart", "build/mousefake.prg"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    env=env, start_new_session=True)

def connect():
    for _ in range(100):
        try:
            return socket.create_connection(("127.0.0.1", PORT), timeout=10)
        except OSError:
            time.sleep(0.2)
    raise SystemExit("ingen forbindelse til VICE")

def recv(s, n):
    b = b""
    while len(b) < n:
        c = s.recv(n - len(b))
        if not c:
            raise SystemExit("VICE lukkede forbindelsen")
        b += c
    return b

rid = 0
def cmd(s, code, body=b""):
    global rid
    rid += 1
    s.sendall(struct.pack("<BBIIB", 2, 2, len(body), rid, code) + body)
    while True:
        _, _, ln, _, err, r = struct.unpack("<BBIBBI", recv(s, 12))
        data = recv(s, ln)
        if r == rid:
            if err:
                raise SystemExit(f"monitorfejl {err} på kommando {code:#x}")
            return data

def peek(s, name, offset=0):
    a = labels[name] + offset
    return cmd(s, 0x01, struct.pack("<BHHBH", 0, a, a, 0, 0))[2]

def run(s, secs):
    cmd(s, 0xAA)
    time.sleep(secs)


def wr(s, addr, v):
    cmd(s, 0x02, struct.pack("<BHHBH", 0, addr, addr, 0, 0) + bytes([v]))

def xdo(*args):
    subprocess.run(["xdotool", *args], env=env, check=False, capture_output=True)

def press(s, key, secs=0.3):
    run(s, 0.3)
    xdo("keydown", key)
    time.sleep(secs)
    xdo("keyup", key)
    time.sleep(0.3)

failed = []
def check(name, ok, info=""):
    print(("OK   " if ok else "FEJL ") + name, info)
    if not ok:
        failed.append(name)

# Testbygning med build/mousefake.prg: musens X/Y og knap styres fra RAM $CF00-$CF02.
# Knap: 0x00 = trykket, 0x10 = sluppet (samme som bit 4 på port 1).
try:
    s = connect()
    run(s, 25)                                  # indlæsning og titelskærm
    win = subprocess.run(["xdotool", "search", "--onlyvisible", "--class", "x64sc|vice|Vice|X64"], env=env, capture_output=True, text=True).stdout.split()
    for w in win:
        xdo("windowactivate", "--sync", w)
    wr(s, 0xCF02, 0x10)                         # knap sluppet fra start
    wr(s, 0xCF00, 0x40); wr(s, 0xCF01, 0x40)
    run(s, 0.5)
    wr(s, 0xCF02, 0x00); run(s, 0.2)            # klik på titelskærmen starter banen uden tastatur
    wr(s, 0xCF02, 0x10); run(s, 2)
    check("klik på titel starter banen", peek(s, "_out") > 0 or peek(s, "_curx") != 80, f"ude={peek(s, '_out')}")
    wr(s, 0xCF00, 0x4A); run(s, 0.6)            # mus virker uden klik i banen
    check("mus flytter uden forudgående klik", peek(s, "_curx") != 80, f"curx={peek(s, '_curx')}")
    wr(s, 0xCF00, 0x40); run(s, 0.4)            # udgangspunkt
    x0, y0 = peek(s, "_curx"), peek(s, "_cury")
    wr(s, 0xCF00, 0x4A); run(s, 0.6)            # +10 -> begrænses til +6
    x1 = peek(s, "_curx")
    check("mus til højre, begrænset til 6", x1 == min(x0 + 6, 159), f"{x0} -> {x1}")
    wr(s, 0xCF00, 0x4D); run(s, 0.6)            # +3
    x2 = peek(s, "_curx")
    check("mus til højre, små skridt", x2 == min(x1 + 3, 159), f"{x1} -> {x2}")
    wr(s, 0xCF00, 0x37); run(s, 0.6)            # -22 -> begrænses til -6
    x3 = peek(s, "_curx")
    check("mus til venstre, begrænset til -6", x3 == max(x2 - 6, 0), f"{x2} -> {x3}")
    y = 0x40
    for _ in range(30):                         # ned til bunden af feltet
        y += 6
        wr(s, 0xCF01, y & 0xFF); run(s, 0.25)
    cy = peek(s, "_cury")
    check("mus ned, stopper ved bunden", cy == 198, f"cury={cy}")
    wr(s, 0xCF00, 0x40 + 0x10); run(s, 0.4)    # klik på bundlinjen vælger evne efter x
    cx = peek(s, "_curx")
    wr(s, 0xCF02, 0x00); run(s, 0.3)            # tryk
    wr(s, 0xCF02, 0x10); run(s, 0.4)            # slip
    check("mus-klik på bundlinjen vælger evne", peek(s, "_skill") == min(cx // 32, 4), f"curx={cx} skill={peek(s, '_skill')}")
    check("klik forbruges", peek(s, "_fire") == 0)
    press(s, "1")
    check("tastatur virker stadig (tast 1)", peek(s, "_skill") == 0, peek(s, "_skill"))
    wr(s, 0xCF02, 0x00); run(s, 0.3)            # knap holdes nede: ingen ny evnevalg
    press(s, "3")
    wr(s, 0xCF02, 0x10); run(s, 0.4)
    check("tast 3 vælger BRO", peek(s, "_skill") == 2, peek(s, "_skill"))
finally:
    os.killpg(vice.pid, 9)
    wm.kill()
    xvfb.kill()
sys.exit(1 if failed else 0)
