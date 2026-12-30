#!/bin/bash
# Disassembles functions of the title image by its exception table, leaf ones too (12/23). usage: fn.sh <rva hex> [...]
IMG=@WORK@/GTA6/PrivateBuildV6/cache/images/larp-image-b99f876b74d4a77f.dll; H=@WORK@/victory-cache/scripts
py -3.11 -I $H/fnrange.py "$IMG" "$@" | tr -d '\r' | while read r a b; do echo "== $r: $a..$b"
"/c/Program Files/LLVM/bin/llvm-objdump.exe" -d --no-show-raw-insn --x86-asm-syntax=intel --start-address=$a --stop-address=$b "$IMG" 2>/dev/null </dev/null | tail -n +7 | grep -v 'int3 *$' | sed 's/^14//;s/[ \t][ \t]*/ /g;s/<[^>]*>//;s/0x14\([0-9a-f]\{7\}\)/T\1/g'
done
