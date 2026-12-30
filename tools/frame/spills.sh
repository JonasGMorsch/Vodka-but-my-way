# registers and spills of all programs of the pack, one process: spills.sh compute|graphics [threads]
tasklist | grep -q larp-134 && { echo "a game is open"; exit 1; }
cd @WORK@/GTA6/PrivateBuildV8/prs/ports; export HUSTLER_TEST_PACK=${PACK:-@WORK@/GTA6/PrivateBuildV8/bin/direct/v7k.pack} HUSTLER_PIPELINES=@WORK@/runners/hustler/run/own/pack/from/created-pipelines.bin HUSTLER_KIND=$1 HUSTLER_THREADS=${2:-34} HUSTLER_SPILLS=${OUT:-@WORK@/victory-cache/rga/spills-v7k-$1.txt}
@WORK@/GTA6/PrivateBuildV8/cache/loop-fly/tests-now.exe what_every_program_spills --ignored --nocapture --test-threads=1 2>&1 | grep -vE "^$|^running" | tail -8; wc -l $HUSTLER_SPILLS
