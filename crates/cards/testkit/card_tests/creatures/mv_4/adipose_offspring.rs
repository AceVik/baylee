//! Adipose Offspring, played: one little Alien, or as many as the emerged-from creature was tough.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("1e21e57e-3bc9-41a8-9746-57b583a5ad63")
}

#[test]
fn it_makes_one_alien_or_as_many_as_the_sacrificed_toughness() {
    let mut e = kit::game_now(SEED, &[craw_wurm()], &[], &[card(), card()], &[]);
    let wurm = kit::obj(&e, P0, craw_wurm());
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    cast_front_face(&mut e, P0, card());
    kit::settle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 1);
    // {5}{W} less the Wurm's mana value of six leaves {W}.
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    let id = in_hand(&e, P0, card()).unwrap();
    e.apply(P0, PlayerAction::CastSpell { card: id }).unwrap();
    for _ in 0..4 {
        match e.pending().clone() {
            Pending::ChooseCards { .. } => kit::choose(&mut e, &[wurm]),
            Pending::ChooseCastMode {
                player, options, ..
            } => {
                let mode = usize::try_from(options.last().unwrap().index).unwrap();
                e.apply(player, PlayerAction::ChooseMode(mode)).unwrap();
            }
            _ => break,
        }
    }
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Graveyard);
    let aliens = tokens_of(&e, P0);
    assert_eq!(aliens.len(), 1 + 4, "Craw Wurm's toughness is four");
    assert!(aliens.iter().all(|id| pt(&e, *id) == (2, 2)));
}
