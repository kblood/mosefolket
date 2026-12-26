#!/usr/bin/env python3
"""Styrer spillet i VICE med rigtige tastetryk (taltastatur = joystick i port 2) og aflæser hukommelsen."""
import os, socket, struct, subprocess, sys, time

ROMS = os.environ.get("VICE_ROMS", "/mnt/gamesNTFS/Games/Emulator/C64/SDL2VICE-3.9-win64/C64")
with socket.socket() as _p:        # en ledig port, så en gammel VICE aldrig aflæses ved en fejl
    _p.bind(("127.0.0.1", 0))
    PORT = _p.getsockname()[1]
UP, DOWN, LEFT, RIGHT, FIRE = 1, 2, 4, 8, 16
labels = {}
for line in open("build/mosefolket.lbl"):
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
    "-controlport1device", "3", "-mouse", "-autostart", "build/mosefolket.prg"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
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

def xdo_out(*args):
    return subprocess.run(["xdotool", *args], env=env, capture_output=True, text=True).stdout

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

def move(s, dx, dy, steps=15):
    run(s, 0.3)             # emulatoren skal køre imens, ellers kommer hele bevægelsen på én gang
    for _ in range(steps):
        xdo("mousemove_relative", "--", str(dx), str(dy))
        time.sleep(0.05)
    run(s, 0.6)

def click(s, button="1"):
    run(s, 0.1)
    xdo("mousedown", button); run(s, 0.4)
    xdo("mouseup", button); run(s, 0.4)

def put(s, name, v):
    wr(s, labels[name], v)

def pos(s):
    return peek(s, "_curx"), peek(s, "_cury")

# VICE's egen 1351 i port 1: værtsmusen flytter den rigtige tæller, som spillet læser gennem SID'en.
try:
    s = connect()
    run(s, 25)                                  # indlæsning og titelskærm
    win = xdo_out("search", "--onlyvisible", "--class", "x64sc|vice|Vice|X64").split()
    for w in win:
        xdo("windowactivate", "--sync", w)
        xdo("mousemove", "--window", w, "200", "200")
    click(s)                                    # klik på titelskærmen starter banen uden tastatur
    run(s, 3)
    check("klik på titel starter banen", peek(s, "_out") > 0, f"ude={peek(s, '_out')}")
    a = pos(s); run(s, 2)
    check("markøren ligger stille, når musen gør", pos(s) == a, f"{a} -> {pos(s)}")
    put(s, "_curx", 80); put(s, "_cury", 100)
    move(s, 4, 0); b = pos(s)
    check("mus til højre", b[0] > 80 and b[1] == 100, f"(80, 100) -> {b}")
    move(s, -4, 0); c = pos(s)
    check("mus til venstre", c[0] < b[0] and c[1] == 100, f"{b} -> {c}")
    move(s, 0, 4); d = pos(s)
    check("mus ned", d[1] > c[1] and d[0] == c[0], f"{c} -> {d}")
    move(s, 0, -4); e = pos(s)
    check("mus op", e[1] < d[1] and e[0] == d[0], f"{d} -> {e}")
    move(s, 0, 5, 40)
    check("mus stopper ved bunden", peek(s, "_cury") == 198, f"cury={peek(s, '_cury')}")
    put(s, "_curx", 100)
    cx = peek(s, "_curx")
    click(s)
    check("klik på bundlinjen vælger evne", peek(s, "_skill") == min(cx // 32, 4), f"curx={cx} skill={peek(s, '_skill')}")
    check("klik forbruges", peek(s, "_fire") == 0)
    check("venstre klik holder ikke pause", peek(s, "_paused") == 0)
    press(s, "2")
    check("tastatur virker stadig (tast 2)", peek(s, "_skill") == 1, peek(s, "_skill"))
    click(s, "3")                               # højre knap deler linje med tasterne 1, 3 og 5
    xdo("mousedown", "3"); run(s, 0.6)
    check("højre knap virker ikke som tast", peek(s, "_skill") == 1 and peek(s, "_paused") == 0, f"skill={peek(s, '_skill')}")
    xdo("mouseup", "3"); run(s, 0.3)
    press(s, "3")
    check("tast 3 vælger BRO", peek(s, "_skill") == 2, peek(s, "_skill"))
finally:
    os.killpg(vice.pid, 9)
    wm.kill()
    xvfb.kill()
sys.exit(1 if failed else 0)
