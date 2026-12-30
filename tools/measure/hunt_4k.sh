# 12/26: runs that name the cause of the broken 4K picture, one after the other. ONLY while nobody plays. usage: hunt_4k.sh <what>...
cd @WORK@/victory-cache/scripts; X=larp-134-v7dq.exe
one() { n=$1; shift; echo "== $n $*"; py -3.11 hunt_picture.py $n $X "$@" || exit 1; py -3.11 streak_scan.py ../shots-hunt/$n; }
for w in "$@"; do case $w in
 sheet) one sheet4k --stay 12 --sheet ;;
 2k)    one quick2k --res 2560x1440 --stay 20 ;;
 nofg)  one nofg4k --stay 20 --env "LARP_FRAME_GENERATION=off" ;;
 fsr4)  one fsr4k --stay 20 --env "LARP_FSR_VERSION=4.1" ;;
 mem)   one mem4k --stay 20 --env "LARP_PC_SAME_TILES=0;LARP_PC_TARGETS_AHEAD=0;LARP_PC_WAIT_PROGRAMS=0;LARP_PC_FINER_MIB=0" ;;
 *)     one ${w%%:*} --stay 20 --env "${w#*:}" ;;
esac; done
