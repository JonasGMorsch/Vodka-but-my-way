# Dumps the #2289 A/B CPU traces (runs 2 ON, 3 ON, 4 OFF) with symbols, 5 s window (5-10 s into each capture).
$x = 'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'
$d = '@WORK@\victory-cache\xperf'
$env:_NT_SYMBOL_PATH = "$d\pdb-pr2289a;C:\symbols"
$env:_NT_SYMCACHE_PATH = 'C:\symcache'
foreach ($n in 'ab2289a-2-ON', 'ab2289a-3-ON', 'ab2289a-4-OFF') {
  if (Test-Path "$d\$n-dump.txt") { continue }
  & $x -i "$d\$n.etl" -tle -symbols -o "$d\$n-dump.txt" -a dumper -range 5000000 10000000 -stacktimeshifting 2>&1 | Out-Null
  "$n $(Get-Date -Format T) $((Get-Item "$d\$n-dump.txt").Length)"
}
