//! No SIGIL here. The client assertions are included by path from the parent example; they were written against
//! the NEXUS trait and never named the catalog. A game that fills the association slot with its own code does this.
#[path = "../../src/clients.rs"]
pub mod clients;
#[path = "../../src/independent.rs"]
pub mod independent;

use nexus::association::Discovery;
use nexus::{ErrorCode, NexusError, RecordRef, Result, SymbolKind};
use std::collections::{BTreeMap, BTreeSet};

/// A game's own discovery: one mark, a few placements, answered from its own rows. Enough to run the scene
/// assertions, which is the point: the client code did not change.
pub struct OwnDiscovery {
    marks: BTreeSet<String>,
    labels: BTreeMap<RecordRef, Vec<(SymbolKind, String)>>,
}

impl OwnDiscovery {
    pub fn scene() -> OwnDiscovery {
        let marks: BTreeSet<String> = ["coast:net_repair", "coast:oak", "coast:waterfront"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        let m = |id: &str| (SymbolKind::Mark, id.to_owned());
        let labels = [
            (
                ("art", "asset", "bench7"),
                vec![m("coast:net_repair"), m("coast:oak")],
            ),
            (("art", "composition", "shed2"), vec![m("coast:net_repair")]),
            (("audio", "clip", "loop3"), vec![m("coast:net_repair")]),
            (("port", "region", "quay"), vec![m("coast:waterfront")]),
            (
                ("port", "placement", "p1"),
                vec![m("coast:net_repair"), m("coast:waterfront")],
            ),
            (
                ("port", "placement", "p2"),
                vec![m("coast:net_repair"), m("coast:waterfront")],
            ),
            (("inland", "placement", "p1"), vec![m("coast:net_repair")]),
        ];
        let labels = labels
            .into_iter()
            .map(|(k, v)| (RecordRef::new(k.0, k.1, k.2).unwrap(), v))
            .collect();
        OwnDiscovery { marks, labels }
    }
}

impl Discovery for OwnDiscovery {
    fn find(&self, kind: SymbolKind, id: &str) -> Result<Vec<RecordRef>> {
        if kind != SymbolKind::Mark || !self.marks.contains(id) {
            return Err(NexusError::new(
                ErrorCode::UnknownReference,
                "find/symbol: no such endpoint",
            ));
        }
        let mut v: Vec<_> = self
            .labels
            .iter()
            .filter(|(_, l)| l.contains(&(kind, id.to_owned())))
            .map(|(r, _)| r.clone())
            .collect();
        v.sort();
        Ok(v)
    }
    fn labels(&self, reference: &RecordRef) -> Result<Vec<(SymbolKind, String)>> {
        self.labels.get(reference).cloned().ok_or_else(|| {
            NexusError::new(
                ErrorCode::UnknownReference,
                "labels/reference: no such endpoint",
            )
        })
    }
}

#[path = "../../src/contrasts.rs"]
pub mod contrasts;
