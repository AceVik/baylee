//! Where the vocabulary of lane "effects" carries a value, a filter or a
//! condition, for every walk that asks what a card reads. A value the engine
//! only keeps while a card reads it would otherwise be zero for a card that
//! reads it from inside one of these.

use baylee_cards_dsl::effect::AnyPlayerCost;
use baylee_cards_dsl::{Amount, CardDef, Condition, ConjureTo, Effect, Filter, ThisWay};

/// What a walk asks about each part it is shown.
pub(super) struct Asks<'a> {
    pub amount: &'a dyn Fn(&Amount) -> bool,
    pub filter: &'a dyn Fn(&Filter) -> bool,
}

impl Asks<'_> {
    /// Whether a part of `effect` that no older arm looks at is asked for.
    pub(super) fn of_effect(&self, effect: &Effect) -> bool {
        match effect {
            Effect::ConniveObject { amount, .. } | Effect::EarthbendAmount(amount) => {
                (self.amount)(amount)
            }
            Effect::PermanentsToOwners { filter }
            | Effect::AnyPlayerMayPayCost {
                cost: AnyPlayerCost::Tap { filter, .. },
                ..
            } => (self.filter)(filter),
            Effect::ChangeOneTarget { from, to, .. } => (self.filter)(from) || (self.filter)(to),
            Effect::Conjure(what) => {
                (self.amount)(&what.count)
                    || matches!(what.to, ConjureTo::AttachedToEach(host) if (self.filter)(host))
            }
            Effect::AnyPlayerMayPayCost {
                cost: AnyPlayerCost::OfOpponents(cost),
                ..
            } => match cost {
                AnyPlayerCost::Sacrifice { filter, .. }
                | AnyPlayerCost::ExileFromGraveyard { filter, .. }
                | AnyPlayerCost::Tap { filter, .. } => (self.filter)(filter),
                AnyPlayerCost::DamageToYou(_)
                | AnyPlayerCost::PayLife(_)
                | AnyPlayerCost::Discard(_)
                | AnyPlayerCost::OfOpponents(_) => false,
            },
            _ => false,
        }
    }
}

/// The cards one of these counts.
pub(super) fn this_way_filter(what: &ThisWay) -> Option<&Filter> {
    match what {
        ThisWay::PutOntoBattlefield(filter)
        | ThisWay::Alike {
            of: ThisWay::Milled(filter) | ThisWay::Exiled(filter),
            ..
        } => Some(filter),
        _ => None,
    }
}

/// "… instead" of the printed number of modes: asked as the spell is cast.
pub(super) fn modes_condition(def: &CardDef, asks: impl Fn(&Condition) -> bool) -> bool {
    def.faces
        .iter()
        .filter_map(|face| face.modes_instead.as_ref())
        .any(|instead| asks(&instead.condition))
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use baylee_cards_dsl::effect::AnyPlayerCost;
    use baylee_cards_dsl::prelude::*;
    use baylee_cards_dsl::{
        Condition, Conjure, ConjureTo, ModeCount, ModesInstead, PlayerRel, ZoneRef,
    };

    static DISCARDED: Amount = Amount::CardsDiscardedThisTurn(PlayerRel::You);
    static AS_MANY: Filter = Filter::CmcAtMostAmount(&DISCARDED);
    static NEW: Filter = Filter::EnteredCurrentZoneThisTurn(Some(ZoneRef::Battlefield));

    fn card(effects: &'static [Effect]) -> CardDef {
        let mut def = CardDef::DEFAULT;
        def.abilities = Box::leak(Box::new([spell!(effects)]));
        def
    }

    /// A count of cards discarded inside each of them is a count that is
    /// kept.
    #[test]
    fn a_value_kept_on_demand_is_seen_in_every_part() {
        static CONJURE: Conjure = Conjure {
            cards: &[],
            count: Amount::CardsDiscardedThisTurn(PlayerRel::You),
            to: ConjureTo::Hand,
            reveal: false,
        };
        static ATTACHED: Conjure = Conjure {
            cards: &[],
            count: Amount::Fixed(1),
            to: ConjureTo::AttachedToEach(&AS_MANY),
            reveal: false,
        };
        static SACRIFICE: AnyPlayerCost = AnyPlayerCost::Sacrifice {
            filter: &AS_MANY,
            count: 1,
        };
        static SEEN: [&[Effect]; 9] = [
            &[Effect::EarthbendAmount(Amount::CardsDiscardedThisTurn(
                PlayerRel::You,
            ))],
            &[Effect::ConniveObject {
                target: TargetSpec::EventObject,
                amount: Amount::CardsDiscardedThisTurn(PlayerRel::You),
            }],
            &[Effect::PermanentsToOwners { filter: &AS_MANY }],
            &[Effect::ChangeOneTarget {
                from: &AS_MANY,
                to: &Filter::Any,
                sole: true,
            }],
            &[Effect::ChangeOneTarget {
                from: &Filter::Any,
                to: &AS_MANY,
                sole: true,
            }],
            &[Effect::Conjure(&CONJURE)],
            &[Effect::Conjure(&ATTACHED)],
            &[Effect::AnyPlayerMayPayCost {
                cost: AnyPlayerCost::Tap {
                    filter: &AS_MANY,
                    count: 1,
                },
                on_payment: true,
                effects: &[],
            }],
            &[Effect::AnyPlayerMayPayCost {
                cost: AnyPlayerCost::OfOpponents(&SACRIFICE),
                on_payment: true,
                effects: &[],
            }],
        ];
        for effects in SEEN {
            assert!(card_reads_discard_count(&card(effects)), "{effects:?}");
        }
        assert!(!card_reads_discard_count(&card(&[Effect::TimeTravel])));
    }

    #[test]
    fn a_filter_kept_on_demand_is_seen_in_every_part() {
        static ATTACHED: Conjure = Conjure {
            cards: &[],
            count: Amount::Fixed(1),
            to: ConjureTo::AttachedToEach(&NEW),
            reveal: false,
        };
        static STRONGEST: Filter = Filter::GreatestPowerOfItsController(&NEW);
        static SEEN: [&[Effect]; 5] = [
            &[Effect::Conjure(&ATTACHED)],
            &[Effect::ChangeOneTarget {
                from: &NEW,
                to: &Filter::Any,
                sole: false,
            }],
            &[Effect::PermanentsToOwners { filter: &NEW }],
            &[Effect::destroy_all(&STRONGEST)],
            &[Effect::DrawCards {
                amount: Amount::ThisWay(ThisWay::PutOntoBattlefield(&NEW)),
            }],
        ];
        for effects in SEEN {
            assert!(card_reads_zone_changes(&card(effects)), "{effects:?}");
        }
    }

    #[test]
    fn a_condition_on_the_modes_or_on_names_is_seen() {
        static DRAW: &[Effect] = &[Effect::draw(1)];
        let with = |condition: Condition| {
            let mut def = card(DRAW);
            let mut face = FaceDef::DEFAULT;
            face.modes_instead = Some(ModesInstead {
                condition,
                choose: ModeCount::ONE,
            });
            def.faces = Box::leak(Box::new([face]));
            def
        };
        assert!(!card_reads_scry_by_turn(&card(DRAW)));
        assert!(card_reads_scry_by_turn(&with(Condition::ScriedThisTurn)));
        assert!(card_reads_zone_changes(&with(Condition::ControlSameName(
            &NEW, 2
        ))));
    }
}
