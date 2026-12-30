# 12/27: compiles a build's driver shaders at the menu, then drives. usage: bash warm_then_laps.sh <exe in bin> <tag> <setting,...> "<why>"
tasklist | grep -qi larp-134 && { echo "a game is open: not started"; exit 1; }
powershell -NoProfile -ExecutionPolicy Bypass -File '@WORK@\GTA6\PrivateBuildV6\bin\warm.ps1' -Exe $1 -MaxMin 40 || exit 1
cd @WORK@/victory-cache/scripts; py -3.11 laps.py "$2" "$3" "$4" --now 2>&1 | grep --line-buffered -E "fps|\*\*|wait|error|not" | cut -c1-260
