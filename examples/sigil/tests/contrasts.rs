use blackaxiom_sigil_examples::{contrasts::*, IndependentCatalog};
use sigil::{Catalog, Discovery, RecordRef, SymbolKind};

#[test]
fn same_decisions_with_either_provider() {
    independent_cases().unwrap();
    blackaxiom_sigil_examples::sigil_cases().unwrap();
}

#[test]
fn public_file_keeps_the_letter_but_omits_the_private_edge() {
    let c = Catalog::parse(ARCHIVE).unwrap();
    let public = c.public().unwrap().canonical();
    assert!(!public.contains("archive:curator"));
    let independent = IndependentCatalog::parse(&public).unwrap();
    archive_case(&c, &independent).unwrap();
    assert!(independent
        .labels(&RecordRef::new("archive", "letter", "sealed").unwrap())
        .unwrap()
        .is_empty());
}

#[test]
fn changing_the_board_leaves_the_catalog_unchanged() {
    let c = Catalog::parse(DRAFT).unwrap();
    let initial = c.hash();
    let card = RecordRef::new("draft", "card", "waterworks").unwrap();
    assert!(c
        .find(SymbolKind::Mark, "draft:wheel")
        .unwrap()
        .contains(&card));
    assert_eq!(legal_tiles(&c, &[card]).unwrap().len(), 2);
    draft_case(&c).unwrap();
    assert_eq!(initial, c.hash());
}
