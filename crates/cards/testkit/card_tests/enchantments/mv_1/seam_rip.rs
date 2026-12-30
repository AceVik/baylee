//! `cards/enchantments/mv_1/seam_rip.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::choice::ArrangePrompt;

fn seam_rip() -> CardIndex {
    card_index("dfd5939e-a71a-4e16-9b93-752162be4ccd")
}

fn optimistic_scavenger() -> CardIndex {
    card_index("0180c67b-c5c8-4a67-9562-d51f9e7ffff5")
}

/// Seat 0 with Optimistic Scavenger and Seam Rip to cast, seat 1 with
/// `p1_board`; trigger order asked (`HouseRules::order_triggers`) at rules
/// revision `revision`.
fn game_at(revision: u16, p1_board: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut e = Duel::new(SEED, plains())
        .battlefield(0, &[optimistic_scavenger(), plains(), plains(), plains()])
        .battlefield(1, p1_board)
        .hand(0, &[seam_rip(), index::DISENCHANT])
        .house_rules(baylee_core::preset::HouseRules {
            order_triggers: true,
            rules_revision: revision,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    e
}

fn is_order_question(e: &Engine<RegistryLookup>) -> bool {
    matches!(
        e.pending(),
        Pending::Arrange {
            prompt: ArrangePrompt::TriggerOrder,
            ..
        }
    )
}

/// Casts the Rip and passes until it has resolved and its enters trigger
/// and the Scavenger's Eerie trigger want something.
fn cast_the_rip(e: &mut Engine<RegistryLookup>) {
    cast_from_hand(e, P0, seam_rip());
    pass_until(e, |e| !matches!(e.pending(), Pending::Priority { .. }));
}

/// Seam Rip ({W} Enchantment): "When this enchantment enters, exile target
/// nonland permanent an opponent controls with mana value 2 or less until
/// this enchantment leaves the battlefield."
#[test]
fn seam_rip_exiles_a_cheap_permanent_until_it_leaves() {
    let mut e = game_at(baylee_core::preset::RULES_REVISION, &[grizzly_bears()]);
    let bears = on_battlefield(&e, P1, grizzly_bears()).expect("the Bears");
    cast_the_rip(&mut e);
    assert!(is_order_question(&e), "{:?}", e.pending());
    let answer = baylee_engine::choice::timeout_answer(e.pending()).expect("an answer");
    e.apply(P0, answer).expect("the offered order");
    // Each trigger's target as it goes on: the Rip's is the Bears, the
    // Scavenger's counter goes on the Scavenger.
    let scavenger = on_battlefield(&e, P0, optimistic_scavenger()).expect("the Scavenger");
    for _ in 0..2 {
        if let Pending::ChooseTargets { options, .. } = e.pending().clone() {
            let pick = if options.contains(&bears) {
                bears
            } else {
                scavenger
            };
            e.apply(
                P0,
                PlayerAction::ChooseTargets {
                    objects: vec![pick],
                    players: vec![],
                },
            )
            .expect("a target");
        }
    }
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit::zone_of(&e, bears), Zone::Exile);

    // The Bears return as soon as the Rip leaves, with no return trigger
    // to wait for (CR 610.3).
    let rip = kit::obj(&e, P0, seam_rip());
    cast_with_floating(&mut e, P0, index::DISENCHANT);
    kit::aim(&mut e, &[rip], &[]);
    pass_until(&mut e, |e| kit::zone_of(e, rip) == Zone::Graveyard);
    assert!(stack_is_empty(&e));
    assert_eq!(on_battlefield(&e, P1, grizzly_bears()), Some(bears));
}

/// BUGS.md #27 (owner's QA, 07.12.2026): with nothing of the opponent's to
/// exile, the Rip's trigger was offered for ordering beside the Eerie
/// trigger and then vanished as it was to go on the stack (CR 603.3d). From
/// rules revision 1 it is taken off before the order is asked, and the one
/// trigger left is nothing to order.
#[test]
fn seam_rip_with_nothing_to_exile_is_not_offered_for_ordering() {
    let mut e = game_at(
        baylee_core::preset::RULES_REVISION,
        &[mountain(), mountain()],
    );
    cast_the_rip(&mut e);
    assert!(!is_order_question(&e), "{:?}", e.pending());
    assert!(e.queued_triggers().is_empty());
}

/// Below revision 1 the same game asks what it asked, so a record of it
/// replays as it was played.
#[test]
fn seam_rip_with_nothing_to_exile_is_offered_below_revision_one() {
    let mut e = game_at(0, &[mountain(), mountain()]);
    cast_the_rip(&mut e);
    assert!(is_order_question(&e), "{:?}", e.pending());
    assert_eq!(e.queued_triggers().len(), 2);
}
