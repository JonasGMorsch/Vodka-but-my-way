# 12/26: builds the pack maker with the change under test, then the sweeps, costliest programs first; idle, last core while the game is open.
cd @WORK@/victory-cache; P=@WORK@/victory-cache/rga
(cd scripts; ANYWAY=1 python behind_game.py bash dev.sh pack) || exit 1
python scripts/behind_game.py python -u scripts/sweep_regs.py $P/mini.pack $P/pack-v7g/census.json $P/sweep-a 6 0.1 > rga/sweep-a.txt 2>&1; tail -3 rga/sweep-a.txt
