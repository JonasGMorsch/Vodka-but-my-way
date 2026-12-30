#!/bin/bash
# 12/27, once the full build v7dp is there: its pipelines, the flicker check of sorted draws (noon and night, one start), then full against quick build at 4K, one start each
cd @WORK@/victory-cache/scripts; B=@WORK@/GTA6/PrivateBuildV6/bin; [ -f $B/larp-134-v7dp.exe ] || { echo "no full build"; exit 1; }
sha256sum $B/larp-134-v7dp.exe | cut -c1-8
py -3.11 guard.py 700 powershell -NoProfile -ExecutionPolicy Bypass -File @WORK@/GTA6/PrivateBuildV6/bin/direct_prepare.ps1 -Exe larp-134-v7dp.exe -Pack 'v7\v7k.pack' -Threads 34 2>&1 | tail -3 | cut -c1-150
powershell -NoProfile -ExecutionPolicy Bypass -File who_is_here.ps1 2>&1 | tail -1
date +%T; py -3.11 still_run.py q56 dp4c LARP_PC_SORT 0 64 LARP_FG_PATCHES=0 2>&1 | tail -5; date +%T; py -3.11 still_look.py q56 2>&1 | tail -14 | cut -c1-420
tasklist | grep -i larp-134; sha256sum $B/larp-134-v6.exe | cut -c1-8
