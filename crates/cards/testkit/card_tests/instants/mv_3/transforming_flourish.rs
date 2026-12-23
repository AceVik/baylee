//! Transforming Flourish — {2}{R} — Instant
//! What it breaks makes room for the next spell of its owner's library.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9fb7e7ca-ad2f-4677-859c-7a9adf8fb5fd")
}

/// Whether the game is quiet again.
fn quiet(e: &Engine<RegistryLookup>) -> bool {
    stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. })
}

/// "Destroy target artifact or creature you don't control. If that permanent is
/// destroyed this way, its controller exiles cards from the top of their library
/// until they exile a nonland card, then they may cast that card without paying
/// its mana cost." The land on the way stays in exile.
#[test]
fn its_controller_casts_the_next_spell_for_free() {
    let (ring, bolt) = (index::SOL_RING, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[], &[ring], &[card()], &[bolt, forest()]);
    let ring = kit::obj(&e, P1, ring);
    let bolt = kit::put_on_top(&mut e, P1, bolt);
    let land = kit::put_on_top(&mut e, P1, forest());
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[ring], &[]);
    let mut casts = 0;
    drive(&mut e, quiet, |_, pending| match pending {
        Pending::YesNo { .. } => Some(PlayerAction::YesNo(false)),
        Pending::ChooseCards {
            player,
            options,
            min,
            ..
        } => {
            assert_eq!((*player, *min, options.as_slice()), (P1, 0, &[bolt][..]));
            casts += 1;
            Some(PlayerAction::ChooseObjects {
                objects: vec![bolt],
            })
        }
        Pending::ChooseTargets { player, .. } => {
            assert_eq!(*player, P1);
            Some(PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![P0],
            })
        }
        _ => None,
    });
    assert_eq!(casts, 1);
    assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, land), Zone::Exile);
    assert_eq!(kit::zone_of(&e, bolt), Zone::Graveyard);
    assert_eq!(kit::life(&e, P0), 17);
}

/// What can't be destroyed turns over no card.
#[test]
fn an_indestructible_target_gives_its_controller_nothing() {
    let relic = index::DARKSTEEL_RELIC;
    let mut e = kit::game_now(SEED, &[], &[relic], &[card()], &[]);
    let (relic, library) = (kit::obj(&e, P1, relic), library_size(&e, P1));
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[relic], &[]);
    drive(&mut e, quiet, |_, pending| match pending {
        Pending::YesNo { .. } => Some(PlayerAction::YesNo(false)),
        _ => None,
    });
    assert_eq!(kit::zone_of(&e, relic), Zone::Battlefield);
    assert_eq!(library_size(&e, P1), library);
}

/// "Demonstrate": your copy takes another permanent of theirs, and their copy
/// one of yours, because "you" is whoever controls the copy.
#[test]
fn demonstrated_it_hits_both_sides() {
    let (ring, myr, thopter) = (index::SOL_RING, index::GOLD_MYR, index::ORNITHOPTER);
    let (bolt, shock) = (index::LIGHTNING_BOLT, index::SHOCK);
    let mut e = kit::game_now(
        SEED,
        &[thopter],
        &[ring, myr],
        &[card(), bolt],
        &[bolt, shock],
    );
    kit::put_on_top(&mut e, P0, bolt);
    kit::put_on_top(&mut e, P1, bolt);
    kit::put_on_top(&mut e, P1, shock);
    let thopter = kit::obj(&e, P0, thopter);
    let [ring, myr] = [ring, myr].map(|c| kit::obj(&e, P1, c));
    let before = [P0, P1].map(|seat| library_size(&e, seat));
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[ring], &[]);
    let mut offers = [0, 0];
    drive(&mut e, quiet, |_, pending| match pending {
        Pending::YesNo { player, .. } => {
            assert_eq!(*player, P0);
            Some(PlayerAction::YesNo(true))
        }
        Pending::ChooseTargets {
            player, options, ..
        } => {
            let aim = if *player == P0 { myr } else { thopter };
            assert!(options.contains(&aim));
            assert_eq!(options.contains(&thopter), *player == P1);
            Some(PlayerAction::ChooseTargets {
                objects: vec![aim],
                players: vec![],
            })
        }
        Pending::ChooseCards { player, .. } => {
            offers[usize::from(player.get())] += 1;
            Some(PlayerAction::ChooseObjects { objects: vec![] })
        }
        _ => None,
    });
    for id in [ring, myr, thopter] {
        assert_eq!(kit::zone_of(&e, id), Zone::Graveyard);
    }
    assert_eq!(offers, [1, 2]);
    assert_eq!(library_size(&e, P0), before[0] - 1);
    assert_eq!(library_size(&e, P1), before[1] - 2);
}
