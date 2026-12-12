import itertools
import math
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from vector_map import detect


class VectorMAP(unittest.TestCase):
    def test_explicit_inverse_oracle(self):
        means = [(-1.5, 1.0), (2.0, -2.0), (1.75, 0.25)]
        count = 0
        for a, b, d, priors, i, j in itertools.product(
            (2, 4), (-1, 0, 1), (2, 3), ((0.25, 0.25, 0.5), (0.2, 0.6, 0.2)),
            range(-5, 6), range(-5, 6)
        ):
            x, y = i / 4, j / 4
            best, scores = detect((x, y), means, priors, (a, b, d))
            expected = []
            for (mx, my), p in zip(means, priors):
                dx, dy = x - mx, y - my
                expected.append(math.log(p) - (
                    d * dx ** 2 - 2 * b * dx * dy + a * dy ** 2
                ) / (2 * (a * d - b * b)))
            for got, want in zip(scores, expected):
                self.assertAlmostEqual(got, want, delta=1e-12)
            self.assertAlmostEqual(expected[best], max(expected), delta=1e-12)
            count += 1
        self.assertEqual(count, 2_904)

    def test_tie_and_bad_inputs(self):
        means = [(-1, 0), (1, 0)]
        y = (0, 0)
        self.assertEqual(detect(y, means, (0.5, 0.5), (1, 0, 1))[0], 0)
        for cov in ((1, 1, 1), (-1, 0, 1), (1, math.nan, 1)):
            with self.assertRaises(ValueError):
                detect(y, means, (0.5, 0.5), cov)
        for p in ((0.5, 0.4), (1, 0), (math.nan, 0.5), (1,)):
            with self.assertRaises(ValueError):
                detect(y, means, p, (1, 0, 1))
        with self.assertRaises(ValueError):
            detect(y, [(sys.float_info.max, 0)], (1,), (1, 0, 1))
