//! A target on the stack of several kinds, and "that targets you".

use super::{read, refused};

fn counter(rest: &str) -> String {
    format!("Name:Hush\nManaCost:1 U\nTypes:Instant\nA:SP$ Counter | {rest}")
}

#[track_caller]
fn says(script: &str, needles: &[&str]) {
    let body = read(script);
    let said = format!("{}{}", body.statics, body.abilities.join("\n"));
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

#[test]
fn an_ability_or_a_spell_of_a_kind() {
    says(
        &counter("TargetType$ Activated,Triggered,Spell.nonCreature | ValidTgts$ Card,Emblem"),
        &[
            "Filter::Or(&[Filter::ActivatedAbilityFrom(&Filter::Any), Filter::TriggeredAbilityFrom(&Filter::Any), Filter::NONCREATURE])",
            "TargetSpec::SpellOrAbility(&TARGET",
            "Effect::CounterTargetSpellOrAbility",
        ],
    );
    // An activated ability has no colour either and is not named.
    says(
        &counter("TargetType$ Spell.Colorless,Triggered | ValidTgts$ Card,Emblem"),
        &[
            "Filter::TriggeredAbilityFrom(&Filter::Any), Filter::And(&[",
            "Filter::Not(&Filter::ActivatedAbilityFrom(&Filter::Any))",
        ],
    );
    says(
        &counter("TargetType$ Instant,Sorcery,Triggered | ValidTgts$ Card,Emblem"),
        &[
            "Filter::HasType(TypeSet::INSTANT)",
            "Filter::HasType(TypeSet::SORCERY)",
        ],
    );
    assert!(refused(&counter(
        "TargetType$ Triggered,Spell.Legendary | ValidTgts$ Creature"
    )));
}

#[test]
fn a_spell_that_targets_you() {
    says(
        &counter("TargetType$ Spell | ValidTgts$ Card | TargetValidTargeting$ You"),
        &["TargetSpec::Spell(", "Filter::TargetsYou"],
    );
    says(
        &counter(
            "TargetType$ Spell | ValidTgts$ Card | TargetValidTargeting$ Permanent.YouCtrl+inRealZoneBattlefield,You",
        ),
        &["Filter::Or(&[Filter::TargetsYou, Filter::TargetsPermanentYouControl])"],
    );
    assert!(refused(&counter(
        "TargetType$ Spell | ValidTgts$ Card | TargetValidTargeting$ Player"
    )));
}

/// "Another target player" and its like keep every effect's "target player"
/// and say the rest in the target.
#[test]
fn a_target_player_of_whom_more_is_said() {
    let script = |who: &str| {
        format!(
            "Name:Probe Collector\nManaCost:B\nTypes:Creature Human\nPT:1/1\n\
             A:AB$ LoseLife | Cost$ B | ValidTgts$ {who} | LifeAmount$ 1"
        )
    };
    for (who, test) in [
        ("Player.Other", "PlayerTest::OtherThan(PlayerRel::You)"),
        ("Player.LostLifeThisTurn", "PlayerTest::LostLifeThisTurn"),
        (
            "Player.wasDealtDamageThisTurnBySource",
            "PlayerTest::DealtDamageBySource { combat: false }",
        ),
        (
            "Player.!CardOwner",
            "PlayerTest::OtherThan(PlayerRel::OwnerOfSource)",
        ),
    ] {
        says(&script(who), &[&format!("TargetSpec::PlayerWho({test})")]);
    }
    assert!(read(&script("Player")).abilities[0].contains("TargetSpec::AnyPlayer"));
    // Of no trigger's player there is nothing to say here.
    assert!(refused(&script("Player.!TriggeredActivator")));
}

/// Who can't block is asked of power and toughness as blockers are declared,
/// which a keyword given earlier cannot answer.
#[test]
fn a_group_held_back_by_its_numbers_is_a_rule() {
    let script = |valid: &str| {
        format!(
            "Name:Probe Stare\nManaCost:R\nTypes:Sorcery\n\
             A:SP$ Effect | StaticAbilities$ Held\n\
             SVar:Held:Mode$ CantBlock | ValidCard$ {valid}"
        )
    };
    says(
        &script("Creature.powerLTtoughness"),
        &["Modifier::CantBlock(&Filter::Any)"],
    );
    says(&script("Creature"), &["KeywordSet::CANT_BLOCK"]);
}

/// "Target player loses the game", and the player a trigger or an Aura is
/// about (CR 104.3e).
#[test]
fn another_player_loses_the_game() {
    let lost = |who: &str| {
        format!("Effect::AsPlayer {{ who: PlayerRel::{who}, effects: &[Effect::LoseGame] }}")
    };
    let door = "Name:Probe Door\nManaCost:5\nTypes:Artifact\n\
                A:AB$ LosesGame | Cost$ T Sac<1/CARDNAME> | ValidTgts$ Player";
    says(door, &[&lost("Chosen")]);
    let blade = "Name:Probe Killer\nManaCost:B\nTypes:Creature Human\nPT:1/1\n\
                 T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | \
                 CombatDamage$ True | Execute$ TrigLose\n\
                 SVar:TrigLose:DB$ LosesGame | Defined$ TriggeredTarget";
    says(blade, &["effects: &[Effect::LoseGame]"]);
}

/// Within a second target's scope an amount is about that target, so damage
/// measured by the first one is not read as if it were.
#[test]
fn damage_measured_by_the_first_of_two_targets_is_refused() {
    let script = |measured: &str| {
        format!(
            "Name:Probe Thunder\nManaCost:2 W\nTypes:Instant\nK:Kicker:R\n\
             A:SP$ Destroy | ValidTgts$ Artifact | SubAbility$ Hurt\n\
             SVar:Hurt:DB$ DealDamage | Condition$ Kicked | ValidTgts$ Creature | NumDmg$ X | \
             TargetMin$ Y | TargetMax$ Y\n\
             SVar:X:{measured}$CardManaCost\nSVar:Y:Count$Kicked.1.0"
        )
    };
    says(&script("Targeted"), &["amount: Amount::TargetCmc"]);
    assert!(refused(&script("ParentTargeted")));
}

/// "Target permanent or suspended card" reaches the battlefield and exile.
#[test]
fn a_permanent_or_a_suspended_card() {
    let script = |step: &str| {
        format!(
            "Name:Probe Clock\nManaCost:1 U\nTypes:Instant\nA:SP$ {step} | TgtZone$ Battlefield,Exile"
        )
    };
    let any = "Permanent.inZoneBattlefield,Card.suspended";
    says(
        &script(&format!(
            "RemoveCounter | ValidTgts$ {any} | CounterType$ TIME | CounterNum$ 2"
        )),
        &[
            "subject: RemoveCounterSubject::Targets, kind: Some(CounterKind::Time)",
            "TargetSpec::PermanentOrSuspended(&Filter::Any)",
        ],
    );
    let timed = "Permanent.counters_GE1_TIME+inZoneBattlefield,Card.suspended";
    says(
        &script(&format!(
            "PutCounter | ValidTgts$ {timed} | CounterType$ TIME | CounterNum$ 2"
        )),
        &[
            "CounterKind::Time, 1)",
            "TargetSpec::PermanentOrSuspended(&TARGET",
        ],
    );
    says(
        &script(&format!(
            "ChangeZone | ValidTgts$ {} | Destination$ Hand",
            any.replace("Permanent.", "Permanent.nonLand+")
        )),
        &["Effect::bounce(TargetSpec::PermanentOrSuspended(&"],
    );
    // A tapped one would have to be asked of the permanent alone.
    assert!(refused(&script(&format!(
        "RemoveCounter | ValidTgts$ {} | CounterType$ TIME | CounterNum$ 2",
        any.replace("Permanent.", "Permanent.tapped+")
    ))));
}
