param([string]$Name = 'cap1-4k')
# Local symbols only (our victory.pdb + the already-downloaded Microsoft cache): no symbol-server waits.
$x = 'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'
$d = '@WORK@\victory-cache\xperf'
$env:_NT_SYMBOL_PATH = '@WORK@\runners\revictory-src\target\release;C:\symbols'
$env:_NT_SYMCACHE_PATH = 'C:\symcache'
& $x -i "$d\$Name.etl" -tle -o "$d\$Name-cswitch.txt" -a cswitch -summary 2>&1 | Out-Null
& $x -i "$d\$Name.etl" -tle -o "$d\$Name-profile.txt" -symbols -a profile -detail 2>&1 | Out-Null
"done" | Set-Content "$d\$Name-analyze.done"
