//! A consumer sees only what is permitted: the catalog's candidates, filtered by the world's present answer.
use crate::world::World;
use nexus::{association::Discovery, RecordRef, Result, SymbolKind};

/// One permitted candidate: a reference the catalog says carries the mark, in a region the world says is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub reference: RecordRef,
    pub region: String,
    /// The symbol that made it a candidate. Never an authorization.
    pub kind: SymbolKind,
    pub mark: String,
}

/// Ask the catalog, then ask the world. Only the permitted survivors reach the consumer.
pub fn permitted(
    d: &dyn Discovery,
    world: &World,
    kind: SymbolKind,
    mark: &str,
) -> Result<Vec<Observation>> {
    Ok(filter(world, kind, mark, &d.find(kind, mark)?))
}
pub fn filter(
    world: &World,
    kind: SymbolKind,
    mark: &str,
    candidates: &[RecordRef],
) -> Vec<Observation> {
    let mut out = vec![];
    for r in candidates {
        if let Ok(state) = world.eligibility(r) {
            if state.open {
                out.push(Observation {
                    region: world.region_of(r).unwrap_or("").to_owned(),
                    reference: r.clone(),
                    kind,
                    mark: mark.to_owned(),
                });
            }
        }
    }
    out.sort_by(|a, b| {
        (
            &a.reference.instance_id,
            &a.reference.namespace,
            &a.reference.local_id,
        )
            .cmp(&(
                &b.reference.instance_id,
                &b.reference.namespace,
                &b.reference.local_id,
            ))
    });
    out
}

/// A reference whose region is closed, for the negative check: it stays a catalog match and is not offered.
pub fn refused(
    d: &dyn Discovery,
    world: &World,
    kind: SymbolKind,
    mark: &str,
) -> Result<Vec<(RecordRef, String)>> {
    let mut out = vec![];
    for r in d.find(kind, mark)? {
        match world.eligibility(&r) {
            Ok(state) if state.open => {}
            Ok(state) => out.push((r, state.reason.clone())),
            Err(e) => out.push((r, e)),
        }
    }
    Ok(out)
}
