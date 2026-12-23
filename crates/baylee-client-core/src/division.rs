//! What the shares of a division (CR 601.2d) are shares of. The engine's
//! question says "damage" for damage that is dealt and for damage that is
//! prevented, and the view says how a division was made and not of what; the
//! card whose instruction it is says which.

use baylee_cards_dsl::{AbilityDef, CounterKind, Effect};
use baylee_core::ids::CardIndex;
use baylee_view::{PlayerView, PublicObject, RulesFace, StackItem};

/// What is divided.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Divided {
    /// Damage that is dealt.
    Damage,
    /// Damage that is prevented.
    Prevention,
    /// Counters.
    Counters(CounterKind),
}

/// What `card` prints on `face` as divided, where it prints one such thing.
fn printed(card: CardIndex, face: usize) -> Option<Divided> {
    divided_by(baylee_cards::by_index(card)?.abilities_for_face(face))
}

fn divided_by(abilities: &[AbilityDef]) -> Option<Divided> {
    let mut found = None;
    for ability in abilities {
        let (AbilityDef::Spell { effects, .. }
        | AbilityDef::Activated { effects, .. }
        | AbilityDef::ActivatedConditional { effects, .. }
        | AbilityDef::Triggered { effects, .. }
        | AbilityDef::Loyalty { effects, .. }) = ability
        else {
            continue;
        };
        for kicked in [false, true] {
            let divided = match Effect::announced_division(effects, kicked) {
                Some(Effect::DealDamageDivided { .. }) => Divided::Damage,
                Some(Effect::PreventDamageDivided { .. }) => Divided::Prevention,
                Some(Effect::PutCountersDivided { kind, .. }) => Divided::Counters(*kind),
                _ => continue,
            };
            if found.is_some_and(|other| other != divided) {
                return None;
            }
            found = Some(divided);
        }
    }
    found
}

/// What the spell or ability `object` on the stack divides, where its card
/// says so.
#[must_use]
pub fn of_stack_object(object: &PublicObject) -> Option<Divided> {
    let rules = stack_rules(object)?;
    printed(rules.card, usize::from(rules.face))
}

/// The card face whose words an object on the stack has.
fn stack_rules(object: &PublicObject) -> Option<RulesFace> {
    match object.stack_item {
        Some(StackItem::Ability { rules, .. }) => rules,
        _ => object.rules,
    }
}

/// The counters the spell or ability that is resolving distributes among
/// permanents nobody targeted (`Effect::DistributeCounters`), where its card
/// distributes one kind. The engine asks who gets some with the question of
/// any choice of cards.
#[must_use]
pub fn distributed(view: &PlayerView) -> Option<CounterKind> {
    let rules = stack_rules(view.stack.last()?)?;
    let face = baylee_cards::by_index(rules.card)?.abilities_for_face(usize::from(rules.face));
    distributed_by(face)
}

fn distributed_by(abilities: &[AbilityDef]) -> Option<CounterKind> {
    let mut kinds = Vec::new();
    for ability in abilities {
        let (AbilityDef::Spell { effects, .. }
        | AbilityDef::Activated { effects, .. }
        | AbilityDef::ActivatedConditional { effects, .. }
        | AbilityDef::Triggered { effects, .. }
        | AbilityDef::Loyalty { effects, .. }) = ability
        else {
            continue;
        };
        Effect::walk(effects, &mut 0, &mut |effect| {
            if let Effect::DistributeCounters { kind, .. } = effect {
                kinds.push(*kind);
            }
        });
    }
    let first = *kinds.first()?;
    kinds.iter().all(|kind| *kind == first).then_some(first)
}

/// What the share the deciding seat is asked for is a share of: read off the
/// spell it is casting, else the ability that has just gone on the stack,
/// else what it can be activating.
#[must_use]
pub fn asked(view: &PlayerView) -> Option<Divided> {
    if let Some(casting) = view.casting {
        let held = crate::decision::hand(view)
            .iter()
            .find(|card| card.id == casting)
            .map(|card| card.card);
        let card = held.or_else(|| view.object(casting).and_then(|object| object.card))?;
        return printed(card.index, 0);
    }
    if let Some(divided) = view.stack.last().and_then(of_stack_object) {
        return Some(divided);
    }
    let mut found = None;
    for rules in view
        .battlefield_of(crate::decision::resource_player(view))
        .filter_map(|object| object.rules)
    {
        let Some(divided) = printed(rules.card, usize::from(rules.face)) else {
            continue;
        };
        if found.is_some_and(|other| other != divided) {
            return None;
        }
        found = Some(divided);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards_dsl::prelude::{spell, triggered};
    use baylee_cards_dsl::{Amount, DivisionAmount, TargetReq, TargetSpec, Trigger};

    const ANY: Option<TargetReq> = Some(TargetReq::up_to(TargetSpec::AnyTarget, 255));
    const PREVENTS: &[Effect] = &[Effect::PreventDamageDivided {
        amount: DivisionAmount::Fixed(5),
    }];

    /// A distribution is found behind a "you may" and in a second target's
    /// instructions; two kinds of counter on one face name neither.
    #[test]
    fn a_face_says_which_counters_it_distributes() {
        const fn shares(kind: CounterKind) -> Effect {
            Effect::DistributeCounters {
                among: baylee_cards_dsl::Recipients::Of(&baylee_cards_dsl::Filter::CREATURE),
                kind,
                amount: Amount::Fixed(3),
            }
        }
        const GROWS: &[Effect] = &[shares(CounterKind::P1P1)];
        static MAY: &[AbilityDef] = &[triggered!(
            Trigger::ETB,
            &[Effect::MayDo { effects: GROWS }]
        )];
        static THEIRS: &[AbilityDef] = &[spell!(&[Effect::WithSecondTarget(GROWS)])];
        static BOTH: &[AbilityDef] = &[
            spell!(GROWS),
            triggered!(Trigger::ETB, &[shares(CounterKind::Stun)]),
        ];
        assert_eq!(distributed_by(MAY), Some(CounterKind::P1P1));
        assert_eq!(distributed_by(THEIRS), Some(CounterKind::P1P1));
        assert_eq!(distributed_by(BOTH), None);
        assert_eq!(divided_by(MAY), None);
    }

    /// Damage, prevention and counters are told apart, in a kicker's branch
    /// too; a face that divides two things says neither.
    #[test]
    fn a_face_says_what_it_divides() {
        static DEALS: &[AbilityDef] = &[spell!(
            &[Effect::DealDamageDivided {
                amount: DivisionAmount::Fixed(3)
            }],
            targets = ANY
        )];
        static PREVENTED: &[AbilityDef] = &[spell!(PREVENTS, targets = ANY)];
        static KICKED: &[AbilityDef] = &[spell!(
            &[Effect::IfKicked {
                then: PREVENTS,
                otherwise: &[],
            }],
            targets = ANY
        )];
        static GROWS: &[AbilityDef] = &[triggered!(
            Trigger::ETB,
            &[Effect::PutCountersDivided {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(2),
            }],
            targets = ANY
        )];
        static BOTH: &[AbilityDef] = &[
            spell!(PREVENTS, targets = ANY),
            triggered!(
                Trigger::ETB,
                &[Effect::DealDamageDivided {
                    amount: DivisionAmount::Fixed(3)
                }],
                targets = ANY
            ),
        ];
        assert_eq!(divided_by(DEALS), Some(Divided::Damage));
        assert_eq!(divided_by(PREVENTED), Some(Divided::Prevention));
        assert_eq!(divided_by(KICKED), Some(Divided::Prevention));
        assert_eq!(
            divided_by(GROWS),
            Some(Divided::Counters(CounterKind::P1P1))
        );
        assert_eq!(divided_by(BOTH), None);
        assert_eq!(divided_by(&[]), None);
    }
}
