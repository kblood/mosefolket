#!/usr/bin/env python3
"""Spiller C64-udgaven i VICE med VICE's egen 1351-mus og aflæser hukommelsen. Kør ./build.sh først.
`./test_mouse.py MAPPE` gemmer desuden skærmbilleder af menuerne dér (PPM)."""
import os, socket, struct, subprocess, sys, time

ROMS = os.environ.get("VICE_ROMS", "/mnt/gamesNTFS/Games/Emulator/C64/SDL2VICE-3.9-win64/C64")
with socket.socket() as _p:
    _p.bind(("127.0.0.1", 0))
    PORT = _p.getsockname()[1]
SHOTS_FROM = os.getcwd()
os.chdir(os.path.dirname(os.path.abspath(__file__)))
NM = os.path.expanduser(os.environ.get("MOS", "~/tools/llvm-mos")) + "/bin/llvm-nm"
labels = {}
for line in subprocess.run([NM, "build/mosefolket-bevy.prg.elf"], capture_output=True, text=True, check=True).stdout.splitlines():
    addr, _, name = line.split(maxsplit=2)
    labels[name] = int(addr, 16)

SHOTS = os.path.join(SHOTS_FROM, sys.argv[1]) if len(sys.argv) > 1 else None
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
    "-controlport1device", "3", "-mouse", "-autostart", "build/mosefolket-bevy.prg"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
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


def mem(s, a, n=1):
    return cmd(s, 0x01, struct.pack("<BHHBH", 0, a, a + n - 1, 0, 0))[2:]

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


SCREEN = 0xCC00 + 23 * 40

def selected(s):
    return [k for k in range(8) if mem(s, SCREEN + k * 4)[0] == 0x87]

def paused(s):
    return mem(s, SCREEN + 32)[0] == 0x70

def at(s):
    x = mem(s, labels["mouse_x"], 2)
    return x[0] | x[1] << 8, mem(s, labels["mouse_y"])[0]

def put(s, x, y):
    wr(s, labels["mouse_x"], x & 255)
    wr(s, labels["mouse_x"] + 1, x >> 8)
    wr(s, labels["mouse_y"], y)

def cell(s, col, row):
    """Farven i en celle: siger, hvilken knap der er valgt."""
    return mem(s, 0xCC00 + row * 40 + col)[0]

def tap(s, x, y):
    put(s, x, y); run(s, 0.2); click(s); run(s, 0.6)

C64 = [0x000000, 0xffffff, 0x813338, 0x75cec8, 0x8e3c97, 0x56ac4d, 0x2e2c9b, 0xedf171, 0x8e5029, 0x553800, 0xc46c71, 0x4a4a4a,
       0x7b7b7b, 0xa9ff9f, 0x706deb, 0xb2b2b2]

def picture(s, name):
    """Skærmen tegnet ud fra hukommelsen: den viste bitmap, dens farver og farve-RAM."""
    if not SHOTS:
        return
    run(s, 0.5)
    shown_a = mem(s, 0xDD00)[0] & 3 == 0
    bitmap = mem(s, 0xE000 if shown_a else 0xA000, 8000)
    screen = mem(s, 0xCC00 if shown_a else 0x8C00, 1000)
    colour = mem(s, 0xD800, 1000)
    out = bytearray()
    for y in range(200):
        for x in range(160):
            c = (y // 8) * 40 + x // 4
            v = bitmap[c * 8 + y % 8] >> (6 - (x % 4) * 2) & 3
            n = [0, screen[c] >> 4, screen[c] & 15, colour[c] & 15][v]
            out += C64[n].to_bytes(3, "big") * 2
    with open(os.path.join(SHOTS, name + ".ppm"), "wb") as f:
        f.write(b"P6 320 200 255\n" + out)

def digit(s):
    """Antallet i felt 1, som det står på begge skærme."""
    return mem(s, 0xE000 + 24 * 320 + 2 * 8, 8) + mem(s, 0xA000 + 24 * 320 + 2 * 8, 8)

try:
    s = connect()
    run(s, 25)                                   # indlæsning
    for w in xdo_out("search", "--onlyvisible", "--class", "x64sc|vice|Vice|X64").split():
        xdo("windowactivate", "--sync", w)
        xdo("mousemove", "--window", w, "200", "200")
    run(s, 1)
    a = at(s); run(s, 2)
    check("markøren ligger stille, når musen gør", at(s) == a, f"{a} -> {at(s)}")
    put(s, 160, 100)
    move(s, 4, 0); b = at(s)
    check("mus til højre", b[0] > 160 and b[1] == 100, f"(160, 100) -> {b}")
    move(s, -4, 0); c = at(s)
    check("mus til venstre", c[0] < b[0] and c[1] == 100, f"{b} -> {c}")
    move(s, 0, 4); d = at(s)
    check("mus ned", d[1] > c[1] and d[0] == c[0], f"{c} -> {d}")
    move(s, 0, -4); e = at(s)
    check("mus op", e[1] < d[1] and e[0] == d[0], f"{d} -> {e}")
    def byte(name):
        return mem(s, labels[name])[0]
    put(s, 104, 64); click(s); run(s, 1)
    check("klik på MOSE vælger anden grad", byte("level") == 10, byte("level"))
    put(s, 40, 64); click(s); run(s, 1)
    check("klik på TUE vælger første grad", byte("level") == 0, byte("level"))
    put(s, 96, 96); click(s); run(s, 1)
    check("klik på felt 3 vælger bane 3", byte("level") == 2, byte("level"))
    put(s, 48, 96); click(s); run(s, 1)
    check("klik på felt 1 vælger bane 1", byte("level") == 0, byte("level"))
    tap(s, 64, 192)
    check("klik på MUSIK slår den fra", byte("music_on") == 0)
    click(s); run(s, 1)
    check("og til igen", byte("music_on") == 1)
    picture(s, "c-da-title")
    tap(s, 160, 192)
    check("klik på sproget skifter til engelsk", byte("lang") == 1)
    picture(s, "c-en-title")
    tap(s, 256, 192)
    check("klik på HELP åbner hjælpen", cell(s, 0, 0) == 0x1D, hex(cell(s, 0, 0)))
    picture(s, "c-en-help0")
    tap(s, 100, 8)
    check("klik på en fane skifter side", byte("help_page") == 1, byte("help_page"))
    picture(s, "c-en-help1")
    tap(s, 180, 8)
    picture(s, "c-en-help2")
    tap(s, 260, 8)
    check("fanen med evner", byte("help_page") == 3, byte("help_page"))
    put(s, 32 + 5 * 32 + 12, 54); run(s, 1.5)
    check("markøren over et ikon viser den evne", byte("help_skill") == 13, byte("help_skill"))
    picture(s, "c-en-skills")
    tap(s, 160, 192)
    check("BACK går tilbage til titlen", cell(s, 0, 0) == 0x9D, hex(cell(s, 0, 0)))
    tap(s, 160, 192)
    check("og sproget skifter til dansk igen", byte("lang") == 0)
    check("titlen spiller nummer 0", byte("want_tune") == 0, byte("want_tune"))
    put(s, 160, 150)
    click(s); run(s, 4)
    check("klik på titlen starter banen", selected(s) == [0], selected(s))
    check("banen spiller gradens nummer", byte("want_tune") == 1, byte("want_tune"))
    put(s, 40, 190); click(s)
    check("klik på felt 2 vælger det", selected(s) == [1], selected(s))
    put(s, 8, 190); click(s)
    check("klik på felt 1 vælger det", selected(s) == [0], selected(s))
    run(s, 3)
    before = digit(s)
    for x in list(range(36, 196, 6)) * 2:
        put(s, x, 50); click(s)
        if digit(s) != before:
            break
    check("klik på en figur giver den evnen", digit(s) != before, f"ved x={x}")
    put(s, 8, 100); click(s, "3"); run(s, 1)
    check("højre knap åbner pausemenuen", paused(s) and cell(s, 8, 4) == 0x1D, hex(cell(s, 8, 4)))
    status = mem(s, 0xE000 + 22 * 320, 320) + mem(s, 0xA000 + 22 * 320, 320)
    run(s, 3)
    check("tiden står stille i menuen", mem(s, 0xE000 + 22 * 320, 320) + mem(s, 0xA000 + 22 * 320, 320) == status)
    picture(s, "c-da-pause")
    tap(s, 100, 88)
    check("menuen slår musikken fra", byte("music_on") == 0)
    tap(s, 100, 88)
    check("og til", byte("music_on") == 1)
    tap(s, 100, 112)
    check("menuen skifter sprog", byte("lang") == 1)
    picture(s, "c-en-pause")
    tap(s, 100, 136)
    check("menuen åbner hjælpen", cell(s, 0, 0) == 0x1D, hex(cell(s, 0, 0)))
    tap(s, 160, 192)
    check("og lukker tilbage til menuen", paused(s) and cell(s, 8, 4) in (0x1D, 0xBD), hex(cell(s, 8, 4)))
    tap(s, 100, 40)
    check("RESUME lukker menuen", not paused(s) and cell(s, 8, 4) == 0x9D, hex(cell(s, 8, 4)))
    put(s, 8, 100)
    press(s, "Escape"); run(s, 1)
    check("RUN/STOP åbner menuen", paused(s))
    press(s, "Down"); press(s, "Down")
    check("pil ned flytter valget", byte("item") == 2, byte("item"))
    press(s, "Return")
    check("RETURN vælger linjen", byte("music_on") == 0)
    press(s, "m")
    check("M slår musikken til", byte("music_on") == 1)
    press(s, "l")
    check("L skifter sprog", byte("lang") == 0)
    press(s, "h"); run(s, 1)
    check("H åbner hjælpen", cell(s, 0, 0) == 0x1D, hex(cell(s, 0, 0)))
    press(s, "Escape"); run(s, 1)
    press(s, "Escape"); run(s, 1)
    check("og RUN/STOP lukker hjælp og menu", not paused(s))
    press(s, "2")
    check("tast 2 vælger felt 2", selected(s) == [1], selected(s))
    put(s, 266, 190); click(s); run(s, 1)
    check("pauseknappen åbner menuen", paused(s))
    tap(s, 100, 160)
    check("LEVEL SELECT går til banevalg", selected(s) == [], selected(s))
finally:
    os.killpg(vice.pid, 9)
    wm.kill()
    xvfb.kill()
sys.exit(1 if failed else 0)
