# 12/29: FSR's own programs against a folder of others, frame by frame in turns. usage: fsr_ab.sh <folder>
bash @WORK@/victory-cache/scripts/fsr_passes.sh "$1" | awk '/^pass/{if($(NF-1)>0.01){printf "%2s %s %-10s %.4f -> %.4f  %+.4f\n",$2,$3,$5,$(NF-1),$NF,$NF-$(NF-1)};next} !/buffer that/'
