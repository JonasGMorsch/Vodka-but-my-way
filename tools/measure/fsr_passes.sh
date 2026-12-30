# 12/29: times every pass of FSR off the game (6 s). usage: fsr_passes.sh [folder of <hash>.dxil that run instead] [picture file]
export LARP_FSR_PLAIN=0 LARP_FSR_FASTER=0; [ -n "$PLAIN" ] && export HUSTLER_FSR_PLAIN=$PLAIN; export HUSTLER_FSR=@WORK@/GTA6/PrivateBuildV8/bin/fsr; [ -n "$1" ] && export HUSTLER_FSR_FORMS="$1"; [ -n "$2" ] && export HUSTLER_FSR_PICTURE="$2"
timeout 60 @WORK@/victory-cache/fsr/passes.exe the_passes_of_an --ignored --nocapture --test-threads=1 2>&1 | grep -E "pass |buffer that|^all|picture|programs|not made|panick|FAILED"
