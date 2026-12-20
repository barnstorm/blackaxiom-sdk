//! `sdk generate` writes what is read from the repositories: `schemas/` and `RELEASE-MANIFEST.json`.
//! `sdk check` proves the SDK against the repositories beside it: the generated files are current, every project, pack
//! and host runs, and the documents name nothing that does not exist.

mod docs;
mod manifest;
mod schemas;

use nexus::{json, Value};
use scribe::workspace::{list, pretty, text};
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Report {
    failed: usize,
    /// What failed, kept and not printed: a check that is meant to fail (`broken`).
    quiet: Option<Vec<String>>,
}

impl Report {
    pub fn check(&mut self, ok: bool, what: &str, why: &str) {
        if let Some(said) = &mut self.quiet {
            if !ok {
                self.failed += 1;
                said.push(format!("{what}\n{why}"));
            }
            return;
        }
        println!("{} {what}", if ok { "ok  " } else { "FAIL" });
        if !ok {
            self.failed += 1;
            for l in why.lines().take(40) {
                println!("       {l}");
            }
        }
    }
}

/// Runs a command and gives whether it succeeded, and what it printed.
fn run(program: &Path, args: &[&str], dir: &Path) -> (bool, String) {
    match Command::new(program).args(args).current_dir(dir).output() {
        Ok(o) => (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))),
        Err(e) => (false, format!("{}: {e}", program.display())),
    }
}

fn read(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    json::parse(&text).unwrap_or_else(|e| panic!("{}: {}", path.display(), e.message))
}

/// The folders directly under `dir` that hold `file`.
fn holding(dir: &Path, file: &str) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join(file).exists()).collect();
    found.sort();
    found
}

fn name(p: &Path) -> String {
    p.components().rev().take(2).map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("/")
}

/// Validates without a warning, runs and exports a project. `allowed` is for a warning that is right and that the
/// project cannot answer: the whole start of its line, which names the one definition it is about.
fn project(r: &mut Report, scribe: &Path, dir: &Path, label: &str, allowed: &[String]) {
    let d = dir.to_string_lossy().to_string();
    let (ok, out) = run(scribe, &["validate", &d], dir);
    let complaints: Vec<&str> = out.lines().filter(|l| (l.starts_with("warning") || l.starts_with("error")) && !allowed.iter().any(|a| l.starts_with(a))).collect();
    r.check(ok && complaints.is_empty(), &format!("{label} validates"), &if ok { complaints.join("\n") } else { out.clone() });
    let (ok, out) = run(scribe, &["run", &d], dir);
    r.check(ok && out.lines().any(|l| l.starts_with("PASS")) && !out.lines().any(|l| l.trim_start().starts_with("FAIL")), &format!("{label} runs"), &out);
    let (ok, out) = run(scribe, &["export", &d], dir);
    r.check(ok, &format!("{label} exports"), &out);
}

fn fixture_row<'a>(doc: &'a mut Value, key: &str, id: &str) -> &'a mut Value {
    let Value::Map(m) = doc else { panic!("expected object") };
    let Some(Value::List(rows)) = m.get_mut(key) else { panic!("missing {key}") };
    rows.iter_mut().find(|row| text(row, "id") == id).unwrap_or_else(|| panic!("missing {key}/{id}"))
}

/// The checks above mean something only if they fail on content that is wrong. Each copy of the ferry here has one mistake
/// in it, goes through the same `project` check, and must fail it at the field that is wrong, export nothing, and leave
/// the export made before the mistake as it was.
fn broken(r: &mut Report, scribe: &Path, ferry: &Path, work: &Path) {
    let good = read(&ferry.join("project.json"));
    // A check of the process status alone would miss an unexpected warning.
    // Keep the required skipper. The extra field cannot prevent the crossing.
    let mut noisy = good.clone();
    let scenario = fixture_row(&mut noisy, "scenarios", "scenario:refusals");
    let Value::Map(step) = fixture_row(scenario, "steps", "step:6") else { unreachable!() };
    let Some(Value::Map(params)) = step.get_mut("params") else { unreachable!() };
    params.insert("boat".into(), "unused".into());
    let dir = work.join("unexpected-warning");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("project.json"), pretty(&noisy)).unwrap();
    let mut probe = Report { failed: 0, quiet: Some(Vec::new()) };
    project(&mut probe, scribe, &dir, "it", &[]);
    let said = probe.quiet.unwrap();
    let warning = "it validates\nwarning [editor] scenarios/scenario:refusals/steps/step:6/params/boat: ";
    r.check(matches!(&said[..], [only] if only.starts_with(warning) && only.contains("[UNKNOWN_REFERENCE]")),
        "the checker flags an unexpected warning even when the ferry runs and exports", &said.join("\n"));

    let cases = [
        ("a misspelt command", "command", Value::from("ferry:stand_asied"), "command"),
        ("a misspelt parameter", "giver", Value::Null, "params/givr"),
        ("a parameter of the wrong kind", "giver", Value::Int(7), "params/giver"),
        ("an effect the world does not have", "type", Value::from("core:set_dimensoin"), "type"),
    ];
    for (what, field, value, path) in cases {
        let mut bad = good.clone();
        let at = if field == "type" {
            let Value::Map(action) = fixture_row(&mut bad, "world_actions", "ferry:stand_aside") else { unreachable!() };
            let Some(Value::List(effects)) = action.get_mut("effects") else { unreachable!() };
            let Value::Map(effect) = effects.iter_mut().find(|e| text(e, "type") == "core:set_dimension").unwrap() else { unreachable!() };
            effect.insert("type".into(), value);
            "world_actions/ferry:stand_aside: ".to_string()
        } else {
            let scenario = fixture_row(&mut bad, "scenarios", "scenario:refusals");
            let Value::Map(step) = fixture_row(scenario, "steps", "step:10") else { unreachable!() };
            if field == "command" {
                step.insert("command".into(), value);
            } else {
                let Some(Value::Map(params)) = step.get_mut("params") else { unreachable!() };
                let giver = params.remove("giver").unwrap();
                if value == Value::Null {
                    params.insert("givr".into(), giver);
                } else {
                    params.insert("giver".into(), value);
                }
            }
            format!("scenarios/scenario:refusals/steps/step:10/{path}: ")
        };
        let dir = work.join(what.replace(' ', "-"));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("project.json");
        let d = dir.to_string_lossy().to_string();
        std::fs::write(&file, pretty(&good)).unwrap();
        let (exported, _) = run(scribe, &["export", &d], &dir);
        let pack = || std::fs::read(dir.join("dist/ferry.edictpack.json")).unwrap_or_default();
        let before = pack();
        let source = pretty(&bad);
        std::fs::write(&file, &source).unwrap();

        let mut probe = Report { failed: 0, quiet: Some(Vec::new()) };
        project(&mut probe, scribe, &dir, "it", &[]);
        let said = probe.quiet.unwrap_or_default();
        let found = |what: &str, why: &str| said.iter().any(|s| s.starts_with(what) && s.contains(why));
        let ok = exported && !before.is_empty()
            && found("it validates", &at)
            && found("it exports", "must be fixed before export")
            && std::fs::read_to_string(&file).unwrap() == source
            && pack() == before;
        r.check(ok, &format!("examples/ferry with {what} is refused at {}", at.trim_matches([':', ' ', '/'])), &said.join("\n"));
    }
}

// Always test a fresh project, without using or changing a developer's editor cache.
// Godot 4.7.2 can abort on shutdown when an import discovers a Rust extension mid-scan.
// List the extension before starting Godot. The import itself must succeed on the first try.
fn godot_fixture(src: &Path, dir: &Path) -> std::io::Result<()> {
    use std::fs;
    fs::create_dir(dir)?;
    for entry in fs::read_dir(src)? {
        let file = entry?.path();
        if file.is_file() && matches!(file.extension().and_then(|e| e.to_str()), Some("gd" | "gdextension" | "godot")) {
            fs::copy(&file, dir.join(file.file_name().unwrap()))?;
        }
    }
    fs::create_dir(dir.join("bin"))?;
    let lib = format!("bin/{}blackaxiom_godot{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
    fs::copy(src.join(&lib), dir.join(lib))?;
    fs::create_dir(dir.join(".godot"))?;
    fs::write(dir.join(".godot/extension_list.cfg"), "res://blackaxiom.gdextension\n")
}

fn godot_ok(success: bool, output: &str, require_pass: bool) -> bool {
    success && (!require_pass || output.lines().any(|l| l.trim() == "PASS"))
        && !output.lines().any(|l| l.contains("ERROR:") || l.contains("leaked at exit")
            || l.trim_start().starts_with("FAIL ") || l.trim() == "FAIL")
}

#[test]
fn godot_requires_clean_shutdown_even_after_passing_assertions() {
    assert!(godot_ok(true, "PASS\n", true));
    assert!(godot_ok(true, "imported", false));
    assert!(!godot_ok(true, "imported", true));
    assert!(!godot_ok(false, "PASS\n", true));
    for issue in ["SCRIPT ERROR: parse error", "FAIL missing event", "WARNING: 7 ObjectDB instances were leaked at exit", "ERROR: 2 resources still in use at exit"] {
        assert!(!godot_ok(true, &format!("PASS\n{issue}"), true));
        assert!(!godot_ok(true, issue, false));
    }
}

fn check(sdk: &Path, workspace: &Path) -> usize {
    let mut r = Report { failed: 0, quiet: None };
    for (file, v) in schemas::all() {
        let held = std::fs::read_to_string(sdk.join("schemas").join(file)).unwrap_or_default().replace("\r\n", "\n");
        r.check(held == pretty(&v), &format!("schemas/{file} is what the code says"), "run `sdk generate`");
    }
    let held = std::fs::read_to_string(sdk.join("RELEASE-MANIFEST.json")).unwrap_or_default().replace("\r\n", "\n");
    r.check(held == pretty(&manifest::build(workspace, json::parse(&held).ok().as_ref())), "RELEASE-MANIFEST.json names the commits and versions beside it", "the repositories have moved: check everything below, then run `sdk generate`");

    docs::check(&mut r, sdk, workspace);

    let (ok, out) = run(Path::new("cargo"), &["run", "--locked", "--quiet"], &sdk.join("examples/decisions"));
    r.check(ok && out.contains("Blue proposes jade") && out.contains("Blue proposes amber"), "examples/decisions runs ANIMUS over a world the game owns", &out);

    let (built, out) = run(Path::new("cargo"), &["build", "--quiet", "--bin", "scribe"], &workspace.join("blackaxiom-scribe"));
    let scribe = workspace.join("blackaxiom-scribe/target/debug").join(format!("scribe{}", std::env::consts::EXE_SUFFIX));
    r.check(built && scribe.exists(), "scribe builds", &out);
    if !built || !scribe.exists() {
        return r.failed;
    }
    for dir in ["templates", "examples", "examples/senses", "domain-packs", "domain-packs/one-idea-four-ways"].iter().flat_map(|d| holding(&sdk.join(d), "project.json")) {
        project(&mut r, &scribe, &dir, &name(&dir), &[]);
    }

    // A design is proved as its reader uses it: proposed against a blank project, accepted, and its run added.
    let work = sdk.join(".work");
    let _ = std::fs::remove_dir_all(&work);
    broken(&mut r, &scribe, &sdk.join("examples/ferry"), &work.join("broken"));
    for pack in holding(&sdk.join("domain-packs"), "design.json") {
        let label = name(&pack);
        let dir = work.join(pack.file_name().unwrap());
        let (d, design, proposal) = (dir.to_string_lossy().to_string(), pack.join("design.json").to_string_lossy().to_string(), dir.join("proposal.json").to_string_lossy().to_string());
        let mut all = true;
        let mut said = String::new();
        for args in [vec!["new", &d, "--template", "blank"], vec!["generate", &d, &design, "--out", &proposal], vec!["generate", &d, "--accept", &proposal]] {
            let (ok, out) = run(&scribe, &args, sdk);
            all &= ok;
            said = out;
            if !ok {
                break;
            }
        }
        r.check(all, &format!("{label} is accepted into a blank project"), &said);
        if !all {
            continue;
        }
        let file = dir.join("project.json");
        let mut doc = read(&file);
        if let Value::Map(m) = &mut doc {
            m.insert("living_runs".into(), Value::List(vec![read(&pack.join("run.json"))]));
        }
        std::fs::write(&file, pretty(&doc)).unwrap();
        // A design has no way to say what a deadline does (see domain-packs/README.md), and SCRIBE is right to ask: for
        // each obligation of this design, and for nothing else.
        let design = read(&pack.join("design.json"));
        let ns = text(&design, "namespace");
        let open: Vec<String> = list(&design, "developments")
            .iter()
            .flat_map(|d| list(d, "obligations").iter().map(move |o| format!("warning [runtime] graphs/{ns}:{}/obligations/{ns}:{}: NOTHING_DECLARED: ", text(d, "name"), text(o, "name"))))
            .collect();
        project(&mut r, &scribe, &dir, &label, &open);
    }

    let export = sdk.join("examples/warehouse/dist");
    let e = export.to_string_lossy().to_string();
    let (ok, out) = run(Path::new("cargo"), &["run", "--quiet", "--", &e], &sdk.join("templates/host-rust"));
    r.check(ok && out.contains("host reports action:carry by agent:wren: OK"), "templates/host-rust runs the warehouse", &out);

    // The export in a host that has neither SCRIBE, OMEN nor ORACLE. It checks the parcels itself and ends with what it found.
    for (priority, winner, then) in [("5", "south", "depot:north could not wait and bought from the mill"), ("30", "north", "depot:south could wait and queued for the next shipment")] {
        let (ok, out) = run(Path::new("cargo"), &["run", "--locked", "--quiet", "--", priority], &sdk.join("examples/logistics"));
        r.check(ok && out.contains(&format!("priority {priority}: the parcel went to depot:{winner}; {then}")), &format!("examples/logistics ships {winner} in a host of its own when north's priority is {priority}"), &out);
    }

    // Godot is optional: set GODOT to the console executable, with the binding's library in templates/host-godot/bin.
    match std::env::var("GODOT") {
        Err(_) => println!("skip templates/host-godot (set GODOT to check it)"),
        Ok(godot) => {
            let dir = work.join("host-godot");
            if let Err(error) = godot_fixture(&sdk.join("templates/host-godot"), &dir) {
                r.check(false, "templates/host-godot prepares a fresh project", &format!("Check the binding in templates/host-godot/bin. {error}"));
                return r.failed;
            }
            let (imported, log) = run(Path::new(&godot), &["--headless", "--path", ".", "--import"], &dir);
            r.check(godot_ok(imported, &log, false), "templates/host-godot imports", &log);
            let (ok, out) = run(Path::new(&godot), &["--headless", "--path", ".", "-s", "res://check.gd", "--", &e], &dir);
            r.check(godot_ok(ok, &out, true), "templates/host-godot runs the warehouse, with EDICT and with world.gd", &out);
        }
    }
    r.failed
}

fn main() {
    let sdk = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let workspace = sdk.parent().unwrap().to_path_buf();
    match std::env::args().nth(1).as_deref() {
        Some("generate") => {
            std::fs::create_dir_all(sdk.join("schemas")).unwrap();
            for (file, v) in schemas::all() {
                std::fs::write(sdk.join("schemas").join(file), pretty(&v)).unwrap();
            }
            let file = sdk.join("RELEASE-MANIFEST.json");
            let held = std::fs::read_to_string(&file).ok().and_then(|t| json::parse(&t).ok());
            std::fs::write(&file, pretty(&manifest::build(&workspace, held.as_ref()))).unwrap();
            println!("wrote schemas/ and RELEASE-MANIFEST.json");
        }
        Some("check") => {
            let failed = check(&sdk, &workspace);
            println!("{}", if failed == 0 { "PASS".to_string() } else { format!("FAIL: {failed}") });
            std::process::exit(if failed == 0 { 0 } else { 1 });
        }
        _ => {
            eprintln!("usage: sdk generate | check");
            std::process::exit(2);
        }
    }
}
