"""What the release workflow (.github/workflows/release.yml) does at each step.

    plan      say whether a tested Python commit, the Godot binding or SIGIL is newer than the manifest
    prepare   check out every repository beside this one, generate the manifest and commit it
    bundle    that commit, for the job that may push
    land      check such a bundle and fast-forward to it

The Python repository tests new engine commits first and pins the ones that pass. This takes the engine
commits from its pins, so an engine that breaks Python never reaches the manifest.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
from urllib.parse import quote

SDK = Path(__file__).resolve().parents[1]
OWNER = "https://github.com/barnstorm"
PYTHON = "blackaxiom-python"
FOLLOWED = ["blackaxiom-godot", "blackaxiom-sigil"]


def run(*args, cwd=SDK):
    return subprocess.check_output([str(arg) for arg in args], cwd=cwd, text=True).strip()


def git(*args):
    return run("git", *args)


def api(path):
    return json.loads(run("gh", "api", path))


def head(name):
    return run("git", "ls-remote", f"{OWNER}/{name}", "refs/heads/main").split()[0]


def named():
    data = json.loads((SDK / "RELEASE-MANIFEST.json").read_text(encoding="utf8"))
    return {name: row["commit"] for name, row in data["repositories"].items()}


def tested(commit, rows):
    """Only our own main branch counts. A pull request from a fork can upload an artifact under any name."""
    return any(row["name"].startswith(f"tested-{commit}-") and not row["expired"]
               and row["workflow_run"]["head_branch"] == "main"
               and row["workflow_run"]["head_repository_id"] == row["workflow_run"]["repository_id"] for row in rows)


def wanted(held, heads, python_tested, python_pins):
    """The commits the next manifest should name. An untested Python commit changes nothing."""
    result = dict(held)
    result.update({name: heads[name] for name in FOLLOWED})
    if python_tested:
        result[PYTHON] = heads[PYTHON]
        result.update(python_pins)
    return result


def plan():
    held = named()
    heads = {name: head(name) for name in [PYTHON, *FOLLOWED]}
    passed = tested(heads[PYTHON], api(f"repos/barnstorm/{PYTHON}/actions/artifacts?per_page=100")["artifacts"])
    pins = {}
    if passed:
        import base64
        file = api(f"repos/barnstorm/{PYTHON}/contents/revisions.json?ref={quote(heads[PYTHON])}")
        pins = {name: row["commit"] for name, row in json.loads(base64.b64decode(file["content"])).items()}
    want = wanted(held, heads, passed, pins)
    moved = {name: commit for name, commit in want.items() if held.get(name) != commit}
    print(f"tested Python {passed}\nmoved {json.dumps(moved, indent=2)}")
    if path := os.environ.get("GITHUB_OUTPUT"):
        with open(path, "a", encoding="utf8") as file:
            file.write(f"due={str(bool(moved)).lower()}\ncommits={json.dumps(want)}\n")


def prepare(commits):
    for name, commit in commits.items():
        folder = SDK.parent / name
        subprocess.run(["git", "clone", "--quiet", "--no-checkout", f"{OWNER}/{name}", folder], check=True)
        run("git", "checkout", "--quiet", "--detach", commit, cwd=folder)
    subprocess.run(["cargo", "run", "--quiet", "--locked", "--bin", "sdk", "--", "generate"], cwd=SDK / "tools", check=True)
    if named() != commits:
        raise SystemExit("The generated manifest does not name the planned commits")
    git("add", "--", "RELEASE-MANIFEST.json", "schemas", "specs")
    if git("diff", "--cached", "--name-only"):
        git("commit", "-q", "-m", "Pin the tested engines and bindings")
    if path := os.environ.get("GITHUB_OUTPUT"):
        with open(path, "a", encoding="utf8") as file:
            file.write(f"commit={git('rev-parse', 'HEAD')}\n"
                       f"changed={str(git('rev-parse', 'HEAD') != git('rev-parse', 'origin/main')).lower()}\n")


def land(bundle, commit):
    git("fetch", "--quiet", bundle, "HEAD")
    if git("rev-parse", "FETCH_HEAD") != commit:
        raise SystemExit("The bundle holds another commit than the one that was tested")
    if git("merge-base", "HEAD", commit) != git("rev-parse", "HEAD"):
        raise SystemExit("main has moved since the check. The next run starts from it.")
    extra = [name for name in git("diff", "--name-only", "HEAD", commit).split("\n")
             if name != "RELEASE-MANIFEST.json" and not name.startswith(("schemas/", "specs/"))]
    if extra:
        raise SystemExit(f"The automation may not change {', '.join(extra)}")
    git("merge", "--quiet", "--ff-only", commit)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("plan")
    commands.add_parser("prepare").add_argument("commits", type=json.loads)
    commands.add_parser("bundle").add_argument("file", type=Path)
    one = commands.add_parser("land")
    one.add_argument("file", type=Path)
    one.add_argument("commit")
    args = parser.parse_args()
    if args.command == "plan":
        plan()
    elif args.command == "prepare":
        prepare(args.commits)
    elif args.command == "bundle":
        git("bundle", "create", args.file.resolve(), "origin/main..HEAD")
    else:
        land(args.file.resolve(), args.commit)


if __name__ == "__main__":
    main()
