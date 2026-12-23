//! Drana, the Last Bloodchief — {3}{B}{B} — Legendary Creature — Vampire Cleric (4/4)
//! The one she attacks picks who rises again, and it rises as a Vampire.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3ae3b901-4d36-40e2-b861-26209fa1e823")
}

/// "Whenever Drana attacks, defending player chooses a nonlegendary creature
/// card in your graveyard. You return that card to the battlefield with an
/// additional +1/+1 counter on it. The creature is a Vampire in addition to its
/// other types." The legendary Hound is not among the choices.
#[test]
fn the_defender_picks_the_next_vampire() {
    let (bears, giant, hound) = (
        index::GRIZZLY_BEARS,
        index::HILL_GIANT,
        index::ISAMARU_HOUND_OF_KONDA,
    );
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears, giant, hound], &[]);
    let drana = kit::obj(&e, P0, card());
    let [bears, giant, hound] = [bears, giant, hound].map(|c| kit::into_graveyard(&mut e, P0, c));
    assert!(kit::attackers_offered(&mut e).contains(&drana));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(drana, Defender::Player(P1))],
        },
    )
    .unwrap();
    let mut asked = 0;
    drive(
        &mut e,
        |e| stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::ChooseCards {
                player,
                options,
                min,
                max,
                ..
            } => {
                assert_eq!((*player, *min, *max, options.len()), (P1, 1, 1, 2));
                assert!(!options.contains(&hound));
                asked += 1;
                Some(PlayerAction::ChooseObjects {
                    objects: vec![bears],
                })
            }
            _ => None,
        },
    );
    assert_eq!(asked, 1);
    assert_eq!(kit::zone_of(&e, bears), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(e.state().object(bears).unwrap().controller, P0);
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, bears), (3, 3));
    let types = &e.state().object(bears).unwrap().characteristics().subtypes;
    assert!(types.contains(baylee_core::generated::subtypes::creature::VAMPIRE));
    assert!(types.contains(baylee_core::generated::subtypes::creature::BEAR));
}
