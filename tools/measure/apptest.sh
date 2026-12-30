# Tests of the app itself, with the title's image so none skips (12/26). usage: apptest.sh [filters...]
cd @WORK@/runners/vodka077v5 || exit 1
if tasklist | grep -q larp-134-v6.exe; then echo "a drive is running"; exit 9; fi
export PATH="/c/Program Files/LLVM/bin:$PATH" CC_PREFER_CLANG_CL_OVER_MSVC=1 RUSTC_BOOTSTRAP=1 CARGO_INCREMENTAL=1 CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=128 RUSTFLAGS="-C target-cpu=native -Z threads=16"
export LARP_TITLE_IMAGE='@WORK@\GTA6\PrivateBuildV6\cache\images\larp-image-b99f876b74d4a77f.dll'
L=@HOME@/AppData/Local/Temp/claude/s/283522513477/scratchpad/apptest.log
CARGO_TARGET_DIR=target-dev-test nice -n 19 cargo test --release -p larp -j 36 --bins -- --nocapture "$@" > $L 2>&1; echo "exit $?"; grep -E "^error|panicked|^test |test result| ns " -A3 $L | grep -v "^--" | head -${ROWS:-200}; grep -E "test result|FAILED" $L
