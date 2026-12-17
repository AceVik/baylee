//! "If an opponent cast three or more spells this turn, you may pay {0}
//! rather than pay this spell's mana cost. Exile any number of target
//! spells." (Mindbreak Trap): a per-player count compared against one, read
//! as the highest one player reaches, and a target maximum counting the
//! stack. The scripts are written for these tests, in the reference's
//! syntax.

use super::*;

const TRAP: &str = "Name:Probe Trap\nManaCost:3 U U\nTypes:Instant Trap\n\
     S:Mode$ AlternativeCost | ValidSA$ Spell.Self | EffectZone$ All | Cost$ 0 | CheckSVar$ Busy | Description$ If an opponent cast four or more spells this turn, you may pay {0} rather than pay this spell's mana cost.\n\
     A:SP$ ChangeZone | TargetType$ Spell | ValidTgts$ Card | TgtZone$ Stack | Origin$ Stack | Destination$ Exile | TargetMin$ 0 | TargetMax$ Many | SpellDescription$ Exile any number of target spells.\n\
     SVar:Busy:PlayerCountOpponents$ConditionGE4 SpellsCastThisTurn\n\
     SVar:Many:Count$ValidStack Card";

#[test]
fn one_opponents_casts_unlock_the_alternative_cost() {
    let body = read(TRAP);
    assert_eq!(
        body.alternative_costs,
        vec![
            "AlternativeCost { cost: cost!(\"{0}\"), condition: AltCondition::If(&Condition::AmountAtLeast(\
             Amount::HighestSpellsCastThisTurn(PlayerRel::EachOpponent), 4)) }"
                .to_string()
        ]
    );
}

#[test]
fn a_maximum_counting_the_stack_is_any_number_of_target_spells() {
    let body = read(TRAP);
    assert_eq!(body.abilities.len(), 1, "{:?}", body.abilities);
    assert!(
        body.abilities[0].contains("Effect::exile(TargetSpec::Spell(&Filter::Any))")
            && body.abilities[0]
                .contains("targets = Some(TargetReq::up_to(TargetSpec::Spell(&Filter::Any), 255))"),
        "{}",
        body.abilities[0]
    );
    // A count of something other than the stack is no "any number".
    assert!(refused(
        &TRAP.replace("Count$ValidStack Card", "Count$ValidHand Card")
    ));
}

/// The same count compared the other way, a count of all players, and the
/// bound a cost reduction reads (Ertai's Scorn's shape); a property the rule
/// does not know stays refused.
#[test]
fn the_player_count_reads_for_players_and_the_other_comparison() {
    use crate::scriptgen::player_count::player_count_condition_of;
    assert_eq!(
        player_count_condition_of("PlayerCountPlayers$ConditionGE2 SpellsCastThisTurn", "GE1")
            .as_deref(),
        Some(
            "Condition::AmountAtLeast(Amount::HighestSpellsCastThisTurn(PlayerRel::EachPlayer), 2)"
        )
    );
    assert_eq!(
        player_count_condition_of(
            "PlayerCountOpponents$ConditionGE3 SpellsCastThisTurn",
            "EQ0"
        )
        .as_deref(),
        Some(
            "Condition::Not(&Condition::AmountAtLeast(Amount::HighestSpellsCastThisTurn(PlayerRel::EachOpponent), 3))"
        )
    );
    assert!(
        player_count_condition_of(
            "PlayerCountOpponents$ConditionGE3 SpellsCastThisTurn",
            "GE2"
        )
        .is_none(),
        "two opponents reaching the bound is another sentence"
    );
    assert!(
        player_count_condition_of(
            "PlayerCountOpponents$ConditionLE3 SpellsCastThisTurn",
            "GE1"
        )
        .is_none()
    );
    assert!(
        player_count_condition_of("PlayerCountOpponents$ConditionGE3 CardsDrawn", "GE1").is_none()
    );

    let reduced = read(
        "Name:Probe Scorn\nManaCost:2 U U\nTypes:Instant\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | CheckSVar$ Busy | Type$ Spell | Amount$ 1 | Color$ U | EffectZone$ All | Description$ This spell costs {U} less to cast if an opponent cast three or more spells this turn.\n\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | SpellDescription$ Counter target spell.\n\
         SVar:Busy:PlayerCountOpponents$ConditionGE3 SpellsCastThisTurn",
    );
    assert!(
        reduced.abilities[0].contains(
            "condition = Some(Condition::AmountAtLeast(Amount::HighestSpellsCastThisTurn(PlayerRel::EachOpponent), 3))"
        ),
        "{:?}",
        reduced.abilities
    );
}
