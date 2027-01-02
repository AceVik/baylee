//! `cards/artifacts/mv_3/braided_net.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::counters;
use baylee_core::generated::index;
use kit::{P0, P1};

fn braided_net() -> CardIndex {
    card_index("86ef06b3-2049-494d-9ecb-ca14766d3b68")
}

const TAP: u32 = 0;
const CRAFT: u32 = 1;

/// A duel in which player 0 has a Net with three net counters.
fn net_and(
    mine: &[CardIndex],
    theirs: &[CardIndex],
    hands: [&[CardIndex]; 2],
) -> (Engine<RegistryLookup>, ObjectId) {
    let mut board = vec![braided_net()];
    board.extend_from_slice(mine);
    let mut e = kit::game_now(SEED, &board, theirs, hands[0], hands[1]);
    let net = kit::obj(&e, P0, braided_net());
    kit::set_counters(&mut e, net, counters::NET, 3);
    (e, net)
}

/// Whether `seat` holds priority and is offered any activated ability of `id`,
/// a mana ability or another one.
#[track_caller]
fn usable(e: &mut Engine<RegistryLookup>, seat: PlayerId, id: ObjectId) -> bool {
    pass_until(
        e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
    );
    let Pending::Priority { legal, .. } = e.pending() else {
        unreachable!()
    };
    legal.abilities.iter().any(|(source, _)| *source == id) || legal.mana_abilities.contains(&id)
}

/// Turns the Net over, as crafting it does.
#[track_caller]
fn turn_over(e: &mut Engine<RegistryLookup>, net: ObjectId) {
    let def = baylee_cards::by_index(braided_net()).unwrap();
    assert!(e.dev_state_mut(P0).unwrap().transform(net, def, 1));
    e.refresh_offer();
}

/// Player 0 pays for the Quipu's ability, and it goes on the stack.
#[track_caller]
fn read_the_quipu(e: &mut Engine<RegistryLookup>) {
    kit::float(e, P0, &[(ManaColor::Blue, 4)]);
    activate(e, P0, braided_net(), 0);
    assert_eq!(kit::pool_total(e, P0), 0, "{{3}}{{U}}");
}

/// The library of `seat` from the top.
fn library(e: &Engine<RegistryLookup>, seat: PlayerId) -> Vec<ObjectId> {
    let n = e.state().zones.list(ZoneLocation::Library(seat)).len();
    kit::top_of(e, seat, n)
}

/// "Enters with three net counters", and each use takes one: a fourth has
/// nothing to pay with.
#[test]
fn three_net_counters_are_three_uses() {
    let mut e = kit::game_now(
        SEED,
        &[index::APHETTO_ALCHEMIST, index::APHETTO_ALCHEMIST],
        &[index::SOL_RING],
        &[braided_net()],
        &[],
    );
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, braided_net());
    kit::settle(&mut e);
    let net = kit::obj(&e, P0, braided_net());
    let ring = kit::obj(&e, P1, index::SOL_RING);
    assert_eq!(counters_on(&e, net, counters::NET), 3);
    for left in [2, 1] {
        kit::use_ability(&mut e, P0, braided_net(), TAP, &[ring], &[]);
        assert!(kit::tapped(&e, net), "{{T}}");
        assert_eq!(counters_on(&e, net, counters::NET), left);
        kit::use_ability(&mut e, P0, index::APHETTO_ALCHEMIST, 0, &[net], &[]);
        assert!(!kit::tapped(&e, net));
    }
    kit::use_ability(&mut e, P0, braided_net(), TAP, &[ring], &[]);
    assert_eq!(counters_on(&e, net, counters::NET), 0);
    kit::next_main(&mut e, P0);
    assert!(!kit::tapped(&e, net));
    assert!(!kit::offered(&e, braided_net(), P0, TAP));
}

/// "Another target nonland permanent": of either player, tapped ones too
/// (ruling), but no land and not the Net itself.
#[test]
fn any_other_nonland_permanent_is_a_target() {
    let (mut e, net) = net_and(
        &[index::GLORIOUS_ANTHEM, index::FOREST],
        &[index::SOL_RING, index::GRIZZLY_BEARS, index::ISLAND],
        [&[], &[]],
    );
    let ring = kit::obj(&e, P1, index::SOL_RING);
    e.dev_state_mut(P0).unwrap().set_tapped(ring, true);
    e.refresh_offer();
    activate(&mut e, P0, braided_net(), TAP);
    let Pending::ChooseTargets {
        mut options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("a permanent is named, got {:?}", e.pending());
    };
    options.sort_unstable();
    let mut all = vec![
        ring,
        kit::obj(&e, P1, index::GRIZZLY_BEARS),
        kit::obj(&e, P0, index::GLORIOUS_ANTHEM),
    ];
    all.sort_unstable();
    assert_eq!((options, min, max), (all, 1, 1));
    kit::aim(&mut e, &[ring], &[]);
    kit::settle(&mut e);
    assert!(kit::tapped(&e, ring));
    assert!(kit::tapped(&e, net));
}

/// "Its activated abilities can't be activated": no mana ability, no loyalty
/// ability, and not even the one that would untap it (ruling). The Monolith
/// doesn't untap by itself, so it stays like that turn after turn.
#[test]
fn no_activated_ability_of_it_can_be_activated() {
    let (mut e, _) = net_and(&[], &[index::BASALT_MONOLITH], [&[], &[]]);
    let monolith = kit::obj(&e, P1, index::BASALT_MONOLITH);
    kit::use_ability(&mut e, P0, braided_net(), TAP, &[monolith], &[]);
    assert!(kit::tapped(&e, monolith));
    for _ in 0..2 {
        kit::next_main(&mut e, P1);
        assert!(kit::tapped(&e, monolith));
        kit::float(&mut e, P1, &[(ManaColor::Colorless, 3)]);
        assert!(!usable(&mut e, P1, monolith), "{{3}}: Untap this artifact");
    }
}

/// Loyalty abilities are activated abilities.
#[test]
fn a_tapped_planeswalker_has_no_loyalty_ability() {
    let (mut e, _) = net_and(&[index::JACE_BELEREN], &[], [&[], &[]]);
    let jace = kit::obj(&e, P0, index::JACE_BELEREN);
    kit::set_counters(&mut e, jace, CounterKind::Loyalty, 3);
    assert!(usable(&mut e, P0, jace));
    kit::use_ability(&mut e, P0, braided_net(), TAP, &[jace], &[]);
    assert!(!usable(&mut e, P0, jace));
}

/// "For as long as it remains tapped": its controller's untap step ends it.
#[test]
fn untapping_gives_the_abilities_back() {
    let (mut e, _) = net_and(&[], &[index::PRODIGAL_SORCERER], [&[], &[]]);
    let sorcerer = kit::obj(&e, P1, index::PRODIGAL_SORCERER);
    assert!(usable(&mut e, P1, sorcerer));
    kit::next_main(&mut e, P0);
    kit::use_ability(&mut e, P0, braided_net(), TAP, &[sorcerer], &[]);
    assert!(!usable(&mut e, P1, sorcerer));
    kit::next_main(&mut e, P1);
    assert!(!kit::tapped(&e, sorcerer));
    assert!(usable(&mut e, P1, sorcerer));
}

/// Once it has untapped, the effect is over for good: tapped again for mana
/// the Monolith may be untapped for {3}.
#[test]
fn tapping_it_again_does_not_bring_the_effect_back() {
    let (mut e, _) = net_and(
        &[],
        &[index::BASALT_MONOLITH, index::APHETTO_ALCHEMIST],
        [&[], &[]],
    );
    let monolith = kit::obj(&e, P1, index::BASALT_MONOLITH);
    kit::use_ability(&mut e, P0, braided_net(), TAP, &[monolith], &[]);
    kit::next_main(&mut e, P1);
    assert!(!usable(&mut e, P1, monolith));
    kit::use_ability(&mut e, P1, index::APHETTO_ALCHEMIST, 0, &[monolith], &[]);
    assert!(usable(&mut e, P1, monolith));
    activate(&mut e, P1, index::BASALT_MONOLITH, 1);
    assert!(kit::tapped(&e, monolith));
    assert_eq!(kit::pool_total(&e, P1), 3);
    assert!(usable(&mut e, P1, monolith));
}

/// The effect follows the tapped permanent, not the Net: it begins and stays
/// although the Net left in response.
#[test]
fn it_outlasts_the_net() {
    let (mut e, net) = net_and(&[], &[index::BASALT_MONOLITH], [&[index::BOOMERANG], &[]]);
    let monolith = kit::obj(&e, P1, index::BASALT_MONOLITH);
    activate(&mut e, P0, braided_net(), TAP);
    kit::aim(&mut e, &[monolith], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P0, index::BOOMERANG, &[net], &[]);
    assert_eq!(kit::zone_of(&e, net), Zone::Hand);
    assert!(kit::tapped(&e, monolith));
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Colorless, 3)]);
    assert!(!usable(&mut e, P1, monolith));
}

/// A permanent that phases out is no longer seen to remain tapped
/// (CR 702.26f). It comes back tapped and free.
#[test]
fn phasing_out_ends_it() {
    let (mut e, _) = net_and(
        &[],
        &[index::BASALT_MONOLITH],
        [&[index::REALITY_RIPPLE], &[]],
    );
    let monolith = kit::obj(&e, P1, index::BASALT_MONOLITH);
    kit::use_ability(&mut e, P0, braided_net(), TAP, &[monolith], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P0, index::REALITY_RIPPLE, &[monolith], &[]);
    kit::next_main(&mut e, P1);
    assert!(kit::tapped(&e, monolith));
    kit::float(&mut e, P1, &[(ManaColor::Colorless, 3)]);
    assert!(usable(&mut e, P1, monolith));
}

/// "Craft with artifact {1}{U}": another artifact you control or an artifact
/// card in your graveyard, at sorcery speed. The Quipu comes back with no net
/// counters: entering with them is the other face's.
#[test]
fn crafting_exiles_another_artifact_from_either_place() {
    for from_graveyard in [false, true] {
        let (mine, hand): (&[CardIndex], &[CardIndex]) = if from_graveyard {
            (&[], &[index::SOL_RING, index::GRIZZLY_BEARS])
        } else {
            (&[index::SOL_RING, index::FOREST], &[])
        };
        let (mut e, net) = net_and(mine, &[index::MOX_SAPPHIRE], [hand, &[]]);
        let ring = if from_graveyard {
            kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
            assert!(!kit::offered(&e, braided_net(), P0, CRAFT), "no material");
            kit::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
            kit::into_graveyard(&mut e, P0, index::SOL_RING)
        } else {
            kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
            kit::obj(&e, P0, index::SOL_RING)
        };
        activate(&mut e, P0, braided_net(), CRAFT);
        if let Pending::ChooseCards { options, .. } = e.pending().clone() {
            assert_eq!(options, [ring]);
            kit::choose(&mut e, &[ring]);
        }
        assert_eq!(kit::pool_total(&e, P0), 0, "{{1}}{{U}}");
        assert_eq!(kit::zone_of(&e, ring), Zone::Exile);
        assert_eq!(kit::zone_of(&e, net), Zone::Exile);
        kit::settle(&mut e);
        let quipu = kit::obj(&e, P0, braided_net());
        assert_eq!(e.state().object(quipu).unwrap().face_index, 1);
        assert_eq!(counters_on(&e, quipu, counters::NET), 0);
    }

    let (mut e, _) = net_and(&[index::SOL_RING], &[], [&[], &[]]);
    kit::to_step(&mut e, P0, Step::End);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    assert!(!kit::offered(&e, braided_net(), P0, CRAFT), "as a sorcery");
}

/// "Draw a card for each artifact you control", the Quipu among them, "then
/// put this artifact into its owner's library third from the top", where it is
/// the Net again.
#[test]
fn the_quipu_draws_for_each_artifact_and_goes_third_from_the_top() {
    let (mut e, net) = net_and(
        &[index::SOL_RING, index::FOREST],
        &[index::MOX_SAPPHIRE],
        [&[], &[]],
    );
    turn_over(&mut e, net);
    let before = library(&e, P0);
    let hand = kit::cards_in_hand(&e, P0);
    read_the_quipu(&mut e);
    assert!(kit::tapped(&e, net), "{{T}}");
    assert_eq!(kit::zone_of(&e, net), Zone::Battlefield, "not a cost");
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), hand + 2);
    let after = library(&e, P0);
    assert_eq!(after[..2], before[2..4], "two cards above it");
    assert_eq!(after[2], net);
    assert_eq!(after[3..], before[4..]);
    assert_eq!(e.state().object(net).unwrap().face_index, 0);
}

/// Two or fewer cards are left after drawing: it goes to the bottom (ruling).
#[test]
fn in_a_short_library_the_quipu_goes_to_the_bottom() {
    for left in [2, 1, 0] {
        let (mut e, net) = net_and(&[], &[], [&[], &[]]);
        turn_over(&mut e, net);
        // One is drawn for the Quipu alone.
        let rest = library(&e, P0).split_off(left + 1);
        for card in rest {
            e.dev_state_mut(P0)
                .unwrap()
                .move_object(
                    card,
                    ZoneLocation::Exile(P0),
                    baylee_engine::zone::ZonePosition::Top,
                    baylee_engine::event::Cause::Setup,
                )
                .unwrap();
        }
        e.refresh_offer();
        read_the_quipu(&mut e);
        kit::settle(&mut e);
        let library = library(&e, P0);
        assert_eq!(library.len(), left + 1);
        assert_eq!(library.last(), Some(&net));
    }
}

/// The artifacts are counted as the ability resolves. A Quipu that was
/// returned to its owner's hand in response isn't one of them and stays there.
#[test]
fn a_quipu_that_left_in_response_stays_where_it_went() {
    let (mut e, net) = net_and(&[index::SOL_RING], &[], [&[index::BOOMERANG], &[]]);
    turn_over(&mut e, net);
    let before = library(&e, P0);
    let hand = kit::cards_in_hand(&e, P0);
    read_the_quipu(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P0, index::BOOMERANG, &[net], &[]);
    assert_eq!(kit::zone_of(&e, net), Zone::Hand);
    assert_eq!(library(&e, P0), before[1..], "one card, for the Sol Ring");
    assert_eq!(kit::cards_in_hand(&e, P0), hand - 1 + 1 + 1);
}

/// Whoever controls it draws, and it goes to its owner's library.
#[test]
fn a_stolen_quipu_goes_back_to_its_owner() {
    let (mut e, net) = net_and(&[], &[], [&[], &[index::STEAL_ARTIFACT]]);
    turn_over(&mut e, net);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 4)]);
    kit::cast_at(&mut e, P1, index::STEAL_ARTIFACT, &[net], &[]);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 4)]);
    let hand = kit::cards_in_hand(&e, P1);
    activate(&mut e, P1, braided_net(), 0);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P1), hand + 1);
    assert_eq!(kit::top_of(&e, P0, 3)[2], net);
}

/// Braided Net // Braided Quipu: the back face prints no mana cost and a blue
/// color indicator, and "an object is each color denoted by its color
/// indicator" (CR 202.2e). Without the indicator the turned-over artifact was
/// colorless.
#[test]
fn braided_quipu_is_blue_after_the_flip() {
    let p0 = PlayerId::new(0);
    let mut e = Duel::new(8301, forest())
        .battlefield(0, &[braided_net()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);
    let net = on_battlefield(&e, p0, braided_net()).expect("Braided Net is on the battlefield");
    let colors =
        |e: &Engine<RegistryLookup>| e.state().object(net).unwrap().characteristics().colors;
    assert_eq!(
        colors(&e),
        baylee_core::color::ColorSet::of(baylee_core::color::Color::Blue),
        "the front face is blue by its {{2}}{{U}} cost"
    );

    let def = baylee_cards::by_index(braided_net()).unwrap();
    assert!(e.dev_state_mut(p0).unwrap().transform(net, def, 1));
    assert_eq!(
        e.state().object(net).unwrap().face_index,
        1,
        "Braided Quipu is up"
    );
    assert_eq!(
        colors(&e),
        baylee_core::color::ColorSet::of(baylee_core::color::Color::Blue),
        "Braided Quipu has no mana cost and a blue color indicator, so it is blue and only blue (CR 202.2e)"
    );
}
