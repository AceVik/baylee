//! Green Sun's Twilight — {X}{G} — Sorcery
//! A creature and a land for the hand, or for the table at five and more.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0221330a-3e7a-40aa-9c78-85c88a4c1a53")
}

/// Casts it for `x` over a Giant, a Bolt and Forests. The Giant is taken where
/// `creature` says so, a Forest always; `play` answers which of the chosen cards
/// go onto the battlefield, where that is asked. Returns the Giant and the Bolt.
fn twilight(x: u32, creature: bool, play: fn(ObjectId, ObjectId) -> Vec<ObjectId>) -> Seen {
    let (giant, bolt) = (index::HILL_GIANT, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), giant, bolt], &[]);
    let bolt = kit::put_on_top(&mut e, P0, bolt);
    let giant = kit::put_on_top(&mut e, P0, giant);
    let library = library_size(&e, P0);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, x)],
    );
    kit::announce(&mut e, P0, card(), 0, x, &[], &[]);
    let (mut asked, mut land) = (0, giant);
    drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards { options, min, .. } => {
            asked += 1;
            assert_eq!(*min, 0);
            assert!(!options.contains(&bolt), "neither creature nor land");
            let objects = match asked {
                1 if creature => {
                    assert_eq!(options.as_slice(), &[giant][..]);
                    vec![giant]
                }
                1 => vec![],
                2 => {
                    assert!(!options.contains(&giant));
                    land = options[0];
                    vec![land]
                }
                _ => play(giant, land),
            };
            Some(PlayerAction::ChooseObjects { objects })
        }
        _ => None,
    });
    let taken = library - library_size(&e, P0);
    assert_eq!(
        taken,
        1 + usize::from(creature),
        "the rest is in the library"
    );
    assert_eq!(kit::zone_of(&e, bolt), Zone::Library);
    Seen {
        e,
        giant,
        land,
        asked,
    }
}

struct Seen {
    e: Engine<RegistryLookup>,
    giant: ObjectId,
    land: ObjectId,
    asked: usize,
}

/// "Reveal the top X plus one cards of your library. Choose a creature card
/// and/or a land card from among them. Put those cards into your hand and the
/// rest on the bottom of your library in a random order."
#[test]
fn below_five_both_go_to_the_hand() {
    let seen = twilight(4, true, |_, _| unreachable!("nothing more is asked"));
    assert_eq!(seen.asked, 2);
    assert_eq!(kit::zone_of(&seen.e, seen.giant), Zone::Hand);
    assert_eq!(kit::zone_of(&seen.e, seen.land), Zone::Hand);

    let seen = twilight(4, false, |_, _| unreachable!("nothing more is asked"));
    assert_eq!(kit::zone_of(&seen.e, seen.giant), Zone::Library);
    assert_eq!(kit::zone_of(&seen.e, seen.land), Zone::Hand);
}

/// "If X is 5 or more, instead put the chosen cards onto the battlefield or into
/// your hand."
#[test]
fn from_five_on_they_may_enter() {
    let seen = twilight(5, true, |giant, land| vec![giant, land]);
    assert_eq!(seen.asked, 3);
    assert_eq!(kit::zone_of(&seen.e, seen.giant), Zone::Battlefield);
    assert_eq!(kit::zone_of(&seen.e, seen.land), Zone::Battlefield);
    assert!(!kit::tapped(&seen.e, seen.land));

    let seen = twilight(5, true, |_, _| vec![]);
    assert_eq!(kit::zone_of(&seen.e, seen.giant), Zone::Hand);
    assert_eq!(kit::zone_of(&seen.e, seen.land), Zone::Hand);
}
