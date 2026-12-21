//! A composed host session. It mounts an immutable catalog by pin, asks its own world for eligibility, and
//! passes only permitted observations to a consumer. Restore under a different pin is refused before dispatch.
use crate::eligibility::{permitted, Observation};
use crate::replay::Record;
use crate::world::World;
use nexus::{association::Discovery, ErrorCode, NexusError, Result, SymbolKind};

/// A session bound to one immutable catalog generation. The catalog is mounted read-only: the host holds a
/// `Discovery` it cannot write through.
pub struct PinnedSession<'a> {
    pub catalog_hash: String,
    discovery: &'a dyn Discovery,
    pub world: World,
    records: Vec<Record>,
}

impl<'a> PinnedSession<'a> {
    /// Mounts a catalog view against an expected pin. A mismatch is refused here, before anything is asked.
    pub fn mount(
        discovery: &'a dyn Discovery,
        catalog_hash: &str,
        expected_pin: &str,
        world: World,
    ) -> Result<Self> {
        if catalog_hash != expected_pin {
            let (mounted, pinned): (&str, &str) = (catalog_hash, expected_pin);
            return Err(NexusError::new(
                ErrorCode::IncompatibleVersion,
                format!("catalog pin mismatch: mounted {mounted}, session pinned {pinned}"),
            )
            .with_details(nexus::Value::map([
                ("mounted", mounted.into()),
                ("pinned", pinned.into()),
            ])));
        }
        Ok(PinnedSession {
            catalog_hash: catalog_hash.to_owned(),
            discovery,
            world,
            records: vec![],
        })
    }

    /// The host answers a consumer's request: catalog candidates, filtered by the world's present permission.
    /// The catalog is read live; nothing about eligibility is cached in it.
    pub fn observe(&mut self, kind: SymbolKind, mark: &str) -> Result<Vec<Observation>> {
        let candidates = self.discovery.find(kind, mark)?;
        let obs = crate::eligibility::filter(&self.world, kind, mark, &candidates);
        self.records.push(Record::new(
            &self.catalog_hash,
            &self.world,
            kind,
            mark,
            candidates,
            obs.clone(),
        ));
        Ok(obs)
    }

    pub fn records(&self) -> &[Record] {
        &self.records
    }

    fn check_pin(&self, record: &Record, expected_pin: &str) -> Result<()> {
        if record.catalog_hash != expected_pin {
            let (recorded, pinned): (&str, &str) = (&record.catalog_hash, expected_pin);
            return Err(NexusError::new(
                ErrorCode::IncompatibleVersion,
                "restore refused: record was made under a different catalog pin",
            )
            .with_details(nexus::Value::map([
                ("record", recorded.into()),
                ("pinned", pinned.into()),
            ])));
        }
        if record.catalog_hash != self.catalog_hash {
            return Err(NexusError::new(
                ErrorCode::IncompatibleVersion,
                "restore refused: the mounted catalog differs from the record",
            ));
        }
        Ok(())
    }

    /// Restore from a record: the pin must match first, and a mismatch is an error with nothing dispatched.
    /// Replay uses the recorded question, candidates and permissions, even for an empty result.
    pub fn restore(&mut self, record: &Record, expected_pin: &str) -> Result<ReplayOutcome> {
        self.check_pin(record, expected_pin)?;
        let mut restored = self.world.clone();
        for (region, open) in &record.open {
            restored.set_open(region, *open, "recorded permission");
        }
        let fresh =
            crate::eligibility::filter(&restored, record.kind, &record.mark, &record.candidates);
        let result = Self::compare(record, &fresh);
        if matches!(result, ReplayOutcome::Identical(_)) {
            self.world = restored;
        }
        Ok(result)
    }

    /// Reconcile a record against the world as it stands now, without touching it (NEXUS I-13: a result whose
    /// outcome is uncertain is checked, not re-executed). The catalog is asked live; the world is not restored.
    /// The first observation that differs from the record is the divergence.
    pub fn verify_against_live(
        &self,
        record: &Record,
        expected_pin: &str,
    ) -> Result<ReplayOutcome> {
        self.check_pin(record, expected_pin)?;

        let live = permitted(self.discovery, &self.world, record.kind, &record.mark)?;
        Ok(Self::compare(record, &live))
    }

    fn compare(record: &Record, fresh: &[Observation]) -> ReplayOutcome {
        match record.replay(fresh) {
            Ok(h) => ReplayOutcome::Identical(h),
            Err((at, recorded, live)) => ReplayOutcome::Diverged { at, recorded, live },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayOutcome {
    Identical(String),
    Diverged {
        at: usize,
        recorded: String,
        live: String,
    },
}
