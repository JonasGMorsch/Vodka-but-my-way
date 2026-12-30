"""Registers our translated shaders take on the RX 6800 (gfx1030), by AMD's
offline compiler, beside the console's own count.

Reads shaders saved with VICTORY_SHADER_SAVE (<hash>.<stage>.dxil and
<hash>.rs), compiles each with rga, and writes a table (TSV) of
hash, stage, console wave, console VGPRs, our VGPRs, SGPRs, scratch.

    python rga_regs.py <shaders dir> <out dir> <console_regs.tsv> [stage ...]
"""
import concurrent.futures as cf
import csv
import os
import re
import subprocess
import sys

RGA = r"D:\Tools\RadeonDeveloperToolSuite\RadeonDeveloperToolSuite-2026-10-02-1872\rga.exe"
GPSO = r"@WORK@\victory-cache\rga\template.gpso"
FLAG = {"compute": "--cs-blob", "pixel": "--ps-blob", "vertex": "--vs-blob", "mesh": "--ms-blob"}


def compile_one(shaders, out, name):
    hash_, stage = name.split(".")[0], name.split(".")[1]
    rs = os.path.join(shaders, hash_ + ".rs")
    if stage not in FLAG or not os.path.exists(rs):
        return None
    stats = os.path.join(out, name + ".txt")
    done = any(name in f and f.endswith(".txt") for f in os.listdir(out))
    if not done:
        cmd = [RGA, "-s", "dx12", "-c", "gfx1030", FLAG[stage], os.path.join(shaders, name), "--rs-bin", rs, "-a", stats]
        if stage != "compute":
            cmd += ["--gpso", GPSO]
        try:
            subprocess.run(cmd, capture_output=True, timeout=600)
        except subprocess.TimeoutExpired:
            return {"hash": hash_, "stage": stage, "vgprs": None, "sgprs": None, "scratch": None, "spills": None, "wave": None, "raw": "timed out"}
    # rga writes <asic>_<name>_<kind>.txt: a CSV header and one row.
    found = [f for f in os.listdir(out) if name in f and f.endswith(".txt")]
    vals = {}
    for f in found:
        lines = open(os.path.join(out, f), encoding="utf-8", errors="replace").read().splitlines()
        if len(lines) >= 2:
            vals = dict(zip(lines[0].split(","), lines[1].split(",")))
    get = lambda k: int(vals[k]) if vals.get(k, "").isdigit() else None
    return {
        "hash": hash_,
        "stage": stage,
        "vgprs": get("USED_VGPRs"),
        "sgprs": get("USED_SGPRs"),
        "scratch": get("SCRATCH_MEM"),
        "spills": get("VGPR_SPILLS"),
        "wave": get("WAVEFRONT_SIZE"),
        "raw": "" if vals else "no stats",
    }


def main():
    shaders, out, console = sys.argv[1], sys.argv[2], sys.argv[3]
    stages = set(sys.argv[4:]) or set(FLAG)
    os.makedirs(out, exist_ok=True)
    cons = {}
    if os.path.exists(console):
        for row in csv.reader(open(console, encoding="utf-8-sig"), delimiter="\t"):
            if len(row) == 4:
                cons.setdefault(row[0], (row[2], row[3]))
    names = sorted(n for n in os.listdir(shaders) if n.endswith(".dxil") and n.split(".")[1] in stages)
    least = int(os.environ.get("RGA_MIN_CONSOLE_VGPRS", "0"))
    if least:
        names = [n for n in names if int(cons.get(".".join(n.split(".")[:2]), ("", "0"))[1] or 0) >= least]
    print(len(names), "to compile", flush=True)
    rows = []
    with cf.ThreadPoolExecutor(int(os.environ.get('RGA_THREADS', '4'))) as pool:
        for r in pool.map(lambda n: compile_one(shaders, out, n), names):
            if r:
                rows.append(r)
    table = os.path.join(out, "..", "regs.tsv")
    with open(table, "w", encoding="utf-8", newline="") as fh:
        fh.write("hash\tstage\tconsole_wave\tconsole_vgprs\tvgprs\tsgprs\tscratch\tspills\n")
        for r in rows:
            w, v = cons.get(r["hash"] + "." + r["stage"], ("", ""))
            fh.write(f"{r['hash']}\t{r['stage']}\t{w}\t{v}\t{r['vgprs']}\t{r['sgprs']}\t{r['scratch']}\t{r['spills']}\n")
    bad = [r for r in rows if r["vgprs"] is None]
    print(f"{len(rows)} compiled, {len(bad)} without a VGPR count; table {os.path.abspath(table)}")
    for r in bad[:3]:
        print("  no count:", r["hash"], r["stage"], r["raw"][:300])


if __name__ == "__main__":
    main()
