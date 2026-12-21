//! The host's own facts. Whether a place is open, who may work, and what a thing is for are the world's to
//! say, and the catalog is never asked. This is the "external world provider" of the plan: a few rows a game
//! would hold itself, exposed only through the questions the host asks.
use std::collections::BTreeMap;

/// What the world knows about a region. The catalog knows the region carries `coast:waterfront`; only this does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegionState {
    pub open: bool,
    pub reason: String,
}

#[derive(Clone, Debug, Default)]
pub struct World {
    regions: BTreeMap<String, RegionState>,
    /// Which placements are bound to which region. That binding is the host's, not an association.
    placement_region: BTreeMap<(String, String, String), String>,
}

impl World {
    pub fn coast() -> World {
        let mut w = World::default();
        w.regions.insert(
            "port:quay".into(),
            RegionState {
                open: true,
                reason: "open".into(),
            },
        );
        w.regions.insert(
            "inland:yard".into(),
            RegionState {
                open: true,
                reason: "open".into(),
            },
        );
        for p in ["p1", "p2"] {
            w.placement_region.insert(
                ("port".into(), "placement".into(), p.into()),
                "port:quay".into(),
            );
        }
        w.placement_region.insert(
            ("inland".into(), "placement".into(), "p1".into()),
            "inland:yard".into(),
        );
        w
    }

    /// The host changes a permission. Nothing else changes: associations stay byte-identical.
    pub fn set_open(&mut self, region: &str, open: bool, reason: &str) {
        self.regions
            .entry(region.to_owned())
            .or_insert(RegionState {
                open,
                reason: reason.into(),
            })
            .reason = reason.into();
        self.regions.get_mut(region).unwrap().open = open;
    }

    pub fn region_of(&self, r: &nexus::RecordRef) -> Option<&str> {
        self.placement_region
            .get(&(
                r.instance_id.clone(),
                r.namespace.clone(),
                r.local_id.clone(),
            ))
            .map(String::as_str)
    }

    pub fn region(&self, name: &str) -> Option<&RegionState> {
        self.regions.get(name)
    }

    /// Every region and whether it is open, in name order: the recorded part of the world a replay depends on.
    pub fn all_regions(&self) -> Vec<(String, RegionState)> {
        self.regions
            .iter()
            .map(|(n, s)| (n.clone(), s.clone()))
            .collect()
    }

    /// The host's current answer for one placement: permitted, or refused with a reason. A reference with no
    /// region binding is refused; the world does not guess.
    pub fn eligibility(&self, r: &nexus::RecordRef) -> Result<&RegionState, String> {
        let region = self
            .region_of(r)
            .ok_or_else(|| format!("{} is in no region the world knows", r))?;
        self.regions
            .get(region)
            .ok_or_else(|| format!("region {region} is unknown"))
    }
}
