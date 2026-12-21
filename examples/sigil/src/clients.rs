//! Read-only clients written once, over the NEXUS contract. They compile and run with SIGIL absent.
//!
//! Every function takes a `&dyn Discovery`: `sigil::Catalog` answers, and so does the independent reader in
//! [`independent`], and so does anything a game writes itself. The assertions are the §1 end-to-end checks.
use nexus::{association::Discovery, RecordRef, Result, SymbolKind};

pub fn mark(id: &str) -> (SymbolKind, String) {
    (SymbolKind::Mark, id.to_owned())
}
pub fn resource(id: &str) -> (SymbolKind, String) {
    (SymbolKind::Resource, id.to_owned())
}
pub fn action(id: &str) -> (SymbolKind, String) {
    (SymbolKind::Action, id.to_owned())
}

/// Sorts the way NEXUS orders references: by the three UTF-8 fields.
pub fn sorted(mut refs: Vec<RecordRef>) -> Vec<RecordRef> {
    refs.sort_by(|a, b| {
        (&a.instance_id, &a.namespace, &a.local_id).cmp(&(
            &b.instance_id,
            &b.namespace,
            &b.local_id,
        ))
    });
    refs.dedup();
    refs
}

pub fn short(r: &RecordRef) -> String {
    format!("{} {} {}", r.instance_id, r.namespace, r.local_id)
}

pub fn find(d: &dyn Discovery, kind: SymbolKind, id: &str) -> Result<Vec<RecordRef>> {
    d.find(kind, id)
}

/// References carrying every one of `all`, in stable order.
pub fn intersection(d: &dyn Discovery, all: &[(SymbolKind, String)]) -> Result<Vec<RecordRef>> {
    let mut it = all.iter();
    let first = it.next().expect("an intersection needs a term");
    let mut acc = find(d, first.0, &first.1)?;
    for (k, id) in it {
        let next: std::collections::BTreeSet<RecordRef> = find(d, *k, id)?.into_iter().collect();
        acc.retain(|r| next.contains(r));
    }
    acc.sort();
    Ok(acc)
}

/// `find` restricted to one namespace, in stable order.
pub fn in_namespace(
    d: &dyn Discovery,
    kind: SymbolKind,
    id: &str,
    namespace: &str,
) -> Result<Vec<RecordRef>> {
    let mut v: Vec<_> = find(d, kind, id)?
        .into_iter()
        .filter(|r| r.namespace == namespace)
        .collect();
    v.sort();
    Ok(v)
}

/// The §1 scene, assertion 1, over any reader. Returns the three answers so a caller can compare readers.
pub fn scene_assertions(d: &dyn Discovery) -> Result<SceneAnswers> {
    let net = find(d, SymbolKind::Mark, "coast:net_repair")?;
    assert_eq!(net.len(), 6, "six references carry net repair: {:?}", net);
    let waterfront = intersection(d, &[mark("coast:net_repair"), mark("coast:waterfront")])?;
    assert_eq!(waterfront.len(), 2, "two carry both: {:?}", waterfront);
    let placements = in_namespace(d, SymbolKind::Mark, "coast:net_repair", "placement")?;
    assert_eq!(
        placements.len(),
        3,
        "three placements carry net repair: {:?}",
        placements
    );

    let p1 = RecordRef::new("port", "placement", "p1")?;
    let p2 = RecordRef::new("port", "placement", "p2")?;
    let l1 = d.labels(&p1)?;
    let l2 = d.labels(&p2)?;
    assert_eq!(
        l1, l2,
        "the two port placements carry identical symbol sets"
    );
    assert_eq!(l1, vec![mark("coast:net_repair"), mark("coast:waterfront")]);

    // Inspection distinguishes the model, both placements and the other scene's p1: same local ID, different instance.
    let inland = RecordRef::new("inland", "placement", "p1")?;
    let li = d.labels(&inland)?;
    assert_eq!(li, vec![mark("coast:net_repair")]);
    assert_ne!(li, l1);
    let model = RecordRef::new("art", "asset", "bench7")?;
    assert_eq!(
        d.labels(&model)?,
        vec![mark("coast:net_repair"), mark("coast:oak")]
    );

    // A known unused symbol is a correct empty answer; an unknown one is an error, not an empty page.
    let oak = find(d, SymbolKind::Mark, "coast:oak")?;
    assert_eq!(oak, vec![model.clone()]);
    let unknown = d.find(SymbolKind::Mark, "coast:never_declared");
    assert_eq!(
        unknown.unwrap_err().code,
        nexus::ErrorCode::UnknownReference
    );
    let ghost = d.labels(&RecordRef::new("port", "placement", "no-such")?);
    assert_eq!(ghost.unwrap_err().code, nexus::ErrorCode::UnknownReference);

    // Kind is part of identity: the same text under another kind is not this mark.
    assert_eq!(
        d.find(SymbolKind::Predicate, "coast:net_repair")
            .unwrap_err()
            .code,
        nexus::ErrorCode::UnknownReference
    );

    Ok(SceneAnswers {
        net: sorted(net),
        waterfront: sorted(waterfront),
        placements: sorted(placements),
        p1: l1,
        p2: l2,
        inland: li,
        model: d.labels(&model)?,
    })
}

/// The political fixture: no space, art, engine or world.
pub fn political_assertions(d: &dyn Discovery) -> Result<Vec<RecordRef>> {
    let reform = find(d, SymbolKind::Mark, "politics:reform")?;
    assert_eq!(reform.len(), 4, "{:?}", reform);
    let both = intersection(d, &[mark("politics:reform"), mark("politics:2026")])?;
    assert_eq!(both.len(), 2, "{:?}", both);
    assert!(both.contains(&RecordRef::new("gov", "document", "manifesto-1")?));
    assert!(both.contains(&RecordRef::new("gov", "activity", "rally")?));
    assert_eq!(
        d.labels(&RecordRef::new("archive", "recording", "speech-77")?)?,
        vec![mark("politics:reform")]
    );
    Ok(sorted(reform))
}

/// The factory fixture: associations to an existing typed symbol, with no second symbol made for it.
pub fn factory_assertions(d: &dyn Discovery) -> Result<()> {
    // `resource` `factory:steel` came in through the pinned import; the catalog resolved it, not a mark.
    let steel = find(d, SymbolKind::Resource, "factory:steel")?;
    assert_eq!(steel.len(), 2, "{:?}", steel);
    assert!(steel.contains(&RecordRef::new("plant", "site", "north-mill")?));
    assert!(steel.contains(&RecordRef::new("plant", "manual", "press-4")?));
    // No mark of that name exists: a reader that confused kinds would answer here.
    assert_eq!(
        d.find(SymbolKind::Mark, "factory:steel").unwrap_err().code,
        nexus::ErrorCode::UnknownReference
    );
    // Same text as a mark exists for the manual only.
    assert_eq!(
        find(d, SymbolKind::Mark, "factory:needs_service")?,
        vec![RecordRef::new("plant", "site", "north-mill")?]
    );
    // An action symbol is a legitimate endpoint too.
    assert_eq!(
        find(d, SymbolKind::Action, "factory:service")?,
        vec![RecordRef::new("plant", "tool", "crane-2")?]
    );
    // Labels list both kinds, ordered by serialized kind then id: action < mark < resource.
    assert_eq!(
        d.labels(&RecordRef::new("plant", "site", "north-mill")?)?,
        vec![mark("factory:needs_service"), resource("factory:steel")]
    );
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneAnswers {
    pub net: Vec<RecordRef>,
    pub waterfront: Vec<RecordRef>,
    pub placements: Vec<RecordRef>,
    pub p1: Vec<(SymbolKind, String)>,
    pub p2: Vec<(SymbolKind, String)>,
    pub inland: Vec<(SymbolKind, String)>,
    pub model: Vec<(SymbolKind, String)>,
}
