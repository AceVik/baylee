//! Éowyn, Fearless Knight: exiles a creature with greater power and protects
//! legendary creatures from its colors for the turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("dcc349e9-399d-4f33-8131-d1801272466a")
}

/// Craw Wurm (6/4, green) is exiled; Hill Giant has power 3, which is not
/// greater. Isamaru is legendary and the Bears are not.
#[test]
fn legends_are_protected_from_the_colors_of_the_exiled_creature() {
    let own = [index::ISAMARU_HOUND_OF_KONDA];
    let theirs = [index::CRAW_WURM, index::HILL_GIANT];
    let hand = [card(), index::GIANT_GROWTH];
    let mut e = kit::game_now(SEED, &own, &theirs, &hand, &[]);
    let wurm = kit::obj(&e, P1, index::CRAW_WURM);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3), (ManaColor::White, 1)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options.as_slice(), &[wurm], "power 3 is not greater than 3");
    kit::aim(&mut e, &[wurm], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Exile);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    let growth = in_hand(&e, P0, index::GIANT_GROWTH).unwrap();
    e.apply(P0, PlayerAction::CastSpell { card: growth })
        .unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is owed, got {:?}", e.pending());
    };
    assert_eq!(
        options.as_slice(),
        &[giant],
        "both legends are protected from green"
    );
}
