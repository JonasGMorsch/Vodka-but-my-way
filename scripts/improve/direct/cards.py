#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Which of the trial programs each family of cards gets from the start (`cards.json`), and whether there is proof for it.

    python cards.py check                    is every entry complete? (exit code 1: no)
    python cards.py state rdna3              in use, trial or off. 'in use' without whole proof counts as a trial
    python cards.py form rdna3               prints the empty form: who fills in what
    python cards.py accept rdna3 form.json   checks the filled form and writes it into cards.json. Never write 'in use' there by hand

PEOPLE TEST, AGENTS WRITE. The numbers come from the loop's table. The two answers under `person` are given by the person who sat in front of that PC and looked;
an agent asks for them and copies the answer, and leaves them empty if it has none. An empty one is not accepted, and that is meant so."""
import json, os, re, sys

FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'cards.json')
FAMILY = {'rdna2': r'RX 6[3-9]\d\d', 'rdna3': r'RX 7[3-9]\d\d', 'rdna4': r'RX 90\d\d'}
FORM = {
    'card': '', 'driver': '', 'date': 'YYYY-MM-DD', 'renderer': 'Radeon native renderer', 'conditions': 'as ours', 'clock': 'free or fixed',
    'laps': {'without': 0, 'with': 0}, 'noise_fps': None,
    'fps': {'without': None, 'with': None}, 'low1': {'without': None, 'with': None}, 'over50': {'without': None, 'with': None},
    'drive': {'minutes': 0, 'errors_in_log': None, 'card_lost': None},
    'person': {'who': '', 'pictures_by_day': '', 'pictures_by_night': ''},
    'report': '',
}


def faults(card, p):
    """What is missing in a proof, a line each"""
    out = []; no = out.append
    if not isinstance(p, dict): return ['the proof is not the form (cards.py form %s)' % card]
    num = lambda *k: next((v for v in [p.get(k[0], {}).get(k[1]) if len(k) > 1 and isinstance(p.get(k[0]), dict) else p.get(k[0]) if len(k) == 1 else None] if isinstance(v, (int, float)) and not isinstance(v, bool)), None)
    if not re.search(FAMILY[card], str(p.get('card', ''))): no('card: name the card, one of this family')
    if not str(p.get('driver', '')).strip(): no('driver: empty')
    if not re.fullmatch(r'20\d\d-\d\d-\d\d', str(p.get('date', ''))): no('date: YYYY-MM-DD')
    if p.get('renderer') != 'Radeon native renderer': no('renderer: only runs of the Radeon native renderer count')
    if p.get('conditions') != 'as ours': no("conditions: `loop.ps1 check` has to say 'as ours'")
    if p.get('clock') not in ('free', 'fixed'): no('clock: free or fixed')
    for s in ('without', 'with'):
        if (num('laps', s) or 0) < 3: no('laps.%s: three at the least' % s)
    noise = num('noise_fps')
    if noise is None: no('noise_fps: what `loop.ps1 noise` says')
    for k, words, worse in (('fps', 'fps', lambda a, b: b < a - max(.3, noise or 0)), ('low1', '1% low', lambda a, b: b < a - max(.7, noise or 0)), ('over50', 'frames over 50 ms', lambda a, b: b > a + 1)):
        a, b = num(k, 'without'), num(k, 'with')
        if a is None or b is None: no('%s: both sides' % k)
        elif worse(a, b): no('%s: worse with it (%s to %s). Then the answer is off, not in use' % (words, a, b))
    if (num('drive', 'minutes') or 0) < 10: no('drive.minutes: ten at the least')
    if num('drive', 'errors_in_log') != 0: no('drive.errors_in_log: has to be 0')
    if not isinstance(p.get('drive'), dict) or p['drive'].get('card_lost') is not False: no('drive.card_lost: has to be false')
    who = p.get('person') if isinstance(p.get('person'), dict) else {}
    if not str(who.get('who', '')).strip() or re.search(r'claude|opus|sonnet|gpt|deepseek|gemini|copilot|agent|\bai\b|\bbot\b', str(who.get('who', '')), re.I): no('person.who: the person who looked at the screen, no AI')
    for k in ('pictures_by_day', 'pictures_by_night'):
        if len(str(who.get(k, '')).strip()) < 10: no('person.%s: what the person saw, in their own words, and where' % k)
    if not str(p.get('report', '')).startswith('https://'): no('report: the link to the pull request or issue with the table and the pictures')
    return out


def state(all_, card):
    e = all_[card]
    if e['pengvin'] == 'in use' and card != 'rdna2' and faults(card, e['proof']): return 'trial'      # (RX 6000: from before this form was)
    return e['pengvin'] if e['pengvin'] in ('in use', 'off') else 'trial'


def main():
    a = sys.argv[1:]; all_ = json.load(open(FILE, encoding='utf-8'))
    if a[:1] == ['check']:
        bad = 0
        for card in FAMILY:
            e = all_[card]; f = [] if e['pengvin'] in ('trial', 'in use', 'off') else ['pengvin: trial, in use or off']
            if e['pengvin'] == 'in use' and card != 'rdna2': f += faults(card, e['proof'])
            print('%s: %s%s' % (card, e['pengvin'], '' if not f else '. NOT PROVEN, counts as a trial:')); [print('  - ' + x) for x in f]; bad += bool(f)
        return bool(bad)
    if len(a) == 2 and a[0] == 'state' and a[1] in FAMILY: print(state(all_, a[1])); return 0
    if len(a) == 2 and a[0] == 'form' and a[1] in FAMILY: print(json.dumps(FORM, indent=2)); return 0
    if len(a) == 3 and a[0] == 'accept' and a[1] in FAMILY:
        p = json.load(open(a[2], encoding='utf-8-sig')); f = faults(a[1], p)
        if f: print('not accepted:'); [print('  - ' + x) for x in f]; return 1
        all_[a[1]].update(pengvin='in use', proof=p); json.dump(all_, open(FILE, 'w', encoding='utf-8', newline='\n'), indent=2, ensure_ascii=False); open(FILE, 'a', newline='\n').write('\n'); print('accepted: everybody with %s has them from the start now' % all_[a[1]]['cards']); return 0
    print(__doc__); return 2


if __name__ == '__main__': sys.exit(main())
