. @WORK@/victory-cache/scripts/disk_guard.sh 8
cd @WORK@/GTA6/PrivateBuildV8/prs/copies; eval "$(sed -n 3p @WORK@/victory-cache/scripts/v8test.sh | sed 's/^cd [^;]*;//')"
export CARGO_TARGET_DIR=@WORK@/GTA6/PrivateBuildV8/cache/target-big CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=1
I="@HOME@/AppData/Local/Temp/claude/s/282039975234/scratchpad/idle.sh"; L=../../cache/loop-fly; a=$SECONDS
bash $I cargo test --offline --release -p hustler-pc --lib -j 2 --no-run > $L/copies-test-build.log 2>&1; echo "test build $? after $((SECONDS-a)) s"; grep -E "^error" -A8 $L/copies-test-build.log | head -20
T=$(grep -oE "[^(]*hustler_pc-[0-9a-f]+\.exe" $L/copies-test-build.log | tail -1 | tr '\\' '/'); echo "$T" > $L/copies-test-exe.txt
bash $I "$T" --test-threads=1 each_call_brings 2>&1 | grep -E "^test |panicked|left|right"
bash $I cargo build --offline --release -p larp -j 2 > $L/copies-build.log 2>&1; echo "game build $? after $((SECONDS-a)) s"; grep -E "^error" -A8 $L/copies-build.log | head -20
mkdir -p $L/build3; ln -f ../../cache/target-big/release/vodka.exe $L/build3/vodka.exe; ln -f ../../cache/target-big/release/vodka.pdb $L/build3/vodka.pdb; cp -rn $L/build2/D3D12 $L/build2/fsr $L/build2/xess $L/build2/SDL3.dll $L/build3/; sha256sum $L/build3/vodka.exe | cut -c1-12
