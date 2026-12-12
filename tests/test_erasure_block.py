import math
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from erasure_block import codebook, decode


class ErasureBlock(unittest.TestCase):
    def test_exact_product_oracle(self):
        count = 0
        for n, rows, reference in [(3, [7], [0, 7]), (5, [7, 25], [0, 7, 25, 30])]:
            words = codebook(rows, n)
            self.assertEqual(words, reference)
            for known in range(1 << n):
                for received in range(1 << n):
                    # p=1/5 conditional on nonerasure. Drop common denominator.
                    likes = [math.prod(
                        4 if (received >> j) % 2 == (word >> j) % 2 else 1
                        for j in range(n) if (known >> j) % 2
                    ) for word in reference]
                    maxima = [m for m, p in enumerate(likes) if p == max(likes)]
                    want = maxima[0] if len(maxima) == 1 else None
                    self.assertEqual(decode(received, known, words, n), want)
                    count += 1
        self.assertEqual(count, 1_088)

    def test_distance_guarantee(self):
        words = codebook([7, 25], 5)
        count = 0
        for message, word in enumerate(words):
            for known in range(32):
                for errors in range(32):
                    if errors & ~known == 0 and 2 * errors.bit_count() + 5 - known.bit_count() < 3:
                        self.assertEqual(decode(word ^ errors, known, words, 5), message)
                        count += 1
        self.assertEqual(count, 84)

    def test_bad_inputs_and_erasure_tie(self):
        for rows in ([], [0], [32], [7, 7], [-1]):
            with self.assertRaises(ValueError):
                codebook(rows, 5)
        self.assertIsNone(decode(3, 0, [0, 7], 3))
        for received, known, words in ((0, 8, [0, 7]), (0, 7, [0, 8]), (0, 0, [])):
            with self.assertRaises(ValueError):
                decode(received, known, words, 3)
