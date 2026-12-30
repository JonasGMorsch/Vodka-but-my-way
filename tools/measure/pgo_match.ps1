# 12/25: does the profile reach our hot functions in a full build? Compiles larp-gpu alone as the full build does (one unit), with the
# compiler's own warnings for functions without a profile or with one of another shape. usage: pgo_match.ps1 [-Prof <profdata>]
param([string]$Prof = '@WORK@\pgo\v7\vodka.profdata')
$r = '@WORK@\runners\vodka077v5-build'; $env:PATH = 'C:\Program Files\LLVM\bin;' + $env:PATH; $env:CC_PREFER_CLANG_CL_OVER_MSVC = '1'
$env:CARGO_TARGET_DIR = '@WORK@\runners\vodka077v5\target-pgouse'
$env:CARGO_PROFILE_RELEASE_LTO = 'off'; $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '1'
$env:RUSTFLAGS = "-C target-cpu=native -Cprofile-use=$Prof -Cllvm-args=-pgo-warn-missing-function"
(Get-Process -Id $PID).PriorityClass = 'Idle'
$o = '@WORK@\victory-cache\logs\pgo-match.txt'
cmd /c "cd /d $r && cargo rustc --release -p larp-gpu --lib -j 36 > $o 2>&1"
"exit $LASTEXITCODE"
