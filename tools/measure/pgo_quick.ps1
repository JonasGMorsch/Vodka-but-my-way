# Profile-guided builds of vodka077v5 with parallel units (12/24). Steps: -Step gen | merge | use
# gen: instrumented exe -> bin\larp-134-v7gen.exe (drive it with setting `gn`, which writes the raw profile at exit)
# merge: raw profiles -> vodka.profdata ; use: -Lto off|thin|fat, -Units n -> bin\larp-134-v7pgo.exe (setting `pg`)
param([string]$Step='gen',[string]$Lto='off',[int]$Units=16,[string]$Tag='p')
$r='@WORK@\runners\vodka077v5'; $S='@HOME@\AppData\Local\Temp\claude\s\283522513477\scratchpad'; $b='@WORK@\GTA6\PrivateBuildV6\bin'; $prof="$S\pgo"
New-Item -ItemType Directory -Force $prof | Out-Null
$env:PATH='C:\Program Files\LLVM\bin;'+$env:PATH; $env:CC_PREFER_CLANG_CL_OVER_MSVC='1'
if ($Step -eq 'merge') {
    $bin=(Get-ChildItem "$HOME\.rustup\toolchains\1.98.1-*\lib\rustlib\*\bin\llvm-profdata.exe" -EA 0 | select -First 1).FullName; if (-not $bin) { $bin='C:\Program Files\LLVM\bin\llvm-profdata.exe' }
    & $bin merge -o "$prof\vodka.profdata" (Get-ChildItem $prof -Filter *.profraw | % FullName); "merge exit $LASTEXITCODE"; & $bin show "$prof\vodka.profdata" | select -First 12; return
}
$gen=$Step -eq 'gen'; $feat=if ($gen) {"--features pgo-flush"} else {""}   # flush: the title ends without the exit hook
$env:CARGO_TARGET_DIR="$S\target-$(if ($gen) {'gen'} else {"use-$Lto"})"
$env:RUSTFLAGS='-C target-cpu=native '+$(if ($gen) { "-Cprofile-generate=$prof" } else { "-Cprofile-use=$prof\vodka.profdata -Cllvm-args=-no-pgo-warn-mismatch" })
$env:CARGO_PROFILE_RELEASE_LTO=$Lto; $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS="$Units"
(Get-Process -Id $PID).PriorityClass='Idle'
$w=[Diagnostics.Stopwatch]::StartNew(); cmd /c "cd /d $r && cargo build -j 36 --release -p larp $feat --target x86_64-pc-windows-msvc > $S\pgo-$Step.txt 2>&1"; "$Step build exit $LASTEXITCODE, $([int]$w.Elapsed.TotalSeconds) s"
if ($LASTEXITCODE) { Select-String "$S\pgo-$Step.txt" -Pattern '^error' -Context 0,8 | select -First 5; exit 1 }
$o="$env:CARGO_TARGET_DIR\x86_64-pc-windows-msvc\release\vodka.exe"; $d=if ($gen) {'larp-134-v7gen.exe'} else {'larp-134-v7pgo.exe'}
Copy-Item $o "$b\$d" -Force; "$d $((Get-FileHash $o).Hash.Substring(0,8)) $([int]((Get-Item $o).Length/1MB)) MB"
if (-not $gen) { $h=(Get-FileHash $o).Hash.Substring(0,8); $p="@WORK@\victory-cache\xperf\pdb-v7y-$h"; New-Item -ItemType Directory -Force $p | Out-Null; Copy-Item $o,($o -replace 'exe$','pdb') $p }
