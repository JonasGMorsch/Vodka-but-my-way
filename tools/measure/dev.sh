# 12/25: the development loop on all 36 threads. usage: bash dev.sh test [filter] | hle [filter] | build | check
. @WORK@/victory-cache/scripts/disk_guard.sh 6
# 128 codegen units + parallel front end + incremental, one target folder per job so test and build run at once.
# Quick code only: never for a play build or a measured sweep against one.
# (12/26: V7 lives on Vodka 0.9.2 now, runners/vodka092; the target folders stay where they were.)
cd ${V7SRC:-@WORK@/runners/vodka092} || exit 1; T=@WORK@/runners/vodka077v5
# (No compiling while a measured drive runs.)
if [ -z "$ANYWAY" ] && tasklist //FI "IMAGENAME eq larp-134-v6.exe" 2>/dev/null | grep -q larp-134; then echo "$1: exit 9, a drive is running"; exit 9; fi
export PATH="/c/Program Files/LLVM/bin:$PATH" CC_PREFER_CLANG_CL_OVER_MSVC=1 RUSTC_BOOTSTRAP=1 CARGO_INCREMENTAL=1
export CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=128 RUSTFLAGS="-C target-cpu=native -Z threads=16"
T0=$SECONDS
case $1 in
  app)   CARGO_TARGET_DIR=$T/target-dev-test  nice -n 19 cargo test  --release -p larp --bin vodka -j 36 -- $2 ;;
  hle)   CARGO_TARGET_DIR=$T/target-dev-test  nice -n 19 cargo test  --release -p larp-hle --lib -j 36 -- $2 ;;
  test)  CARGO_TARGET_DIR=$T/target-dev-test  nice -n 19 cargo test  --release -p larp-gpu --lib -j 36 -- $2 ;;
  build) CARGO_TARGET_DIR=$T/target-dev-build nice -n 19 cargo build --release -p larp -j 36 ;;
  pc)    CARGO_TARGET_DIR=$T/target-dev-test  nice -n 19 cargo test  --release -p hustler-pc --lib -j 36 -- $2 ;;
  pc1)   CARGO_TARGET_DIR=$T/target-dev-test  nice -n 19 cargo test  --release -p hustler-pc --lib -j 36 -- $2 --test-threads=1 ;;   # the renderer's tests share low addresses: one after the other
  shader) CARGO_TARGET_DIR=$T/target-dev-test nice -n 19 cargo test  --release -p larp-shader --lib -j 36 -- $2 ;;
  shaderall) CARGO_TARGET_DIR=$T/target-dev-test nice -n 19 cargo test  --release -p larp-shader --lib --test key -j 36 -- $2 ;;
  pack)  CARGO_TARGET_DIR=$T/target-dev-build nice -n 19 cargo build --release -p hustler-pack -j 36 ;;
  check) CARGO_TARGET_DIR=$T/target-dev-check nice -n 19 cargo check --release -p larp -j 36 ;;
esac > @WORK@/victory-cache/logs/dev-$1.log 2>&1
R=$?; L=@WORK@/victory-cache/logs/dev-$1.log
grep -E "^error|test result|\.\.\. FAILED|panicked at" -A5 $L | head -60; tail -1 $L | cut -c1-200; echo "$1: exit $R, $((SECONDS-T0)) s"
exit $R
