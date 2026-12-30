# 12/26: the programs direct drawing (LARP_DIRECT=1) uses on this PC: V7's translator, V7's hand-written shaders, and the player's screen effects left out.
# Usage: guard.py 400 bash make_v7_pack.sh <name> [effects left out, default depth_of_field,vignette]   -> hustler/run/own/pack/v7/<name>.pack
cd @WORK@/runners/hustler/run/own/pack || exit 1
RUST_LOG=warn @WORK@/runners/vodka077v5/target-dev-build/release/make-pack.exe --card rdna2 --threads 35 --over render-rdna2.pack --choice v7/choice.txt \
  --written v7/written --without "${2-depth_of_field,vignette}" from/created-shaders.bin "v7/$1.pack" 2>&1 | grep -v ": [0-9]* of [0-9]*$"
