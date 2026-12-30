cd @WORK@/GTA6/PrivateBuildV8/prs/ports; eval "$(sed -n 3p @WORK@/victory-cache/scripts/v8test.sh | sed 's/^cd [^;]*;//')"; export CARGO_TARGET_DIR=@WORK@/GTA6/PrivateBuildV8/cache/target-big CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=1
L="py -3.11 @WORK@/victory-cache/scripts/lastcore.py"; a=$SECONDS; G=@WORK@/GTA6/PrivateBuildV8/cache/loop-fly
$L cargo test --offline --release -p hustler-pc --lib -j 2 --no-run > $G/ports-test-build.log 2>&1; echo "test build $? after $((SECONDS-a)) s"; grep -E "^error" -A9 $G/ports-test-build.log | head -40
X=$(grep -oE "[^(]*hustler_pc-[0-9a-f]+\.exe" $G/ports-test-build.log | tail -1 | tr '\\' '/'); echo "$X" > $G/ports-test-exe.txt
for t in radeon_tests engine::uploads system::memory system::reads hooks_upscaler system::streamed; do echo "== $t"; $L "$X" $t --test-threads=2 2>&1 | grep -E "FAILED|panicked|test result|^error" | head -8; done; echo "all after $((SECONDS-a)) s"
