#!/bin/sh
# Kører et .prg i VICE uden vindue og gemmer et skærmbillede.
# VICE_EXTRA=-ntsc giver NTSC.
#   test/run.sh build/mosefolket-test.prg build/shot.png [cyklusser] [reu-KB|0]
VICE_ROMS=${VICE_ROMS:-/mnt/gamesNTFS/Games/Emulator/C64/SDL2VICE-3.9-win64/C64}
prg=$1; shot=$2; cycles=${3:-30000000}; reu=${4:-512}
if [ "$reu" = 0 ]; then reuopt="+reu"; else reuopt="-reu -reusize $reu"; fi
rm -f "$shot"
GDK_BACKEND=x11 timeout 300 xvfb-run -a x64sc -default -warp +sound \
  $VICE_EXTRA -kernal "$VICE_ROMS/kernal-901227-03.bin" -basic "$VICE_ROMS/basic-901226-01.bin" \
  -chargen "$VICE_ROMS/chargen-901225-01.bin" $reuopt \
  -autostartprgmode 1 -limitcycles "$cycles" -exitscreenshot "$shot" \
  -autostart "$prg" >"${shot%.png}.log" 2>&1
test -f "$shot"
