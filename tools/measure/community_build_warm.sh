#!/bin/sh
# Wait for victory.exe to exit, build the community branch, then warm its own cache with #121 on.
until ! tasklist | grep -qi "victory.exe"; do sleep 20; done
echo "game closed $(date +%H:%M:%S), building"
cd @WORK@/runners/revictory-community || exit 1
cargo build --release --locked -p victory 2>&1 | grep -E "^error|^warning|Finished|error\[" -A8 | head -60
[ -f target/release/victory.exe ] || { echo "BUILD FAILED $(date +%H:%M:%S)"; exit 1; }
echo "built $(date +%H:%M:%S), warming cache-community"
powershell -NoProfile -ExecutionPolicy Bypass -Command "\$env:VICTORY_FIDELITYFX_DIR='@WORK@\runners\revictory-community\bin\fidelityfx-2.4.0'; \$env:VICTORY_DATA_DIR='@DATA@'; \$env:VICTORY_CACHE_DIR='@DATA@\cache-community'; Set-Location '@WORK@\runners\revictory-community'; & '.\scripts\play.ps1' -Build release -Warm -More @{VICTORY_THIN_SPLIT='1'; VICTORY_WINDOWS_BAR_MB='0'; VICTORY_SHADER_OPT='1279'; VICTORY_HEAP_TWIN='1'} *>&1 | Select-Object -Last 4"
echo "warm end $(date +%H:%M:%S)"
