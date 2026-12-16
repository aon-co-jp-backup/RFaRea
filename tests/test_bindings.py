import unittest

import rfarea


class Bindings(unittest.TestCase):
    def test_text(self):
        self.assertEqual(rfarea.render_text("東京<&>\x00🙂"), "東京&lt;&amp;&gt;\x00🙂")
        self.assertEqual(rfarea.render_text(""), "")
        with self.assertRaises(ValueError):
            rfarea.render_text("a" * (2**20 + 1))
        with self.assertRaises(TypeError):
            rfarea.render_text(None)

    def test_grid(self):
        self.assertEqual(rfarea.grid_cell(6, 30, 7), 36)
        for invalid in [(7, 0, 7), (0, 0, 0), (0, 2**32, 7), (-1, 0, 7)]:
            self.assertEqual(rfarea.grid_cell(*invalid), -1)
        with self.assertRaises(TypeError):
            rfarea.grid_cell(False, 0, 7)


if __name__ == "__main__":
    unittest.main()
