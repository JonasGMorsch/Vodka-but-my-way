# What standing a table's list costs, off the game, on the real device (12/26). usage: bindbench.sh [runs]   Same words = same result.
. @WORK@/victory-cache/scripts/disk_guard.sh 4
cd @WORK@/runners/vodka077v5 || exit 1
if tasklist //FI "IMAGENAME eq larp-134-v6.exe" 2>/dev/null | grep -q larp-134; then echo "a drive is running"; exit 9; fi
export PATH="/c/Program Files/LLVM/bin:$PATH" CC_PREFER_CLANG_CL_OVER_MSVC=1 RUSTC_BOOTSTRAP=1 CARGO_INCREMENTAL=1 CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=128 RUSTFLAGS="-C target-cpu=native -Z threads=16"
L=@HOME@/AppData/Local/Temp/claude/s/283522513477/scratchpad/bindbench.log; a=$SECONDS
CARGO_TARGET_DIR=target-dev-bench cargo build --release -p larp-gpu --features replay --example tablebench -j 36 > $L 2>&1 || { grep -E "^error" -A9 $L | head -${ROWS:-70}; exit 1; }
echo "built in $((SECONDS-a)) s"
for i in $(seq ${1:-1}); do target-dev-bench/release/examples/tablebench.exe 2>&1 | grep -E "a table|panicked" -A3; done
