use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

#[test]
fn locks_opponents_spells_and_permanents_only_on_its_controllers_turn() {
    let card = card_index("c749f23c-40c0-4159-b84c-a70cbb062c14");
    let mut e = kit::game_now(
        SEED,
        &[sol_ring()],
        &[sol_ring(), forest(), llanowar_elves()],
        &[card],
        &[lightning_bolt()],
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, card);
    kit::settle(&mut e);
    assert!(kit::offered(&e, sol_ring(), P0, 0));
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Priority { player: P1, .. })
    });
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    assert!(!kit::castable(&e, P1, lightning_bolt()));
    assert!(!kit::offered(&e, sol_ring(), P1, 0));
    assert!(!kit::offered(&e, llanowar_elves(), P1, 0));
    assert!(!priority_offer(&e).mana_abilities.is_empty());
    reach_their_main_phase(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    assert!(kit::castable(&e, P1, lightning_bolt()));
    assert!(kit::offered(&e, sol_ring(), P1, 0));
    assert!(kit::offered(&e, llanowar_elves(), P1, 0));
}

#[test]
fn the_lock_follows_the_activator_even_on_another_players_permanent() {
    let card = card_index("c749f23c-40c0-4159-b84c-a70cbb062c14");
    let ogre = card_index("e81fe764-8b26-40b3-8e17-741ab5e231b4");
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = kit::game_at(revision, SEED, &[card, ogre], &[ogre], &[], &[silence()]);
        let ours = kit::obj(&e, P0, ogre);
        let theirs = kit::obj(&e, P1, ogre);
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        assert!(priority_offer(&e).abilities.contains(&(theirs, 0)));
        e.apply(
            P0,
            PlayerAction::ActivateAbility {
                source: theirs,
                ability_index: 0,
            },
        )
        .unwrap();
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::Priority { player: P1, .. })
        });
        kit::float(&mut e, P1, &[(ManaColor::White, 1)]);
        assert_eq!(kit::castable(&e, P1, silence()), revision == 5);
        assert_eq!(
            priority_offer(&e).abilities.contains(&(ours, 0)),
            revision == 5
        );
        assert_eq!(
            e.apply(
                P1,
                PlayerAction::ActivateAbility {
                    source: ours,
                    ability_index: 0
                }
            )
            .is_ok(),
            revision == 5
        );
    }
}
