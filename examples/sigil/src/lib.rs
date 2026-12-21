//! Pieces a host composes. Nothing here decides anything: the catalog says what carries a name, the world
//! says what is permitted, and the two never stand in for one another.
pub mod clients;
pub mod eligibility;
pub mod host;
pub mod independent;
pub mod replay;
pub mod world;

pub use eligibility::Observation;
pub use host::{PinnedSession, ReplayOutcome};
pub use independent::IndependentCatalog;
pub use world::World;

/// Reads a fixture shipped with this example. Tests and `main` both start from the original bytes.
pub fn fixture(name: &str) -> std::io::Result<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name);
    std::fs::read_to_string(path)
}

pub mod contrasts;

/// Run the same host decisions through the optional catalog implementation.
pub fn sigil_cases() -> nexus::Result<()> {
    use contrasts::*;
    use sigil::Catalog;
    watch_case(&Catalog::parse(WATCH)?)?;
    draft_case(&Catalog::parse(DRAFT)?)?;
    let archive = Catalog::parse(ARCHIVE)?;
    archive_case(&archive, &archive.public()?)?;
    institutions(
        &Catalog::parse(include_str!("../fixtures/politics.json"))?,
        &Catalog::parse(include_str!("../fixtures/factory.json"))?,
    )
}
