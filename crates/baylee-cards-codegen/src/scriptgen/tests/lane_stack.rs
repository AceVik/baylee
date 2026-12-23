//! Targets on the stack said by several kinds, and a reflexive trigger's
//! target of the damaged player (`scriptgen/lane_stack.rs`).

use super::{read, read_with_tokens, refused, refused_with_tokens};

#[track_caller]
fn holds(script: &str, parts: &[&str]) {
    let card = read(script);
    let text = format!("{:?}", (&card.statics, &card.abilities));
    for part in parts {
        assert!(text.contains(part), "{part} in {text}");
    }
}

fn denial(api: &str, kinds: &str) -> String {
    let rest = if api == "CopySpellAbility" {
        " | MayChooseTarget$ True"
    } else {
        ""
    };
    format!(
        "Name:Test Denial\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ {api} | TargetType$ {kinds} | ValidTgts$ Card,Emblem{rest}\n\
         Oracle:You may choose new targets for the copy."
    )
}

#[test]
fn a_target_is_an_ability_or_some_spell() {
    for (kinds, abilities, spell) in [
        (
            "Activated,Triggered,Spell.Legendary",
            "Filter::Or(&[Filter::AbilityFrom(&Filter::Any), ".to_string(),
            "SupertypeSet::LEGENDARY",
        ),
        (
            "Activated,Triggered,Spell.nonCreature",
            "Filter::Or(&[Filter::AbilityFrom(&Filter::Any), ".to_string(),
            "NONCREATURE",
        ),
        (
            "Spell.Colorless,Triggered",
            "Filter::Or(&[Filter::TriggeredAbilityFrom(&Filter::Any), ".to_string(),
            "Color",
        ),
        (
            "Spell.Instant,Spell.Sorcery,Activated,Triggered",
            "Filter::Or(&[Filter::AbilityFrom(&Filter::Any), ".to_string(),
            "INSTANT",
        ),
    ] {
        holds(
            &denial("Counter", kinds),
            &[
                &abilities,
                spell,
                "Filter::And(&[Filter::Not(&Filter::AbilityFrom(&Filter::Any)), ",
                "TargetSpec::SpellOrAbility(&TARGET",
            ],
        );
    }
    holds(
        &denial("CopySpellAbility", "Activated,Triggered,Instant,Sorcery"),
        &[
            "Filter::AbilityFrom(&Filter::Any), ",
            "TargetSpec::SpellOrAbility(&TARGET",
            "Effect::CopySpellOrAbility",
        ],
    );
    // What was read before needs none of it.
    let plain = read(&denial("Counter", "Spell,Activated,Triggered"));
    let text = format!("{:?}", (&plain.statics, &plain.abilities));
    assert!(!text.contains("Filter::AbilityFrom"), "{text}");
    for unknown in ["Spell.Weird,Triggered", "Spell.Colorless,Loyalty"] {
        assert!(refused(&denial("Counter", unknown)), "{unknown}");
    }
}

/// "Copy target instant or sorcery spell" without the word that says it is
/// one on the stack.
#[test]
fn a_spell_of_a_type_is_copied() {
    let copies = |valid: &str| {
        format!(
            "Name:Test Mage\nManaCost:1 U U\nTypes:Creature Human Wizard\nPT:2/2\n\
             A:AB$ CopySpellAbility | Cost$ 1 U | ValidTgts$ {valid} | MayChooseTarget$ True\n\
             Oracle:Copy target instant or sorcery spell. You may choose new targets for the copy."
        )
    };
    for valid in ["Instant,Sorcery", "Instant.YouCtrl,Sorcery.YouCtrl"] {
        holds(
            &copies(valid),
            &[
                "TargetSpec::Spell(",
                "Effect::CopyTargetSpell { mods: &[] }",
            ],
        );
    }
    assert!(refused(&copies("Instant,Creature")));
}

fn gust(valid: &str) -> String {
    format!(
        "Name:Test Gust\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ ChangeZone | ValidTgts$ {valid} | TgtZone$ Battlefield,Stack \
         | Origin$ Battlefield,Stack | Destination$ Hand"
    )
}

/// The same words of the spell and of the permanent are one filter.
#[test]
fn a_spell_or_a_permanent_is_said_once() {
    holds(
        &gust("Permanent.cmcGE1,Card.inZoneStack+cmcGE1"),
        &["TargetSpec::StackOrBattlefield(&TARGET", "Filter::Cmc"],
    );
    holds(
        &gust("Card.inZoneStack+Red,Card.inZoneStack+Green,Permanent.Red,Permanent.Green"),
        &["TargetSpec::StackOrBattlefield(&TARGET", "Filter::Or(&["],
    );
    for apart in [
        "Permanent.cmcGE1,Card.inZoneStack+cmcGE2",
        "Card.inZoneStack+Red,Permanent.Red,Permanent.Green",
        "Permanent.Red+nonLand,Permanent.Green,Card.inZoneStack+Red,Card.inZoneStack+Green",
    ] {
        assert!(refused(&gust(apart)), "{apart}");
    }
}

fn silencer(head: &str, valid: &str) -> String {
    format!(
        "Name:Test Silencer\nManaCost:3 B\nTypes:Creature Human Ninja\nPT:2/1\n\
         T:{head} | Execute$ TrigImmediate | OptionalDecider$ You\n\
         SVar:TrigImmediate:AB$ ImmediateTrigger | Cost$ Discard<1/Creature> | Execute$ TrigDestroy\n\
         SVar:TrigDestroy:DB$ Destroy | ValidTgts$ {valid}"
    )
}

#[test]
fn a_reflexive_trigger_aims_at_the_damaged_player() {
    const DAMAGE: &str = "Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player \
                          | CombatDamage$ True";
    const THEIRS: &str = "Creature.ControlledBy Spawner>TriggeredTarget,\
                          Planeswalker.ControlledBy Spawner>TriggeredTarget";
    holds(
        &silencer(DAMAGE, THEIRS),
        &[
            "TargetSpec::ObjectOfEventPlayer(&Filter::CREATURE_OR_PLANESWALKER)",
            "remember: TriggerRemember::EventObject",
        ],
    );
    // One alternative of anybody's, and an event about no player.
    assert!(refused(&silencer(
        DAMAGE,
        "Creature.ControlledBy Spawner>TriggeredTarget,Planeswalker"
    )));
    assert!(refused(&silencer(
        "Mode$ Attacks | ValidCard$ Card.Self",
        THEIRS
    )));
}

/// "If that creature is attacking": the target named inside the filter is
/// the target named beside it.
#[test]
fn a_condition_is_about_the_target() {
    let spell = |first: &str, rest: &str| {
        format!("Name:Test Crack\nManaCost:1 R\nTypes:Instant\nA:SP$ {first}\n{rest}")
    };
    let attacking = spell(
        "Tap | ValidTgts$ Creature | SubAbility$ Burn",
        "SVar:Burn:DB$ DealDamage | Defined$ TargetedController | NumDmg$ 2 \
         | ConditionPresent$ Creature.targetedBy+attacking | ConditionCompare$ GE1",
    );
    holds(
        &attacking,
        &["Condition::ObjectMatches { what: &TargetSpec::Object(&Filter::Any), filter: "],
    );
    let either = |count: &str| {
        spell(
            "GainControl | ValidTgts$ Creature | LoseControl$ EOT | ConditionCheckSVar$ X",
            &format!("SVar:X:{count}\nSVar:Y:Count$Valid Goblin.Other+YouCtrl"),
        )
    };
    holds(
        &either("Count$Valid Creature.targetedBy+powerLE2/Plus.Y"),
        &[
            "Condition::Any(&[Condition::ObjectMatches { what: ",
            "Filter::PowerAtMost(2)",
        ],
    );
    assert!(refused(&either(
        "Count$Valid Creature.targetedBy+powerLE2/Times.Y"
    )));
}

/// "Where X is the number of creatures those opponents control": one number
/// for all of them, on a card that names several.
#[test]
fn several_players_creatures_are_one_number() {
    let calls = |sub: &str| {
        format!(
            "Name:Test Call\nManaCost:2 W\nTypes:Instant\n\
             A:SP$ TargetOnly | ValidTgts$ Opponent | TargetMin$ 0 | TargetMax$ Most \
             | SubAbility$ Rest\n\
             SVar:Most:PlayerCountOpponents$Amount\n\
             SVar:Rest:{sub}\n\
             SVar:X:Count$Valid Creature.TargetedPlayerCtrl"
        )
    };
    holds(
        &calls("DB$ Draw | NumCards$ X"),
        &[
            "TargetReq::up_to(TargetSpec::AnyOpponent, 255)",
            "Amount::CountOf { filter: &THEIRS",
            "Filter::ControlledBy(PlayerRel::Chosen)])",
        ],
    );
    // An amount each of them has of their own.
    assert!(refused(&calls(
        "DB$ Mill | Defined$ Targeted | NumCards$ X"
    )));
}

#[test]
fn the_targeted_players_creatures_are_dealt_damage() {
    let gale = |more: &str| {
        format!(
            "Name:Test Gale\nManaCost:R\nTypes:Sorcery\n\
             A:SP$ Draw | Defined$ You | ValidTgts$ Player | SubAbility$ Burn\n\
             SVar:Burn:DB$ DamageAll | NumDmg$ 1 \
             | ValidCards$ Creature.White+TargetedPlayerCtrl,Creature.Blue+TargetedPlayerCtrl{more}"
        )
    };
    holds(
        &gale(""),
        &[
            "Effect::DealDamageEach { amount: Amount::Fixed(1), filter: &EACH",
            "Filter::ControlledBy(PlayerRel::Chosen)])",
        ],
    );
    assert!(refused(&gale(
        " | SubAbility$ Resolve\nSVar:Resolve:DB$ DamageResolve"
    )));
}

/// "And 3 damage to up to one target creature that player or that
/// planeswalker's controller controls."
#[test]
fn a_second_target_belongs_to_the_firsts_player() {
    let soul = |least: &str| {
        format!(
            "Name:Test Soul\nManaCost:4 R R\nTypes:Creature Avatar\nPT:6/6\n\
             A:AB$ DealDamage | Cost$ 3 R R | ValidTgts$ Player,Planeswalker | NumDmg$ 3 \
             | SubAbility$ More\n\
             SVar:More:DB$ DealDamage | ValidTgts$ Creature.ControlledBy TargetedOrController \
             | {least}NumDmg$ 3"
        )
    };
    holds(
        &soul("TargetMin$ 0 | TargetMax$ 1 | "),
        &[
            "second_targets = Some(TargetReq::up_to_one(TargetSpec::ObjectOfFirstTargetsPlayer(",
            "Effect::WithSecondTarget(&[",
        ],
    );
    assert!(refused(&soul("")));
}

#[test]
fn you_and_the_targeted_opponent_each_create_one() {
    let gift = |who: &str| {
        format!(
            "Name:Test Gift\nManaCost:1 R\nTypes:Instant\n\
             A:SP$ Token | ValidTgts$ {who} | TokenOwner$ TargetedAndYou | TokenScript$ r_1_1_goblin"
        )
    };
    let card = read_with_tokens(&gift("Opponent"));
    assert!(
        card.abilities[0]
            .contains("Effect::CreateTokensFor { player: PlayerRel::YouAndTargetOpponent, "),
        "{:?}",
        card.abilities
    );
    // The engine's word is about an opponent.
    assert!(refused_with_tokens(&gift("Player")));
}
