//! `crates/cards/sets/2006/src/gpt/izzet_guildmage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn izzet_guildmage() -> CardIndex {
    card_index("34778e85-cd02-40c8-855c-4f4529aa458b")
}

/// Izzet Guildmage ({U/R}{U/R} 2/2 Human Wizard):
/// "{2}{U}: Copy target instant spell you control with mana value 2 or less.
/// You may choose new targets for the copy."
/// "{2}{R}: Copy target sorcery spell you control with mana value 2 or less.
/// You may choose new targets for the copy."
#[test]
fn izzet_guildmage_copies_instant_with_retargeting_and_filters_sorcery_mv() {
    let mut e = lk::game(
        SEED,
        &[izzet_guildmage()],
        &[index::GRIZZLY_BEARS],
        &[
            index::LIGHTNING_BOLT,
            index::DIVINATION,
            index::NIGHT_S_WHISPER,
        ],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // Ability 0: copy MV 1 instant Lightning Bolt and redirect copy to Grizzly Bears.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    lk::announce(&mut e, lk::P0, index::LIGHTNING_BOLT, 0, 0, &[], &[lk::P1]);
    let bolt = e.state().zones.list(ZoneLocation::Stack)[0];

    activate(&mut e, lk::P0, izzet_guildmage(), 0);
    lk::aim(&mut e, &[bolt], &[]);
    // Resolve ability 0 -> retarget prompt for copy -> choose Grizzly Bears.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard, "copy killed Bears");
    assert_eq!(lk::life(&e, lk::P1), 17, "original Bolt hit P1 for 3");

    // MV 3 sorcery Divination is NOT a legal target for ability 1 (MV <= 2).
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 4),
        ],
    );
    cast_with_floating(&mut e, lk::P0, index::DIVINATION);
    assert!(
        !lk::offered(&e, izzet_guildmage(), lk::P0, 1),
        "MV 3 Divination exceeds MV 2 limit"
    );
    lk::settle(&mut e);

    // Ability 1: copy MV 2 sorcery Night's Whisper -> draws 4 total and loses 4 life.
    let hand_before = hand_size(&e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, index::NIGHT_S_WHISPER);
    let whisper = e.state().zones.list(ZoneLocation::Stack)[0];
    lk::use_ability(&mut e, lk::P0, izzet_guildmage(), 1, &[whisper], &[]);

    assert_eq!(hand_size(&e, lk::P0), hand_before - 1 + 4);
    assert_eq!(lk::life(&e, lk::P0), 16);
}
