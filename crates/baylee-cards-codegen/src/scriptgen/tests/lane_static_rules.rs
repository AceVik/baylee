//! Lane "statics": sentences read as `Modifier::Rule`, the printed beam me up
//! cost, and beside each the nearest sentence that is still refused.

use super::*;

fn creature(line: &str) -> String {
    format!("Name:Odd Goblin\nManaCost:1 R\nTypes:Creature Goblin\nPT:2/2\n{line}")
}

/// The one ability of an invented creature with this line.
#[track_caller]
fn ability(line: &str) -> String {
    let body = read(&creature(line));
    assert_eq!(body.abilities.len(), 1, "{:?}", body.abilities);
    body.abilities[0].clone()
}

#[test]
fn a_static_ability_names_whom_its_rule_is_about() {
    for (line, filter, rule) in [
        (
            "S:Mode$ IgnoreLegendRule | ValidCard$ Creature",
            "Filter::CREATURE",
            "NoLegendRule",
        ),
        ("S:Mode$ IgnoreLegendRule", "Filter::Any", "NoLegendRule"),
        (
            "S:Mode$ CanBlockIfShadow | ValidAttacker$ Creature.withShadow | ValidBlocker$ Creature.Self",
            "Filter::This",
            "BlocksDespiteShadow",
        ),
        (
            "S:Mode$ CanBlockIfReach | ValidAttacker$ Creature.Goblin | ValidBlocker$ Creature.Self",
            "Filter::This",
            "BlocksAsThoughWithReach(&",
        ),
        (
            "S:Mode$ CantAttach | ValidCard$ Card.Self | Target$ Creature.nonLegendary",
            "Filter::This",
            "CantBeAttachedTo(&",
        ),
        (
            "S:Mode$ ActivateAbilityAsIfHaste | ValidCard$ Creature.YouCtrl+inZoneBattlefield",
            "",
            "ActivatesAsThoughWithHaste",
        ),
        (
            "S:Mode$ CantBeBeamedUp | ValidCard$ Card.Self",
            "Filter::This",
            "CantBeBeamedUp",
        ),
    ] {
        let read = ability(line);
        assert!(
            read.contains(filter) && read.contains(&format!("Modifier::Rule(StaticRule::{rule}")),
            "{line}: {read}"
        );
    }
}

/// "The legend rule doesn't apply to permanents you control" was read before
/// there was a filter, and its cards keep their words.
#[test]
fn the_older_sentence_keeps_its_own_modifier() {
    assert!(
        ability("S:Mode$ IgnoreLegendRule | ValidCard$ Permanent.YouCtrl")
            .contains("Modifier::LegendRuleOff")
    );
}

#[test]
fn a_rule_may_stand_under_a_condition_and_not_under_a_stray_word() {
    let two = ability(
        "S:Mode$ IgnoreLegendRule | ValidCard$ Creature.Goblin | IsPresent$ Creature.Goblin | \
         PresentCompare$ EQ2",
    );
    assert!(
        two.contains("StaticRule::NoLegendRule") && two.contains("AmountCmp::Equal"),
        "{two}"
    );
    for line in [
        "S:Mode$ IgnoreLegendRule | ValidCard$ Creature | OnlyOnce$ True",
        "S:Mode$ CanBlockIfShadow | ValidAttacker$ Creature.Goblin | ValidBlocker$ Creature.Self",
        "S:Mode$ CanBlockIfShadow | ValidAttacker$ Creature.withShadow",
        "S:Mode$ CantAttach | ValidCard$ Card.Self",
        "S:Mode$ CantAttach | ValidCard$ Creature.Goblin | Target$ Card.Self",
        "S:Mode$ CantBeBeamedUp",
    ] {
        assert!(refused(&creature(line)), "{line}");
    }
}

#[test]
fn lands_and_searches_name_their_players() {
    let everyone = ability("S:Mode$ Continuous | Affected$ Player | AdjustLandPlays$ 1");
    assert!(
        everyone.contains(
            "Modifier::Rule(StaticRule::ExtraLandPlays { who: PlayerRel::EachPlayer, count: 1 })"
        ),
        "{everyone}"
    );
    assert!(
        ability("S:Mode$ Continuous | Affected$ You | AdjustLandPlays$ 1")
            .contains("Modifier::ExtraLandDrops(1)")
    );
    let nobody = ability("S:Mode$ Continuous | Affected$ Player | AddKeyword$ CantSearchLibrary");
    assert!(
        nobody.contains(
            "Modifier::Rule(StaticRule::CantSearchLibraries { who: PlayerRel::EachPlayer })"
        ),
        "{nobody}"
    );
    assert!(
        ability("S:Mode$ Continuous | Affected$ Opponent | AddKeyword$ CantSearchLibrary")
            .contains(
                "Modifier::Rule(StaticRule::CantSearchLibraries { who: PlayerRel::EachOpponent })"
            )
    );
}
