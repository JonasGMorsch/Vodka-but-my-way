# 12/25: tests and quick build at once on all cores; only if both pass, the drives. usage: bash dev_batch.sh <exe name> <tag> <trace settings or -> <count setting or ->
S=@WORK@/victory-cache/scripts; O=$(mktemp -d)
bash $S/dev.sh build > $O/b & bash $S/dev.sh test > $O/t & wait
tail -4 $O/b; grep -E "FAILED|panicked|^error" -A4 $O/t | head -30; tail -1 $O/t
grep -q "build: exit 0" $O/b && grep -q "test: exit 0" $O/t || { echo "not driven"; exit 1; }
T=$3; C=$4; [ "$T" = - ] && T=; [ "$C" = - ] && C=
powershell -NoProfile -ExecutionPolicy Bypass -File '@WORK@\victory-cache\scripts\dev_drive.ps1' -Exe $1 -Tag $2 ${T:+-Trace "$T"} ${C:+-Count "$C"}
