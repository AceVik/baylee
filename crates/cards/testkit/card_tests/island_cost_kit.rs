//! "You may return N Islands you control to their owner's hand rather than pay
//! this spell's mana cost" (Ensnare, Thwart, Tidal Bore).

use super::legends_kit as lk;
#[allow(clippy::wildcard_imports)] // the card tests' own vocabulary
use super::*;

/// Casts `card` from `seat`'s hand with no mana to spend, aims it at `target`
/// and pays with `n` Islands, checking that nothing but an Island `seat`
/// controls is offered and that each is in hand once the spell is on the
/// stack. Stops with the spell on the stack.
#[track_caller]
pub fn cast_returning_islands(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    card: CardIndex,
    n: usize,
    target: Option<ObjectId>,
) {
    assert_eq!(lk::pool_total(e, seat), 0, "no mana pays for this");
    assert!(may_cast(e, seat, card), "the Islands do");
    let islands = all_on_battlefield(e, seat, island());
    let spell = in_hand(e, seat, card).expect("the spell is in hand");
    e.apply(seat, PlayerAction::CastSpell { card: spell })
        .expect("the Islands make it castable");
    let mut returned = Vec::new();
    for _ in 0..10 {
        match e.pending().clone() {
            Pending::ChooseCastMode { options, .. } => {
                let slot = options
                    .iter()
                    .position(|o| matches!(o.kind, CastModeKind::Alternative(0)))
                    .expect("the Islands are one of the ways to pay");
                e.apply(seat, PlayerAction::ChooseMode(slot)).unwrap();
            }
            Pending::ChooseTargets { .. } => {
                lk::aim(e, &[target.expect("the spell has a target")], &[]);
            }
            Pending::ChooseCards {
                options, prompt, ..
            } => {
                assert_eq!(prompt, ChoicePrompt::CostReturn);
                assert!(
                    options.iter().all(|o| islands.contains(o)),
                    "only Islands you control: {options:?}"
                );
                returned.push(options[0]);
                e.apply(
                    seat,
                    PlayerAction::ChooseObjects {
                        objects: vec![options[0]],
                    },
                )
                .unwrap();
            }
            _ => break,
        }
    }
    assert_eq!(lk::zone_of(e, spell), Zone::Stack);
    assert_eq!(returned.len(), n, "one question for each Island");
    assert!(returned.iter().all(|i| lk::zone_of(e, *i) == Zone::Hand));
    assert_eq!(
        all_on_battlefield(e, seat, island()).len(),
        islands.len() - n
    );
}

/// Whether `card` in `seat`'s hand can be paid for as things stand.
pub fn may_cast(e: &Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> bool {
    lk::castable(e, seat, card)
}
