cd @WORK@/GTA6/PrivateBuildV8/prs/copies; export HUSTLER_FSR=@WORK@/GTA6/PrivateBuildV8/bin/fsr
a=$SECONDS; for v in 4.1 3.1; do HUSTLER_WIRES=$v @WORK@/GTA6/PrivateBuildV8/cache/loop-fly/wires.exe thin_wires --ignored --nocapture --test-threads=1 2>&1 | grep -E "\| |panicked|error|test result"; echo "after $((SECONDS-a)) s"; done
