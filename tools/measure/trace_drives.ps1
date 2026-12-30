# 12/25: one traced drive per setting, packed with deep stacks, etl deleted. usage: trace_drives.ps1 -Order sh0,sod -Tag cp3 -Pdb <folder of the exe's pdb>
param([Parameter(Mandatory)][string]$Order, [Parameter(Mandatory)][string]$Tag, [Parameter(Mandatory)][string]$Pdb)
$b = '@WORK@\GTA6\PrivateBuildV6\bin'; $s = '@WORK@\victory-cache\scripts'; $d = '@WORK@\victory-cache\xperf'
if ($Order -ne 'none') { & "$b\ab_interleave.ps1" -Order $Order -Track fast-drive-short -Tag $Tag -Trace | Out-Null }
$env:_NT_SYMBOL_PATH = "$Pdb;C:\symbols"; $env:_NT_SYMCACHE_PATH = 'C:\symcache'
# Each trace on all cores, cut in time slices, nothing but the pack written to disk (12/26).
foreach ($e in Get-ChildItem "$d\$Tag-*.etl" | Where-Object { $_.Name -notmatch '-(gpu|kernel)\.etl$' }) {
    py -3.11 $s\dxg_dump.py $e.FullName "$d\$($e.BaseName)-dxg.gz"   # the card's queue beside the CPU (12/26)
    py -3.11 $s\trace_pack_fast.py $e.FullName larp-134-v6.exe "$d\$($e.BaseName).pkl"
    if ($LASTEXITCODE -eq 0) { Remove-Item "$d\$($e.BaseName)*.etl" -Confirm:$false } else { "NOT unpacked, etl kept: $($e.BaseName)" }
}
"installed exe: " + (Get-FileHash "$b\larp-134-v6.exe").Hash.Substring(0, 8)
