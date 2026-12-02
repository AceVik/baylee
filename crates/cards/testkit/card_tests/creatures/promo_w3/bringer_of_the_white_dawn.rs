//! `cards/creatures/promo_w3/bringer_of_the_white_dawn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn bringer_of_the_white_dawn() -> CardIndex {
    card_index("d6ee95a9-e518-49fd-bc11-02453c3220cd")
}

/// Bringer of the White Dawn ({7}{W}{W} 5/5 Trample Bringer):
/// "You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost."
/// "At the beginning of your upkeep, you may return target artifact card from
/// your graveyard to the battlefield."
#[test]
fn bringer_of_the_white_dawn_casts_for_wubrg_and_reanimates_artifact_in_upkeep() {
    let mut e = lk::game(
        SEED,
        &[index::BONESPLITTER],
        &[],
        &[bringer_of_the_white_dawn(), vindicate()],
        &[],
    );
    let split = lk::obj(&e, lk::P0, index::BONESPLITTER);

    // Cast Bringer via its {W}{U}{B}{R}{G} alternative cost.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
            (ManaColor::Red, 1),
            (ManaColor::Green, 1),
        ],
    );
    cast_with_floating(&mut e, lk::P0, bringer_of_the_white_dawn());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Alternative(0));
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    let bringer = lk::obj(&e, lk::P0, bringer_of_the_white_dawn());
    assert_eq!(pt(&e, bringer), (5, 5));
    assert!(keywords(&e, bringer).contains(KeywordSet::TRAMPLE));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    // Put Bonesplitter into P0's graveyard, then advance to P0's next upkeep.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Black, 1)],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[split], &[]);
    assert_eq!(lk::zone_of(&e, split), Zone::Graveyard);

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[split], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(
        lk::zone_of(&e, split),
        Zone::Battlefield,
        "upkeep trigger returned Bonesplitter from graveyard to battlefield"
    );
}
