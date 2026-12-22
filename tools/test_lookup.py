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

    def test_guide_locations_include_host_terms_without_claiming_a_declaration(self):
        rows = self.query("binding_references", "perceive_setup", "event_occurred", code=1)
        self.assertFalse(rows["binding_references"]["schema"])
        for name, row in rows.items():
            for hit in row["guides"]:
                lines = (TOOL.parents[1] / hit["file"]).read_text(encoding="utf-8").splitlines()
                self.assertIn(name, lines[hit["line"] - 1])
        self.assertTrue(any(h["file"] == "guides/host-integration.md" for h in rows["binding_references"]["guides"]))
        self.assertTrue(any(h["file"] == "guides/persistent-agency.md" for h in rows["perceive_setup"]["guides"]))
        self.assertTrue(any("each thing" in h["section"] for h in rows["event_occurred"]["guides"]))

    def test_together_searches_beyond_first_three_uses(self):
        for terms, project in [(("perception", "core:transmit_information", "obligations"), "market"),
                               (("learning", "request_world_action"), "experience")]:
            rows = self.query("--together", *terms)
            for term in terms:
                self.assertIn(f"examples/{project}/project.json", [u["file"] for u in rows[term]["uses"]])
        rows = self.query("--together", "learning", "no_such_operation", code=1)
        self.assertTrue(rows["learning"]["schema"])
        self.assertFalse(rows["learning"]["uses"])

    def test_contract_and_host_names_lead_to_the_same_route(self):
        rows = self.query("request_motivation", "request_world_action", "NO_DECISION_HANDLER", code=1)
        locations = [{(hit["file"], hit["section"]) for hit in row["guides"]} for row in rows.values()]
        self.assertTrue(set.intersection(*locations))


if __name__ == "__main__":
    unittest.main()
