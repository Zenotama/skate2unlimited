"""Small generated fixtures for the local converter. No game data needed."""
import math
import unittest
from collections import namedtuple

import import_stilwater as converter


Entry = namedtuple("Entry", "name width height bitmap_format data_offset")


class Materials(unittest.TestCase):
    def test_card_masks_use_different_channels(self):
        # One opaque green BC1 block. Blue is zero and green is full.
        block = bytes.fromhex("e007000000000000")
        for name, old, expected in ((b"pchathair_shaggy.tga", True, 0),
                                    (b"pchai_flatmoa.tga", True, 0),
                                    (b"cmhai_example_dos.tga", False, 255)):
            entry = Entry(name, 4, 4, 400, 0)
            tile = converter.layer(entry, block, old, False)
            self.assertEqual(set(tile[1::2]), {expected})

    def test_bc3_buckle_holes(self):
        entry = Entry(b"cmbel_test_d.tga", 4, 4, 402, 0)
        block = bytes.fromhex("00ff010000000000 ffff000000000000")
        tile = converter.layer(entry, block, False, False)
        self.assertEqual(tile[1], 255)
        self.assertEqual(tile[2*64+1], 0)

    def test_polish_preserves_an_open_edge_and_original_vertices(self):
        triangle = [(0.,0.,0.), (1.,0.,0.), (0.,1.,0.)]
        vs, fs = converter.polish(triangle, [(0,1,2)])
        self.assertEqual([p[:3] for p in vs[:3]], triangle)
        self.assertEqual(len(fs), 16)
        self.assertTrue(all(math.isfinite(v) for p in vs for v in p))
        self.assertTrue(all(0 <= i < len(vs) for f in fs for i in f))
        self.assertAlmostEqual(sum(
            abs((vs[b][0]-vs[a][0])*(vs[c][1]-vs[a][1])
                - (vs[b][1]-vs[a][1])*(vs[c][0]-vs[a][0]))
            for a, b, c in fs), 1.)


if __name__ == "__main__":
    unittest.main()
