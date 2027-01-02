//! The words of a valid-string `filter_words` reads.

use super::{read, refused};

fn sorcery(line: &str) -> String {
    format!("Name:Kind Word\nManaCost:1 W\nTypes:Sorcery\n{line}")
}

#[track_caller]
fn says(script: &str, needles: &[&str]) {
    let body = read(script);
    let said = format!("{}{}", body.statics, body.abilities.join("\n"));
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

/// Typecycling is a cycling ability (CR 702.29f), so the two alternatives of
/// a script are one filter.
#[test]
fn a_card_with_an_ability_a_keyword_names() {
    let back = |valid: &str| {
        sorcery(&format!(
            "A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Hand | ValidTgts$ {valid}"
        ))
    };
    let cycling = back("Card.YouOwn+withCycling,Card.YouOwn+withTypeCycling");
    says(&cycling, &["Filter::WithAbility(NamedAbility::Cycling)"]);
    assert!(!format!("{:?}", read(&cycling).statics).contains("Filter::Or"));
    for (word, named) in [
        ("withFlashback", "Flashback"),
        ("withDisturb", "Disturb"),
        ("withConvoke", "Convoke"),
        ("withCascade", "Cascade"),
        ("withMutate", "Mutate"),
    ] {
        says(
            &back(&format!("Card.YouOwn+{word}")),
            &[&format!("Filter::WithAbility(NamedAbility::{named})")],
        );
    }
}

#[test]
fn a_creature_measured_against_itself() {
    let falls = |valid: &str| sorcery(&format!("A:SP$ Destroy | ValidTgts$ Creature.{valid}"));
    for (word, filter) in [
        (
            "powerLTtoughness",
            "Filter::PowerAgainstToughness(AmountCmp::LessThan)",
        ),
        (
            "!equalPT",
            "Filter::Not(&Filter::PowerAgainstToughness(AmountCmp::Equal))",
        ),
        ("totalPT_LE5", "Filter::PowerPlusToughnessAtMost(5)"),
    ] {
        says(&falls(word), &[filter]);
    }
    assert!(refused(&falls("totalPT_GE5")));
}

/// What follows the Aura is said of the Aura and not of the creature.
#[test]
fn an_aura_is_one_word_with_whose_it_is() {
    let draws = |valid: &str| {
        format!(
            "Name:Wax Seal\nManaCost:2 W\nTypes:Enchantment\n\
             S:Mode$ Continuous | Affected$ Creature.{valid} | AddKeyword$ Flying"
        )
    };
    let yours = draws("OppCtrl+EnchantedBy Aura.YouCtrl");
    says(
        &yours,
        &[
            "Filter::ControlledByOpponent",
            "Filter::HasAttached(&Filter::And(&[Filter::HasSubtype(subtypes::enchantment::AURA), Filter::ControlledByYou]))",
        ],
    );
    says(
        &draws("EnchantedBy Aura.Other"),
        &["Filter::HasSubtype(subtypes::enchantment::AURA), Filter::Another]))"],
    );
    assert!(refused(&draws("EnchantedBy Aura.OppCtrl")));
    // It wore the Aura as it died, and wears none now.
    assert!(refused(
        "Name:Wax Seal\nManaCost:2 W\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature.EnchantedBy Aura.YouCtrl | TriggerZones$ Battlefield | Execute$ One\n\
         SVar:One:DB$ Draw | NumCards$ 1"
    ));
}

/// Below nought there is nothing: "less than X" is not "X minus one or less".
#[test]
fn less_than_a_number_leaves_the_number_out() {
    says(
        "Name:Short Cut\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ Back\n\
         SVar:Back:DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Creature.cmcLTN | ChangeNum$ 1\n\
         SVar:N:TriggeredCard$CardManaCost",
        &[
            "Filter::CmcAtMostAmount(&Amount::EventManaValue), Filter::Not(&Filter::CmcEqualsAmount(&Amount::EventManaValue))",
        ],
    );
}

/// Jasmine Boreal's words, where a blocker is asked for an ability and the
/// attacker for none.
#[test]
fn a_creature_with_no_abilities() {
    let none = "Filter::Not(&Filter::WithAbility(NamedAbility::Any))";
    says(
        "Name:Kind Glyph\nManaCost:3 G\nTypes:Enchantment\n\
         S:Mode$ Continuous | Affected$ Creature.NoAbilities | AddPower$ 2 | AddToughness$ 2",
        &[none, "Modifier::ModifyPT(2, 2)"],
    );
    says(
        "Name:Kind Druid\nManaCost:1 G W\nTypes:Creature Human Druid\nPT:2/4\n\
         A:AB$ Mana | Cost$ T | Produced$ G W | RestrictValid$ Spell.Creature+NoAbilities\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Creature.NoAbilities+YouCtrl | \
         ValidBlocker$ Creature.!NoAbilities",
        &[none],
    );
}

/// The sum is read where the greatest is.
#[test]
fn the_total_toughness_of_your_creatures() {
    let total = "Amount::TotalToughnessAmong(&Filter::YOUR_CREATURE)";
    let value = "SVar:X:Count$Valid Creature.YouCtrl$CardToughness";
    for script in [
        sorcery(&format!(
            "A:SP$ SetLife | Defined$ You | LifeAmount$ X\n{value}"
        )),
        format!(
            "Name:Kind Dragon\nManaCost:2 W B G\nTypes:Creature Dragon\nPT:5/7\n\
             T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | \
             Execute$ TrigDraw | CheckSVar$ X | SVarCompare$ GE10\n\
             SVar:TrigDraw:DB$ Draw\n{value}"
        ),
        format!(
            "Name:Kind Bard\nManaCost:4 U\nTypes:Creature Merfolk Bard\nPT:2/2\n\
             S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ 3 | \
             EffectZone$ All | CheckSVar$ X | SVarCompare$ GE10\n{value}"
        ),
        format!(
            "Name:Kind Shell\nManaCost:10 G\nTypes:Creature Turtle\nPT:2/15\n\
             S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ X | \
             EffectZone$ All\n{value}"
        ),
    ] {
        says(&script, &[total]);
    }
}

/// "Exile all … until this leaves the battlefield" is the single exile's
/// "until", for each of them.
#[test]
fn all_of_them_until_it_leaves() {
    let net = |duration: &str| {
        format!(
            "Name:Kind Net\nManaCost:4\nTypes:Artifact\n\
             T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | \
             Execute$ TrigExile\n\
             SVar:TrigExile:DB$ ChangeZoneAll | Origin$ Battlefield | Destination$ Exile | \
             ChangeType$ Creature.powerGE5 | Duration$ {duration}"
        )
    };
    says(
        &net("UntilHostLeavesPlay"),
        &[
            "Effect::RepeatEachObject { zone: ZoneSel::Battlefield",
            "Effect::ExileLinked { target: TargetSpec::EventObject, \
             until: Some(ExileUntil::SourceLeavesBattlefield) }",
        ],
    );
    assert!(refused(&net("UntilYourNextTurn")));
}
