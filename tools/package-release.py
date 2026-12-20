"""Make a source distribution from committed public siblings without a remote or a tag."""
import argparse
import hashlib
import io
import json
from pathlib import Path
import subprocess
import zipfile

SDK = Path(__file__).resolve().parents[1]
PUBLIC = {"blackaxiom-" + name for name in ("nexus", "edict", "animus", "omen", "oracle", "host", "scribe")}


def git(repo, *args):
    return subprocess.check_output(["git", "-C", str(repo), *args])


def revision(repo):
    if Path(git(repo, "rev-parse", "--show-toplevel").decode().strip()).resolve() != repo:
        raise SystemExit(f"Expected a repository at {repo}")
    if git(repo, "status", "--porcelain", "--untracked-files=normal"):
        raise SystemExit(f"Uncommitted files in {repo}")
    return git(repo, "rev-parse", "HEAD").decode().strip()


def snapshots():
    sdk_revision = revision(SDK)
    manifest = json.loads(git(SDK, "show", sdk_revision + ":RELEASE-MANIFEST.json"))
    repos = manifest["repositories"]
    if {k for k, v in repos.items() if v["access"] == "public"} != PUBLIC:
        raise SystemExit("Review the public repository list before packaging")
    pins = {SDK.name: sdk_revision}
    for name in sorted(PUBLIC):
        repo = SDK.parent / name
        commit = revision(repo)
        if commit != repos[name]["commit"]:
            raise SystemExit(f"{name}: expected {repos[name]['commit']}, found {commit}")
        pins[name] = commit
    return pins


def package(target):
    pins = snapshots()
    # Finish in memory before creating the output. No working-tree files,
    # private bindings, repository histories, or local build products.
    output = io.BytesIO()
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as archive:
        for name, commit in pins.items():
            source = git(SDK.parent / name, "-c", "core.autocrlf=false", "archive", "--format=zip", commit)
            with zipfile.ZipFile(io.BytesIO(source)) as files:
                if "LICENSE" not in files.namelist():
                    raise SystemExit(f"{name} has no LICENSE")
                for entry in files.infolist():
                    if entry.is_dir():
                        continue
                    item = zipfile.ZipInfo(f"{name}/{entry.filename}")
                    item.external_attr = entry.external_attr
                    archive.writestr(item, files.read(entry), compress_type=zipfile.ZIP_DEFLATED)
        archive.writestr(zipfile.ZipInfo("COMMITS.json"), json.dumps(pins, indent=2, sort_keys=True) + "\n")
    with target.open("xb") as f:
        f.write(output.getbuffer())
    print(hashlib.sha256(output.getbuffer()).hexdigest(), target.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="a new zip file outside the repositories")
    package(parser.parse_args().output)
