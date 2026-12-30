cd @WORK@/GTA6/PrivateBuildV8/prs/ports; eval "$(sed -n 3p @WORK@/victory-cache/scripts/v8test.sh | sed 's/^cd [^;]*;//')"; export CARGO_TARGET_DIR=@WORK@/GTA6/PrivateBuildV8/cache/target-big CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=1
L="py -3.11 @WORK@/victory-cache/scripts/lastcore.py"; a=$SECONDS
$L cargo check --offline --release -p hustler-pc --tests -j 2 2>&1 | grep -E "^error|^warning: unused" -A8 | head -60; echo "checked after $((SECONDS-a)) s"
