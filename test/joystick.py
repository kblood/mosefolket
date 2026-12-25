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
    "-autostart", "build/mosefolket.prg"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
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

KEYS = {UP: "KP_8", DOWN: "KP_2", LEFT: "KP_4", RIGHT: "KP_6", FIRE: "KP_0"}

def xdo(*args):
    subprocess.run(["xdotool", *args], env=env, check=False, capture_output=True)

def press(s, key, secs=0.3):
    run(s, 0.3)             # emulatoren skal køre, mens tasten trykkes
    xdo("keydown", key)
    time.sleep(secs)
    xdo("keyup", key)
    time.sleep(0.3)

def joy(s, value, secs=0.3):
    press(s, KEYS[value], secs)

failed = []
def check(name, ok, info=""):
    print(("OK   " if ok else "FEJL ") + name, info)
    if not ok:
        failed.append(name)

try:
    s = connect()
    run(s, 25)                                  # indlæsning og titelskærm
    win = subprocess.run(["xdotool", "search", "--onlyvisible", "--class", "x64sc|vice|Vice|X64"], env=env, capture_output=True, text=True).stdout.split()
    for w in win:
        xdo("windowactivate", "--sync", w)
    xdo("mousemove", "500", "400")
    xdo("click", "1")
    print("vinduer:", win)
    joy(s, FIRE)                                # start
    run(s, 2)
    x, y = peek(s, "_curx"), peek(s, "_cury")
    joy(s, RIGHT)
    check("joystick højre", peek(s, "_curx") > x, f"{x} -> {peek(s, '_curx')}")
    x = peek(s, "_curx")
    joy(s, LEFT)
    check("joystick venstre", peek(s, "_curx") < x)
    joy(s, DOWN, 4)
    check("joystick ned", peek(s, "_cury") >= 176, f"{y} -> {peek(s, '_cury')}")
    joy(s, LEFT, 5)
    joy(s, FIRE)
    check("fyr vælger GRAV", peek(s, "_skill") == 0, peek(s, "_skill"))
    for _ in range(20):                         # hen til felt 4 (STOP): x 96-127
        cx = peek(s, "_curx")
        if 100 <= cx <= 124:
            break
        joy(s, RIGHT if cx < 100 else LEFT, 0.3)
    joy(s, FIRE)
    check("fyr vælger STOP", peek(s, "_skill") == 3, f"skill={peek(s, '_skill')} x={peek(s, '_curx')}")
    joy(s, UP, 0.4)
    check("joystick op", peek(s, "_cury") < 198)
    press(s, "3")
    check("tast 3 vælger BRO", peek(s, "_skill") == 2, peek(s, "_skill"))
    press(s, "5")
    check("tast 5 vælger BLAD", peek(s, "_skill") == 4, peek(s, "_skill"))
    press(s, "1")
    check("tast 1 vælger GRAV", peek(s, "_skill") == 0, peek(s, "_skill"))
    press(s, "space")
    check("mellemrum holder pause", peek(s, "_paused") == 1)
    press(s, "space")
    check("mellemrum fortsætter", peek(s, "_paused") == 0)
    run(s, 8)
    before = peek(s, "_out")
    press(s, "r")
    after = peek(s, "_out")
    check("R starter banen forfra", before > 2 and after < before, f"figurer ude {before} -> {after}")
    skill = peek(s, "_skill")
    press(s, "m")
    check("M slår musik fra", peek(s, "_music_on") == 0, peek(s, "_music_on"))
    check("M ændrer ikke evne", peek(s, "_skill") == skill)
    press(s, "m")
    check("M slår musik til igen", peek(s, "_music_on") == 1, peek(s, "_music_on"))
finally:
    os.killpg(vice.pid, 9)
    wm.kill()
    xvfb.kill()
sys.exit(1 if failed else 0)
