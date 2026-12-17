//! What `schemas/` holds, read from the code that decides it. Nothing here is written by hand except the titles: a
//! second, hand-kept list of keys or names would be the defect the suite's second rule forbids.

use nexus::Value;
use scribe::schema::{self, SECTIONS};

fn strings(l: &[&str]) -> Value {
    Value::List(l.iter().map(|s| (*s).into()).collect())
}

/// The parts of a progression OMEN's loader reads, by name (`scribe::schema::graph_part_keys`).
const GRAPH_PARTS: [&str; 7] = ["activation_triggers", "roles", "nodes", "edges", "constraints", "obligations", "outcome_groups"];

/// `project-sections.json`: every section of `project.json`, who reads it and the keys its entries take.
pub fn sections() -> Value {
    let list = SECTIONS
        .iter()
        .map(|(name, reads)| {
            let mut m = vec![("section", Value::from(*name)), ("read_by", (*reads).into())];
            let keys = schema::section_keys(name);
            if !keys.is_empty() {
                m.push(("entry_keys", strings(keys)));
            }
            let own = schema::map_keys(name);
            if !own.is_empty() {
                m.push(("keys", strings(own)));
            }
            Value::map(m)
        })
        .collect();
    let parts = GRAPH_PARTS
        .iter()
        .filter_map(|p| schema::graph_part_keys(p).map(|(keys, nested)| (*p, keys, nested)))
        .map(|(p, keys, nested)| {
            let nested = Value::Map(nested.into_iter().map(|(k, v)| (k.into(), strings(v))).collect());
            (p, Value::map([("keys", strings(keys)), ("nested", nested)]))
        });
    Value::map([
        ("sections", Value::List(list)),
        ("every_entry", strings(&["id", "label", "note"])),
        ("graph_parts", Value::map(parts)),
        ("condition_keys", strings(schema::CONDITION_KEYS)),
        ("effect_keys", strings(schema::EFFECT_KEYS)),
        ("extension_keys", "a key of your own starts with x_; any other key nothing reads is reported by `scribe validate`".into()),
    ])
}

/// `project.schema.json`: the same, as a JSON Schema an editor can use. It knows names, not meanings: `scribe validate`
/// decides whether a project is valid.
pub fn json_schema() -> Value {
    let any = || Value::Map(Default::default());
    let extension = || Value::map([("^x_", any())]);
    let object = |keys: Vec<&str>| {
        Value::map([
            ("type", "object".into()),
            ("properties", Value::Map(keys.into_iter().map(|k| (k.into(), any())).collect())),
            ("patternProperties", extension()),
            ("additionalProperties", false.into()),
        ])
    };
    let mut properties = Vec::new();
    for (name, reads) in SECTIONS {
        let mut s = match *name {
            "format" => Value::map([("const", scribe::workspace::PROJECT_FORMAT.into())]),
            "format_version" => Value::map([("const", scribe::workspace::PROJECT_FORMAT_VERSION.into())]),
            n if !schema::section_keys(n).is_empty() => {
                let mut keys = vec!["id", "label", "note"];
                keys.extend(schema::section_keys(n));
                Value::map([("type", "array".into()), ("items", object(keys))])
            }
            n if !schema::map_keys(n).is_empty() => object(schema::map_keys(n).to_vec()),
            _ => any(),
        };
        if let Value::Map(m) = &mut s {
            m.insert("description".into(), (*reads).into());
        }
        properties.push((*name, s));
    }
    Value::map([
        ("$schema", "https://json-schema.org/draft/2020-12/schema".into()),
        ("title", "SCRIBE project.json".into()),
        ("type", "object".into()),
        ("required", strings(&["format", "format_version", "project", "modules"])),
        ("properties", Value::map(properties)),
        ("patternProperties", extension()),
        ("additionalProperties", false.into()),
    ])
}

/// `vocabulary.json`: the names the suite already has, by the package that owns each.
pub fn vocabulary() -> Value {
    let one = |v: nexus::Vocabulary| {
        let mut kinds: std::collections::BTreeMap<String, Vec<Value>> = Default::default();
        for s in v.symbols() {
            kinds.entry(s.kind.as_str().to_string()).or_default().push(s.id.as_str().into());
        }
        Value::Map(kinds.into_iter().map(|(k, v)| (k.into(), Value::List(v))).collect())
    };
    Value::map([
        ("nexus", one(nexus::vocabulary::builtin_vocabulary())),
        ("edict", one(edict::builtin_vocabulary())),
        ("animus", one(animus::builtin_vocabulary())),
        ("omen", one(omen::builtin_vocabulary())),
    ])
}

/// `narrative-language.json`: each condition operator and effect type with the keys it takes. OMEN has no list of them
/// but its loader, which names the keys of each where it refuses any other (`reject_unknown_keys("cond ...", v, &[..])`),
/// so they are read from there.
pub fn narrative_language() -> Value {
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../blackaxiom-omen/src/load.rs")).expect("OMEN's loader is beside the SDK");
    let read = |what: &str, skip: &str| {
        let mut found = std::collections::BTreeMap::new();
        for at in source.split(&format!("\"{what} ")).skip(1) {
            let name: String = at.chars().take_while(|c| c.is_ascii_lowercase() || *c == '_').collect();
            let Some((before, rest)) = at.split_once("&[") else { continue };
            if before.contains(';') || name.is_empty() {
                continue;
            }
            let keys = rest.split(']').next().unwrap_or("").split('"').skip(1).step_by(2).filter(|k| *k != skip).map(Value::from).collect();
            found.insert(name.into(), Value::List(keys));
        }
        assert!(found.len() > 5, "OMEN's loader no longer names the keys of a {what} where this looks");
        Value::Map(found.into())
    };
    Value::map([("conditions", read("cond", "op")), ("effects", read("effect", "type"))])
}

/// `world-records.json`: the fields of each kind of record the world keeps, as `{"record": ...}` and a `records` query
/// read them. They are not the parameters of the command that makes it (an individual is made with `place` and kept with
/// `place_id`), so they are read from a world that has one of each (`tools/records.json`). And every event with its
/// payload, the society's included, which `edict::schema::catalog` leaves out.
pub fn world_records() -> Value {
    let work = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.work/records");
    std::fs::create_dir_all(&work).expect(".work");
    std::fs::write(work.join("project.json"), include_str!("../records.json")).expect(".work");
    let project = scribe::workspace::Project::load(&work).expect("records.json loads");
    scribe::export(&work, &project.doc).expect("records.json exports");
    let mut session = blackaxiom_host::Session::open(&work.join("dist").to_string_lossy(), "records", 1, None, &[]).expect("records.json opens");
    session.step_tick(session.tick() + 1, 1000).expect("records.json runs");
    let mut records = std::collections::BTreeMap::new();
    for c in scribe::forms::catalog().get("record_collections").and_then(Value::as_list).expect("record_collections") {
        let q = Value::map([("kind", "records".into()), ("collection", c.clone())]);
        let page = session.query("world", &q).ok();
        let first = page.as_ref().and_then(|p| p.get("items")).and_then(Value::as_list).and_then(|l| l.first()).and_then(Value::as_map);
        if let (Some(c), Some(m)) = (c.as_str(), first) {
            records.insert(c.into(), Value::List(m.keys().map(|k| k.as_str().into()).collect()));
        }
    }
    assert!(records.contains_key("individuals") && records.contains_key("memberships"), "the world no longer shows its records here");
    use edict::schema::{CORE_EVENTS, GENERAL_EVENTS, SOCIETY_EVENTS};
    let events = CORE_EVENTS.iter().chain(SOCIETY_EVENTS).chain(GENERAL_EVENTS).map(|e| {
        (e.event_type.into(), Value::Map(e.fields.iter().map(|(n, k)| (n.into(), Value::from(*k))).collect()))
    });
    Value::map([("records", Value::Map(records.into())), ("events", Value::Map(events.collect()))])
}

/// Every generated file: its name under `schemas/` and its content.
pub fn all() -> Vec<(&'static str, Value)> {
    vec![
        ("project-sections.json", sections()),
        ("project.schema.json", json_schema()),
        ("forms.json", scribe::forms::catalog()),
        ("edict-catalog.json", edict::schema::catalog()),
        ("narrative-language.json", narrative_language()),
        ("world-records.json", world_records()),
        ("vocabulary.json", vocabulary()),
    ]
}
