"""Debug: compile one mesh+pixel pair with rga and print what it says."""
import os
import subprocess
import sys

RGA = r"D:\Tools\RadeonDeveloperToolSuite\RadeonDeveloperToolSuite-2026-10-02-1872\rga.exe"
S = r"@WORK@\victory-cache\shaders-v2"
O = r"@WORK@\victory-cache\rga\one"
GPSO = sys.argv[3] if len(sys.argv) > 3 else r"@WORK@\victory-cache\rga\template.gpso"
os.makedirs(O, exist_ok=True)
a, b = sys.argv[1], sys.argv[2]
flag = {"mesh": "--ms-blob", "pixel": "--ps-blob", "vertex": "--vs-blob"}
cmd = [RGA, "-s", "dx12", "-c", "gfx1030", "--rs-bin", os.path.join(S, a.split(".")[0] + ".rs"),
       "--gpso", GPSO, "-a", os.path.join(O, "p.txt"), "--isa", os.path.join(O, "isa.txt")]
for s in (a, b):
    cmd += [flag[s.split(".")[1]], os.path.join(S, s + ".dxil")]
r = subprocess.run(cmd, capture_output=True)
print(r.returncode)
print(r.stdout.decode("latin1")[-1500:])
print(r.stderr.decode("latin1")[-800:])
print(os.listdir(O))
