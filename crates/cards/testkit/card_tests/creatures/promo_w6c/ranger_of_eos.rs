//! `cards/sets/2008/src/ala/ranger_of_eos.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::event::Cause;

fn ranger_of_eos() -> CardIndex {
    card_index("b9c8b929-f3ee-457f-9cbc-9de18eb69dc5")
}

#[test]
fn ranger_of_eos_searches_up_to_two_mana_value_one_or_less_creatures() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[
            ranger_of_eos(),
            llanowar_elves(),
            index::ORNITHOPTER,
            grizzly_bears(),
        ],
        &[],
    );
    let elf = in_hand(&e, lk::P0, llanowar_elves()).unwrap();
    let thopter = in_hand(&e, lk::P0, index::ORNITHOPTER).unwrap();
    let bear = in_hand(&e, lk::P0, grizzly_bears()).unwrap();
    {
        let st = e.dev_state_mut(lk::P0).unwrap();
        for card in [elf, thopter, bear] {
            st.move_object(
                card,
                ZoneLocation::Library(lk::P0),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
        }
    }
    e.refresh_offer();

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 4)]);
    cast_with_floating(&mut e, lk::P0, ranger_of_eos());
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (0, 2));
    assert!(options.contains(&elf) && options.contains(&thopter));
    assert!(!options.contains(&bear), "MV 2 excluded");

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![elf, thopter],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_hand(&e, lk::P0, llanowar_elves()).is_some());
    assert!(in_hand(&e, lk::P0, index::ORNITHOPTER).is_some());
    assert!(in_hand(&e, lk::P0, grizzly_bears()).is_none());
}
