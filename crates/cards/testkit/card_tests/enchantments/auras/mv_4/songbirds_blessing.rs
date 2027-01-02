//! `songbirds_blessing.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The first Aura of the library is put onto the battlefield, or into the
/// hand when its player declines; the cards before it go to the bottom.
#[test]
fn the_aura_found_enters_or_comes_to_hand() {
    let blessing = card_index("2598294c-a9a7-4bef-a562-23f297a80536");
    let pacifism = index::PACIFISM;
    for take in [true, false] {
        let mut e = lk::game_now(
            SEED,
            &[index::GRIZZLY_BEARS],
            &[index::ELVISH_MYSTIC],
            &[blessing, pacifism, index::LIGHTNING_BOLT],
            &[],
        );
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let mystic = lk::obj(&e, P1, index::ELVISH_MYSTIC);
        let aura = lk::put_on_top(&mut e, P0, pacifism);
        let bolt = lk::put_on_top(&mut e, P0, index::LIGHTNING_BOLT);
        lk::float(&mut e, P0, &[(ManaColor::White, 4)]);
        lk::cast_at(&mut e, P0, blessing, &[bears], &[]);
        lk::attackers_offered(&mut e);
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, baylee_core::ids::Defender::Player(P1))],
            },
        )
        .unwrap();
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        lk::choose(&mut e, &[aura][..usize::from(take)]);
        // The Aura's controller says what it enchants (CR 303.4f).
        for _ in 0..3 {
            match e.pending().clone() {
                Pending::ChooseCards { options, .. } if options.contains(&mystic) => {
                    lk::choose(&mut e, &[mystic]);
                }
                Pending::ChooseTargets { .. } => lk::aim(&mut e, &[mystic], &[]),
                _ => break,
            }
        }
        lk::go_on(&mut e);
        if take {
            assert_eq!(lk::zone_of(&e, aura), Zone::Battlefield);
            assert_eq!(e.state().object(aura).unwrap().attached_to, Some(mystic));
        } else {
            assert_eq!(lk::zone_of(&e, aura), Zone::Hand);
        }
        assert_eq!(lk::zone_of(&e, bolt), Zone::Library);
        assert_ne!(lk::top_of(&e, P0, 1), [bolt]);
    }
}
