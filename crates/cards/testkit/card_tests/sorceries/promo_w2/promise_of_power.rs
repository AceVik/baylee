//! `Promise of Power` (`MRD`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{color::Color, generated::subtypes};

fn promise_of_power() -> CardIndex {
    card_index("fde459b2-f45f-40d2-b328-58f65440f494")
}

/// `Promise of Power` offers mode 0 (draw 5, lose 5 life), mode 1 (create an
/// X/X black flying Demon sized to hand size), and Entwine `{4}` (runs mode 0
/// first so the newly drawn 5 cards enlarge the Demon created by mode 1).
#[test]
fn promise_of_power_runs_each_mode_and_entwine_sizes_demon_after_drawing() {
    let p0 = PlayerId::new(0);

    // Mode 0: draw 5, lose 5 life, no token.
    let mut draw_mode = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(); 5])
        .hand(0, &[promise_of_power()])
        .start();
    keep_mulligans(&mut draw_mode);
    reach_main_phase(&mut draw_mode, p0);

    let lib_before = library_size(&draw_mode, p0);
    cast_from_hand(&mut draw_mode, p0, promise_of_power());
    let slot0 = choose_cast_kind(&draw_mode, CastModeKind::Mode(0));
    draw_mode
        .apply(p0, PlayerAction::ChooseMode(slot0))
        .unwrap();
    pass_until(&mut draw_mode, |e| at_rest(e, p0));

    assert_eq!(life_of(&draw_mode, p0), 15);
    assert_eq!(library_size(&draw_mode, p0), lib_before - 5);
    assert!(tokens_of(&draw_mode, p0).is_empty());

    // Mode 1: 2 other cards in hand -> 2/2 black Demon with flying, life unchanged.
    let mut demon_mode = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(); 5])
        .hand(0, &[promise_of_power(), plains(), island()])
        .start();
    keep_mulligans(&mut demon_mode);
    reach_main_phase(&mut demon_mode, p0);

    cast_from_hand(&mut demon_mode, p0, promise_of_power());
    let slot1 = choose_cast_kind(&demon_mode, CastModeKind::Mode(1));
    demon_mode
        .apply(p0, PlayerAction::ChooseMode(slot1))
        .unwrap();
    pass_until(&mut demon_mode, |e| at_rest(e, p0));

    assert_eq!(life_of(&demon_mode, p0), 20);
    let demons = tokens_of(&demon_mode, p0);
    assert_eq!(demons.len(), 1);
    let demon = demon_mode.state().object(demons[0]).unwrap();
    assert_eq!(pt(&demon_mode, demons[0]), (2, 2));
    assert!(demon.characteristics().colors.contains(Color::Black));
    assert!(
        demon
            .characteristics()
            .subtypes
            .contains(subtypes::creature::DEMON)
    );
    assert!(keywords(&demon_mode, demons[0]).contains(KeywordSet::FLYING));

    // Entwine {4} ({6}{B}{B}{B} total): 1 card in hand + 5 drawn = 6/6 Demon.
    let mut entwined = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(); 9])
        .hand(0, &[promise_of_power(), plains()])
        .start();
    keep_mulligans(&mut entwined);
    reach_main_phase(&mut entwined, p0);

    tap_all_mana(&mut entwined, p0);
    cast_with_floating(&mut entwined, p0, promise_of_power());
    let both = choose_cast_kind(&entwined, CastModeKind::Modes(3));
    entwined.apply(p0, PlayerAction::ChooseMode(both)).unwrap();
    assert_eq!(
        entwined.state().players[0].mana_pool.total(),
        0,
        "spent {{6}}{{B}}{{B}}{{B}}"
    );
    pass_until(&mut entwined, |e| at_rest(e, p0));

    assert_eq!(life_of(&entwined, p0), 15);
    assert_eq!(entwined.state().zones.list(ZoneLocation::Hand(p0)).len(), 6);
    let big_demons = tokens_of(&entwined, p0);
    assert_eq!(big_demons.len(), 1);
    assert_eq!(pt(&entwined, big_demons[0]), (6, 6));
    assert!(keywords(&entwined, big_demons[0]).contains(KeywordSet::FLYING));
}
