//! A recorded observation set and its hash. Replay feeds the recorded answers back with no live lookups and
//! must produce the same hash; a different set is the first divergence.
use crate::eligibility::Observation;
use nexus::{json, RecordRef, SymbolKind, Value};

pub fn hash_of(observations: &[Observation]) -> String {
    let rows: Vec<Value> = observations
        .iter()
        .map(|o| {
            Value::map([
                ("kind", o.kind.as_str().into()),
                ("mark", o.mark.as_str().into()),
                ("region", o.region.as_str().into()),
                ("reference", o.reference.to_value()),
            ])
        })
        .collect();
    json::hash(&Value::List(rows))
}

/// What a session records: the catalog pin, the world's permissions, and what was permitted.
#[derive(Clone, Debug)]
pub struct Record {
    pub catalog_hash: String,
    pub kind: SymbolKind,
    pub mark: String,
    pub candidates: Vec<RecordRef>,
    pub open: Vec<(String, bool)>,
    pub observations: Vec<Observation>,
    pub observation_hash: String,
}

impl Record {
    pub fn new(
        catalog_hash: &str,
        world: &crate::world::World,
        kind: SymbolKind,
        mark: &str,
        candidates: Vec<RecordRef>,
        observations: Vec<Observation>,
    ) -> Record {
        let open = world
            .all_regions()
            .into_iter()
            .map(|(n, s)| (n, s.open))
            .collect();
        let observation_hash = hash_of(&observations);
        Record {
            kind,
            mark: mark.into(),
            candidates,
            catalog_hash: catalog_hash.to_owned(),
            open,
            observations,
            observation_hash,
        }
    }

    /// Replay with no live dispatch: compare the recorded answers against a fresh computation.
    /// Returns the first divergent index, if any, and both hashes.
    pub fn replay(
        &self,
        fresh: &[Observation],
    ) -> std::result::Result<String, (usize, String, String)> {
        let fresh_hash = hash_of(fresh);
        if fresh == self.observations && fresh_hash == self.observation_hash {
            return Ok(fresh_hash);
        }
        let at = fresh
            .iter()
            .zip(&self.observations)
            .position(|(a, b)| a != b)
            .unwrap_or(fresh.len().min(self.observations.len()));
        Err((at, self.observation_hash.clone(), fresh_hash))
    }
}
