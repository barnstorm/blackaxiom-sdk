"""Every check an SDK release must pass, Godot included: python tools/release_check.py

Needs the pinned repositories beside this one and the Godot 4.7.2 archive, in Downloads or named by GODOT_ZIP.
"""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zipfile

SDK = Path(__file__).resolve().parents[1]
ENGINE = "Godot_v4.7.2-stable_win64.exe"
ENGINE_SHA256 = "731980f9608d61333e5baf54a2ef17210acc7a538446c0cb9969f002aca1e953"


def godot(env):
    """Exercise both world providers and the schedule check with a fresh default-feature DLL. Never replace a
    developer's template binary."""
    archive = Path(env.get("GODOT_ZIP") or Path.home() / "Downloads" / (ENGINE + ".zip"))
    if hashlib.sha256(archive.read_bytes()).hexdigest() != ENGINE_SHA256:
        sys.exit(f"{archive} is not the expected Godot build")
    binding = SDK.parent / "blackaxiom-godot"
    subprocess.run(["cargo", "build", "--locked"], cwd=binding, env=env, check=True)
    with tempfile.TemporaryDirectory(dir=env.get("TEST_TMPDIR"), ignore_cleanup_errors=True) as tmp:
        temp = Path(tmp).resolve()
        game = temp / "host-godot"
        shutil.copytree(SDK / "templates/host-godot", game, ignore=shutil.ignore_patterns(".godot", "bin"))
        (game / "bin").mkdir()
        shutil.copy2(binding / "target/debug/blackaxiom_godot.dll", game / "bin")
        (game / ".godot").mkdir()
        (game / ".godot/extension_list.cfg").write_text("res://blackaxiom.gdextension\n")
        with zipfile.ZipFile(archive) as files:
            exe = files.extract(ENGINE, temp)
        command = [exe, "--headless", "--path", game]
        subprocess.run([*command, "--import"], timeout=90, check=True)
        for script in ("check.gd", "schedule_check.gd"):
            result = subprocess.run(
                [*command, "-s", script, "--", SDK / "examples/warehouse/dist", SDK / "examples/alife/dist"],
                capture_output=True, timeout=90, text=True, encoding="utf8", errors="replace",
            )
            sys.stdout.buffer.write((result.stdout + result.stderr).encode())
            sys.stdout.buffer.flush()
            result.check_returncode()
            if "PASS" not in result.stdout.splitlines() or any(
                marker in result.stderr for marker in ("ERROR:", "leaked at exit")
            ):
                sys.exit(f"{script} failed")
            print(f"ok   templates/host-godot {script}", flush=True)


def main():
    env = dict(os.environ)
    env.setdefault("CARGO_BUILD_JOBS", "2")
    env["PATH"] = str(Path.home() / ".cargo/bin") + os.pathsep + env["PATH"]
    subprocess.run(["cargo", "run", "--locked", "--bin", "sdk", "--", "check"], cwd=SDK / "tools", env=env, check=True)
    godot(env)


if __name__ == "__main__":
    main()
