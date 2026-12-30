#!/bin/bash
# v8native_build.sh <ref> <name>: Vodka Continued's own native renderer (native/apps/game) of a branch, optimized, no LTO, idle priority. Result: PrivateBuildV8\cache\native-exe\<name>.exe. 12/28
. @WORK@/victory-cache/scripts/disk_guard.sh 10
tasklist | grep -qi "larp-134" && { echo "a game is open: not started"; exit 1; }
S=@WORK@/GTA6/PrivateBuildV8/prs/native; O=@WORK@/GTA6/PrivateBuildV8/cache/native-exe; mkdir -p $O; cd $S || exit 1
[ -z "$(git status --porcelain)" ] || { echo "the tree is not committed"; exit 1; }
was=$(git branch --show-current); git checkout -q --detach $1 || exit 1; h=$(git log -1 --format=%h); cd native; eval "$(sed -n 3p @WORK@/victory-cache/scripts/v8test.sh | sed 's/^cd [^;]*;//')"
export CARGO_TARGET_DIR=@WORK@/GTA6/PrivateBuildV8/cache/target-native CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=1
a=$SECONDS; touch /tmp/v8nb; nice -n 19 cargo build --offline --release --manifest-path apps/game/Cargo.toml -j 32 > @WORK@/victory-cache/logs/native-$2.log 2>&1; r=$?
cd $S; git switch -q $was; [ $r = 0 ] || { grep -A8 "^error" @WORK@/victory-cache/logs/native-$2.log | head -30; exit 1; }
X=$(ls -t $CARGO_TARGET_DIR/release/*.exe | head -1); cp $X $O/$2.exe; echo "$2 from $h ($(basename $X)) in $((SECONDS-a)) s: $(sha256sum $O/$2.exe | cut -c1-8)"
