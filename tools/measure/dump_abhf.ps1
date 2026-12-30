# Dumps the #3859 heap-feed A/B CPU traces (12/08, larp-hf) with symbols, 5 s window (5-10 s into each capture).
$x = 'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'
$d = '@WORK@\victory-cache\xperf'
$env:_NT_SYMBOL_PATH = "$d\pdb-hf;C:\symbols"
$env:_NT_SYMCACHE_PATH = 'C:\symcache'
foreach ($n in 'abhf-1-OFF', 'abhf-2-ON', 'abhf-3-ON', 'abhf-4c-OFF') {
  if (Test-Path "$d\$n-dump.txt") { continue }
  & $x -i "$d\$n.etl" -tle -symbols -o "$d\$n-dump.txt" -a dumper -range 5000000 10000000 -stacktimeshifting 2>&1 | Out-Null
  "$n $(Get-Date -Format T) $((Get-Item "$d\$n-dump.txt" -ErrorAction SilentlyContinue).Length)"
}
