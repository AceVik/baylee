//! `crates/cards/sets/2005/src/rav/ordruun_commando.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn ordruun_commando() -> CardIndex {
    card_index("f44a8a72-2c51-429e-8447-7bd8155b6f72")
}

/// Ordruun Commando ({3}{R} 4/1 Minotaur Soldier):
/// "{W}: Prevent the next 1 damage that would be dealt to this creature this
/// turn."
#[test]
fn ordruun_commando_stacks_prevention_shields_to_survive_damage() {
    let mut e = lk::game(
        SEED,
        &[ordruun_commando(), index::PRODIGAL_SORCERER],
        &[],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let commando = lk::obj(&e, lk::P0, ordruun_commando());

    // Prevent 1 damage -> survives 1-damage ping from Prodigal Sorcerer.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 4), (ManaColor::Red, 1)],
    );
    lk::use_ability(&mut e, lk::P0, ordruun_commando(), 0, &[], &[]);
    lk::use_ability(
        &mut e,
        lk::P0,
        index::PRODIGAL_SORCERER,
        0,
        &[commando],
        &[],
    );
    assert_eq!(lk::zone_of(&e, commando), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, commando), 0);

    // Stack three shields ({W}{W}{W}) -> survives 3-damage Lightning Bolt.
    for _ in 0..3 {
        lk::use_ability(&mut e, lk::P0, ordruun_commando(), 0, &[], &[]);
    }
    cast_with_floating(&mut e, lk::P0, index::LIGHTNING_BOLT);
    lk::aim(&mut e, &[commando], &[]);
    loop {
        pass_until(&mut e, |eng| {
            stack_is_empty(eng) || matches!(eng.pending(), Pending::ChooseDamageEffect { .. })
        });
        if let Pending::ChooseDamageEffect {
            player,
            choice,
            options,
            ..
        } = e.pending().clone()
        {
            let effect = options[0].id;
            e.apply(player, PlayerAction::ChooseDamageEffect { choice, effect })
                .unwrap();
        } else {
            break;
        }
    }
    assert_eq!(lk::zone_of(&e, commando), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, commando), 0);
}
