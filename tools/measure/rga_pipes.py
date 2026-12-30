"""Registers our translated graphics pipelines take on the RX 6800 (gfx1030):
each vertex+pixel or mesh+pixel pair listed in pipelines.tsv (saved with
VICTORY_SHADER_SAVE), compiled together by rga, beside the console's counts.

    python rga_pipes.py <shaders dir> <out dir> <console_regs.tsv> [limit]

Env: RGA_THREADS (default 36), RGA_MIN_CONSOLE_VGPRS (a pair is kept if
either stage's console count reaches it; default 0).
Writes <out dir>/../pipes.tsv.
"""
import concurrent.futures as cf
import csv
import os
import subprocess
import sys

RGA = r"D:\Tools\RadeonDeveloperToolSuite\RadeonDeveloperToolSuite-2026-10-02-1872\rga.exe"
GPSO = r"@WORK@\victory-cache\rga\template.gpso"
FLAG = {"pixel": "--ps-blob", "vertex": "--vs-blob", "mesh": "--ms-blob"}
KIND = {"pixel": "pixel", "vertex": "vert", "mesh": "mesh"}


def stats_of(out, tag):
    """rga's per-stage CSV files for this tag: {stage: {column: value}}."""
    got = {}
    for f in os.listdir(out):
        if tag not in f or not f.endswith(".txt"):
            continue
        lines = open(os.path.join(out, f), encoding="utf-8", errors="replace").read().splitlines()
        if len(lines) < 2:
            continue
        vals = dict(zip(lines[0].split(","), lines[1].split(",")))
        for stage, kind in KIND.items():
            if f"_{kind}" in f.replace(tag, ""):
                got[stage] = vals
    return got


def compile_pair(shaders, out, pair):
    a, b = pair
    tag = a.split(".")[0] + "_" + b.split(".")[0]
    got = stats_of(out, tag)
    if not got:
        for rs_of in (a, b):
            rs = os.path.join(shaders, rs_of.split(".")[0] + ".rs")
            if not os.path.exists(rs):
                continue
            cmd = [RGA, "-s", "dx12", "-c", "gfx1030", "--rs-bin", rs, "--gpso", GPSO,
                   "-a", os.path.join(out, tag + ".txt")]
            for s in (a, b):
                cmd += [FLAG[s.split(".")[1]], os.path.join(shaders, s + ".dxil")]
            try:
                subprocess.run(cmd, capture_output=True, timeout=600)
            except subprocess.TimeoutExpired:
                return None
            got = stats_of(out, tag)
            if got:
                break
    rows = []
    for s in (a, b):
        st = s.split(".")[1]
        v = got.get(st, {})
        n = lambda k: int(v[k]) if v.get(k, "").isdigit() else None
        rows.append((s, n("USED_VGPRs"), n("USED_SGPRs"), n("SCRATCH_MEM"), n("VGPR_SPILLS")))
    return pair, rows


def main():
    shaders, out, console = sys.argv[1], sys.argv[2], sys.argv[3]
    limit = int(sys.argv[4]) if len(sys.argv) > 4 else 0
    os.makedirs(out, exist_ok=True)
    cons = {}
    for row in csv.reader(open(console, encoding="utf-8-sig"), delimiter="\t"):
        if len(row) == 4:
            cons.setdefault(row[0], (row[2], int(row[3])))
    pairs = set()
    for line in open(os.path.join(shaders, "pipelines.tsv"), encoding="utf-8", errors="replace"):
        parts = line.strip().split("\t")
        if len(parts) != 2 or not all(p.count(".") == 1 and p.split(".")[1] in FLAG for p in parts):
            continue
        if not all(os.path.exists(os.path.join(shaders, p + ".dxil")) for p in parts):
            continue
        pairs.add(tuple(parts))
    least = int(os.environ.get("RGA_MIN_CONSOLE_VGPRS", "0"))
    pairs = sorted(p for p in pairs if max(cons.get(s, ("", 0))[1] for s in p) >= least)
    if limit:
        pairs = pairs[:limit]
    print(len(pairs), "pairs to compile", flush=True)
    done = []
    with cf.ThreadPoolExecutor(int(os.environ.get("RGA_THREADS", "36"))) as pool:
        for r in pool.map(lambda p: compile_pair(shaders, out, p), pairs):
            if r:
                done.append(r)
    table = os.path.join(out, "..", "pipes.tsv")
    with open(table, "w", encoding="utf-8", newline="") as fh:
        fh.write("pipeline\tshader\tconsole_wave\tconsole_vgprs\tvgprs\tsgprs\tscratch\tspills\n")
        for (a, b), rows in done:
            for s, vg, sg, sc, sp in rows:
                w, c = cons.get(s, ("", ""))
                fh.write(f"{a}+{b}\t{s}\t{w}\t{c}\t{vg}\t{sg}\t{sc}\t{sp}\n")
    counted = sum(1 for _, rows in done if rows[0][1] is not None)
    print(f"{len(done)} pairs, {counted} with counts; table {os.path.abspath(table)}")


if __name__ == "__main__":
    main()
