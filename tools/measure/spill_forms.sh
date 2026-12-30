# 12/28: what the installed driver makes of forms of some programs. spill_forms.sh <folder of folders made by make-pack --apart> <hash,hash...>
O=$1; H=$2; export HUSTLER_TEST_PACK=@WORK@/GTA6/PrivateBuildV8/bin/direct/v7k.pack HUSTLER_KIND=compute HUSTLER_THREADS=4 HUSTLER_ONLY=$H; cd @WORK@/GTA6/PrivateBuildV8/prs/ports; mkdir -p "$O/said"
one() { LARP_PC_RENDER_SWAP="$1/$2" HUSTLER_SPILLS="$1/said/$2.txt" timeout 100 @WORK@/GTA6/PrivateBuildV8/cache/loop-fly/tests-now.exe what_every_program_spills --ignored --test-threads=1 >/dev/null 2>&1; }
export -f one; ls "$O" | grep '^w' | xargs -P 12 -I{} bash -c "one '$O' {}"
