//! `cards/instants/promo_w2b/mystical_teachings.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn mystical_teachings() -> CardIndex {
    card_index("81d72511-88b4-45ec-a5a9-e722caf55577")
}

#[test]
fn mystical_teachings_finds_flash_creature_or_instant_only_and_flashbacks() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            mystical_teachings(),
            index::BENALISH_KNIGHT,
            shock(),
            grizzly_bears(),
        ],
        &[],
    );
    let teach_id = in_hand(&engine, lk::P0, mystical_teachings()).unwrap();
    let lib = kit::replace_library(
        &mut engine,
        lk::P0,
        &[index::BENALISH_KNIGHT, shock(), grizzly_bears()],
    );
    let (knight_id, shock_id, bears_id) = (lib[0], lib[1], lib[2]);

    // First cast: finds Flash creature Benalish Knight; non-Flash Grizzly Bears excluded.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut engine, lk::P0, mystical_teachings());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&knight_id) && options.contains(&shock_id));
    assert!(!options.contains(&bears_id));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![knight_id],
            },
        )
        .unwrap();
    lk::settle(&mut engine);
    assert!(in_hand(&engine, lk::P0, index::BENALISH_KNIGHT).is_some());
    assert_eq!(kit::zone_of(&engine, teach_id), Zone::Graveyard);

    // Flashback {5}{B} finds Shock and exiles Mystical Teachings.
    lk::float(
        &mut engine,
        lk::P0,
        &[(ManaColor::Colorless, 5), (ManaColor::Black, 1)],
    );
    engine
        .apply(lk::P0, PlayerAction::CastSpell { card: teach_id })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine
            .apply(lk::P0, PlayerAction::ChooseMode(slot))
            .unwrap();
    }
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![shock_id],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert!(in_hand(&engine, lk::P0, shock()).is_some());
    assert_eq!(kit::zone_of(&engine, teach_id), Zone::Exile);
}
