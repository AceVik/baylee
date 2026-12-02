//! `cards/creatures/promo_w1a/chameleon_spirit.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn chameleon_spirit() -> CardIndex {
    card_index("9ae547df-d280-41fb-81b4-24e52d60c25b")
}

/// Chameleon Spirit ({3}{U} */* Illusion Spirit):
/// "As this creature enters, choose a color.
/// Chameleon Spirit's power and toughness are each equal to the number of
/// permanents of the chosen color your opponents control."
#[test]
fn chameleon_spirit_counts_only_opponents_permanents_of_the_chosen_color() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[grizzly_bears(), llanowar_elves(), gray_ogre(), forest()],
        &[chameleon_spirit(), lightning_bolt()],
        &[],
    );
    let their_elf = lk::obj(&e, lk::P1, llanowar_elves());

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 4), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, chameleon_spirit());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    assert!(matches!(e.pending(), Pending::ChooseColor { player, .. } if *player == lk::P0));
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Green))
        .unwrap();
    lk::settle(&mut e);

    let spirit = lk::obj(&e, lk::P0, chameleon_spirit());
    assert_eq!(
        pt(&e, spirit),
        (2, 2),
        "counts P1's green permanents only (excludes P0's Bears, P1's Ogre, and colorless Forest)"
    );

    // Removing one of P1's green permanents shrinks Chameleon Spirit dynamically.
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[their_elf], &[]);
    assert_eq!(pt(&e, spirit), (1, 1));
}
