"""Reads a game's host code and fails on the known ways a hand-written BlackAxiom host loop goes wrong.

    python -I check_host_loop.py <game folder> --export <export dist folder> [--exclude tests,check.gd] [--sessions 1] [--host-file host.gd]

Prints PASS, FAIL or NOTHING TO CHECK first. Exit code 0, 1 or 2.
Needs only Python 3. It reads GDScript (.gd) and Rust (.rs) as text and runs nothing.
"""
import argparse
import json
import pathlib
import re
import sys

ALWAYS_SKIPPED = {".git", ".godot", "addons", "target", "node_modules"}
# Calls that belong to the loop the SDK's host already runs.
LOOP_CALLS = ("host_intents", "report_outcome", "report_outcome_as", "set_action_route", "perceive_setup")
USES_BLACKAXIOM = re.compile(r"BlackAxiomHost|BlackAxiomSession|blackaxiom_host|host_intents|action_wanted")
STEP_CALL = re.compile(r"\b(\w*(?:host|session)\w*)\.(?:step|step_tick)\(", re.IGNORECASE)
# A submit or a host command written as a statement of its own: nothing takes its answer.
UNREAD = re.compile(r"^\s*[\w.]+\.(?:submit|command)\(")
STRING = re.compile(r'"((?:[^"\\]|\\.)*)"')
FUNC = re.compile(r"^(?:static\s+)?func\s+(\w+)\s*\(")
PLACEHOLDER = re.compile(r"%[sd]|\{[^}]*\}")


def export_ids(folder):
    """Action ids, and the prefixes of actor ids, from the export's ANIMUS files."""
    actions, prefixes = set(), set()
    for path in sorted(pathlib.Path(folder).glob("*.json")):
        try:
            doc = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        if not isinstance(doc, dict):
            continue
        fmt = doc.get("format", "")
        if fmt == "scribe.actor_bindings":
            actions.update(doc.get("actions", {}))
            # Actor ids only. The game makes and names its own entities; an actor's id is declared content.
            prefixes.update(actor.split(":", 1)[0] for actor in doc.get("actors", {}) if ":" in actor)
        elif fmt == "animus.agent_package":
            actions.update(a["id"] for a in doc.get("actions", []) if isinstance(a, dict) and "id" in a)
            prefixes.update(a["id"].split(":", 1)[0] for a in doc.get("agents", []) if isinstance(a, dict) and ":" in a.get("id", ""))
    return actions, prefixes


def code_of(line, suffix):
    """The line without its comment. A comment mark inside a string is kept."""
    mark = "#" if suffix == ".gd" else "//"
    at = line.find(mark)
    while at >= 0:
        if line.count('"', 0, at) % 2 == 0:
            return line[:at]
        at = line.find(mark, at + 1)
    return line


def split_args(text):
    """The arguments of a call, given the text after its opening bracket."""
    args, depth, start = [], 0, 0
    for i, ch in enumerate(text):
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            if depth == 0:
                args.append(text[start:i].strip())
                return [a for a in args if a]
            depth -= 1
        elif ch == "," and depth == 0:
            args.append(text[start:i].strip())
            start = i + 1
    return [a for a in args if a]


def skipped(path, root, excluded):
    parts = set(path.relative_to(root).parts[:-1])
    return bool(parts & (ALWAYS_SKIPPED | excluded)) or path.name in excluded or any(part.startswith(".") for part in parts)


def check(root, export, excluded, host_files, sessions=1):
    actions, prefixes = export_ids(export)
    built = re.compile(r'"(?:%s):[^"]*"' % "|".join(sorted(map(re.escape, prefixes)))) if prefixes else None
    faults, warnings, steps, read = [], [], [], 0
    own_loop = {}
    seen_blackaxiom = False

    export_dir = pathlib.Path(export).resolve()
    for path in sorted(root.rglob("*")):
        if path.suffix == ".json" and path.is_file():
            if skipped(path, root, excluded) or export_dir in path.resolve().parents or path.name == "project.json":
                continue
            text = path.read_text(encoding="utf-8", errors="replace")
            if re.search(r'^\s*\{[^{}]*"format"\s*:', text):
                continue   # an export or a pack, wherever it lies
            name = path.relative_to(root).as_posix()
            for number, line in enumerate(text.splitlines(), 1):
                for found in STRING.finditer(line):
                    if found.group(1) in actions:
                        faults.append(("second-name", "%s:%d" % (name, number), 'a game file names the action "%s" to give it another word. Two names for one thing: make the game use the name the content declares, or have the content declare the game\'s' % found.group(1)))
            continue
        if path.suffix not in (".gd", ".rs") or not path.is_file():
            continue
        if skipped(path, root, excluded):
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        read += 1
        seen_blackaxiom = seen_blackaxiom or bool(USES_BLACKAXIOM.search(text))
        name = path.relative_to(root).as_posix()
        is_host = path.name in host_files or re.search(r"^class_name\s+BlackAxiomHost\b", text, re.MULTILINE) is not None
        if is_host:
            continue

        lines = [code_of(line, path.suffix) for line in text.splitlines()]
        handlers = set(re.findall(r"action_wanted\.connect\(\s*(\w+)", "\n".join(lines)))
        func = ""
        reads_intents = False
        for number, line in enumerate(lines, 1):
            started = FUNC.match(line)
            if started:
                func = started.group(1)
            where = "%s:%d" % (name, number)

            for call in LOOP_CALLS:
                if re.search(r"\.%s\(" % call, line):
                    own_loop.setdefault(name, []).append((number, call))
            if started:
                reads_intents = False
            if ".host_intents(" in line:
                reads_intents = True
            at = line.find(".report_outcome(")
            if at >= 0 and reads_intents:
                args = split_args(line[at + len(".report_outcome("):])
                if len(args) > 1 and args[1] == "true":
                    faults.append(("done-at-start", where, "reports success in the function that reads the intent. Accepted is not done: report success from the world's receipt or the game's own message that the act ended"))
            for found in STRING.finditer(line):
                if found.group(1) in actions:
                    faults.append(("action-name", where, 'names the action "%s". Carry out what the intent says (performs, params, entity) without knowing which action it is' % found.group(1)))
            if built:
                for found in built.finditer(line):
                    after = line[found.end():].lstrip()
                    if PLACEHOLDER.search(found.group(0)) or after[:1] in ("+", "%"):
                        faults.append(("built-id", where, "builds the id %s from parts. Take the actor from the intent, or from the export's actor bindings" % found.group(0)))
            if UNREAD.match(line):
                faults.append(("unread-answer", where, "sends to the session and does not read the answer. The receipt says whether it was taken or refused: read it, and say so when it is refused"))
            if STEP_CALL.search(line):
                steps.append(where)
            if func in handlers:
                at = line.find("action_shown(")
                if at >= 0:
                    args = split_args(line[at + len("action_shown("):])
                    if len(args) < 2 or args[1] != "false":
                        warnings.append(("done-at-start", where, "reports the action as shown in the same call that received it. Accepted is not done: report when the game says the act ended"))

    for name, calls in own_loop.items():
        warnings.append(("own-loop", "%s:%d" % (name, calls[0][0]), "runs the intent loop itself (%s). The SDK's host already does this: every rule here now rests on this file" % ", ".join(sorted({c for _, c in calls}))))
    if len(steps) > sessions:
        for where in steps:
            faults.append(("two-steppers", where, "one of %d places that step a session, and the game has %d. One place owns each session's tick" % (len(steps), sessions)))
    return faults, warnings, read, seen_blackaxiom, bool(actions)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("game", help="the folder holding the game's code")
    parser.add_argument("--export", required=True, help="the SCRIBE export (dist) folder the game opens")
    parser.add_argument("--exclude", default="", help="folder or file names to leave out, separated by commas: the game's own checks and tools")
    parser.add_argument("--sessions", type=int, default=1, help="how many separate BlackAxiom sessions the game opens (default 1)")
    parser.add_argument("--host-file", default="", help="file names that are the SDK's host, separated by commas, if it was renamed")
    args = parser.parse_args()

    root = pathlib.Path(args.game)
    excluded = {x for x in args.exclude.split(",") if x}
    hosts = {x for x in args.host_file.split(",") if x}
    faults, warnings, read, seen, has_actions = check(root, args.export, excluded, hosts, args.sessions)

    if not seen:
        print("NOTHING TO CHECK: no file under %s uses BlackAxiomHost or a BlackAxiom session (%d files read)" % (root, read))
        return 2
    print("%s host loop: %d faults, %d warnings, %d files read" % ("FAIL" if faults else "PASS", len(faults), len(warnings), read))
    for kind, rows in (("", faults), ("warn ", warnings)):
        for rule, where, what in rows:
            print("%s%-13s %s  %s" % (kind, rule, where, what))
    if not has_actions:
        print("note: %s declares no actor actions, so action names could not be looked for" % args.export)
    print("Cannot show: that an outcome is reported when the act really ended, that any game event reaches the session, that the game's names match the content's, or that the content is sound. It reads text and runs nothing.")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
