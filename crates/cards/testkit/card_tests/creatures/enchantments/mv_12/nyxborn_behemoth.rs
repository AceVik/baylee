//! `cards/creatures/enchantments/mv_12/nyxborn_behemoth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn nyxborn_behemoth() -> CardIndex {
    card_index("58e20ca7-5fe3-49ff-bee0-0388722e3cab")
}

/// "This spell costs {X} less to cast, where X is the total mana value of
/// noncreature enchantments you control." Ours: Glorious Anthem (3); Nyx-
/// Fleece Ram (2) is an enchantment creature, and their Glorious Anthem is
/// not ours. {10}{G}{G} - 3 = {7}{G}{G}.
#[test]
fn nyxborn_behemoth_costs_less_by_the_mana_value_of_your_noncreature_enchantments() {
    let mut e = lk::game(
        SEED,
        &[index::GLORIOUS_ANTHEM, index::NYX_FLEECE_RAM],
        &[index::GLORIOUS_ANTHEM],
        &[nyxborn_behemoth()],
        &[],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 8)],
    );
    assert!(
        !lk::castable(&e, lk::P0, nyxborn_behemoth()),
        "the reduction pays generic mana only, never the second {{G}}"
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    assert!(lk::castable(&e, lk::P0, nyxborn_behemoth()));
    cast_with_floating(&mut e, lk::P0, nyxborn_behemoth());
    lk::settle(&mut e);
    let behemoth = lk::obj(&e, lk::P0, nyxborn_behemoth());
    assert_eq!(
        lk::pool_total(&e, lk::P0),
        1,
        "{{7}}{{G}}{{G}} left one of the eight colorless: only the Anthem counted"
    );
    assert!(keywords(&e, behemoth).contains(KeywordSet::TRAMPLE));
}

/// "{1}{G}, Sacrifice another enchantment: This creature gains
/// indestructible until end of turn." Their enchantment and the Behemoth
/// itself are not offered, and with no other enchantment of ours the
/// ability is not either.
#[test]
fn nyxborn_behemoth_sacrifices_another_enchantment_for_indestructible() {
    let mut e = lk::game(
        SEED,
        &[nyxborn_behemoth(), index::GLORIOUS_ANTHEM],
        &[index::GLORIOUS_ANTHEM],
        &[],
        &[],
    );
    let behemoth = lk::obj(&e, lk::P0, nyxborn_behemoth());
    let anthem = lk::obj(&e, lk::P0, index::GLORIOUS_ANTHEM);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, nyxborn_behemoth(), 1);
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!(
            "the enchantment to sacrifice is chosen, got {:?}",
            e.pending()
        )
    };
    assert_eq!(options, vec![anthem], "another enchantment of ours");
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![anthem],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert!(keywords(&e, behemoth).contains(KeywordSet::INDESTRUCTIBLE));
    assert!(in_graveyard(&e, lk::P0, index::GLORIOUS_ANTHEM).is_some());
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "{{1}}{{G}}");

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    assert!(
        !lk::offered(&e, nyxborn_behemoth(), lk::P0, 1),
        "no other enchantment of ours is left"
    );

    reach_their_main_phase(&mut e, lk::P1);
    assert!(
        !keywords(&e, behemoth).contains(KeywordSet::INDESTRUCTIBLE),
        "until end of turn"
    );
}
