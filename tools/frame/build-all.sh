cd @WORK@/GTA6/PrivateBuildV8/prs/ports; eval "$(sed -n 3p @WORK@/victory-cache/scripts/v8test.sh | sed 's/^cd [^;]*;//')"; export CARGO_TARGET_DIR=@WORK@/GTA6/PrivateBuildV8/cache/target-big CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=1; G=@WORK@/GTA6/PrivateBuildV8/cache/loop-fly; a=$SECONDS
cargo test --offline --release -p hustler-pc --lib -j 34 --no-run > $G/ports-test-build.log 2>&1; echo "test build $? after $((SECONDS-a)) s"; grep -E "^error" -A9 $G/ports-test-build.log | head -30
grep -oE "[^(]*hustler_pc-[0-9a-f]+\.exe" $G/ports-test-build.log | tail -1 | tr '\\' '/' | sed 's/^ *//' > $G/ports-test-exe.txt; cp "$(cat $G/ports-test-exe.txt)" $G/tests-now.exe
[ "$1" = tests ] && exit
cargo build --offline --release -p larp -j 34 > $G/ports-build.log 2>&1; echo "game build $? after $((SECONDS-a)) s"; grep -E "^error" -A9 $G/ports-build.log | head; sha256sum $CARGO_TARGET_DIR/release/vodka.exe | cut -c1-8
