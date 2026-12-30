"""Per-queue submission timing from an RGP (RDF) capture: for each D3D12
queue, GPU busy time (union of command buffers in flight), idle gaps, and
how long each submission waited between the CPU submit and the GPU start.

    python rgp_queues.py <capture.rgp> [frame]
"""
import struct
import sys
from collections import defaultdict

KIND = {1: "graphics", 2: "compute", 3: "copy"}


def chunks(d):
    off, size = struct.unpack_from("<QQ", d, 16)
    for k in range(size // 64):
        e = d[off + k * 64: off + k * 64 + 64]
        name = e[:16].rstrip(b"\0")
        _idx, _ver, _ho, _hs, do, ds, _c = struct.unpack_from("<IIQQQQI", e, 16)
        yield name, d[do:do + ds]


def main():
    d = open(sys.argv[1], "rb").read()
    want = int(sys.argv[2]) if len(sys.argv) > 2 else None
    queues, events, cal = {}, [], None
    gpu_hz = 1e8
    for name, b in chunks(d):
        if name == b"QueueInfo":
            qid = struct.unpack_from("<Q", b, 8)[0]
            queues[qid] = KIND.get(b[24], f"type{b[24]}")
        elif name == b"QueueEvent":
            qid, kind, _cb, frame = struct.unpack_from("<QIIQ", b, 8)
            cpu, g0, g1 = struct.unpack_from("<QQQ", b, 48)
            events.append((qid, kind, frame, cpu, g0, g1))
        elif name == b"ClockCalibration":
            cal = struct.unpack_from("<QQ", b, 8)
    ccal, gcal = cal
    to_gpu = lambda c: gcal + (c - ccal) * (gpu_hz / 1e7)  # QPC 10 MHz
    ms = lambda t: t / gpu_hz * 1e3
    subs = [e for e in events if e[1] == 0 and e[5] > e[4] > 0 and (want is None or e[2] == want)]
    if not subs:
        print("no submissions"); return
    t0 = min(e[4] for e in subs); t1 = max(e[5] for e in subs)
    print(f"window {ms(t1 - t0):.1f} ms, {len(subs)} submissions" + (f" (frame {want})" if want else ""))
    by = defaultdict(list)
    for e in subs:
        by[e[0]].append(e)
    allspans = []
    for qid, es in sorted(by.items(), key=lambda x: -len(x[1])):
        es.sort(key=lambda e: e[4])
        spans = [(e[4], e[5]) for e in es]
        allspans += spans
        busy, gaps, end = 0, [], None
        for a, b in spans:
            if end is None or a > end:
                if end is not None:
                    gaps.append(a - end)
                busy += b - a; end = b
            elif b > end:
                busy += b - end; end = b
        waits = sorted(max(0, e[4] - to_gpu(e[3])) for e in es)
        dur = sorted(e[5] - e[4] for e in es)
        med = lambda v: v[len(v) // 2]
        print(f"  {queues.get(qid, '?'):8} {qid:#x}: {len(es):4} subs, busy {ms(busy):7.1f} ms ({100 * busy / (t1 - t0):3.0f}%),"
              f" idle gaps {len(gaps)} sum {ms(sum(gaps)):6.1f} ms max {ms(max(gaps, default=0)):5.1f};"
              f" submit->start median {ms(med(waits)):5.1f} max {ms(waits[-1]):6.1f} ms; run median {ms(med(dur)):5.2f} max {ms(dur[-1]):6.2f} ms")
    allspans.sort()
    busy, end, gaps = 0, None, []
    for a, b in allspans:
        if end is None or a > end:
            if end is not None:
                gaps.append(a - end)
            busy += b - a; end = b
        elif b > end:
            busy += b - end; end = b
    print(f"  any queue busy {ms(busy):.1f} ms ({100 * busy / (t1 - t0):.0f}%), all-idle gaps {len(gaps)} sum {ms(sum(gaps)):.1f} ms")


if __name__ == "__main__":
    main()
