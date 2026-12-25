"""Run from the skill folder: python -I tests/test_check_host_loop.py"""
import pathlib
import subprocess
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
SCRIPT = HERE.parent / "scripts" / "check_host_loop.py"
FIX = HERE / "fixtures"


def run(folder, *more):
    out = subprocess.run(
        [sys.executable, "-I", str(SCRIPT), str(FIX / folder), "--export", str(FIX / "export"), *more],
        capture_output=True, text=True)
    return out.returncode, out.stdout


class HostLoopCheck(unittest.TestCase):
    def test_the_hand_written_loop_fails_on_every_fault(self):
        code, out = run("bad")
        self.assertEqual(code, 1, out)
        self.assertTrue(out.startswith("FAIL"), out)
        for rule in ["action-name", "built-id", "two-steppers", "done-at-start", "unread-answer"]:
            self.assertIn(rule, out)
        self.assertIn("outbound.gd", out)

    def test_the_sdk_host_with_one_generic_handler_passes(self):
        # A world the game fills may branch on world actions; the game's own check is left out by name.
        code, out = run("good", "--exclude", "check_shop.gd")
        self.assertEqual(code, 0, out)
        self.assertTrue(out.startswith("PASS"), out)

    def test_a_faithful_own_loop_passes_with_a_warning(self):
        code, out = run("own_loop")
        self.assertEqual(code, 0, out)
        self.assertIn("warn own-loop", out)

    def test_success_reported_where_the_intent_is_read_fails(self):
        code, out = run("done_at_start")
        self.assertEqual(code, 1, out)
        self.assertIn("done-at-start", out)
        self.assertIn("outbound.gd:12", out)

    def test_a_data_file_that_renames_an_action_fails(self):
        code, out = run("second_name")
        self.assertEqual(code, 1, out)
        self.assertIn("second-name", out)
        self.assertIn("orders.json", out)

    def test_the_export_and_its_project_inside_the_game_are_not_read(self):
        out = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), str(FIX / "own_export"), "--export", str(FIX / "own_export" / "sim" / "exported")],
            capture_output=True, text=True)
        self.assertEqual(out.returncode, 0, out.stdout)

    def test_a_submit_whose_answer_is_not_read_fails(self):
        code, out = run("unread_answer")
        self.assertEqual(code, 1, out)
        self.assertIn("unread-answer", out)
        self.assertIn("bridge.gd:11", out)

    def test_a_second_caller_of_step_fails_alone(self):
        code, out = run("two_steppers")
        self.assertEqual(code, 1, out)
        self.assertIn("two-steppers", out)
        self.assertNotIn("own-loop", out)
        self.assertNotIn("action-name", out)

    def test_a_game_with_two_sessions_says_so(self):
        # Text cannot tell two sessions from one stepped twice, so the game states how many it has.
        code, out = run("two_steppers", "--sessions", "2")
        self.assertEqual(code, 0, out)

    def test_an_excluded_folder_is_not_read(self):
        code, out = run(".", "--exclude", "bad,two_steppers,export,hidden,own_loop,done_at_start,second_name,own_export,unread_answer,check_shop.gd")
        self.assertEqual(code, 0, out)

    def test_a_check_that_names_an_action_fails_unless_left_out(self):
        code, out = run("good")
        self.assertEqual(code, 1, out)
        self.assertIn("check_shop.gd", out)
        self.assertNotIn("world.gd", out)

    def test_a_hidden_folder_is_not_read(self):
        # Worktrees and tool folders under a dot folder hold other copies of the game.
        code, out = run("hidden")
        self.assertEqual(code, 0, out)

    def test_a_folder_with_no_host_code_says_so(self):
        code, out = run("export")
        self.assertEqual(code, 2, out)
        self.assertTrue(out.startswith("NOTHING TO CHECK"), out)


if __name__ == "__main__":
    unittest.main()
