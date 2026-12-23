//! Sarpadian Empires, Vol. VII: it makes the one kind of token chosen as it
//! entered.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f71d55f5-f220-4cb0-9468-b8d339ab8535")
}

/// "As this artifact enters, choose white Citizen, blue Camarid, black
/// Thrull, red Goblin, or green Saproling. {3}, {T}: Create a 1/1 creature
/// token of the chosen color and type."
#[test]
fn it_makes_the_kind_chosen_as_it_entered() {
    use baylee_core::generated::subtypes::creature::{CAMARID, CITIZEN, GOBLIN, SAPROLING, THRULL};
    for (at, kind) in [CITIZEN, CAMARID, THRULL, GOBLIN, SAPROLING]
        .into_iter()
        .enumerate()
    {
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
        kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
        cast_with_floating(&mut e, P0, card());
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        e.apply(P0, PlayerAction::ChooseMode(at)).unwrap();
        kit::settle(&mut e);
        kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
        kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
        let tokens = tokens_of(&e, P0);
        assert_eq!(tokens.len(), 1);
        assert_eq!(pt(&e, tokens[0]), (1, 1));
        let token = e.state().object(tokens[0]).unwrap().characteristics();
        assert!(token.subtypes.contains(kind), "choice {at}");
    }
}
