//! Small host choices. Change one input while holding the catalog fixed.
use crate::clients::{mark, short};
use crate::independent::IndependentCatalog;
use nexus::{association::Discovery, RecordRef, Result, SymbolKind};

pub const WATCH: &str = include_str!("../fixtures/watch.json");
pub const DRAFT: &str = include_str!("../fixtures/draft.json");
pub const ARCHIVE: &str = include_str!("../fixtures/archive.json");

#[derive(Debug, PartialEq, Eq)]
pub struct Observation {
    pub possible_sounds: Vec<RecordRef>,
    pub seen_lights: Vec<RecordRef>,
}

// The game reports the evidence that reached this observer. It never supplies
// the hidden sound source. Uncertainty is represented by the remaining candidates.
pub fn observe(d: &dyn Discovery, heard_ring: bool, saw_flash: bool) -> Result<Observation> {
    let evidence = |received: bool, id: &str, kind: &str| -> Result<Vec<RecordRef>> {
        if !received {
            return Ok(vec![]);
        }
        Ok(d.find(SymbolKind::Mark, id)?
            .into_iter()
            .filter(|r| r.namespace == kind)
            .collect())
    };
    Ok(Observation {
        possible_sounds: evidence(heard_ring, "watch:ring", "sound")?,
        seen_lights: evidence(saw_flash, "watch:flash", "lamp")?,
    })
}

// Only the board knows which tile instances have already been taken.
pub fn legal_tiles(d: &dyn Discovery, claimed: &[RecordRef]) -> Result<Vec<RecordRef>> {
    let mut out = Vec::new();
    for tile in d.find(SymbolKind::Mark, "draft:wheel")? {
        if tile.namespace == "tile"
            && !claimed.contains(&tile)
            && d.labels(&tile)?.contains(&mark("draft:river"))
        {
            out.push(tile)
        }
    }
    Ok(out)
}

// Host decisions are evaluated against current inputs, never written into the catalog.
pub fn party_vote(d: &dyn Discovery, pledged: bool) -> Result<Option<RecordRef>> {
    let party = d
        .find(SymbolKind::Mark, "politics:reform")?
        .into_iter()
        .find(|r| r.namespace == "party");
    Ok(party.filter(|_| pledged))
}
pub fn service_site(d: &dyn Discovery, crane_online: bool) -> Result<Option<RecordRef>> {
    let tools = d.find(SymbolKind::Action, "factory:service")?;
    if !crane_online || !tools.contains(&RecordRef::new("plant", "tool", "crane-2")?) {
        return Ok(None);
    }
    let steel = d.find(SymbolKind::Resource, "factory:steel")?;
    Ok(d.find(SymbolKind::Mark, "factory:needs_service")?
        .into_iter()
        .find(|r| r.namespace == "site" && steel.contains(r)))
}

pub fn watch_case(d: &dyn Discovery) -> Result<()> {
    let behind_wall = observe(d, true, false)?;
    let clear = observe(d, true, true)?;
    assert_eq!(
        behind_wall
            .possible_sounds
            .iter()
            .map(short)
            .collect::<Vec<_>>(),
        ["watch sound bell", "watch sound klaxon"]
    );
    assert_eq!(clear.possible_sounds, behind_wall.possible_sounds);
    assert!(behind_wall.seen_lights.is_empty());
    assert_eq!(
        clear.seen_lights,
        [RecordRef::new("watch", "lamp", "east")?]
    );
    assert!(observe(d, false, true)?.possible_sounds.is_empty());
    println!(
        "Watch: a ring leaves two possible sources. Opening the shutter reveals the east lamp."
    );
    Ok(())
}
pub fn draft_case(d: &dyn Discovery) -> Result<()> {
    let bridge = RecordRef::new("draft", "tile", "bridge")?;
    let mill = RecordRef::new("draft", "tile", "mill")?;
    assert_eq!(legal_tiles(d, &[])?, [bridge.clone(), mill.clone()]);
    assert_eq!(
        legal_tiles(d, std::slice::from_ref(&bridge))?,
        [mill.clone()]
    );
    assert!(legal_tiles(d, &[bridge, mill])?.is_empty());
    println!("Draft: bridge and mill qualify. Taking the bridge leaves the mill. Then the supply is empty.");
    Ok(())
}

pub fn archive_case(curator: &dyn Discovery, visitor: &dyn Discovery) -> Result<()> {
    let note = RecordRef::new("archive", "letter", "sealed")?;
    let topic = "archive:appeal";
    assert!(curator.labels(&note)?.contains(&mark(topic)));
    // A public object can have a private association. It remains addressable.
    assert!(visitor.labels(&note)?.is_empty());
    assert!(curator.find(SymbolKind::Mark, topic)?.contains(&note));
    assert_eq!(
        visitor
            .find(SymbolKind::Mark, topic)?
            .iter()
            .map(short)
            .collect::<Vec<_>>(),
        ["archive letter hearing", "archive portrait founder"]
    );
    println!("Archive: visitors see the letter in the inventory. Only the curator sees its link to the appeal.");
    Ok(())
}
pub fn institutions(party: &dyn Discovery, factory: &dyn Discovery) -> Result<()> {
    assert_eq!(party_vote(party, false)?, None);
    assert_eq!(
        party_vote(party, true)?,
        Some(RecordRef::new("gov", "party", "harbour")?)
    );
    assert_eq!(service_site(factory, false)?, None);
    assert_eq!(
        service_site(factory, true)?,
        Some(RecordRef::new("plant", "site", "north-mill")?)
    );
    println!(
        "Institutions: a party must pledge its vote. The mill needs an available service crane."
    );
    Ok(())
}

pub fn independent_cases() -> Result<()> {
    watch_case(&IndependentCatalog::parse(WATCH)?)?;
    draft_case(&IndependentCatalog::parse(DRAFT)?)?;
    let archive = IndependentCatalog::parse(ARCHIVE)?;
    archive_case(&archive, &archive.public())?;
    institutions(
        &IndependentCatalog::parse(include_str!("../fixtures/politics.json"))?,
        &IndependentCatalog::parse(include_str!("../fixtures/factory.json"))?,
    )
}
