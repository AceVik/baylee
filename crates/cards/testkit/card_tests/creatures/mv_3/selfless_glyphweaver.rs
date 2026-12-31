#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn deadly_vanity_spares_one_and_destroys_the_others_together() {
    let card = index::SELFLESS_GLYPHWEAVER;
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &[index::GRAY_OGRE],
        &[index::ZULAPORT_CUTTHROAT, index::ZULAPORT_CUTTHROAT],
        &[card],
        &[],
    );
    let keep = lk::obj(&e, P0, index::GRAY_OGRE);
    lk::float(&mut e, P0, &[(ManaColor::Black, 8), (ManaColor::White, 1)]);
    cast_with_floating(&mut e, P0, card);
    let Pending::ChooseCastMode { options, .. } = e.pending() else {
        panic!("choose a face")
    };
    let slot = options
        .iter()
        .position(|o| matches!(o.kind, CastModeKind::Face(1)))
        .unwrap();
    e.apply(P0, PlayerAction::ChooseMode(slot)).unwrap();
    lk::go_on(&mut e);
    lk::choose(&mut e, &[keep]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, keep), Zone::Battlefield);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (16, 24));
}
