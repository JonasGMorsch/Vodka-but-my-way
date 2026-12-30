#!/bin/sh
# dump_trace.sh NAME: symbolized xperf dumper text of logs/NAME.etl -> logs/NAME.dump.txt
cd @WORK@/victory-cache/logs
export _NT_SYMBOL_PATH='@WORK@\victory-fork-privado-AMD-BR-main\target\release'
"/c/Program Files (x86)/Windows Kits/10/Windows Performance Toolkit/xperf.exe" -i "$1.etl" -symbols -o "$1.dump.txt" -a dumper -stacktimeshifting
ls -la "$1.dump.txt"
