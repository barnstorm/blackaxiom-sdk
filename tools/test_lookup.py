"""Run with python tools/test_lookup.py. No compiler or sibling repositories required."""
import json
from pathlib import Path
import subprocess
import sys
import unittest

TOOL = Path(__file__).resolve().with_name("lookup.py")


class AgentLookup(unittest.TestCase):
    def query(self, *terms, code=0):
        result = subprocess.run([sys.executable, TOOL, *terms], capture_output=True, text=True)
        self.assertEqual(result.returncode, code, result.stderr)
        return {row["term"]: row for row in json.loads(result.stdout)}

    def test_schema_and_usage_are_separate(self):
        rows = self.query("belief_decay", "graphs", "belief", "request_world_action", "outcomes", "resolution_conditions")
        self.assertIn("interval_ticks", rows["belief_decay"]["schema"][0][2])
        self.assertIn("parameters", rows["request_world_action"]["schema"][0][2])
        self.assertIn("effects", rows["outcomes"]["schema"][0][2])
        self.assertTrue(rows["resolution_conditions"]["schema"])
        self.assertTrue(rows["belief"]["uses"])
        for row in rows.values():
            for use in row["uses"]:
                value = json.loads((TOOL.parents[1] / use["file"]).read_text(encoding="utf-8"))
                for segment in use["path"].split("/")[1:]:
                    value = value[int(segment)] if isinstance(value, list) else value[segment]

    def test_commands_and_metadata(self):
        rows = self.query("core:emit", "core:create_individual", "$tick")
        self.assertEqual(rows["$tick"]["schema"][0][2], "integer")
        self.assertIn("event_type", {p["name"] for p in rows["core:emit"]["schema"][0][2]["params"]})
        self.assertIn("params.id", {p["key"] for p in rows["core:create_individual"]["schema"][0][2]})

    def test_mistake_is_not_a_match(self):
        row = self.query("world_actoins", code=1)["world_actoins"]
        self.assertFalse(row["schema"] or row["uses"])
        self.assertIn("world_actions", row["nearby_names"])


if __name__ == "__main__":
    unittest.main()
