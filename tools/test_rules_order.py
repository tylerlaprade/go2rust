import unittest

import rules_order as order


class OrderTests(unittest.TestCase):
    def test_whole_output_matters(self) -> None:
        good = "say1 say2 => 12\npanic: <nil>\n"
        for bad in [
            good.replace("say1 say2", "say2 say1"),
            good.replace("12", "21"),
            good.replace("<nil>", "division by zero"),
            good + "extra",
            good + good,
            "",
        ]:
            with self.subTest(bad=bad):
                self.assertNotEqual(order.results(good), order.results(bad))

    def test_both_receive_paths(self) -> None:
        source = order.program(order.sample(None))
        self.assertIn("case s[", source)
        self.assertIn("st.c <- 7;", source)

    def test_seed_reproduces_statements(self) -> None:
        self.assertEqual(order.sample(5), order.sample(5))
        self.assertNotEqual(order.sample(5), order.sample(6))
        self.assertTrue(set(order.sample(5)) - set(order.sample(None)))
