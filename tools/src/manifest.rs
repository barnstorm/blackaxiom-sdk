//! `RELEASE-MANIFEST.json`: which commits this SDK describes, and the versions their code declares. The versions are
//! read from the code's own constants and the commits from git; only `notes.json` is written by hand.

use nexus::{json, Value};
use std::path::Path;
use std::process::Command;

const NOTES: &str = include_str!("../notes.json");

pub fn git(repo: &Path, args: &[&str]) -> String {
    Command::new("git").arg("-C").arg(repo).args(args).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

fn crate_version(repo: &Path) -> String {
    let toml = std::fs::read_to_string(repo.join("Cargo.toml")).unwrap_or_default();
    toml.lines().find_map(|l| l.strip_prefix("version = ")).map(|v| v.trim_matches('"').to_string()).unwrap_or_default()
}

/// `held` is the manifest as it stands: a repository that is not here (the Godot binding is optional) keeps its entry.
pub fn build(workspace: &Path, held: Option<&Value>) -> Value {
    let notes = json::parse(NOTES).expect("notes.json is JSON");
    let mut repos = std::collections::BTreeMap::new();
    for (name, note) in notes.get("repositories").and_then(Value::as_map).expect("repositories") {
        let dir = workspace.join(name);
        if let (false, Some(entry)) = (dir.exists(), held.and_then(|h| h.get("repositories")).and_then(|r| r.get(name))) {
            repos.insert(name.clone(), entry.clone());
            continue;
        }
        let mut m = note.as_map().cloned().unwrap_or_default();
        // One address for one repository: a clone may have been made from it with or without `.git`.
        m.insert("remote".into(), git(&dir, &["remote", "get-url", "origin"]).trim_end_matches(".git").into());
        m.insert("commit".into(), git(&dir, &["rev-parse", "HEAD"]).as_str().into());
        m.insert("version".into(), crate_version(&dir).as_str().into());
        repos.insert(name.clone(), Value::Map(m.into()));
    }
    let format = |name: &str, version: i64| Value::map([("format", name.into()), ("version", version.into())]);
    let formats = vec![
        format(scribe::workspace::PROJECT_FORMAT, scribe::workspace::PROJECT_FORMAT_VERSION),
        format(scribe::generate::DESIGN_FORMAT, scribe::generate::DESIGN_FORMAT_VERSION),
        format(scribe::generate::PROPOSAL_FORMAT, scribe::generate::PROPOSAL_FORMAT_VERSION),
        format(scribe::living::RECORD_FORMAT, scribe::living::RECORD_FORMAT_VERSION),
        format(scribe::imports::LOCK_FORMAT, scribe::imports::LOCK_FORMAT_VERSION),
        format(nexus::vocabulary::SYMBOLS_FORMAT, nexus::vocabulary::SYMBOLS_FORMAT_VERSION),
        format(nexus::vocabulary::SYMBOLS_FORMAT, nexus::vocabulary::MARKS_FORMAT_VERSION),
        format(nexus::ownership::OWNERSHIP_FORMAT, nexus::ownership::OWNERSHIP_FORMAT_VERSION),
        format(nexus::record::RUN_RECORD_FORMAT, nexus::record::RUN_RECORD_VERSION),
        format(edict::package::PACKAGE_FORMAT, edict::package::PACKAGE_FORMAT_VERSION),
        format(animus::content::PACKAGE_FORMAT, animus::content::PACKAGE_FORMAT_VERSION),
        format("edict checkpoint", edict::state::FORMAT_VERSION),
        format("edict checkpoint (trimmed history)", edict::state::RETAINED_FORMAT_VERSION),
        format("edict checkpoint (acknowledged receipts)", edict::state::ACK_FORMAT_VERSION),
        format("animus snapshot schema", animus::SCHEMA_VERSION),
        format("omen checkpoint", omen::domain::CHECKPOINT_FORMAT_VERSION),
        format("omen content schema (default)", omen::load::DEFAULT_CONTENT_SCHEMA_VERSION),
        format("omen content schema (newest)", omen::load::CONTENT_SCHEMA_VERSION),
    ];
    let p = nexus::PROTOCOL;
    Value::map([
        ("sdk", notes.get("sdk").cloned().unwrap()),
        ("status", notes.get("status").cloned().unwrap()),
        ("verified", notes.get("verified").cloned().unwrap()),
        ("open", notes.get("open").cloned().unwrap()),
        ("not_part_of_the_sdk", notes.get("not_part_of_the_sdk").cloned().unwrap()),
        ("repositories", Value::Map(repos.into())),
        ("protocol", format!("{}.{}", p.major, p.minor).as_str().into()),
        ("formats", Value::List(formats)),
        (
            "c_abi",
            Value::map([
                ("nexus.h", (nexus::abi::NX_ABI_VERSION as i64).into()),
                ("edict_sdk.h", (edict::abi::EDICT_ABI_VERSION as i64).into()),
                ("animus_sdk.h", (animus::abi::AL_ABI_VERSION as i64).into()),
                ("decision_sdk.h", (oracle::abi::DEC_ABI_VERSION as i64).into()),
            ]),
        ),
    ])
}
