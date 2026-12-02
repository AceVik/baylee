//! `crates/cards/sets/2004/src/chk/kami_of_the_palace_fields.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kami_of_the_palace_fields() -> CardIndex {
    card_index("e8d44867-9519-41f2-aa0f-4079444aeef9")
}

/// Kami of the Palace Fields ({5}{W} 3/2 Spirit):
/// "Flying, first strike. Soulshift 5 (When this creature dies, you may return
/// target Spirit card with mana value 5 or less from your graveyard to your
/// hand.)"
#[test]
fn kami_of_the_palace_fields_has_flying_first_strike_and_soulshift_5() {
    let mut e = lk::game(
        SEED,
        &[kami_of_the_palace_fields()],
        &[index::GRIZZLY_BEARS, index::WIND_DRAKE],
        &[
            index::LIGHTNING_BOLT,
            kami_of_the_palace_fields(),
            index::HUNDRED_TALON_KAMI,
        ],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, kami_of_the_palace_fields());
    let mv6_spirit = hand_to_graveyard(&mut e, lk::P0, kami_of_the_palace_fields());
    let mv5_spirit = hand_to_graveyard(&mut e, lk::P0, index::HUNDRED_TALON_KAMI);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let drake = lk::obj(&e, lk::P1, index::WIND_DRAKE);

    // Ground Bears cannot block; flying 2/2 Wind Drake dies to First Strike before dealing damage.
    let offer = lk::attack(&mut e, &[kami]);
    assert!(!lk::may_block(&offer, bears, kami));
    assert!(lk::may_block(&offer, drake, kami));
    lk::block(&mut e, &[(drake, kami)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, drake), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, kami), Zone::Battlefield);
    assert_eq!(
        lk::damage_on(&e, kami),
        0,
        "first strike prevents combat damage"
    );

    // Kill Kami -> Soulshift 5 offers MV 5 Spirit, excludes MV 6 Spirit.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::announce(&mut e, lk::P0, index::LIGHTNING_BOLT, 0, 0, &[kami], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&mv5_spirit));
    assert!(!options.contains(&mv6_spirit), "MV 6 exceeds Soulshift 5");
    lk::aim(&mut e, &[mv5_spirit], &[]);

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, mv5_spirit), Zone::Hand);
}
