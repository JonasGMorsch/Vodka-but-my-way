p = r'@WORK@\victory-cache\RUN_LOG.md'
d = open(p, encoding='utf-8').read()
d += '| 229 | R165 KILLED mid-run per forward-only order (R164 18.6 already answered the fps question; partial data discarded, not banked). | — | killed (user order) | — | — | run165.err (partial) |\n'
d += '| 230 | CODE pending-bitmask port CUT (no new run yet): HostHeap.pending_bits AtomicU64; queue_texture sets bit + pushes; textures_now drains set parts only, loop-until-clean. Same delay semantics as today (push always waited for next drain call). check clean, 58/0 targeted tests. | — | — | — | — | (code+tests) |\n'
open(p, 'w', encoding='utf-8').write(d)
print('logged')
