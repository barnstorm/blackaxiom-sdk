//! The same client assertions that pass over SIGIL and the independent reader pass over a game's own rows, in a
//! build where SIGIL is not in the dependency tree at all. Run `cargo tree` on this manifest to see that.
use blackaxiom_sigil_examples_nexus_only::{clients, OwnDiscovery};
use nexus::{association::Discovery, RecordRef, SymbolKind};

#[test]
fn the_scene_assertions_run_without_sigil_in_the_tree() {
    let own = OwnDiscovery::scene();
    let a = clients::scene_assertions(&own).unwrap();
    assert_eq!(a.net.len(), 6);
    assert_eq!(a.waterfront.len(), 2);
    assert_eq!(a.placements.len(), 3);
    assert_eq!(a.p1, a.p2);
}

#[test]
fn activation_and_unknown_endpoints() {
    assert!(nexus::association::activate(None, false).unwrap().is_none());
    assert!(nexus::association::activate(None, true).is_err());
    let own = OwnDiscovery::scene();
    assert!(nexus::association::activate(Some(&own), true)
        .unwrap()
        .is_some());
    assert_eq!(
        own.find(SymbolKind::Mark, "coast:never_declared")
            .unwrap_err()
            .code,
        nexus::ErrorCode::UnknownReference
    );
    assert_eq!(
        own.labels(&RecordRef::new("port", "placement", "none").unwrap())
            .unwrap_err()
            .code,
        nexus::ErrorCode::UnknownReference
    );
}

#[test]
fn independent_reader_with_nexus_alone() {
    use blackaxiom_sigil_examples_nexus_only::independent::IndependentCatalog;
    let file = include_str!("../../fixtures/coast.json");
    let c = IndependentCatalog::parse(file).unwrap();
    assert_eq!(clients::scene_assertions(&c).unwrap().net.len(), 6);
}

#[test]
fn two_instances_of_the_slot_answer_alike() {
    // NEXUS ARC-006: multiple isolated instances. Two catalogs in one process, no shared state.
    let a = OwnDiscovery::scene();
    let b = OwnDiscovery::scene();
    assert_eq!(
        a.find(SymbolKind::Mark, "coast:net_repair").unwrap(),
        b.find(SymbolKind::Mark, "coast:net_repair").unwrap()
    );
}

#[test]
fn contrasts_work_without_sigil() {
    blackaxiom_sigil_examples_nexus_only::contrasts::independent_cases().unwrap();
}
