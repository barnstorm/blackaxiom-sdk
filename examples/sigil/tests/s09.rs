//! T15 and T16 from the implementation plan, §7.
//!
//! T15: run the physical, political and factory examples, then repeat with an independent reader. A NEXUS-only
//! build (`no_sigil.rs`) and SIGIL with NEXUS alone (`cargo tree`) both hold. Nothing here needs an engine, a host
//! binding, a GUI or a clock.
//!
//! T16: mount an immutable catalog, change world permission only, replay without live lookups, then restore with a
//! mismatched pin. A mark must never authorize; hidden material must never reach a decision; an incompatible
//! restore must not proceed.

use blackaxiom_sigil_examples::{
    clients, eligibility, fixture, host::PinnedSession, independent::IndependentCatalog, replay,
    world::World,
};
use nexus::{association::Discovery, ErrorCode, RecordRef, SymbolKind};
use sigil::Catalog;

/// `unwrap_err` for Ok types that are not `Debug`.
fn refused<T>(r: nexus::Result<T>) -> nexus::NexusError {
    r.err().expect("must be refused")
}

/// Rebuilds a top-level list of the fixture, with one entry's object changed by `f`.
fn with_entry(
    text: &str,
    list: &'static str,
    i: usize,
    f: impl Fn(&std::collections::BTreeMap<nexus::Text, nexus::Value>) -> nexus::Value,
) -> String {
    let v = nexus::json::parse(text).unwrap();
    let m = v.as_map().unwrap();
    let mut out = std::collections::BTreeMap::new();
    for (k, val) in m {
        let val = if k.as_str() == list {
            nexus::Value::List(
                val.as_list()
                    .unwrap()
                    .iter()
                    .enumerate()
                    .map(|(j, x)| {
                        if j == i {
                            f(x.as_map().unwrap())
                        } else {
                            x.clone()
                        }
                    })
                    .collect(),
            )
        } else {
            val.clone()
        };
        out.insert(k.clone(), val);
    }
    nexus::json::encode(&nexus::Value::Map(out.into()))
}

fn append_entry(text: &str, list: &'static str, entry: nexus::Value) -> String {
    let v = nexus::json::parse(text).unwrap();
    let m = v.as_map().unwrap();
    let mut out = std::collections::BTreeMap::new();
    for (k, val) in m {
        let val = if k.as_str() == list {
            let mut l = val.as_list().unwrap().to_vec();
            l.push(entry.clone());
            nexus::Value::List(l)
        } else {
            val.clone()
        };
        out.insert(k.clone(), val);
    }
    nexus::json::encode(&nexus::Value::Map(out.into()))
}

fn with_top(text: &str, key: &'static str, val: nexus::Value) -> String {
    let v = nexus::json::parse(text).unwrap();
    let mut m = v.as_map().unwrap().clone();
    m.insert(key.into(), val);
    nexus::json::encode(&nexus::Value::Map(m.into()))
}

fn map_with(
    base: &std::collections::BTreeMap<nexus::Text, nexus::Value>,
    key: &'static str,
    val: nexus::Value,
) -> nexus::Value {
    let mut m = base.clone();
    m.insert(key.into(), val);
    nexus::Value::Map(m.into())
}

fn both(text: &str) -> (Catalog, IndependentCatalog) {
    let s = Catalog::parse(text).expect("sigil parses");
    let i = IndependentCatalog::parse(text).expect("independent parses");
    (s, i)
}

// ───────────────────────────── T15 ─────────────────────────────

#[test]
fn t15_scene_runs_over_both_readers_with_identical_answers() {
    let text = fixture("coast.json").unwrap();
    let (s, i) = both(&text);
    let a = clients::scene_assertions(&s).unwrap();
    let b = clients::scene_assertions(&i).unwrap();
    assert_eq!(a, b);
    // The exact expected fixture, stored alongside it (plan §7).
    assert_eq!(
        a.net.iter().map(clients::short).collect::<Vec<_>>(),
        vec![
            "art asset bench7",
            "art composition shed2",
            "audio clip loop3",
            "inland placement p1",
            "port placement p1",
            "port placement p2"
        ]
    );
    assert_eq!(
        a.waterfront.iter().map(clients::short).collect::<Vec<_>>(),
        vec!["port placement p1", "port placement p2"]
    );
}

#[test]
fn t15_political_fixture_needs_no_space_art_engine_or_world() {
    let text = fixture("politics.json").unwrap();
    let (s, i) = both(&text);
    assert_eq!(
        clients::political_assertions(&s).unwrap(),
        clients::political_assertions(&i).unwrap()
    );
    // No namespace in this fixture is spatial, and nothing was instantiated beyond the two readers.
    for r in s.references() {
        assert!(
            !matches!(r.namespace.as_str(), "placement" | "region" | "site"),
            "{} is spatial",
            r
        );
    }
}

#[test]
fn t15_factory_associates_to_an_existing_typed_symbol_and_makes_no_second_one() {
    let text = fixture("factory.json").unwrap();
    let (s, i) = both(&text);
    clients::factory_assertions(&s).unwrap();
    clients::factory_assertions(&i).unwrap();
    // The resource is exactly the imported definition: one owner, one version, one hash; not redeclared here.
    let imported = s
        .vocabulary()
        .resolve(SymbolKind::Resource, "factory:steel")
        .unwrap();
    assert_eq!(
        (imported.owner.as_str(), imported.version.as_str()),
        ("factory:world", "1")
    );
    assert!(
        s.vocabulary()
            .of_kind(SymbolKind::Mark)
            .all(|m| m.id != "factory:steel"),
        "no mark named factory:steel"
    );
    // Export carries the import and the typed endpoint verbatim, and a round trip is stable.
    let exported = nexus::json::encode(&s.export());
    let back = Catalog::parse(&exported).unwrap();
    assert_eq!(back.hash(), s.hash());
    clients::factory_assertions(&back).unwrap();
}

#[test]
fn t15_readers_agree_answer_for_answer_across_every_symbol_and_reference() {
    for name in ["coast.json", "politics.json", "factory.json"] {
        let text = fixture(name).unwrap();
        let (s, i) = both(&text);
        let symbols: Vec<_> = s
            .vocabulary()
            .symbols()
            .map(|x| (x.kind, x.id.clone()))
            .collect();
        assert!(!symbols.is_empty());
        for (k, id) in &symbols {
            let a = s.find(*k, id);
            let b = i.find(*k, id);
            match (a, b) {
                (Ok(a), Ok(b)) => assert_eq!(a, b, "{name}: find {k:?} {id}"),
                (Err(e), Err(f)) => assert_eq!(
                    (e.code, e.message),
                    (f.code, f.message),
                    "{name}: find {k:?} {id}"
                ),
                (a, b) => panic!("{name}: one reader answered {a:?}, the other {b:?}"),
            }
        }
        // Labels: every registered reference, plus a reference that is not registered.
        let refs: Vec<_> = s.references().cloned().collect();
        let mut refs = refs;
        refs.push(RecordRef::new("x", "y", "z").unwrap());
        for r in &refs {
            let a = s.labels(r);
            let b = i.labels(r);
            match (a, b) {
                (Ok(a), Ok(b)) => assert_eq!(a, b, "{name}: labels {r}"),
                (Err(e), Err(f)) => assert_eq!(
                    (e.code, e.message),
                    (f.code, f.message),
                    "{name}: labels {r}"
                ),
                (a, b) => panic!("{name}: one reader answered {a:?}, the other {b:?}"),
            }
        }
    }
}

/// SG01 orders a reference's symbols by serialized kind name, then id. The enum's declaration order is
/// different (`EntityType` is declared first; `"entity_type"` sorts after `"capability"`). A reader that sorted by
/// discriminant would pass every same-kind fixture and fail here.
#[test]
fn t15_symbols_are_ordered_by_serialized_kind_not_by_declaration() {
    let doc = r#"{"format":"blackaxiom.sigil","format_version":1,"package_id":"order:pack","version":"1",
      "imports":[{"format":"blackaxiom.symbols","format_version":2,"package_id":"order:world","version":"1","symbols":[
        {"kind":"entity_type","id":"order:thing","owner":"order:world","version":"1","definition":{}},
        {"kind":"unit","id":"order:each","owner":"order:world","version":"1","definition":{}}]}],
      "marks":["order:a_mark"],
      "references":[{"instance_id":"x","namespace":"n","local_id":"1","scope":"order:s"}],
      "associations":[
        {"reference":{"instance_id":"x","namespace":"n","local_id":"1"},"scope":"order:s","symbol":{"kind":"unit","id":"order:each"}},
        {"reference":{"instance_id":"x","namespace":"n","local_id":"1"},"scope":"order:s","symbol":{"kind":"mark","id":"order:a_mark"}},
        {"reference":{"instance_id":"x","namespace":"n","local_id":"1"},"scope":"order:s","symbol":{"kind":"entity_type","id":"order:thing"}}]}"#;
    assert!(
        Catalog::parse(doc).is_err(),
        "an unpinned import was accepted"
    );
    assert!(IndependentCatalog::parse(doc).is_err());
    let mut vocab = nexus::Vocabulary::new();
    for (kind, id) in [
        (SymbolKind::Unit, "order:each"),
        (SymbolKind::EntityType, "order:thing"),
    ] {
        vocab
            .define(
                nexus::Symbol::new(kind, id, "order:world", "1", nexus::Value::map([])).unwrap(),
            )
            .unwrap();
    }
    let mut data = nexus::json::parse(doc).unwrap();
    if let nexus::Value::Map(fields) = &mut data {
        fields.insert(
            "imports".into(),
            nexus::Value::List(vec![vocab.to_file("order:world", "1")]),
        );
    }
    let pinned = nexus::json::encode(&data);
    let s = Catalog::parse(&pinned).expect("sigil parses");
    let i = IndependentCatalog::parse(&pinned).expect("independent parses");
    let r = RecordRef::new("x", "n", "1").unwrap();
    let want = vec![
        (SymbolKind::EntityType, "order:thing".to_owned()),
        (SymbolKind::Mark, "order:a_mark".to_owned()),
        (SymbolKind::Unit, "order:each".to_owned()),
    ];
    assert_eq!(
        s.labels(&r).unwrap(),
        want,
        "sigil: entity_type < mark < unit by serialized name"
    );
    assert_eq!(i.labels(&r).unwrap(), want, "independent: the same order");
    // By declaration order it would have been EntityType, Unit, Mark. Make sure that is not what we got.
    assert_ne!(i.labels(&r).unwrap()[1].0, SymbolKind::Unit);
}

#[test]
fn t15_independent_reader_links_nothing_but_nexus() {
    // The reader is built from the exported bytes alone, with no sigil type in its construction path. Parsing
    // the canonical export (not the source) gives the same public answers as sigil's own public view.
    let text = fixture("coast.json").unwrap();
    let s = Catalog::parse(&text).unwrap();
    let export = nexus::json::encode(&s.export());
    let from_export = IndependentCatalog::parse(&export).unwrap();
    let from_source = IndependentCatalog::parse(&text).unwrap();
    assert_eq!(
        clients::scene_assertions(&from_export).unwrap(),
        clients::scene_assertions(&from_source).unwrap()
    );
    assert_eq!(
        clients::scene_assertions(&s).unwrap(),
        clients::scene_assertions(&from_export).unwrap()
    );
}

#[test]
fn t15_refuses_bad_packs_before_answering() {
    let text = fixture("coast.json").unwrap();
    let first_ref = nexus::json::parse(&text)
        .unwrap()
        .get("references")
        .and_then(nexus::Value::as_list)
        .unwrap()[0]
        .clone();
    let first_assoc = nexus::json::parse(&text)
        .unwrap()
        .get("associations")
        .and_then(nexus::Value::as_list)
        .unwrap()[0]
        .clone();
    let ghost_symbol = |m: &std::collections::BTreeMap<nexus::Text, nexus::Value>| {
        map_with(
            m,
            "symbol",
            nexus::Value::map([("kind", "mark".into()), ("id", "coast:nowhere".into())]),
        )
    };
    let ghost_ref = |m: &std::collections::BTreeMap<nexus::Text, nexus::Value>| {
        map_with(
            m,
            "reference",
            RecordRef::new("a", "b", "c").unwrap().to_value(),
        )
    };
    for (label, doc) in [
        (
            "unknown symbol",
            with_entry(&text, "associations", 0, ghost_symbol),
        ),
        (
            "unknown reference",
            with_entry(&text, "associations", 0, ghost_ref),
        ),
        (
            "duplicate reference",
            append_entry(&text, "references", first_ref),
        ),
        (
            "duplicate edge",
            append_entry(&text, "associations", first_assoc),
        ),
        (
            "unknown field",
            with_top(&text, "locator", "file://x.glb".into()),
        ),
    ] {
        let e1 = refused(Catalog::parse(&doc));
        let e2 = refused(IndependentCatalog::parse(&doc));
        assert_eq!(
            e1.code, e2.code,
            "{label}: both readers refuse the same way ({e1} vs {e2})"
        );
        assert_ne!(e1.code, ErrorCode::Internal, "{label}");
    }
}

// ───────────────────────────── T16 ─────────────────────────────

#[test]
fn t16_change_world_permission_only_and_the_catalog_does_not_move() {
    let text = fixture("coast.json").unwrap();
    let s = Catalog::parse(&text).unwrap();
    let pin = s.hash();
    let mut session = PinnedSession::mount(&s, &pin, &pin, World::coast()).unwrap();
    let open = session
        .observe(SymbolKind::Mark, "coast:net_repair")
        .unwrap();
    assert_eq!(open.len(), 3);

    session.world.set_open("port:quay", false, "storm");
    let closed = session
        .observe(SymbolKind::Mark, "coast:net_repair")
        .unwrap();
    assert_eq!(
        closed.len(),
        1,
        "only the inland placement is still permitted"
    );
    // The associations are byte-identical: the catalog's own answers have not changed.
    assert_eq!(
        s.find(SymbolKind::Mark, "coast:net_repair").unwrap().len(),
        6
    );
    assert_eq!(s.hash(), pin);
    // The catalog never says "work here": it only names candidates.
    let r = eligibility::refused(&s, &session.world, SymbolKind::Mark, "coast:net_repair").unwrap();
    assert!(r.iter().any(
        |(x, why)| x == &RecordRef::new("port", "placement", "p1").unwrap() && why == "storm"
    ));
}

#[test]
fn t16_a_mark_authorizes_nothing_and_kinds_never_interchange() {
    let text = fixture("coast.json").unwrap();
    let s = Catalog::parse(&text).unwrap();
    let world = World::coast();
    // A sound, a region and an action can share text; the host asks by kind and the world answers only for places.
    for ns in ["clip", "composition", "asset", "region"] {
        let candidates = s
            .find(SymbolKind::Mark, "coast:net_repair")
            .unwrap()
            .into_iter()
            .filter(|r| r.namespace == ns);
        for c in candidates {
            assert!(
                world.eligibility(&c).is_err(),
                "{c} must not be offered as a place to work"
            );
        }
    }
    // Asking for the mark under another kind is unknown, not the same thing.
    assert_eq!(
        s.find(SymbolKind::Action, "coast:net_repair")
            .unwrap_err()
            .code,
        ErrorCode::UnknownReference
    );
    // The same text in another catalog is a different mark: package-qualified, never confused.
    let pol = fixture("politics.json").unwrap();
    let p = Catalog::parse(&pol).unwrap();
    assert_eq!(
        p.find(SymbolKind::Mark, "coast:net_repair")
            .unwrap_err()
            .code,
        ErrorCode::UnknownReference
    );
}

#[test]
fn t16_replay_without_live_lookups_matches_and_detects_divergence() {
    let text = fixture("coast.json").unwrap();
    let s = Catalog::parse(&text).unwrap();
    let pin = s.hash();
    let mut session = PinnedSession::mount(&s, &pin, &pin, World::coast()).unwrap();
    session
        .observe(SymbolKind::Mark, "coast:net_repair")
        .unwrap();
    session.world.set_open("port:quay", false, "storm");
    session
        .observe(SymbolKind::Mark, "coast:net_repair")
        .unwrap();
    let record = session.records()[1].clone();

    // Replay onto a fresh session whose live world differs: the recorded permissions are put back first, so the
    // computation reproduces the record without inheriting the live state the session started from.
    let mut fresh = PinnedSession::mount(&s, &pin, &pin, World::coast()).unwrap();
    fresh
        .world
        .set_open("inland:yard", false, "unrelated closure");
    fresh.world.set_open("port:quay", true, "cleared");
    let outcome = fresh.restore(&record, &pin).unwrap();
    assert_eq!(
        outcome,
        blackaxiom_sigil_examples::host::ReplayOutcome::Identical(record.observation_hash.clone())
    );
    // Replay put the world back to what was recorded: that is what replay is.
    assert!(!fresh.world.region("port:quay").unwrap().open);
    assert!(fresh.world.region("inland:yard").unwrap().open);

    // Reconciliation does not touch the world. With the live world differing from the record it is the first
    // divergence, reported, not accepted, and the world is left as it was.
    fresh.world.set_open("port:quay", true, "cleared");
    match fresh.verify_against_live(&record, &pin).unwrap() {
        blackaxiom_sigil_examples::host::ReplayOutcome::Diverged { at, recorded, live } => {
            assert_eq!(record.observations[0].region, "inland:yard");
            assert_eq!(at, 1);
            assert_ne!(recorded, live);
        }
        _ => panic!("must diverge"),
    }
    assert!(
        fresh.world.region("port:quay").unwrap().open,
        "verify left the live world alone"
    );
    // The same question with the world put back by hand reconciles cleanly.
    fresh.world.set_open("port:quay", false, "storm");
    assert_eq!(
        fresh.verify_against_live(&record, &pin).unwrap(),
        blackaxiom_sigil_examples::host::ReplayOutcome::Identical(record.observation_hash.clone())
    );
    // The hash is over content, not over order of recording: the same answers hash the same.
    assert_eq!(
        replay::hash_of(&record.observations),
        record.observation_hash
    );
}

#[test]
fn t16_restore_with_a_mismatched_pin_is_refused_before_dispatch() {
    let text = fixture("coast.json").unwrap();
    let s = Catalog::parse(&text).unwrap();
    let pin = s.hash();
    let other = Catalog::parse(&fixture("politics.json").unwrap()).unwrap();
    assert_ne!(other.hash(), pin);

    // Mounting under the wrong pin fails.
    let e = refused(PinnedSession::mount(
        &s,
        &other.hash(),
        &pin,
        World::coast(),
    ));
    assert_eq!(e.code, ErrorCode::IncompatibleVersion);
    // Restoring a record from another catalog fails, and nothing is dispatched.
    let mut session = PinnedSession::mount(&s, &pin, &pin, World::coast()).unwrap();
    let foreign = replay::Record::new(
        &other.hash(),
        &session.world,
        SymbolKind::Mark,
        "coast:net_repair",
        vec![],
        vec![],
    );
    let before = session.records().len();
    let e = refused(session.restore(&foreign, &pin));
    assert_eq!(e.code, ErrorCode::IncompatibleVersion);
    assert_eq!(session.records().len(), before);
    assert_eq!(
        session.world.region("port:quay").unwrap().open,
        true,
        "a refused restore changed nothing"
    );
    // A record pinned to a catalog this session did not mount is refused even when the session's pin is right.
    let e = refused(session.restore(&foreign, &pin));
    assert_eq!(e.code, ErrorCode::IncompatibleVersion);
}

#[test]
fn t16_hidden_material_is_indistinguishable_from_absent_on_every_surface() {
    let text = fixture("coast.json").unwrap();
    let hidden = with_top(
        &text,
        "private_scopes",
        nexus::Value::List(vec!["inland:scene".into()]),
    );
    let absent = strip_inland(&text);

    let pub_sigil = Catalog::parse(&hidden).unwrap().public().unwrap();
    let pub_reader = IndependentCatalog::parse(&hidden).unwrap().public();
    let abs_sigil = Catalog::parse(&absent).unwrap();
    let abs_reader = IndependentCatalog::parse(&absent).unwrap();
    // Privileged positive control: the trusted editor does see the sixth.
    assert_eq!(
        Catalog::parse(&hidden)
            .unwrap()
            .find(SymbolKind::Mark, "coast:net_repair")
            .unwrap()
            .len(),
        6
    );

    for (h, n, who) in [
        (
            &pub_sigil as &dyn Discovery,
            &abs_sigil as &dyn Discovery,
            "sigil",
        ),
        (&pub_reader, &abs_reader, "independent"),
    ] {
        assert_eq!(
            h.find(SymbolKind::Mark, "coast:net_repair").unwrap(),
            n.find(SymbolKind::Mark, "coast:net_repair").unwrap(),
            "{who}"
        );
        assert_eq!(
            h.find(SymbolKind::Mark, "coast:net_repair").unwrap().len(),
            5,
            "{who}: the player sees five"
        );
        let inland = RecordRef::new("inland", "placement", "p1").unwrap();
        let ghost = RecordRef::new("none", "placement", "ghost").unwrap();
        let (a, b) = (
            h.labels(&inland).unwrap_err(),
            h.labels(&ghost).unwrap_err(),
        );
        assert_eq!(
            (a.code, a.message),
            (b.code, b.message),
            "{who}: hidden equals unknown, text included"
        );
        // The public export carries no trace of the scope or its contributions.
        let exported = nexus::json::encode(&pub_sigil.export());
        assert!(
            !exported.contains("inland"),
            "{who}: export leaks the hidden instance"
        );
        assert!(
            !exported.contains("private_scopes"),
            "{who}: export names the hidden scope"
        );
    }
    // Hidden material never reaches a decision: a consumer served from the public view cannot have the inland
    // placement permitted, because it cannot be a candidate at all.
    let world = World::coast();
    let permitted =
        eligibility::permitted(&pub_sigil, &world, SymbolKind::Mark, "coast:net_repair").unwrap();
    assert_eq!(permitted.len(), 2);
    assert!(permitted.iter().all(|o| o.reference.instance_id == "port"));
}

fn strip_inland(text: &str) -> String {
    let v = nexus::json::parse(text).unwrap();
    let m = v.as_map().unwrap();
    let not_inland_ref =
        |x: &nexus::Value| x.get("instance_id").and_then(nexus::Value::as_str) != Some("inland");
    let not_inland_assoc = |x: &nexus::Value| {
        x.get("reference")
            .and_then(|r| r.get("instance_id"))
            .and_then(nexus::Value::as_str)
            != Some("inland")
    };
    let mut out = std::collections::BTreeMap::new();
    for (k, val) in m {
        let val = match k.as_str() {
            "references" => nexus::Value::List(
                val.as_list()
                    .unwrap()
                    .iter()
                    .filter(|x| not_inland_ref(x))
                    .cloned()
                    .collect(),
            ),
            "associations" => nexus::Value::List(
                val.as_list()
                    .unwrap()
                    .iter()
                    .filter(|x| not_inland_assoc(x))
                    .cloned()
                    .collect(),
            ),
            _ => val.clone(),
        };
        out.insert(k.clone(), val);
    }
    nexus::json::encode(&nexus::Value::Map(out.into()))
}

#[test]
fn replay_with_disconnected_provider_handles_empty_and_corrupt_answers() {
    struct Disconnected;
    impl Discovery for Disconnected {
        fn find(&self, _: SymbolKind, _: &str) -> nexus::Result<Vec<RecordRef>> {
            panic!("live find")
        }
        fn labels(&self, _: &RecordRef) -> nexus::Result<Vec<(SymbolKind, String)>> {
            panic!("live labels")
        }
    }
    use blackaxiom_sigil_examples::host::ReplayOutcome;
    let s = Catalog::parse(&fixture("coast.json").unwrap()).unwrap();
    let pin = s.hash();
    let mut host = PinnedSession::mount(&s, &pin, &pin, World::coast()).unwrap();
    host.observe(SymbolKind::Mark, "coast:net_repair").unwrap();
    host.world.set_open("port:quay", false, "storm");
    host.world.set_open("inland:yard", false, "storm");
    assert!(host
        .observe(SymbolKind::Mark, "coast:net_repair")
        .unwrap()
        .is_empty());
    let mut replay = PinnedSession::mount(&Disconnected, &pin, &pin, World::coast()).unwrap();
    for record in host.records() {
        assert!(matches!(
            replay.restore(record, &pin).unwrap(),
            ReplayOutcome::Identical(_)
        ));
    }
    let mut damaged = host.records()[0].clone();
    damaged.observations.clear();
    assert!(matches!(
        replay.restore(&damaged, &pin).unwrap(),
        ReplayOutcome::Diverged { at: 0, .. }
    ));
    assert!(!replay.world.region("port:quay").unwrap().open);
}
