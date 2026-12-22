"""Look up exact authoring names without loading whole catalogs into an agent's context."""
import argparse
from collections import defaultdict
import difflib
import json
from pathlib import Path
import re

SDK = Path(__file__).resolve().parents[1]


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def index():
    entries = defaultdict(list)
    schemas = SDK / "schemas"
    project = read(schemas / "project-sections.json")
    for section in project["sections"]:
        name = section["section"]
        keys = section.get("keys", [])
        if "entry_keys" in section:
            keys = project["every_entry"] + section["entry_keys"]
        entries[name].append(("section", section["read_by"], keys))
        for key in keys:
            entries[key].append(("field", name, None))
    for name, part in project["graph_parts"].items():
        entries[name].append(("graph part", name, part["keys"]))
        for sub, keys in part["nested"].items():
            entries[sub].append(("graph part", name + "." + sub, keys))
        for key in part["keys"]:
            entries[key].append(("graph field", name, None))
    for kind, rows in read(schemas / "narrative-language.json").items():
        for name, keys in rows.items():
            entries[name].append(("narrative", kind, keys))
    for kind, rows in read(schemas / "world-records.json").items():
        for name, fields in rows.items():
            entries[name].append(("world", kind, fields))
    catalog = read(schemas / "edict-catalog.json")
    for item in catalog["event_metadata"]:
        entries[item["name"]].append(("event metadata", item["name"], item["kind"]))
    for command in catalog["commands"]:
        entries[command["command"]].append(("world", "commands", command))
    for command in read(schemas / "forms.json")["society"]["commands"]:
        params = [{key: field[key] for key in ("key", "param_kind", "required") if key in field}
                  for field in command["fields"]]
        entries[command["command"]].append(("world", "society command", params))
    for op in catalog["operators"]:
        entries[op].append(("world expression", op, None))
    return entries


def uses(value, term, path=""):
    if isinstance(value, list):
        for i, item in enumerate(value):
            yield from uses(item, term, f"{path}/{i}")
    if isinstance(value, dict):
        for key, item in value.items():
            where = f"{path}/{key}"
            if term == key and item not in ([], {}):
                yield where, item[0] if isinstance(item, list) else item
            elif key in ("command", "type", "op", "kind", "action", "event_type", "event_field") and item == term:
                yield where, value
            yield from uses(item, term, where)


def guide_sections(term):
    """One location per section. References in prose are not authoring declarations."""
    pattern = re.compile(r"(?<!\w)" + re.escape(term) + r"(?!\w)")
    for file in sorted((SDK / "guides").glob("*.md")):
        section, found = "", False
        for number, line in enumerate(file.read_text(encoding="utf-8").splitlines(), 1):
            if line.startswith("#"):
                section, found = line.lstrip("# "), False
            if not found and pattern.search(line):
                yield {"file": file.relative_to(SDK).as_posix(), "section": section, "line": number}
                found = True


def project_uses(terms, together):
    sources = {name: [] for name in terms}
    for folder in ("templates", "examples", "domain-packs"):
        root = SDK / folder
        for file in sorted([*root.glob("*/project.json"), *root.glob("*/*/project.json")]):
            project = read(file)
            matches = {name: next(uses(project, name), None) for name in sources
                       if together or len(sources[name]) < 3}
            if together and not all(matches.values()):
                continue
            for name, match in matches.items():
                if match:
                    where, sample = match
                    source = {"file": file.relative_to(SDK).as_posix(), "path": where}
                    if len(json.dumps(sample)) <= 480:
                        source["example"] = sample
                    sources[name].append(source)
            if not together and all(len(rows) == 3 for rows in sources.values()):
                return sources
    return sources


def lookup(term, entries, sources):
    matches = entries.get(term, [])
    # Prefer definitions to incidental appearances as another section's field.
    definitions = [m for m in matches if m[2] is not None]
    result = {"term": term, "schema": definitions or matches, "uses": sources[term],
              "guides": list(guide_sections(term))}
    if not matches:
        result["nearby_names"] = difflib.get_close_matches(term, entries, n=5)
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--together", action="store_true", help="show all projects using every requested name")
    parser.add_argument("names", nargs="+", help="section, field, graph part, operation, event, record or operator")
    args = parser.parse_args()
    entries = index()
    sources = project_uses(args.names, args.together)
    results = [lookup(term, entries, sources) for term in args.names]
    print(json.dumps(results, ensure_ascii=True, indent=2))
    if args.together:
        raise SystemExit(int(not any(sources.values())))
    raise SystemExit(int(any(not (r["schema"] or r["uses"]) for r in results)))
