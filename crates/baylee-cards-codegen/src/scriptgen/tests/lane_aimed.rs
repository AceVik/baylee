//! Spells and abilities by what they target (`scriptgen/lane_aimed.rs`).

use super::{read, refused};

#[track_caller]
fn holds(script: &str, parts: &[&str]) {
    let card = read(script);
    let text = format!("{:?}", (&card.statics, &card.abilities));
    for part in parts {
        assert!(text.contains(part), "{part} in {text}");
    }
}

fn counter(kind: &str, aimed: &str) -> String {
    format!(
        "Name:Test Denial\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ {kind} | ValidTgts$ Card | TargetValidTargeting$ {aimed}"
    )
}

#[test]
fn a_spell_is_countered_for_what_it_targets() {
    for (aimed, filter) in [
        ("You", "Filter::TargetsPlayer(PlayerRel::You)"),
        ("Player", "Filter::TargetsPlayer(PlayerRel::EachPlayer)"),
        (
            "Creature.inRealZoneBattlefield",
            "Filter::TargetsPermanent(&Filter::CREATURE)",
        ),
        (
            "Permanent.YouCtrl+inRealZoneBattlefield,You",
            "Filter::Or(&[Filter::TargetsPermanent(&Filter::ControlledByYou), \
             Filter::TargetsPlayer(PlayerRel::You)])",
        ),
    ] {
        holds(
            &counter("Spell", aimed),
            &[filter, "TargetSpec::Spell(", "Effect::CounterTargetSpell"],
        );
    }
    holds(
        &counter(
            "Spell,Activated,Triggered",
            "You,Creature.YouCtrl+inRealZoneBattlefield",
        ),
        &[
            "Filter::TargetsPlayer(PlayerRel::You), Filter::TargetsPermanent(",
            "TargetSpec::SpellOrAbility(",
        ],
    );
    // What was read before is read the same way.
    holds(
        &counter("Spell", "Creature.YouCtrl+inRealZoneBattlefield"),
        &["Filter::TargetsYouControl(&Filter::CREATURE)"],
    );
}

#[test]
fn what_a_spell_targets_is_said_with_its_zone() {
    for aimed in [
        "Creature",
        "Creature.inZoneGraveyard",
        "Creature.YouDontCtrl",
    ] {
        assert!(refused(&counter("Spell", aimed)), "{aimed}");
    }
}

#[test]
fn a_target_is_changed_to_what_the_card_says() {
    let change = |rest: &str| {
        format!("Name:Test Turn\nManaCost:1 U\nTypes:Instant\nA:SP$ ChangeTargets | {rest}")
    };
    holds(
        &change(
            "TargetType$ Spell.numTargets EQ1 | TargetValidTargeting$ Player | ValidTgts$ Card \
             | TargetRestriction$ Player",
        ),
        &[
            "Filter::And(&[Filter::WithSingleTarget, \
             Filter::TargetsPlayer(PlayerRel::EachPlayer)])",
            "Effect::ChangeTargetToPlayer",
        ],
    );
    holds(
        &change(
            "TargetType$ Spell | ValidTgts$ Card | TargetRestriction$ Creature.Other \
             | ConditionTargetValidTargeting$ Creature.inZoneBattlefield \
             | ConditionTargetsSingleTarget$ True",
        ),
        &[
            "Filter::And(&[Filter::WithSingleTarget, \
             Filter::TargetsPermanent(&Filter::CREATURE)])",
            "Effect::IfTargetMatches { filter: &IF_AIMED",
            "then: &[Effect::ChangeTarget { to: &Filter::CREATURE }]",
        ],
    );
    holds(
        "Name:Test Slip\nManaCost:3 U\nTypes:Creature Shapeshifter\nPT:3/3\n\
         A:AB$ ChangeTargets | Cost$ U | TargetType$ SpellAbility.numTargets EQ1+IsTargeting Self \
         | ValidTgts$ Card,Emblem",
        &[
            "Filter::And(&[Filter::WithSingleTarget, \
             Filter::TargetsPermanent(&Filter::This)])",
            "TargetSpec::SpellOrAbility(",
            "Effect::ChangeTarget { to: &Filter::Any }",
        ],
    );
    for other in [
        "TargetType$ Spell | ValidTgts$ Card | TargetRestriction$ Player",
        "TargetType$ Spell | ValidTgts$ Card | TargetRestriction$ Creature \
         | ConditionTargetValidTargeting$ Creature.inZoneBattlefield",
        "TargetType$ Spell.numTargets EQ1 | ValidTgts$ Card | TargetRestriction$ Creature \
         | RandomTarget$ True",
    ] {
        assert!(refused(&change(other)), "{other}");
    }
}
