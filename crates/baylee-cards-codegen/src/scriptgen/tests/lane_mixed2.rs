//! Wordings of the lane "mixed2" ([`super::super::lane_mixed2`]).

use super::read;

/// The statics and the abilities of a script this reader takes, as one text.
pub(super) fn said(script: &str) -> String {
    let body = read(script);
    format!("{}{}", body.statics, body.abilities.join("\n"))
}

#[track_caller]
pub(super) fn says(script: &str, needles: &[&str]) {
    let said = said(script);
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

/// Reads without `needle`.
#[track_caller]
pub(super) fn says_not(script: &str, needle: &str) {
    let said = said(script);
    assert!(!said.contains(needle), "`{needle}` in\n{said}");
}

#[track_caller]
pub(super) fn refused(script: &str) {
    assert!(super::refused(script), "read as\n{}", said(script));
}

/// One creature with a rules line and what it names.
pub(super) fn creature(lines: &str) -> String {
    format!("Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/3\n{lines}")
}

/// One sorcery with a rules line and what it names.
pub(super) fn sorcery(lines: &str) -> String {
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
    // A static beside it means permanents, whichever stands first.
    let elsewhere = "S:Mode$ Continuous | Affected$ Creature.YouCtrl+inZoneStack,Creature.YouOwn+!inZoneBattlefield+!inZoneStack | AffectedZone$ All | AddPower$ 3 | AddToughness$ 3";
    let here =
        "S:Mode$ Continuous | Affected$ Creature.Other+YouCtrl | AddPower$ 1 | AddToughness$ 1";
    for lines in [
        format!("{here}\n{elsewhere}"),
        format!("{elsewhere}\n{here}"),
    ] {
        says(
            &creature(&lines),
            &[
                "static_ability!(Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou, Filter::InZone(ZoneRef::Battlefield)]), Modifier::ModifyPT(1, 1))",
            ],
        );
    }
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

#[test]
fn a_library_is_exiled_but_for_its_bottom_cards() {
    let said_of = |who: &str, keep: u32, face_down: bool| {
        format!("Effect::ExileAllButBottom {{ who: {who}, keep: {keep}, face_down: {face_down} }}")
    };
    says(
        &sorcery(
            "A:SP$ ChangeZoneAll | ChangeType$ Card.OppOwn+!BottomLibrary | Origin$ Library | Destination$ Exile",
        ),
        &[&said_of("PlayerRel::EachOpponent", 1, false)],
    );
    let each = "A:SP$ RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ Each\n\
         SVar:Each:DB$ Dig | DigNum$ Y | ChangeNum$ All | Defined$ Player.IsRemembered | DestinationZone$ Exile | ExileFaceDown$ True | NoReveal$ True\n\
         SVar:Y:Count$ValidLibrary Card.RememberedPlayerCtrl/Minus.6";
    says(
        &sorcery(each),
        &[&said_of("PlayerRel::EachPlayer", 6, true)],
    );
    // Whose library is counted has to be whose library is exiled.
    says_not(
        &sorcery(&each.replace("RememberedPlayerCtrl", "YouCtrl")),
        "ExileAllButBottom",
    );
}

/// A permanent with `statics`, one per line.
fn permanent(types: &str, rest: &str) -> String {
    format!("Name:Odd Thing\nManaCost:2\nTypes:{types}\nPT:2/2\n{rest}")
}

#[test]
fn a_creature_counts_for_what_its_rule_says_when_it_is_tapped() {
    let taps = |who: &str, uses: &str, value: &str| {
        permanent(
            "Creature Pilot",
            &format!(
                "S:Mode$ TapPowerValue | ValidCard$ {who} | ValidSA$ {uses} | Value$ {value}\n\
                 SVar:Y:Count$CardPower/Twice"
            ),
        )
    };
    let rule = |uses: &str, value: &str| {
        format!(
            "Modifier::Rule(StaticRule::TapsWithPower {{ uses: &[{uses}], value: TapPower::{value} }})"
        )
    };
    says(
        &taps("Card.Self", "Activated.Crew+Vehicle", "3"),
        &[&format!(
            "static_ability!(Filter::This, {})",
            rule("TapUse::CrewVehicle", "More(3)")
        )],
    );
    says(
        &taps(
            "Card.Self",
            "Activated.Crew+Vehicle,Activated.Saddle+Mount",
            "Toughness",
        ),
        &[&rule(
            "TapUse::CrewVehicle, TapUse::SaddleMount",
            "Toughness",
        )],
    );
    says(
        &taps(
            "Card.Self",
            "Activated.Station+Spacecraft,Activated.Crew+Vehicle",
            "Y",
        ),
        &[&rule(
            "TapUse::StationSpacecraft, TapUse::CrewVehicle",
            "Times(3)",
        )],
    );
    says(
        &taps(
            "Creature.powerLTtoughness+YouCtrl",
            "Activated.Station",
            "Toughness",
        ),
        &[
            "Filter::YOUR_CREATURE",
            &rule("TapUse::Station", "ToughnessIfGreater"),
        ],
    );
    // The bonus for both that cards were read with before keeps its modifier.
    says(
        &taps(
            "Card.Self",
            "Activated.Crew+Vehicle,Activated.Saddle+Mount",
            "2",
        ),
        &["Modifier::CrewSaddlePowerBonus(2)"],
    );
    refused(&taps("Card.Self", "Activated.Crew+Artifact", "2"));
    refused(&taps("Card.Self", "Activated.Crew+Vehicle", "Z"));
}

#[test]
fn zero_loyalty_and_negative_power_are_read_by_their_rules() {
    says(
        &permanent(
            "Creature Horror",
            "S:Mode$ IgnorePlaneswalkerZeroLoyaltyRule | ValidCard$ Planeswalker.YouCtrl",
        ),
        &["Modifier::Rule(StaticRule::StaysWithoutLoyalty)"],
    );
    let negative = |who: &str| {
        permanent(
            "Creature Horror",
            &format!("S:Mode$ CombatDamageNegatePower | ValidCard$ {who}"),
        )
    };
    says(
        &negative("Card.Self+powerLT0"),
        &["static_ability!(Filter::This, Modifier::Rule(StaticRule::NegativePowerDealsDamage))"],
    );
    refused(&negative("Card.Self+powerLT1"));
}

#[test]
fn a_chosen_creatures_abilities_trigger_once_more_while_the_source_is_tapped() {
    let script = |more: &str| {
        permanent(
            "Creature Advisor",
            &format!(
                "A:AB$ Effect | Cost$ 2 T | ValidTgts$ Creature.Other+YouCtrl | StaticAbilities$ Again | Duration$ UntilUntaps | RememberObjects$ Targeted | ExileOnMoved$ Battlefield\n\
                 SVar:Again:Mode$ Panharmonicon | ValidCard$ Card.IsRemembered{more}"
            ),
        )
    };
    says(
        &script(""),
        &[
            "Effect::ModifyTargets { modifier: Modifier::Rule(StaticRule::TriggersAgain), duration: Duration::WhileSourceTapped { control: false, power_limited: false } }",
        ],
    );
    refused(&script(" | ValidMode$ Attacks"));
}

#[test]
fn a_copy_enters_with_the_counters_of_what_it_copies() {
    let script = |counters: &str| {
        permanent(
            "Creature Shapeshifter",
            &format!(
                "K:ETBReplacement:Copy:Become:Optional\n\
                 SVar:Become:DB$ Clone | Choices$ Artifact.Other,Creature.Other | NonLegendary$ True | SubAbility$ More | RememberCloneOrigin$ True\n\
                 SVar:More:DB$ PutCounter | Defined$ Self | ETB$ True | {counters} | SubAbility$ Forget\n\
                 SVar:Forget:DB$ Cleanup | ClearRemembered$ True"
            ),
        )
    };
    says(
        &script("CounterType$ EachFromSource | EachFromSource$ Remembered"),
        &["AbilityDef::CopyOnEnter {", "CopyMod::AddCountersOfCopied]"],
    );
    refused(&script(
        "CounterType$ EachFromSource | EachFromSource$ Self",
    ));
}

#[test]
fn an_ability_costs_less_for_a_big_starting_deck() {
    let script = |size: &str| {
        permanent(
            "Creature Homunculus",
            &format!(
                "A:AB$ Draw | Cost$ 3 T | ReduceCost$ X | NumCards$ 1\n\
                 SVar:X:Count$Compare Size GE200.3.0\n\
                 SVar:Size:{size}"
            ),
        )
    };
    says(
        &script("Count$YourStartingLibrarySize"),
        &[
            "Some(CostReduction::If { condition: Condition::AmountAtLeast(Amount::StartingDeckSize(PlayerRel::You), 200), amount: 3 })",
        ],
    );
    refused(&script("Count$YourStartingSideboardSize"));
}

#[test]
fn the_first_big_attack_of_a_turn_asks_for_the_total_power() {
    let script = |check: &str, reset: &str| {
        permanent(
            "Creature Dragon",
            &format!(
                "T:Mode$ AttackersDeclared | ValidAttackers$ Creature.YouCtrl | Execute$ Go | TriggerZones$ Battlefield | CheckSVar$ Total | SVarCompare$ {check}\n\
                 SVar:Go:DB$ GainLife | LifeAmount$ 2 | SubAbility$ Off\n\
                 SVar:Off:DB$ StoreSVar | SVar$ Once | Type$ Number | Expression$ 0\n\
                 SVar:Total:Count$Valid Creature.attacking$CardPower/Times.Once\n\
                 T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ On | Static$ True\n\
                 {reset}\
                 SVar:On:DB$ StoreSVar | SVar$ Once | Type$ Number | Expression$ 1"
            ),
        )
    };
    let turn = "T:Mode$ TurnBegin | Execute$ On | Static$ True\n";
    let good = script("GE7 | NoResolvingCheck$ True", turn);
    says(
        &good,
        &["triggered!(Trigger::FirstAttackWithTotalPower(7), &[Effect::gain_life(2)])"],
    );
    // Asked again as it resolves, a number at most, and a switch that no turn
    // turns on again are other sentences.
    refused(&script("GE7", turn));
    refused(&script("LE7 | NoResolvingCheck$ True", turn));
    refused(&script("GE7 | NoResolvingCheck$ True", ""));
}

#[test]
fn a_loyalty_ability_says_when_it_may_be_activated() {
    let script = |count: &str| {
        format!(
            "Name:Test\nManaCost:3 U U\nTypes:Legendary Planeswalker Jace\nLoyalty:5\n\
             A:AB$ Draw | Cost$ AddCounter<0/LOYALTY> | Planeswalker$ True | CheckSVar$ Y | SVarCompare$ GE9 | NumCards$ 2\n\
             SVar:Y:{count}"
        )
    };
    says(
        &script("Count$Valid Planeswalker.YouCtrl$CardCounters.LOYALTY"),
        &[
            "loyalty!(0, &[Effect::ActivateOnlyIf { condition: Condition::AmountAtLeast(Amount::",
            "9) }, Effect::draw(2)])",
        ],
    );
    refused(&script("Count$LifeYouLostThisTurn"));
}

#[test]
fn a_spell_somebody_helped_to_pay_for() {
    let script = |more: &str, who: &str| {
        permanent(
            "Creature Druid",
            &format!(
                "S:Mode$ Continuous | Affected$ Card.YouCtrl | Condition$ PlayerTurn | AffectedZone$ Stack | AddKeyword$ Assist | CheckSVar$ X | SVarCompare$ EQ0\n\
                 T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ You | ActivatorThisTurnCast$ EQ1 | ValidSA$ Spell.ManaSpentBy Player.Other{more} | PlayerTurn$ True | Execute$ Each | TriggerZones$ Battlefield\n\
                 SVar:Each:DB$ Draw | Defined$ You & {who}\n\
                 SVar:X:Count$ThisTurnCast_Card.YouCtrl"
            ),
        )
    };
    says(
        &script("", "TriggeredSpellAbility>ManaSpender.Other"),
        &[
            "Modifier::AddKeyword(KeywordSet::ASSIST)",
            "Filter = Filter::And(&[Filter::ControlledByYou, Filter::FirstMatchingSpellThisTurn(&Filter::ControlledByYou)]);",
            "Trigger::SpellCastWithHelp(&TRIGGER",
            "Effect::draw(1), Effect::DrawCardsFor { amount: Amount::Fixed(1), who: PlayerRel::EventPlayer }",
        ],
    );
    // Its caster is nobody this trigger speaks of.
    refused(&script("", "TriggeredActivator"));
    refused(&script(
        ",Spell.Warp",
        "TriggeredSpellAbility>ManaSpender.Other",
    ));
}

#[test]
fn an_optional_cost_that_replaces_the_target() {
    let script = |cost: &str, first: &str, second: &str| {
        format!(
            "Name:Pact\nManaCost:2 B\nTypes:Sorcery\n\
             S:Mode$ OptionalCost | EffectZone$ All | ValidCard$ Card.Self | ValidSA$ Spell | Cost$ {cost}\n\
             A:SP$ {first} | TargetMin$ X | TargetMax$ X | SubAbility$ Two\n\
             SVar:Two:DB$ {second} | TargetMin$ Y | TargetMax$ Y\n\
             SVar:X:Count$OptionalGenericCostPaid.0.1\n\
             SVar:Y:Count$OptionalGenericCostPaid.1.0"
        )
    };
    let small =
        "ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Creature.cmcLE3";
    let any = "ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Creature";
    says(
        &script("Sac<1/Artifact>", small, any),
        &[
            "Filter::ByOptionalCost { ordinary: &TARGET",
            ", paid: &Filter::CREATURE };",
            "targets = Some(TargetReq::one(TargetSpec::Object(&PAID",
        ],
    );
    says(
        &script(
            "Sac<1/Artifact>",
            "ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature.YouOwn+cmcLE4",
            "ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature.YouOwn",
        ),
        &[
            "Filter::ByOptionalCost",
            "TargetSpec::CardInGraveyard(&PAID",
            ", PlayerRel::You)",
        ],
    );
    // Paid with mana, the price is not asked about where a target is.
    refused(&script("2", small, any));
    // The two do not do the same.
    refused(&script(
        "Sac<1/Artifact>",
        small,
        "ChangeZone | Origin$ Battlefield | Destination$ Hand | ValidTgts$ Creature",
    ));
}

#[test]
fn a_gift_that_replaces_the_spell_that_is_countered() {
    says(
        "Name:Tide\nManaCost:U U\nTypes:Instant\nK:Gift\n\
         SVar:GiftAbility:DB$ Draw | Defined$ Promised | GiftDescription$ a card\n\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Creature | TargetMin$ X | TargetMax$ X | SubAbility$ Two\n\
         SVar:Two:DB$ Counter | TargetType$ Spell | ValidTgts$ Card | TargetMin$ Y | TargetMax$ Y\n\
         SVar:X:Count$PromisedGift.0.1\n\
         SVar:Y:Count$PromisedGift.1.0",
        &["Filter::ByGift { ordinary: ", "TargetSpec::Spell(&GIFT"],
    );
}

#[test]
fn an_inset_spell_that_is_cast_from_the_graveyard_only() {
    let script = |types: &str| {
        format!(
            "Name:Death\nManaCost:4 B B\nTypes:Creature God\nPT:6/6\nK:Flying\nAlternateMode:Vengeance\n\
             ALTERNATE\n\
             Name:Debt\nManaCost:1 B B\nTypes:{types}\nA:SP$ Draw | NumCards$ 1"
        )
    };
    let body = read(&script("Sorcery Vengeance"));
    assert!(!body.aftermath, "the creature is cast from the hand");
    let back = body.back.as_deref().expect("the spell");
    assert!(back.aftermath);
    assert_eq!(back.abilities, ["spell!(&[Effect::draw(1)])"]);
    refused(&script("Sorcery"));
    refused(&script("Creature Vengeance"));
}
