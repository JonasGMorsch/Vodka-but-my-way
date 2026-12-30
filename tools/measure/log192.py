p = r'@WORK@\victory-cache\RUN_LOG.md'
d = open(p, encoding='utf-8').read()
d += '| 192 | R146 queue2=3 verdict: prison 9.2 (n=35) prep 32.2, transit 8.3 (n=7), NO removal. Lanes correctly idle all run (uploads 0.0, fetches <1, holds 0, landing 0MB): parked cell + auto-transit move no bytes through card_before/relay_card_back. Killed by static-scene rule (data solid). Usage: shared 8.4 / dedicated 12.5 / commit 51.0. Banked: SAFE + INERT here. Grading needs TRAFFIC (driven run, world-sim writes) — lanes only fire when card copies change. | NO removal | prison+transit | static-kill | none | run146.err/.usage |\n'
d += '| 193 | R147 QUEUED: QUEUE2=3 DRIVEN (user drives city; grade lanes under world-sim traffic: up-lane uploads + down-lane fetches + hold/stood) | — | — | — | — | run147.err |\n'
open(p, 'w', encoding='utf-8').write(d)
print('logged')
