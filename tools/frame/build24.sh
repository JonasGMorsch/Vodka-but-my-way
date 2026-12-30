# 12/29: tests of the renderer's frame counting, then the quick build (last two cores) into build24
P=@WORK@/GTA6/PrivateBuildV8/prs/ports; W=@WORK@/GTA6/PrivateBuildV8/cache/loop-fly; S=@WORK@/victory-cache/scripts; cd $P || exit 1
o=$(TREE=$P FILTER="late:: pace:: frames:: window::" bash $S/v8test.sh hustler-pc 2>&1 | tail -8); echo "$o"; echo "$o" | grep -q "test result: ok" || exit 1
rm -f $W/build24/vodka.exe; o=$(TREE=$P ALL=0 bash $S/v8quick.sh late 2>&1); r=$?; echo "$o" | tail -20; [ $r = 0 ] || exit 1
mkdir -p $W/build24; cp @WORK@/GTA6/PrivateBuildV8/cache/target-quick/release/vodka.exe $W/build24/ && cp -r $W/build23/{D3D12,fsr,xess,SDL3.dll} $W/build24/; sha256sum $W/build24/vodka.exe | cut -c1-8; date
