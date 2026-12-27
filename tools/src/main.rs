//! `sdk generate` writes what is read from the repositories: `specs/`, `schemas/` and `RELEASE-MANIFEST.json`.
//! `sdk check` proves the SDK against the repositories beside it: the generated files are current, every project, pack
//! and host runs, and the documents name nothing that does not exist.

mod docs;
mod manifest;
mod schemas;
mod specs;

use nexus::{json, Value};
use scribe::workspace::pretty;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Report {
    failed: usize,
}

impl Report {
    pub fn check(&mut self, ok: bool, what: &str, why: &str) {
        println!("{} {what}", if ok { "ok  " } else { "FAIL" });
        if !ok {
            self.failed += 1;
            for l in why.lines().take(40) {
                println!("       {l}");
            }
        }
    }
}

// Cargo owns the build layout (including target-dir, target triple and profile).
// Only an artifact reported by this successful build is eligible to run.
fn scribe_artifact(messages: &str) -> Option<PathBuf> {
    messages.lines().find_map(|line| {
        let event = json::parse(line).ok()?;
        let target = event.get("target")?;
        if event.get("reason")?.as_str()? != "compiler-artifact"
            || target.get("name")?.as_str()? != "scribe"
            || !target.get("kind")?.as_list()?.iter().any(|kind| kind.as_str() == Some("bin"))
        {
            return None;
        }
        Some(PathBuf::from(event.get("executable")?.as_str()?))
    })
}

#[test]
fn use_only_the_binary_reported_by_cargo_even_when_fresh() {
    let unrelated = r#"{"reason":"compiler-artifact","target":{"kind":["lib"],"name":"scribe"},"executable":"other"}"#;
    assert_eq!(scribe_artifact(unrelated), None);
    let bin = r#"{"reason":"compiler-artifact","target":{"kind":["bin"],"name":"scribe"},"fresh":true,"executable":"custom dir/debug/scribe.exe"}"#;
    assert_eq!(scribe_artifact(&format!("{unrelated}\n{bin}")), Some(PathBuf::from("custom dir/debug/scribe.exe")));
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

/// Validates without a warning (`allowed` ones aside), runs and exports a project.
fn project(r: &mut Report, scribe: &Path, dir: &Path, label: &str, allowed: &[&str]) {
    let d = dir.to_string_lossy().to_string();
    let (ok, out) = run(scribe, &["validate", &d], dir);
    let complaints: Vec<&str> = out.lines().filter(|l| (l.starts_with("warning") || l.starts_with("error")) && !allowed.iter().any(|a| l.contains(a))).collect();
    r.check(ok && complaints.is_empty(), &format!("{label} validates"), &if ok { complaints.join("\n") } else { out.clone() });
    let (ok, out) = run(scribe, &["run", &d], dir);
    r.check(ok && out.lines().any(|l| l.starts_with("PASS")) && !out.lines().any(|l| l.trim_start().starts_with("FAIL")), &format!("{label} runs"), &out);
    let (ok, out) = run(scribe, &["export", &d], dir);
    r.check(ok, &format!("{label} exports"), &out);
}

fn build_scribe(workspace: &Path) -> Result<PathBuf, String> {
    let result = Command::new("cargo")
        .args(["build", "--quiet", "--bin", "scribe", "--message-format=json-render-diagnostics"])
        .current_dir(workspace.join("blackaxiom-scribe"))
        .output();
    match result {
        Ok(output) if output.status.success() => scribe_artifact(&String::from_utf8_lossy(&output.stdout))
            .filter(|path| path.is_absolute() && path.is_file())
            .ok_or_else(|| "Cargo reported no usable scribe executable".to_owned()),
        Ok(output) => Err(String::from_utf8_lossy(&output.stderr).into_owned()),
        Err(error) => Err(error.to_string()),
    }
}

/// The SDK and SCRIBE may be built in a shared target directory. Exercise
/// both a rebuilt binary and Cargo's "fresh" response against real content.
#[test]
fn check_uses_cargos_selected_scribe_to_run_the_two_stall_case() {
    let sdk = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let workspace = sdk.parent().unwrap();
    let Some(target) = std::env::var_os("CARGO_TARGET_DIR") else { return };
    let target = PathBuf::from(target);
    if !target.is_absolute() { return; }
    let binary = build_scribe(workspace).unwrap();
    assert!(binary.starts_with(&target), "{}", binary.display());
    assert_eq!(build_scribe(workspace).unwrap(), binary);
    let example = sdk.join("examples/market");
    let (ok, out) = run(&binary, &["run", ".", "run:two_stalls"], &example);
    assert!(ok && out.lines().any(|line| line.starts_with("PASS")), "{out}");
}

fn check(sdk: &Path, workspace: &Path) -> usize {
    let mut r = Report { failed: 0 };
    for (file, v) in schemas::all() {
        let held = std::fs::read_to_string(sdk.join("schemas").join(file)).unwrap_or_default().replace("\r\n", "\n");
        r.check(held == pretty(&v), &format!("schemas/{file} is what the code says"), "run `sdk generate`");
    }
    let held = std::fs::read_to_string(sdk.join("RELEASE-MANIFEST.json")).unwrap_or_default().replace("\r\n", "\n");
    r.check(held == pretty(&manifest::build(workspace, json::parse(&held).ok().as_ref())), "RELEASE-MANIFEST.json names the commits and versions beside it", "the repositories have moved: check everything below, then run `sdk generate`");

    specs::check(&mut r, sdk, workspace, &read(&sdk.join("RELEASE-MANIFEST.json")));
    docs::check(&mut r, sdk, workspace);

    let (ok, out) = run(Path::new("cargo"), &["run", "--locked", "--quiet"], &sdk.join("examples/decisions"));
    r.check(ok, "examples/decisions checks shelter, senses, drafting and adaptation", &out);
    let sigil = sdk.join("examples/sigil");
    let (ok, out) = run(Path::new("cargo"), &["test", "--locked", "--quiet"], &sigil.join("nexus-only"));
    r.check(ok, "independent association reader with NEXUS alone", &out);
    let (ok, out) = run(Path::new("cargo"), &["run", "--locked", "--quiet"], &sigil.join("nexus-only"));
    r.check(ok && ["Watch:", "Draft:", "Archive:", "Institutions:"].iter().all(|label| out.contains(label)), "SIGIL examples run with the independent reader", &out);
    if workspace.join("blackaxiom-sigil/Cargo.toml").is_file() {
        for action in ["test", "run"] {
            let (ok, out) = run(Path::new("cargo"), &[action, "--locked", "--quiet"], &sigil);
            r.check(ok, &format!("examples/sigil {action} with both providers"), &out);
        }
    } else {
        println!("skip optional SIGIL comparison (blackaxiom-sigil absent)");
    }

    let scribe = build_scribe(workspace);
    r.check(scribe.is_ok(), "scribe builds", scribe.as_ref().err().map_or("", String::as_str));
    let Ok(scribe) = scribe else { return r.failed };
    for dir in ["templates", "examples", "examples/senses", "domain-packs", "domain-packs/one-idea-four-ways"].iter().flat_map(|d| holding(&sdk.join(d), "project.json")) {
        project(&mut r, &scribe, &dir, &name(&dir), &[]);
    }

    let (ok, out) = run(Path::new("cargo"), &["run", "--locked", "--quiet"], &sdk.join("examples/logistics"));
    r.check(ok, "examples/logistics conserves stock in the standalone host", &out);

    // A design is proved as its reader uses it: proposed against a blank project, accepted, and its run added.
    // Keep logs and other projects in .work intact, including open files on Windows.
    let scratch = sdk.join(".work");
    std::fs::create_dir_all(&scratch).expect("create SDK scratch directory");
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let work = scratch.join(format!("designs-{}-{stamp}", std::process::id()));
    std::fs::create_dir(&work).expect("create fresh SDK design directory");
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
        // Two things SCRIBE says of every generated project, which a design cannot avoid (see domain-packs/README.md).
        project(&mut r, &scribe, &dir, &label, &["generated/#", "NOTHING_DECLARED"]);
    }

    if r.failed == 0 {
        if let Err(e) = std::fs::remove_dir_all(&work) {
            eprintln!("retained {}: {e}", work.display());
        }
    } else {
        eprintln!("design checks retained in {}", work.display());
    }
    let export = sdk.join("examples/warehouse/dist");
    let e = export.to_string_lossy().to_string();
    let (ok, out) = run(Path::new("cargo"), &["run", "--quiet", "--", &e], &sdk.join("templates/host-rust"));
    r.check(ok && out.contains("host reports action:carry by agent:wren: OK"), "templates/host-rust runs the warehouse", &out);

    // Godot is optional: set GODOT to the console executable, with the binding's library in templates/host-godot/bin.
    match std::env::var("GODOT") {
        Err(_) => println!("skip templates/host-godot (set GODOT to check it)"),
        Ok(godot) => {
            let dir = sdk.join("templates/host-godot");
            // The first import of a project ends in a crash after it is saved (blackaxiom-godot README, known issue).
            let _ = run(Path::new(&godot), &["--headless", "--path", ".", "--import"], &dir);
            let (_, out) = run(Path::new(&godot), &["--headless", "--path", ".", "-s", "res://check.gd", "--", &e], &dir);
            r.check(out.lines().any(|l| l.trim() == "PASS"), "templates/host-godot runs the warehouse, with EDICT and with world.gd", &out);
            let (_, out) = run(Path::new(&godot), &["--headless", "--path", ".", "-s", "res://schedule_check.gd", "--", &e], &dir);
            r.check(out.lines().any(|l| l.trim() == "PASS"), "templates/host-godot sets a part's interval and wake policy and visits every tick", &out);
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
            let pins = manifest::build(&workspace, held.as_ref());
            specs::generate(&sdk, &workspace, &pins);
            std::fs::write(&file, pretty(&pins)).unwrap();
            println!("wrote specifications, schemas and release manifest");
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
