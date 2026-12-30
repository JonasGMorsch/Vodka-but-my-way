#!/bin/bash
# Lines of the title image's disassembly matching a regex, 30 parts at a time (12/23). usage: xref.sh <extended regex>   (addresses are 0x140000000 + rva)
IMG=${IMG:-@WORK@/GTA6/PrivateBuildV6/cache/images/larp-image-b99f876b74d4a77f.dll}; OD="/c/Program Files/LLVM/bin/llvm-objdump.exe"
END=${END:-$((0x6200000))}; STEP=$((END/90)); export IMG OD RX="$1" STEP
seq 0 90 | xargs -P 30 -I{} bash -c 'a=$((0x140001000+{}*STEP)); "$OD" -d --no-show-raw-insn --x86-asm-syntax=intel --start-address=$a --stop-address=$((a+STEP)) "$IMG" 2>/dev/null | grep -E "$RX"' | sort -u
