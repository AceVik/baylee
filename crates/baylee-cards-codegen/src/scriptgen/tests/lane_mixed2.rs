//! Wordings of the lane "mixed2" ([`super::super::lane_mixed2`]).

use super::read;

/// The statics and the abilities of a script this reader takes, as one text.
fn said(script: &str) -> String {
    let body = read(script);
    format!("{}{}", body.statics, body.abilities.join("\n"))
}

#[track_caller]
fn says(script: &str, needles: &[&str]) {
    let said = said(script);
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

#[track_caller]
fn refused(script: &str) {
    assert!(super::refused(script), "read as\n{}", said(script));
}

/// One creature with a rules line and what it names.
fn creature(lines: &str) -> String {
    format!("Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/3\n{lines}")
}

/// One sorcery with a rules line and what it names.
fn sorcery(lines: &str) -> String {
    format!("Name:Ledger Entry\nManaCost:X U\nTypes:Sorcery\n{lines}")
}

#[test]
fn a_toughness_is_compared_with_an_amount() {
    let sweep = |atom: &str, amount: &str| {
        sorcery(&format!(
            "A:SP$ DestroyAll | ValidCards$ Creature.{atom}\nSVar:X:{amount}"
        ))
    };
    says(
        &sweep("toughnessLEX", "Count$xPaid"),
        &["Filter::CREATURE, Filter::ToughnessAtMostAmount(&Amount::X)"],
    );
    says(
        &sweep("toughnessLTX", "Count$Valid Island.YouCtrl"),
        &[
            "Filter::Not(&Filter::ToughnessAtLeastAmount(&Amount::CountOf",
            "Filter::HasSubtype(subtypes::land::ISLAND), Filter::ControlledByYou",
        ],
    );
    // A spell has no toughness of its own to measure by.
    refused(&sweep("toughnessLEX", "Count$CardToughness"));
    // Nor is an amount nobody knows a bound.
    refused(&sweep("toughnessLEX", "Count$SomethingUnheardOf"));
}

#[test]
fn the_sources_own_toughness_bounds_an_ability() {
    says(
        &creature(
            "A:AB$ Destroy | Cost$ T | ValidTgts$ Creature.Other+toughnessLTX\nSVar:X:Count$CardToughness",
        ),
        &["Filter::Not(&Filter::ToughnessAtLeastAmount(&Amount::SourceToughness))"],
    );
}

#[test]
fn a_creature_that_outgrows_this_one_is_compared_once_and_asked_twice() {
    let outgrown = |valid: &str, again: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ {valid} | Execute$ Grow | TriggerZones$ Battlefield\n\
             SVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1 | ConditionCheckSVar$ X\n\
             SVar:X:TriggeredCard$Valid {again}\n\
             SVar:Y:Count$CardPower\n\
             SVar:Z:Count$CardToughness"
        ))
    };
    let valid = "Creature.Other+YouCtrl+powerGTY,Creature.Other+YouCtrl+toughnessGTZ";
    let again = "Creature.powerGTY,Creature.toughnessGTZ";
    says(
        &outgrown(valid, again),
        &[
            "Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou])",
            "condition = Some(Condition::EvolveFromEvent)",
        ],
    );
    // The two halves speak of different creatures, or the effect asks
    // something else than the trigger did: that is no such comparison, and
    // is read clause by clause.
    for (valid, again) in [
        (
            "Creature.Other+YouCtrl+powerGTY,Creature.Other+OppCtrl+toughnessGTZ",
            again,
        ),
        (
            "Creature.Other+YouCtrl+powerGTZ,Creature.Other+YouCtrl+toughnessGTY",
            again,
        ),
        (valid, "Creature.powerGTY,Creature.toughnessGTZ+nonToken"),
    ] {
        assert!(!said(&outgrown(valid, again)).contains("EvolveFromEvent"));
    }
}

#[test]
fn an_ability_on_the_stack_is_a_target_by_its_kind_and_its_source() {
    let copy = |kinds: &str, source: &str| {
        creature(&format!(
            "A:AB$ CopySpellAbility | Cost$ T | TargetType$ {kinds} | ValidTgts$ {source} | MayChooseTarget$ True"
        ))
    };
    let mine = "Activated.YouCtrl,Triggered.YouCtrl";
    for (kinds, source, filter) in [
        (
            mine,
            "Artifact",
            "Filter::And(&[Filter::ControlledByYou, Filter::AbilityFrom(&Filter::ARTIFACT)])",
        ),
        (
            mine,
            "Card.Creature",
            "Filter::And(&[Filter::ControlledByYou, Filter::AbilityFrom(&Filter::CREATURE)])",
        ),
        (
            mine,
            "Card.Colorless,Emblem",
            "Filter::And(&[Filter::ControlledByYou, Filter::AbilityFrom(&Filter::IsColorless)])",
        ),
        (
            "Triggered.YouCtrl",
            "Card,Emblem",
            "Filter::And(&[Filter::ControlledByYou, Filter::TriggeredAbilityFrom(&Filter::Any)])",
        ),
        (
            "Triggered",
            "Enchantment",
            "Filter::TriggeredAbilityFrom(&Filter::ENCHANTMENT)",
        ),
    ] {
        says(
            &copy(kinds, source),
            &[
                filter,
                "Effect::CopyTargetAbility",
                "TargetSpec::AbilityOnStack(&TARGET1)",
            ],
        );
    }
    // Any source at all stays the older words.
    says(
        &copy(mine, "Card,Emblem"),
        &["TargetSpec::AbilityOnStack(&Filter::ControlledByYou)"],
    );
    refused(&copy(mine, "Emblem"));
}

#[test]
fn a_counter_you_put_on_it_this_turn_is_read_with_its_kind() {
    says(
        &creature(
            "S:Mode$ Continuous | Affected$ Creature.YouCtrl+countersReceivedThisTurn_GE1_P1P1_You | AddKeyword$ Hexproof",
        ),
        &["Filter::YouPutCounterOnThisTurn(Some(CounterKind::P1P1))"],
    );
    says(
        &creature(
            "A:AB$ GainLife | Cost$ T | LifeAmount$ X\nSVar:X:Count$Valid Permanent.YouCtrl+countersReceivedThisTurn_GE1_Any_You",
        ),
        &["Filter::YouPutCounterOnThisTurn(None)"],
    );
    // Two of them, or an opponent's, is another sentence.
    for atom in [
        "countersReceivedThisTurn_GE2_P1P1_You",
        "countersReceivedThisTurn_GE1_P1P1_Opponent",
    ] {
        refused(&creature(&format!(
            "S:Mode$ Continuous | Affected$ Creature.YouCtrl+{atom} | AddKeyword$ Hexproof"
        )));
    }
}

#[test]
fn base_power_is_a_quality_of_its_own() {
    for (atoms, filter) in [
        ("basePowerEQ1", "Filter::BasePower(AmountCmp::Equal, 1)"),
        ("basePowerLE1", "Filter::BasePower(AmountCmp::AtMost, 1)"),
        (
            "baseToughnessEQ3",
            "Filter::BaseToughness(AmountCmp::Equal, 3)",
        ),
        (
            "powerGTbasePower",
            "Filter::PowerAgainstBase(AmountCmp::GreaterThan)",
        ),
        (
            "powerNOTbasePower",
            "Filter::PowerAgainstBase(AmountCmp::NotEqual)",
        ),
    ] {
        says(
            &creature(&format!(
                "A:AB$ GainLife | Cost$ T | LifeAmount$ X\nSVar:X:Count$Valid Creature.{atoms}+YouCtrl"
            )),
            &[filter, "Filter::ControlledByYou"],
        );
    }
    for atom in ["basePowerEQX", "basePowerNE1", "powerGTbaseToughness"] {
        refused(&creature(&format!(
            "A:AB$ GainLife | Cost$ T | LifeAmount$ X\nSVar:X:Count$Valid Creature.{atom}+YouCtrl"
        )));
    }
}

#[test]
fn an_entry_that_causes_no_trigger_is_named_by_what_entered() {
    let silent = |rest: &str| {
        creature(&format!(
            "S:Mode$ DisableTriggers | ValidMode$ ChangesZone,ChangesZoneAll | {rest}"
        ))
    };
    says(
        &silent("ValidCause$ Creature | Destination$ Battlefield"),
        &["AbilityDef::Replacement(ReplacementRule::EntryTriggerSuppress(&Filter::CREATURE))"],
    );
    says(
        &silent("ValidCause$ Artifact,Creature | Destination$ Battlefield"),
        &["ReplacementRule::EntryTriggerSuppress(&Filter::ARTIFACT_OR_CREATURE)"],
    );
    // Dying silently is a look back, and one side's abilities are another
    // sentence.
    refused(&silent(
        "ValidCause$ Creature | Origin$ Battlefield | Destination$ Graveyard",
    ));
    refused(&silent(
        "ValidCause$ Creature | Destination$ Battlefield | ValidCard$ Permanent.OppCtrl",
    ));
}

#[test]
fn power_up_abilities_of_other_creatures_cost_less() {
    says(
        &creature(
            "S:Mode$ ReduceCost | ValidCard$ Creature.Other+YouCtrl | ValidSpell$ Activated.PowerUp | Amount$ 3 | AffectedZone$ Battlefield",
        ),
        &[
            "static_ability!(Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]), ",
            "Modifier::ActivatedAbilitiesWithKeywordCostLess { who: PlayerRel::EachPlayer, keyword: ActivatedAbilityKind::PowerUp, amount: Amount::Fixed(3) }",
        ],
    );
}

#[test]
fn a_card_chosen_from_a_hand_is_linked_when_a_static_ability_lets_it_be_cast() {
    let summoner = |permission: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Take\n\
             SVar:Take:DB$ ChangeZone | Origin$ Hand | Destination$ Exile | DefinedPlayer$ Targeted | ValidTgts$ Opponent | Chooser$ You | ChangeType$ Card.nonLand | ChangeNum$ 1 | Mandatory$ True\n\
             {permission}\n\
             Oracle:When this enters, target opponent reveals their hand."
        ))
    };
    says(
        &summoner(
            "S:Mode$ Continuous | Affected$ Card.nonLand+ExiledWithSource | MayPlay$ True | MayPlayIgnoreType$ True | AffectedZone$ Exile | Condition$ Threshold | Description$ You may cast the exiled card, and mana of any type can be spent to cast that spell.",
        ),
        &[
            "movement: ChooseMove::ExileLinked",
            "zones: AltCastZones::LinkedExile, grant_zone_permission: true, allow_lands: false",
            "ZonePlayManaSpending::AnyType",
            "condition = Some(",
        ],
    );
    says(&summoner("K:Flying"), &["movement: ChooseMove::Exile,"]);
}

#[test]
fn a_step_may_ask_two_things_at_once() {
    let step = |more: &str| {
        creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Choose\n\
             SVar:Choose:DB$ TargetOnly | ValidTgts$ Creature.Other | SubAbility$ Haste\n\
             SVar:Haste:DB$ PutCounter | Defined$ Self | CounterType$ Haste | CounterNum$ 1 | ConditionPresent$ Creature.targetedBy+withHaste | ConditionPresent2$ {more} | SubAbility$ Life\n\
             SVar:Life:DB$ GainLife | Defined$ You | LifeAmount$ 1"
        ))
    };
    says(
        &step("Card.Self+withoutHaste"),
        &[
            "Condition::SourceMatches(&",
            "then: &[Effect::IfCondition { condition: Condition::ObjectMatches { what: &TargetSpec::",
            "Filter::Not(&Filter::HasKeyword(KeywordSet::HASTE))",
            "otherwise: &[] }, Effect::gain_life(1)",
        ],
    );
    says(
        &step("Enchantment.YouCtrl"),
        &["condition: Condition::BattlefieldCount(&", "ENCHANTMENT"],
    );
    refused(&step("Enchantment.YouCtrl | ConditionCompare2$ GE3"));
}

#[test]
fn a_ward_cost_may_be_a_choice_of_two() {
    says(
        &creature("K:Ward:Discard<1/Card>:2"),
        &[
            "triggered!(Trigger::Ward, &[Effect::PlayerMayPayCostOr { player: PlayerRel::ControllerOfTarget, cost: &CostPart::Discard(",
            "effect: &Effect::PlayerMayPayOr { player: PlayerRel::ControllerOfTarget, mana: Amount::Fixed(2), effect: &Effect::CounterTargetSpellOrAbility } }])",
        ],
    );
    refused(&creature("K:Ward:Discard<1/Card>:tapXType<1/Creature>"));
}

#[test]
fn creature_spells_and_cards_elsewhere_get_a_bonus() {
    let bonus = |affected: &str| {
        creature(&format!(
            "S:Mode$ Continuous | Affected$ {affected} | AffectedZone$ All | AddPower$ 3 | AddToughness$ 3"
        ))
    };
    says(
        &bonus("Creature.YouCtrl+inZoneStack,Creature.YouOwn+!inZoneBattlefield+!inZoneStack"),
        &[
            "Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::InZone(ZoneRef::Stack)])",
            "Filter::And(&[Filter::CREATURE, Filter::OwnedByYou, Filter::InZone(ZoneRef::NotBattlefield), Filter::Not(&Filter::InZone(ZoneRef::Stack))])",
            "Modifier::ModifyPT(3, 3)",
        ],
    );
    refused(&bonus("Creature.YouCtrl"));
    refused(&bonus("Creature.YouCtrl+inZoneStack"));
}

#[test]
fn counters_among_the_permanents_of_a_subtype_are_counted() {
    says(
        &creature(
            "A:AB$ GainLife | Cost$ T | LifeAmount$ 1 | CheckSVar$ Y | SVarCompare$ GE25\nSVar:Y:Count$Valid Goblin.YouCtrl$CardCounters.P1P1",
        ),
        &[
            "Filter = Filter::HasSubtype(subtypes::creature::GOBLIN);",
            "Amount::TotalCountersAmong { filter: &COUNT1, controller: Some(PlayerRel::You), kind: Some(CounterKind::P1P1), exclude_source: false }",
            "25",
        ],
    );
}

#[test]
fn a_spell_knows_whether_it_was_cast_from_your_hand() {
    let twice = "Name:T\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Draw | NumCards$ 1 | ConditionDefined$ Self | ConditionPresent$ Card.wasCastFromYourHand | ConditionCompare$ EQ1 | SubAbility$ Two\n\
         SVar:Two:DB$ Draw | NumCards$ 2 | ConditionDefined$ Self | ConditionPresent$ Card.wasCastFromYourHand | ConditionCompare$ EQ0\n\
         K:Flashback:1 UR UR Discard<1/Card>\nOracle:x";
    says(
        twice,
        &[
            "Effect::IfCondition { condition: Condition::All(&[Condition::SourceWasCastByYou, Condition::SourceMatches(&Filter::CastFromHand)]), then: &[Effect::draw(1)]",
            "Effect::IfCondition { condition: Condition::Not(&Condition::All(&[Condition::SourceWasCastByYou, Condition::SourceMatches(&Filter::CastFromHand)])), then: &[Effect::draw(2)]",
        ],
    );
    assert_eq!(read(twice).flashback_parts, ["Discard(&Filter::Any)"]);
    refused(&twice.replace("ConditionCompare$ EQ0", "ConditionCompare$ LE4"));
}
