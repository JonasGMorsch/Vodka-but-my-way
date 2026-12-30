# 12/27 (the owner): D: never under 30 GB. Source it: . disk_guard.sh [GB this step may write = 6]   Stops the caller if the step would go under; tells where work files go (RAMDIR if there is a RAM drive).
F=$(df -BG /d | tail -1 | awk '{print $4+0}'); W=${1:-6}
if [ "$F" -lt $((30+W)) ]; then echo "D: has $F GB free; this step may write $W GB and 30 must stay: not started"; exit 7; fi
[ -d /r/ ] && export RAMDIR=R:/ || export RAMDIR=
