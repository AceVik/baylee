//! Emperor deck admission. The host can check the same definitions as
//! setup before a player joins. Only the owner sees which card failed.
use baylee_cards_dsl::{
    AbilityDef, ActivationZone, Amount, CardDef, CostPart, Coverage, Filter, ManaSource,
    TargetChooser, TargetReq, TargetSpec, TriggerZone, ZoneSel,
    parts::{Part, Parts},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Local,
    Players,
    Targets,
    Battlefield,
    Event,
    Layer,
    Replacement,
    Shield,
    Result,
    Refuse,
}

// No wildcard. Even a new unit variant must acquire a route. The
// discriminants and the order of the DSL itself are left untouched.
macro_rules! inventory {
    ($function:ident: $family:ident $($route:ident => [$($name:ident,)+])+) => {
        #[deny(unreachable_patterns)]
        pub(super) const fn $function(item: &$family) -> (Route, &'static str) {
            match item {
                $($($family::$name { .. } => (Route::$route, concat!(stringify!($family), "::", stringify!($name))),)+)+
            }
        }

        #[cfg(test)]
        mod $function {
            #[test]
            fn one_route_per_variant() {
                let mut seen = std::collections::BTreeSet::new();
                $(
                    let names = [$(stringify!($name)),+];
                    assert!(names.is_sorted(), "{} entries in {}", stringify!($route), stringify!($family));
                    for name in names {
                        assert!(seen.insert(name), "{name}");
                        let key = format!("{}::{name}", stringify!($family));
                        assert_eq!(super::Route::$route, super::super::tests::tested_route(&key),
                            "add a near and a far example for {key} before admitting it");
                    }
                )+
            }
        }
    };
}

mod inventory;

/// Check every submitted zone before shuffling. Hosts must only show a
/// rejected card's name to the player who supplied the list.
#[must_use]
pub fn unavailable(
    cards: impl IntoIterator<Item = baylee_core::ids::CardIndex>,
    lookup: impl Fn(baylee_core::ids::CardIndex) -> Option<&'static CardDef>,
) -> Option<&'static str> {
    let mut seen = std::collections::BTreeSet::new();
    cards
        .into_iter()
        .filter(|&id| seen.insert(id))
        .filter_map(lookup)
        .find_map(|card| unsupported(card).map(|_| card.name()))
}

/// Check a complete table, including its initial battlefield.
#[must_use]
pub fn unavailable_at_table(
    preset: &baylee_core::preset::GamePreset,
    lookup: impl Fn(baylee_core::ids::CardIndex) -> Option<&'static CardDef>,
) -> Option<&'static str> {
    if !preset
        .house_rules
        .game_type
        .as_ref()
        .is_some_and(baylee_core::preset::SpecialGameType::limits_range)
    {
        return None;
    }
    unavailable(table_cards(preset), lookup)
}

pub(crate) fn table_cards(
    preset: &baylee_core::preset::GamePreset,
) -> impl Iterator<Item = baylee_core::ids::CardIndex> {
    preset.seats.iter().flat_map(|seat| {
        seat.deck
            .iter()
            .chain(&seat.sideboard)
            .chain(&seat.commanders)
            .chain(&seat.starting_battlefield)
            .chain(seat.starting_hand.iter().flatten())
            .map(|entry| entry.card)
    })
}

/// First unsupported family in any face, nested ability or effect of
/// this card. This check is made before play, never on a priority path.
#[must_use]
pub fn unsupported(card: &CardDef) -> Option<&'static str> {
    if !matches!(card.coverage, Coverage::Implemented | Coverage::Generated) {
        return Some("Coverage");
    }
    // Keywords and entry costs also implement rules outside the
    // ordinary ability list. Keep the unverified ones out at admission.
    if !local_keywords(card.keywords) || card.faces.iter().any(|f| !local_keywords(f.keywords)) {
        return Some("KeywordSet");
    }
    if card.faces.iter().any(|f| !f.enter_modifiers.is_empty()) {
        return Some("EnterModifier");
    }
    if card.faces.len() != 1
        || card.faces.iter().any(|f| {
            !f.alternative_costs.is_empty()
                || !f.additional_costs.is_empty()
                || !f.mandatory_additional_costs.is_empty()
                || f.gift.is_some()
                || f.casualty.is_some()
                || f.bargain
                || f.has_face_down_cast()
                || f.meld_partner.is_some()
        })
    {
        return Some("Casting");
    }
    let mut reason = None;
    card.any_part(&mut |part| {
        reason = check(part);
        reason.is_some()
    });
    reason
}

fn local_keywords(keys: baylee_cards_dsl::KeywordSet) -> bool {
    use baylee_cards_dsl::KeywordSet as K;
    const VERIFIED: u128 = K::FLYING.bits()
        | K::FIRST_STRIKE.bits()
        | K::DOUBLE_STRIKE.bits()
        | K::DEATHTOUCH.bits()
        | K::HASTE.bits()
        | K::HEXPROOF.bits()
        | K::INDESTRUCTIBLE.bits()
        | K::LIFELINK.bits()
        | K::MENACE.bits()
        | K::REACH.bits()
        | K::TRAMPLE.bits()
        | K::VIGILANCE.bits()
        | K::DEFENDER.bits()
        | K::FLASH.bits()
        | K::SHROUD.bits()
        | K::FEAR.bits()
        | K::INTIMIDATE.bits()
        | K::SHADOW.bits()
        | K::HORSEMANSHIP.bits()
        | K::INFECT.bits()
        | K::WITHER.bits()
        | K::SKULK.bits()
        | K::CHANGELING.bits()
        | K::UNBLOCKABLE.bits()
        | K::UNCOUNTERABLE.bits();
    keys.bits() & !VERIFIED == 0
}

fn ordinary_target(req: Option<TargetReq>) -> bool {
    req.is_none_or(|r| r.chooser == TargetChooser::Controller)
}

fn local_mana(source: &ManaSource) -> bool {
    matches!(
        source,
        ManaSource::Fixed(_)
            | ManaSource::Choice(_)
            | ManaSource::IntrinsicBasicLandTypes
            | ManaSource::CommanderIdentity
    )
}

fn check(part: Part<'_>) -> Option<&'static str> {
    let (route, family) = match part {
        Part::Ability(AbilityDef::Replacement(rule)) => inventory::replacementrule(rule),
        Part::Ability(AbilityDef::Activated {
            cost,
            targets,
            second_targets: None,
            third_targets: None,
            cost_reduction: None,
            zone: ActivationZone::Battlefield,
            ..
        }) if ordinary_target(*targets)
            && cost
                .parts
                .iter()
                .all(|part| matches!(part, CostPart::TapSelf | CostPart::SacrificeSelf)) =>
        {
            return None;
        }
        Part::Ability(
            AbilityDef::Spell {
                targets,
                second_targets: None,
                third_targets: None,
                ..
            }
            | AbilityDef::Triggered {
                targets,
                second_targets: None,
                third_targets: None,
                zone: TriggerZone::Battlefield,
                ..
            },
        ) if ordinary_target(*targets) => return None,
        Part::Effect(baylee_cards_dsl::Effect::PumpTarget { keywords: keys, .. })
        | Part::Modifier(baylee_cards_dsl::Modifier::AddKeyword(keys))
            if !local_keywords(*keys) =>
        {
            return Some("KeywordSet");
        }
        Part::Effect(baylee_cards_dsl::Effect::AddMana { source, .. }) if !local_mana(source) => {
            return Some("ManaSource");
        }
        Part::Effect(effect) => inventory::effect(effect),
        Part::Trigger(trigger) => inventory::trigger(trigger),
        Part::Condition(condition) => inventory::condition(condition),
        Part::Modifier(modifier) => inventory::modifier(modifier),
        Part::Ability(AbilityDef::Static(_))
        | Part::Amount(
            Amount::Fixed(_)
            | Amount::X
            | Amount::CountOf {
                zone: ZoneSel::Battlefield,
                ..
            }
            | Amount::NegXFixed(_)
            | Amount::TargetPower
            | Amount::TargetToughness
            | Amount::SourcePower,
        )
        | Part::Filter(
            Filter::Any
            | Filter::This
            | Filter::Another
            | Filter::And(_)
            | Filter::Or(_)
            | Filter::Not(_)
            | Filter::HasType(_)
            | Filter::LacksType(_)
            | Filter::HasSubtype(_)
            | Filter::HasNonbasicLandType
            | Filter::HasSupertype(_)
            | Filter::HasColor(_)
            | Filter::IsColorless
            | Filter::IsToken
            | Filter::ControlledByYou
            | Filter::ControlledByOpponent
            | Filter::ControlledByYourTeam,
        )
        | Part::Target(
            TargetSpec::Object(_)
            | TargetSpec::AnyPlayer
            | TargetSpec::AnyTarget
            | TargetSpec::AnyOpponent
            | TargetSpec::AnyTeammate
            | TargetSpec::Player(_)
            | TargetSpec::ThisObject
            | TargetSpec::Spell(_)
            | TargetSpec::EventObject
            | TargetSpec::CardInGraveyard(..),
        ) => return None,
        Part::Ability(_) => return Some("AbilityDef"),
        Part::Amount(_) => return Some("Amount"),
        Part::Filter(_) => return Some("Filter"),
        Part::Target(_) => return Some("TargetSpec"),
        Part::CastZones(_) | Part::Metric(_) => return Some("Casting"),
    };
    (route == Route::Refuse).then_some(family)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Independent of the admission decision. Every family starts closed.
    // The test named above its group exercises the route on both sides
    // of the boundary. The registry walk below checks the closed families.
    pub(super) fn tested_route(family: &str) -> Route {
        match family {
            // families::all_admitted_trigger_events_have_a_range_check
            "Trigger::Attacks"
            | "Trigger::BecomesBlocked"
            | "Trigger::BecomesBlockedBy"
            | "Trigger::Blocks"
            | "Trigger::BlocksCreature"
            | "Trigger::Dies"
            | "Trigger::Draws"
            | "Trigger::EntersBattlefield"
            | "Trigger::LeavesBattlefield"
            | "Trigger::SpellCast"
            | "Trigger::StepBegin" => Route::Event,
            // choices::all_admitted_targeted_effects_go_through_the_offer_and_the_answer
            "Effect::DealDamage"
            | "Effect::Destroy"
            | "Effect::Exile"
            | "Effect::PumpTarget"
            | "Effect::ReturnToHand" => Route::Targets,
            // families::only_players_in_range_draw_or_gain_life, local_conditions_stay_local
            // and the land activations in each full game
            "Effect::AddMana"
            | "Effect::DrawCards"
            | "Effect::GainLife"
            | "Condition::CountersOnSelf"
            | "Condition::LifeAtMost"
            | "Condition::LifeBelowStarting"
            | "Condition::YourTurn" => Route::Local,
            // families::player_modifiers_follow_the_controller_of_the_effect
            // and scope::cr801_10_and_11_count_and_affect_only_within_reach
            "Effect::DrawCardsFor"
            | "Effect::GainLifeFor"
            | "Effect::LoseLife"
            | "Modifier::NamedPlayersCantLose"
            | "Modifier::PlayerHexproof"
            | "Modifier::PlayersCantWin" => Route::Players,
            // families::mass_exile_and_destruction_by_mana_value_stop_at_the_boundary
            // and the count and sweep in scope
            "Effect::DestroyAll"
            | "Effect::DestroyAllWithManaValue"
            | "Effect::ExileAll"
            | "Condition::ControlCount"
            | "Condition::ControlCountAtMost"
            | "Condition::OpponentControlCount" => Route::Battlefield,
            // families and scope exercise entry, departure and counter placement.
            "ReplacementRule::DoubleCounterPlacement"
            | "ReplacementRule::EnterTapped"
            | "ReplacementRule::EnterUntapped"
            | "ReplacementRule::ExileOpponentsGraveyard" => Route::Replacement,
            // families and scope exercise projections and untap and attack restrictions.
            "Modifier::AddKeyword"
            | "Modifier::CantAttack"
            | "Modifier::DoesNotUntap"
            | "Modifier::ModifyPT"
            | "Modifier::SetPT" => Route::Layer,
            // scope::cr801_13_unspecified_shield_requires_both_ends_in_reach
            "Effect::PreventAllCombatDamageThisTurn" => Route::Shield,
            // results and families::lose_game_takes_the_emperors_team
            "Effect::WinGame" | "Effect::DrawGame" | "Effect::LoseGame" => Route::Result,
            _ => Route::Refuse,
        }
    }

    #[test]
    fn every_printed_refused_family_blocks_the_entire_card() {
        let mut families = std::collections::BTreeSet::new();
        let mut admitted = 0;
        let mut total = 0;
        for def in baylee_cards::all() {
            total += 1;
            let refusal = unsupported(def);
            admitted += usize::from(refusal.is_none());
            def.any_part(&mut |part| {
                let (route, name) = match part {
                    Part::Effect(e) => inventory::effect(e),
                    Part::Trigger(t) => inventory::trigger(t),
                    Part::Ability(AbilityDef::Replacement(r)) => inventory::replacementrule(r),
                    Part::Condition(c) => inventory::condition(c),
                    Part::Modifier(m) => inventory::modifier(m),
                    _ => return false,
                };
                families.insert(name);
                if route == Route::Refuse {
                    assert!(refusal.is_some(), "{} admitted with {name}", def.name());
                }
                false
            });
        }
        assert!(admitted > 0 && admitted < total);
        eprintln!(
            "{admitted} of {total} definitions admitted, {} distinct printed families checked",
            families.len()
        );
    }
}
