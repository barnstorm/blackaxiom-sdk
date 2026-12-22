//! Copy only the named documents from the exact commits in the release manifest.
//! An uncommitted edit to a sibling must never be presented as a published requirement.
use crate::Report;
use nexus::Value;
use std::path::Path;
use std::process::Command;

const PACKAGES: &[(&str, &[&str])] = &[
    ("nexus", &["ARCHITECTURE.md"]),
    ("edict", &["edict_addendum_01.md"]),
    (
        "animus",
        &["animus_addendum_01.md", "ADDENDUM-FIELD-DISPOSITIONS.md"],
    ),
    ("omen", &["omen_addendum_01.md"]),
    ("oracle", &[]),
    ("scribe", &["AUTHORING_GUIDANCE.md"]),
    ("sigil", &[]),
];

fn visit(sdk: &Path, workspace: &Path, pins: &Value, mut visit: impl FnMut(&Path, Option<&str>)) {
    for &(part, extra) in PACKAGES {
        let name = format!("blackaxiom-{part}");
        let repo = workspace.join(&name);
        let entry = pins
            .get("repositories")
            .and_then(|r| r.get(&name))
            .expect("manifest entry");
        let pin = entry
            .get("commit")
            .and_then(Value::as_str)
            .expect("commit pin");
        assert!(
            pin.len() == 40 && pin.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid pin for {name}"
        );
        for file in ["SPECIFICATION.md", "LICENSE"].iter().chain(extra) {
            let dest = sdk.join("specs").join(part).join(file);
            if part == "sigil" && !repo.exists() {
                // A public checkout retains the bundled copy, like the optional manifest entry.
                visit(&dest, None);
                continue;
            }
            let blob = format!("{pin}:{file}");
            let out = Command::new("git")
                .arg("-C")
                .arg(&repo)
                .args(["cat-file", "blob", &blob])
                .output()
                .expect("read pinned document");
            assert!(out.status.success(), "cannot read {name} {blob}");
            let src = String::from_utf8(out.stdout)
                .expect("UTF-8 document")
                .replace("\r\n", "\n");
            assert!(!src.trim().is_empty(), "empty {name}/{file}");
            visit(&dest, Some(&src));
        }
    }
}

pub fn generate(sdk: &Path, workspace: &Path, pins: &Value) {
    visit(sdk, workspace, pins, |dest, src| {
        if let Some(text) = src {
            std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
            std::fs::write(dest, text).unwrap();
        } else {
            assert!(
                dest.is_file(),
                "missing optional snapshot {}",
                dest.display()
            );
        }
    });
}

pub fn check(r: &mut Report, sdk: &Path, workspace: &Path, pins: &Value) {
    visit(sdk, workspace, pins, |dest, src| {
        let held = std::fs::read_to_string(dest)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        let label = dest.strip_prefix(sdk).unwrap().display();
        let valid = src.map_or(!held.trim().is_empty(), |expected| expected == held);
        let status = if src.is_some() {
            "matches its pin"
        } else {
            "present (optional source absent)"
        };
        r.check(
            valid,
            &format!("{label} {status}"),
            "restore the pinned file or run sdk generate",
        );
    });
}
