//! `cards/creatures/promo_w4/isao_enlightened_bushi.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn isao_enlightened_bushi() -> CardIndex {
    card_index("15ec1bfc-b0a0-4058-87bb-8dbaf17b7f3b")
}

/// Isao, Enlightened Bushi ({2}{G} 2/1 Legendary Human Samurai):
/// "This spell can't be countered."
/// "Bushido 2"
/// "{2}: Regenerate target Samurai."
#[test]
fn isao_cannot_be_countered_by_counterspell() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[isao_enlightened_bushi()],
        &[counterspell()],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e, lk::P0, isao_enlightened_bushi());
    let spell_id = on_stack(&e, lk::P0, isao_enlightened_bushi()).expect("Isao on stack");

    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut e, lk::P1, counterspell(), &[spell_id], &[]);

    let isao = lk::obj(&e, lk::P0, isao_enlightened_bushi());
    assert_eq!(pt(&e, isao), (2, 1));
    assert!(keywords(&e, isao).contains(KeywordSet::UNCOUNTERABLE));
}

#[test]
fn isao_has_bushido_2_and_regenerates_target_samurai_only() {
    let mut e = lk::game(
        SEED,
        &[isao_enlightened_bushi(), grizzly_bears()],
        &[grizzly_bears()],
        &[vindicate()],
        &[],
    );
    let isao = lk::obj(&e, lk::P0, isao_enlightened_bushi());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    // Ability 1 ({2}): targets Samurai only, regenerates Isao against Vindicate.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, isao_enlightened_bushi(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Samurai target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&isao));
    assert!(
        !options.contains(&my_bear),
        "non-Samurai is not a legal target"
    );
    lk::aim(&mut e, &[isao], &[]);
    lk::settle(&mut e);

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 1),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[isao], &[]);
    assert_eq!(lk::zone_of(&e, isao), Zone::Battlefield);
    assert!(lk::tapped(&e, isao));

    // Next turn, Bushido 2 makes 2/1 Isao a 4/3 when blocked by 2/2 Grizzly Bears.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _offer = lk::attack(&mut e, &[isao]);
    lk::block(&mut e, &[(opp_bear, isao)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, isao), Zone::Battlefield);
    assert_eq!(pt(&e, isao), (4, 3));
}
