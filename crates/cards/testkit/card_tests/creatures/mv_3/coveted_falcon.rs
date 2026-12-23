//! Coveted Falcon — {1}{U}{U} — Artifact Creature — Bird (1/4)
//! It gives your things away for cards and flies out to take them back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4c495e94-3194-47c7-8129-dd0a0f915daa")
}

/// "When this creature is turned face up, target opponent gains control of any
/// number of target permanents you control. Draw a card for each one they gained
/// control of this way." Two are given away. Then "Whenever this creature
/// attacks, gain control of target permanent you own but don't control": only
/// those two are targets.
#[test]
fn it_sells_two_and_fetches_one_back() {
    let (ring, bears, giant) = (index::SOL_RING, index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[ring, bears], &[giant], &[card()], &[]);
    let [ring, bears] = [ring, bears].map(|c| kit::obj(&e, P0, c));
    let quiet = |e: &Engine<RegistryLookup>| {
        stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. })
    };
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 1)],
    );
    let hidden = in_hand(&e, P0, card()).unwrap();
    e.apply(P0, PlayerAction::CastSpell { card: hidden })
        .unwrap();
    let mode = choose_cast_kind(&e, CastModeKind::Disguise);
    e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
    kit::settle(&mut e);
    let falcon = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, falcon), (2, 2), "face down");

    let hand = kit::cards_in_hand(&e, P0);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: falcon,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    drive(&mut e, quiet, |_, pending| match pending {
        Pending::ChooseTargets {
            options,
            player_options,
            ..
        } => Some(if player_options.is_empty() {
            assert!(options.contains(&ring) && options.contains(&bears));
            PlayerAction::ChooseTargets {
                objects: vec![ring, bears],
                players: vec![],
            }
        } else {
            assert_eq!(player_options.as_slice(), &[P1][..]);
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![P1],
            }
        }),
        _ => None,
    });
    assert_eq!(pt(&e, falcon), (1, 4));
    for id in [ring, bears] {
        assert_eq!(e.state().object(id).unwrap().controller, P1);
    }
    assert_eq!(kit::cards_in_hand(&e, P0), hand + 2);

    kit::next_main(&mut e, P0);
    assert!(kit::attackers_offered(&mut e).contains(&falcon));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(falcon, Defender::Player(P1))],
        },
    )
    .unwrap();
    drive(&mut e, quiet, |_, pending| match pending {
        Pending::ChooseTargets { options, .. } => {
            assert_eq!(options.len(), 2, "owned, and in other hands");
            assert!(options.contains(&ring) && options.contains(&bears));
            Some(PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            })
        }
        _ => None,
    });
    assert_eq!(e.state().object(bears).unwrap().controller, P0);
    assert_eq!(e.state().object(ring).unwrap().controller, P1);
    kit::next_main(&mut e, P1);
    assert_eq!(e.state().object(bears).unwrap().controller, P0, "for good");
}
