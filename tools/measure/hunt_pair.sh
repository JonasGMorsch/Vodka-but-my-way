# 12/26: the same scene with several packs. usage: hunt_pair.sh <name>=<pack> ...   (extra hunt_picture options in OPT)
cd @WORK@/victory-cache/scripts
for t in "$@"; do n=${t%%=*}; p=${t#*=}
  py -3.11 hunt_picture.py $n larp-134-v7dq.exe --stay 24 $OPT --env "LARP_PC_RENDER_PACK=@WORK@/runners/hustler/run/own/pack/v7/${p}.pack"
  py -3.11 streak_scan.py ../shots-hunt/$n; done
