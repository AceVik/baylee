//! `cards/creatures/promo_w2a/voice_of_the_woods.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn voice_of_the_woods() -> CardIndex {
    card_index("12da8ba3-ca60-44c8-8627-1b4af2a2c4a3")
}

/// Voice of the Woods ({3}{G}{G} 2/2 Elf):
/// "Tap five untapped Elves you control: Create a 7/7 green Elemental creature
/// token with trample."
#[test]
fn voice_of_the_woods_taps_five_elves_to_create_7_7_trample_elemental() {
    let mut e = lk::game(
        SEED,
        &[
            voice_of_the_woods(),
            llanowar_elves(),
            llanowar_elves(),
            llanowar_elves(),
            grizzly_bears(),
        ],
        &[llanowar_elves()],
        &[llanowar_elves()],
        &[],
    );
    assert!(
        !lk::offered(&e, voice_of_the_woods(), lk::P0, 0),
        "four Elves you control is not enough; Bear and opponent's Elf do not count"
    );

    // Cast a fifth Elf (summoning sick, still legal for a non-{T} TapN cost).
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, lk::P0, llanowar_elves());
    lk::settle(&mut e);

    let voice = lk::obj(&e, lk::P0, voice_of_the_woods());
    let mut elves = all_on_battlefield(&e, lk::P0, llanowar_elves());
    elves.push(voice);
    assert_eq!(elves.len(), 5);
    assert!(lk::offered(&e, voice_of_the_woods(), lk::P0, 0));

    activate(&mut e, lk::P0, voice_of_the_woods(), 0);
    assert!(matches!(
        e.pending(),
        Pending::ChooseCards {
            prompt: ChoicePrompt::CostTap,
            min: 5,
            max: 5,
            ..
        }
    ));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: elves.clone(),
        },
    )
    .unwrap();
    lk::settle(&mut e);

    for elf in elves {
        assert!(lk::tapped(&e, elf));
    }
    let tokens = tokens_of(&e, lk::P0);
    assert_eq!(tokens.len(), 1);
    let token = tokens[0];
    let printed = e.state().object(token).unwrap().token.unwrap();
    assert_eq!(printed.name, "Elemental");
    assert_eq!(pt(&e, token), (7, 7));
    assert!(printed.colors.contains(baylee_core::color::Color::Green));
    assert!(keywords(&e, token).contains(KeywordSet::TRAMPLE));
}
