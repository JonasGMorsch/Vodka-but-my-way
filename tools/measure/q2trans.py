seg = open(r'@WORK@\victory-cache\scripts\q2tests.txt', encoding='utf-8').read()
seg = seg.replace(
    'host.relay_card_back(&[(sent_a.number, plan)], &mut fetch, fence_a, sent_a.number);',
    'host.relay_card_back(&[(plan, sent_a.number)], &mut fetch, &mut || {});')
seg = seg.replace(
    'host.relay_card_back(&[(sent_b.number, plan)], &mut fetch, fence_b, sent_b.number);',
    'host.relay_card_back(&[(plan, sent_b.number)], &mut fetch, &mut || {});')
assert 'fence_a, sent_a.number' not in seg and 'fence_b, sent_b.number' not in seg
p = r'@WORK@\victory-fork-privado-AMD-BR-main\crates\victory-gpu\src\host.rs'
d = open(p, encoding='utf-8').read()
assert 'mod queue2_tests' not in d
open(p, 'w', encoding='utf-8').write(d + '\n' + seg + '\n')
print('transplanted, queue2_tests blocks:', seg.count('fn warp_'))
