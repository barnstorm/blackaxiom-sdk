//! The S09 demonstration. Every step prints what it proved, and the process exits nonzero on any failed
//! assertion, so a release run is one command.
use blackaxiom_sigil_examples::{
    clients, eligibility, fixture, host::PinnedSession, independent::IndependentCatalog,
    replay::Record, world::World,
};
use nexus::{association::Discovery, RecordRef, SymbolKind};
use sigil::Catalog;

fn hr(title: &str) {
    println!("\n== {title}");
}

fn main() {
    // ───────── 1. The scene, over SIGIL and over the independent reader ─────────
    hr("1. coast: the §1 scene through two readers");
    let coast_text = fixture("coast.json").expect("fixture");
    let sigil = Catalog::parse(&coast_text).expect("sigil parses coast");
    let reader = IndependentCatalog::parse(&coast_text).expect("independent reader parses coast");
    let a = clients::scene_assertions(&sigil).expect("sigil answers");
    let b = clients::scene_assertions(&reader).expect("independent answers");
    assert_eq!(a, b, "both readers give answer for answer the same result");
    println!(
        "six carry net repair:      {}",
        a.net
            .iter()
            .map(clients::short)
            .collect::<Vec<_>>()
            .join(" | ")
    );
    println!(
        "two carry both marks:      {}",
        a.waterfront
            .iter()
            .map(clients::short)
            .collect::<Vec<_>>()
            .join(" | ")
    );
    println!(
        "three placements:          {}",
        a.placements
            .iter()
            .map(clients::short)
            .collect::<Vec<_>>()
            .join(" | ")
    );
    println!("port p1 and p2 labels:     {:?} / {:?}", a.p1, a.p2);
    println!("inland p1 labels:          {:?}", a.inland);

    // ───────── 2. Political and factory fixtures ─────────
    hr("2. politics and factory");
    let pol = fixture("politics.json").unwrap();
    let sig = Catalog::parse(&pol).unwrap();
    let ind = IndependentCatalog::parse(&pol).unwrap();
    let pa = clients::political_assertions(&sig).unwrap();
    let pb = clients::political_assertions(&ind).unwrap();
    assert_eq!(pa, pb);
    println!(
        "politics reform:           {}",
        pa.iter()
            .map(clients::short)
            .collect::<Vec<_>>()
            .join(" | ")
    );
    let fac = fixture("factory.json").unwrap();
    clients::factory_assertions(&Catalog::parse(&fac).unwrap()).unwrap();
    clients::factory_assertions(&IndependentCatalog::parse(&fac).unwrap()).unwrap();
    println!("factory: resource factory:steel reaches site and manual through the pinned import; no mark made for it");

    // ───────── 3. A composed host: catalog for candidates, world for permission ─────────
    hr("3. host eligibility: the world decides, the catalog only names");
    let pin = sigil.hash();
    println!("catalog pin:               {pin}");
    let mut session =
        PinnedSession::mount(&sigil, &pin, &pin, World::coast()).expect("pin matches");
    let before = session
        .observe(SymbolKind::Mark, "coast:net_repair")
        .unwrap();
    println!(
        "quay open: permitted       {}",
        before
            .iter()
            .map(|o| clients::short(&o.reference))
            .collect::<Vec<_>>()
            .join(" | ")
    );
    assert_eq!(
        before.len(),
        3,
        "p1, p2 and the inland p1 are all in open regions"
    );

    // Change world permission only. Associations are byte-identical; the catalog's answers must not move.
    session.world.set_open("port:quay", false, "storm");
    let after = session
        .observe(SymbolKind::Mark, "coast:net_repair")
        .unwrap();
    let still = sigil.find(SymbolKind::Mark, "coast:net_repair").unwrap();
    assert_eq!(
        still.len(),
        6,
        "discovery over the assets is unchanged by the world"
    );
    println!(
        "quay closed: permitted     {}",
        after
            .iter()
            .map(|o| clients::short(&o.reference))
            .collect::<Vec<_>>()
            .join(" | ")
    );
    assert_eq!(after.len(), 1);
    let refused =
        eligibility::refused(&sigil, &session.world, SymbolKind::Mark, "coast:net_repair").unwrap();
    assert!(refused
        .iter()
        .any(|(r, _)| r == &RecordRef::new("port", "placement", "p1").unwrap()));
    println!(
        "refused with reason:       {}",
        refused
            .iter()
            .map(|(r, why)| format!("{} ({why})", clients::short(r)))
            .collect::<Vec<_>>()
            .join(" | ")
    );

    // A sound, a place and an action sharing a name never become interchangeable: the host asks by kind.
    let sound = sigil
        .find(SymbolKind::Mark, "coast:net_repair")
        .unwrap()
        .into_iter()
        .find(|r| r.namespace == "clip")
        .expect("the clip carries the mark");
    assert!(
        session.world.eligibility(&sound).is_err(),
        "a sound clip is in no region and is never offered as a place to work"
    );

    // ───────── 4. Replay ─────────
    hr("4. replay: recorded permissions, same catalog pin, same hash");
    let record = session.records()[1].clone();
    let outcome = session.restore(&record, &pin).unwrap();
    assert_eq!(
        outcome,
        blackaxiom_sigil_examples::host::ReplayOutcome::Identical(record.observation_hash.clone())
    );
    println!(
        "replayed to the same hash: {}…",
        &record.observation_hash[..16]
    );
    // Reconcile against the world as it stands now, without touching it: a changed world is the first divergence.
    session.world.set_open("port:quay", true, "cleared");
    let diverged = session.verify_against_live(&record, &pin).unwrap();
    match &diverged {
        blackaxiom_sigil_examples::host::ReplayOutcome::Diverged { at, .. } => {
            println!("changed world diverges at observation {at} (detected, not accepted)")
        }
        _ => panic!("a changed world must diverge"),
    }

    // ───────── 5. Restore under a different pin is refused before dispatch ─────────
    hr("5. pinning: a different catalog cannot restore this session");
    let other = Catalog::parse(&pol).unwrap();
    let err = PinnedSession::mount(&other, &other.hash(), &pin, World::coast())
        .err()
        .expect("mount must refuse");
    assert_eq!(err.code, nexus::ErrorCode::IncompatibleVersion);
    println!("mount refused:             {}", err);
    let mut fresh = PinnedSession::mount(&sigil, &pin, &pin, World::coast()).unwrap();
    let foreign = Record::new(
        &other.hash(),
        &fresh.world,
        SymbolKind::Mark,
        "coast:net_repair",
        vec![],
        vec![],
    );
    let err = fresh.restore(&foreign, &pin).unwrap_err();
    assert_eq!(err.code, nexus::ErrorCode::IncompatibleVersion);
    assert!(fresh.records().is_empty(), "nothing was dispatched");
    println!("restore refused:           {}", err);

    // ───────── 6. Privacy: hidden is as if it never existed ─────────
    hr("6. a hidden scope leaks nothing, through either reader");
    let hidden_text = json_with_private(&coast_text, "inland:scene");
    let hid_sigil = Catalog::parse(&hidden_text).unwrap().public().unwrap();
    let hid_reader = IndependentCatalog::parse(&hidden_text).unwrap().public();
    let never = coast_without_inland(&coast_text);
    let nev_sigil = Catalog::parse(&never).unwrap();
    let nev_reader = IndependentCatalog::parse(&never).unwrap();
    for (h, n, who) in [
        (
            &hid_sigil as &dyn Discovery,
            &nev_sigil as &dyn Discovery,
            "sigil",
        ),
        (&hid_reader, &nev_reader, "independent"),
    ] {
        let h5 = h.find(SymbolKind::Mark, "coast:net_repair").unwrap();
        let n5 = n.find(SymbolKind::Mark, "coast:net_repair").unwrap();
        assert_eq!(h5, n5, "{who}: hidden must equal absent");
        assert_eq!(h5.len(), 5);
        // The hidden reference itself is unknown, same as one that never existed.
        let ghost = RecordRef::new("nope", "placement", "zz").unwrap();
        let inland = RecordRef::new("inland", "placement", "p1").unwrap();
        let (e1, e2) = (
            h.labels(&inland).unwrap_err(),
            h.labels(&ghost).unwrap_err(),
        );
        assert_eq!(
            (e1.code, e1.message),
            (e2.code, e2.message),
            "{who}: a hidden reference is indistinguishable from an unknown one"
        );
    }
    println!("five visible, the hidden p1 unknown: identical through both readers");

    hr("7. Change evidence, a board, a grant, a pledge and a machine");
    blackaxiom_sigil_examples::sigil_cases().unwrap();
    println!("\nS09 demonstration complete.");
}

fn json_with_private(text: &str, scope: &str) -> String {
    let mut v = nexus::json::parse(text).unwrap();
    if let nexus::Value::Map(m) = &mut v {
        m.insert(
            "private_scopes".into(),
            nexus::Value::List(vec![scope.into()]),
        );
    }
    nexus::json::encode(&v)
}

fn coast_without_inland(text: &str) -> String {
    let v = nexus::json::parse(text).unwrap();
    let strip = |list: &str, pred: &dyn Fn(&nexus::Value) -> bool| {
        nexus::Value::List(
            v.get(list)
                .and_then(nexus::Value::as_list)
                .unwrap()
                .iter()
                .filter(|x| !pred(x))
                .cloned()
                .collect(),
        )
    };
    let inland_ref =
        |x: &nexus::Value| x.get("instance_id").and_then(nexus::Value::as_str) == Some("inland");
    let inland_assoc = |x: &nexus::Value| {
        x.get("reference")
            .and_then(|r| r.get("instance_id"))
            .and_then(nexus::Value::as_str)
            == Some("inland")
    };
    let mut m = std::collections::BTreeMap::new();
    for (k, val) in v.as_map().unwrap() {
        let val = if k.as_str() == "references" {
            strip("references", &inland_ref)
        } else if k.as_str() == "associations" {
            strip("associations", &inland_assoc)
        } else {
            val.clone()
        };
        m.insert(k.clone(), val);
    }
    nexus::json::encode(&nexus::Value::Map(m.into()))
}
