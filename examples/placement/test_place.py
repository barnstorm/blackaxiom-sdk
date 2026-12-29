import unittest

from place import plan, read


class Placement(unittest.TestCase):
    def test_work_area(self):
        scene = read("interior")
        original = read("interior")
        proposal = plan(scene)
        self.assertEqual(scene, original)
        self.assertEqual(proposal["selected"], 540)
        self.assertEqual(proposal["existing"], original["existing"])
        scene["clear"].append([240, 900])
        self.assertEqual(plan(scene)["selected"], -540)
        scene["clear"] = [[-900, 900]]
        self.assertEqual(plan(scene)["additions"], [])
        scene["clear"] = []
        self.assertEqual(plan(scene)["rejected"][0], [0, "occupied"])

    def test_route_and_contacts(self):
        scene = read("exterior")
        proposal = plan(scene)
        self.assertEqual(proposal["selected"], "C")
        self.assertEqual(
            proposal["rejected"], [["A", "route", 1250], ["B", "height spread", 70]]
        )
        scene["route"] = 1250
        other = plan(scene)
        self.assertEqual(other["selected"], "A")
        self.assertEqual(other["existing"], proposal["existing"])
        scene["route"] = 1400
        scene["pads"]["C"][0] = None
        self.assertEqual(plan(scene)["additions"], [])
        scene["adjustment"] = 70
        self.assertEqual(plan(scene)["selected"], "B")

    def test_identity(self):
        scene = read("interior")
        scene["add"]["id"] = "bench"
        with self.assertRaises(ValueError):
            plan(scene)


if __name__ == "__main__":
    unittest.main()
