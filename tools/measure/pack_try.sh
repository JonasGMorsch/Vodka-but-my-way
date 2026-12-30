# 12/26: builds the pack maker as the source stands, then every distinct form of the programs of a census in a cost range. ANYWAY=1 python scripts/behind_game.py bash scripts/pack_try.sh <out dir> <hours> [least ms] [most ms]
cd @WORK@/victory-cache || exit 1
ANYWAY=1 bash scripts/dev.sh pack || exit 2
python -u scripts/sweep_regs.py @WORK@/victory-cache/rga/mini.pack rga/pack-v7g/census.json "$1" "$2" ${3:-.1} ${4:-99} > "$1.txt" 2>&1
echo done
