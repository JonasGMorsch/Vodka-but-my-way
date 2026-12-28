"""Checks of loop.py that need no game: python -m unittest scripts/improve/test_loop.py"""
import importlib.util, json, os, tempfile, unittest
HERE = os.path.dirname(os.path.abspath(__file__)); spec = importlib.util.spec_from_file_location('loop', os.path.join(HERE, 'loop.py')); loop = importlib.util.module_from_spec(spec); spec.loader.exec_module(loop)


def lap(**k): return dict(dict(over50=0, low1=25.0, fps=35.0, cpu=400.0, ram=9.0), **k)


class Loop(unittest.TestCase):
    def test_neither_side_always_comes_first(self):
        self.assertEqual(loop.order(2, 6), [0, 1, 1, 0, 0, 1]); self.assertEqual(loop.order(3, 7), [0, 1, 2, 2, 1, 0, 0])

    def test_switches(self):
        self.assertEqual(loop.switches('A=1;B=x y=2'), {'A': '1', 'B': 'x', 'y': '2'}); self.assertEqual(loop.switches(''), {}); self.assertEqual(loop.groups_of(['A:', 'B:LARP_X=']), [('A', {}), ('B', {'LARP_X': ''})])

    def test_values_with_spaces_and_commas_stay_whole(self):
        self.assertEqual(loop.switches(r'exe=C:\Program Files\Vodka\vodka.exe LARP_X=1,2,3; LARP_Y=0;'), {'exe': r'C:\Program Files\Vodka\vodka.exe', 'LARP_X': '1,2,3', 'LARP_Y': '0'})

    def test_a_gain_inside_the_scatter_is_none(self):
        self.assertEqual(loop.judge([lap(fps=34), lap(fps=36)], [lap(fps=35), lap(fps=36.2)])[0], 'no change')
        self.assertEqual(loop.judge([lap(fps=34.9), lap(fps=35.1)], [lap(fps=36.4), lap(fps=36.6)])[0], 'kept')

    def test_long_frames_come_before_fps(self):
        self.assertEqual(loop.judge([lap(), lap()], [lap(fps=39, over50=5), lap(fps=39, over50=6)])[0], 'worse')
        self.assertEqual(loop.judge([lap(over50=9), lap(over50=8)], [lap(fps=34.5), lap(fps=34.5)])[0], 'kept')

    def test_small_gains_are_remembered(self): self.assertEqual(loop.judge([lap(fps=35.0), lap(fps=35.0)], [lap(fps=35.2), lap(fps=35.2)])[0], 'small')

    def test_one_lap_is_no_answer(self): self.assertEqual(loop.judge([lap()], [lap(fps=60), lap(fps=60)])[0], 'failed')

    def test_generated_pictures_do_not_count(self):
        self.assertEqual(loop.real([10, 20] * 50, True), [30] * 50); self.assertEqual(loop.real([30.0] * 40), [30.0] * 40)
        self.assertAlmostEqual(sum(loop.real([5.0, 25.0] * 50)) / 50, 30.0)

    def test_lows(self): self.assertAlmostEqual(loop.low([20.0] * 99 + [100.0], .01), 10.0)

    def test_a_route_turns_the_short_way(self):
        with tempfile.TemporaryDirectory() as d:
            c = os.path.join(d, 'c.json'); json.dump(dict(work=d), open(c, 'w')); was, loop.CONFIG = loop.CONFIG, c; p = os.path.join(d, 'p.txt'); open(p, 'w').write('# x y z pitch heading\n0 0 10 -6 170\n10 0 10 -6 -170 1\n')
            try: loop.route(type('O', (), dict(points=p, name='r', hour=22)))
            finally: loop.CONFIG = was
            P, hour = loop.points_of(os.path.join(d, 'r.toml')); self.assertEqual((len(P), hour), (11, 22)); self.assertTrue(all(abs(q[5]) >= 170 for q in P)); self.assertAlmostEqual(P[5][1], 5.0)

    def test_a_report_names_nobody(self):
        c = dict(exe=r'C:\Users\someone\b\vodka.exe', game=r'E:\g', virage=r'E:\v', work=r'E:\w', shaders='', sensors=''); t = loop.clean('| at C:\\Users\\someone\\b\\vodka.exe and E:\\w\\logs\\a.log 34.4 fps |', c); self.assertNotIn('someone', t); self.assertNotIn('E:', t); self.assertIn('34.4 fps', t)

    def test_the_candidates_are_whole(self):
        C = json.load(open(os.path.join(HERE, 'candidates.json'), encoding='utf-8'))['candidates']; self.assertEqual(len({x['name'] for x in C}), len(C))
        for x in C: self.assertTrue(x['note'] and loop.switches(x['set']) and set(x['for']) <= {'cpu', 'ram', 'card', 'stutter'}, x['name'])


if __name__ == '__main__': unittest.main()
