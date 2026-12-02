//! `cards/1998/src/exo/pandemonium.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pandemonium() -> CardIndex {
    card_index("073551ca-2e84-4d49-8484-9890718cc483")
}

fn resolve_pandemonium(
    engine: &mut Engine<RegistryLookup>,
    controller: PlayerId,
    target_player: PlayerId,
    accept: bool,
) {
    pass_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == controller),
    );
    engine
        .apply(
            controller,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![target_player],
            },
        )
        .unwrap();
    pass_until(engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::MayDo,
                ..
            } if *player == controller
        )
    });
    engine
        .apply(controller, PlayerAction::YesNo(accept))
        .unwrap();
    pass_until(engine, stack_is_empty);
}

/// `Pandemonium` ({3}{R}, Enchantment):
/// Whenever a creature enters (under either player's control), its controller
/// may have it deal damage equal to its power to any target.
#[test]
fn pandemonium_triggers_on_any_players_entering_creature_accept_or_decline() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                pandemonium(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[forest(), forest(), mountain(), mountain(), mountain()])
        .hand(0, &[earth_elemental()])
        .hand(1, &[grizzly_bears(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // P0 casts 4/5 Earth Elemental and accepts -> P1 takes 4 damage.
    cast_from_hand(&mut engine, p0, earth_elemental());
    resolve_pandemonium(&mut engine, p0, p1, true);
    assert_eq!(life_of(&engine, p1), 16);

    // P1 casts 2/2 Grizzly Bears and declines -> P0 stays at 20.
    reach_their_main_phase(&mut engine, p1);
    let forests_p1 = all_on_battlefield(&engine, p1, forest());
    tap_mana_where(&mut engine, p1, |id| forests_p1.contains(&id));
    cast_with_floating(&mut engine, p1, grizzly_bears());
    resolve_pandemonium(&mut engine, p1, p0, false);
    assert_eq!(life_of(&engine, p0), 20);

    // P1 casts 2/2 Gray Ogre and accepts -> P0 takes 2 damage (20 -> 18).
    let mountains_p1 = all_on_battlefield(&engine, p1, mountain());
    tap_mana_where(&mut engine, p1, |id| mountains_p1.contains(&id));
    cast_with_floating(&mut engine, p1, gray_ogre());
    resolve_pandemonium(&mut engine, p1, p0, true);
    assert_eq!(life_of(&engine, p0), 18);
}
