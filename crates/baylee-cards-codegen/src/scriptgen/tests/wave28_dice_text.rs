#![allow(clippy::too_many_lines)]

use super::{read, read_with_tokens, refused};

#[test]
fn wave28_roll_dice_modes_modifiers_stats_and_treasure_amount() {
    let treasure_dice = read(
        "Name:CasinoBoss\nManaCost:R W B\nTypes:Legendary Creature\nPT:0/4\n\
         A:AB$ RollDice | Cost$ 4 T | Amount$ Count$TotalManaSpent Treasure/Plus.1",
    );
    assert_eq!(
        treasure_dice.abilities,
        ["activated!(cost!(\"{4}\", TapSelf), \
             &[Effect::RollDice { count: Amount::Plus { base: &Amount::TreasureManaSpent, offset: 1 }, \
             sides: 6, modifier: 0 }])"]
    );

    let bobble = read_with_tokens(
        "Name:LuckyCharm\nManaCost:3\nTypes:Artifact\n\
         A:AB$ RollDice | Cost$ 1 T | Amount$ X | Sides$ 6 | MaxRollsResults$ True | EvenOddResults$ True | SubAbility$ MakeTok\n\
         SVar:MakeTok:DB$ Token | TokenScript$ r_1_1_goblin | TokenTapped$ True | TokenAmount$ Y | SubAbility$ CheckSeven\n\
         SVar:CheckSeven:DB$ WinsGame | Defined$ You | ConditionCheckSVar$ MaxRolls | ConditionSVarCompare$ EQ7\n\
         SVar:Y:SVar$EvenResults\n\
         SVar:X:Count$Valid Artifact.YouCtrl",
    );
    assert!(
        bobble.abilities[0].contains("Effect::RollDiceEx")
            && bobble.abilities[0].contains("mode: DiceRollMode::Sum")
            && bobble.abilities[0].contains("Amount::LastDiceEvenCount")
            && bobble.abilities[0].contains(
                "Condition::AmountCompare { left: &Amount::LastDiceMaxFaceCount, \
                 op: AmountCmp::Equal, right: &Amount::Fixed(7) }"
            ),
        "{}",
        bobble.abilities[0]
    );

    let distinct = read_with_tokens(
        "Name:ThreeDice\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ RollDice | Amount$ 3 | Sides$ 6 | DifferentResults$ True | SubAbility$ MakeTok\n\
         SVar:MakeTok:DB$ Token | TokenAmount$ DifferentResults | TokenScript$ r_1_1_goblin",
    );
    assert!(
        distinct.abilities[0].contains("Effect::RollDiceEx")
            && distinct.abilities[0].contains("Amount::LastDiceDistinctCount"),
        "{}",
        distinct.abilities[0]
    );

    let neg_mod = read(
        "Name:HandPenaltyDie\nManaCost:5\nTypes:Artifact\n\
         A:AB$ RollDice | Cost$ 2 T | Sides$ 20 | Modifier$ HandNeg | ResultSubAbilities$ Else:Low,1-9:Mid,10-20:High\n\
         SVar:HandNeg:Count$ValidHand Card.YouOwn/Negative\n\
         SVar:Low:DB$ LoseLife | Defined$ You | LifeAmount$ 2\n\
         SVar:Mid:DB$ GainLife | Defined$ You | LifeAmount$ 1\n\
         SVar:High:DB$ Draw | NumCards$ 2",
    );
    assert!(
        neg_mod.abilities[0].contains(
            "add_modifier: Amount::Fixed(0), sub_modifier: Amount::HandSize(PlayerRel::You), \
             mode: DiceRollMode::Sum"
        ) && neg_mod.abilities[0].contains("Effect::IfDieRollInRange"),
        "{}",
        neg_mod.abilities[0]
    );

    let highest_two = read(
        "Name:AdvantageD20\nManaCost:1 R\nTypes:Instant\n\
         A:SP$ RollDice | Amount$ 2 | Sides$ 20 | IgnoreLower$ 1 | ResultSubAbilities$ 1-10:Hit1,11-20:Hit2\n\
         SVar:Hit1:DB$ Draw | NumCards$ 1\n\
         SVar:Hit2:DB$ Draw | NumCards$ 2",
    );
    assert!(
        highest_two.abilities[0].contains("mode: DiceRollMode::Highest"),
        "{}",
        highest_two.abilities[0]
    );

    let diff_two = read(
        "Name:DeltaDice\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ RollDice | Amount$ 2 | Sides$ 6 | UseDifferenceBetweenRolls$ True | ResultSVar$ Z | SubAbility$ Gain\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ Z",
    );
    assert!(
        diff_two.abilities[0].contains("mode: DiceRollMode::Difference")
            && diff_two.abilities[0].contains("Amount::LastDieRoll"),
        "{}",
        diff_two.abilities[0]
    );
}

#[test]
fn wave28_etb_dice_counters_and_rolled_die_triggers() {
    let hydra = read(
        "Name:PolyHydra\nManaCost:X X G G\nTypes:Creature\nPT:0/0\n\
         K:ETBReplacement:Other:RollIn\n\
         SVar:RollIn:DB$ RollDice | Amount$ X | ETB$ True | ResultSVar$ R | SubAbility$ PutIn\n\
         SVar:PutIn:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ R | ETB$ True\n\
         SVar:X:Count$xPaid",
    );
    assert_eq!(
        hydra.enter_modifiers,
        [
            "EnterModifier::WithDiceRollCounters { kind: CounterKind::P1P1, count: Amount::X, sides: 6 }"
        ]
    );

    let once_sum = read(
        "Name:ChargeBox\nManaCost:3\nTypes:Artifact\n\
         T:Mode$ RolledDieOnce | TriggerZones$ Battlefield | ValidPlayer$ You | Execute$ PutC\n\
         SVar:PutC:DB$ PutCounter | CounterType$ CHARGE | CounterNum$ Total\n\
         SVar:Total:TriggerCount$Result",
    );
    assert!(
        once_sum.abilities[0]
            .contains("Trigger::DiceRolledOnce { who: PlayerRel::You, capture_max: false }")
            && once_sum.abilities[0].contains("Amount::EventAmount"),
        "{}",
        once_sum.abilities[0]
    );

    let once_max = read(
        "Name:HighRoller\nManaCost:2 U R\nTypes:Creature\nPT:3/3\n\
         T:Mode$ RolledDieOnce | TriggerZones$ Battlefield | ValidPlayer$ You | Execute$ CheckTen\n\
         SVar:CheckTen:DB$ Draw | ConditionCheckSVar$ BestRoll | ConditionSVarCompare$ GE10\n\
         SVar:BestRoll:TriggerCountMax$Result",
    );
    assert!(
        once_max.abilities[0]
            .contains("Trigger::DiceRolledOnce { who: PlayerRel::You, capture_max: true }")
            && once_max.abilities[0].contains(
                "Condition::AmountCompare { left: &Amount::EventAmount, \
                 op: AmountCmp::AtLeast, right: &Amount::Fixed(10) }"
            ),
        "{}",
        once_max.abilities[0]
    );

    let range_and_highest = read(
        "Name:PrismWard\nManaCost:3 U\nTypes:Enchantment\n\
         T:Mode$ RolledDie | TriggerZones$ Battlefield | Natural$ True | ValidResult$ Highest | ValidPlayer$ You | Execute$ D1\n\
         T:Mode$ RolledDie | TriggerZones$ Battlefield | ValidResult$ 1,2 | ValidSides$ 6 | ValidPlayer$ You | Execute$ D1\n\
         SVar:D1:DB$ Draw | NumCards$ 1",
    );
    assert!(
        range_and_highest.abilities[0]
            .contains("Trigger::DieRolledHighestNatural { who: PlayerRel::You }"),
        "{}",
        range_and_highest.abilities[0]
    );
    assert!(
        range_and_highest.abilities[1].contains(
            "Trigger::DieRolledInRange { who: PlayerRel::You, min: 1, max: 2, \
             sides: Some(6), natural_only: false }"
        ),
        "{}",
        range_and_highest.abilities[1]
    );
}

#[test]
fn wave28_cardname_combat_keywords_and_verified_text_lines() {
    let lure_one = read(
        "Name:TauntBrute\nManaCost:2 G\nTypes:Creature\nPT:3/3\n\
         K:CARDNAME must be blocked if able.",
    );
    assert_eq!(
        lure_one.abilities,
        ["static_ability!(Filter::This, Modifier::MustBeBlockedByAtLeastIfAble(1))"]
    );

    let exact_one = read(
        "Name:StalkerPride\nManaCost:3 G G G\nTypes:Creature\nPT:3/3\n\
         K:CARDNAME must be blocked by exactly one creature if able.",
    );
    assert_eq!(
        exact_one.abilities,
        [
            "static_ability!(Filter::This, Modifier::MustBeBlockedByAtLeastIfAble(1))",
            "static_ability!(Filter::This, Modifier::MaxBlockers(1))",
        ]
    );

    let pack_goblin = read(
        "Name:PackBrawler\nManaCost:1 R\nTypes:Creature Goblin\nPT:3/3\n\
         K:CARDNAME can't attack or block alone.",
    );
    assert_eq!(
        pack_goblin.abilities,
        [
            "static_ability!(Filter::This, Modifier::CantAttackUnlessCoAttackers { min_others: 1, filter: &Filter::Any })",
            "static_ability!(Filter::This, Modifier::CantBlockUnlessCoBlockers { min_others: 1, filter: &Filter::Any })",
        ]
    );

    let coward_giant = read(
        "Name:TimidBrute\nManaCost:1 R\nTypes:Creature\nPT:4/4\n\
         K:CARDNAME can't attack unless a creature with greater power also attacks.\n\
         K:CARDNAME can't block unless a creature with greater power also blocks.",
    );
    assert_eq!(
        coward_giant.abilities,
        [
            "static_ability!(Filter::This, Modifier::CantAttackUnlessGreaterPowerAttacks)",
            "static_ability!(Filter::This, Modifier::CantBlockUnlessGreaterPowerBlocks)",
        ]
    );

    let color_pack = read(
        "Name:DuskCat\nManaCost:R\nTypes:Creature\nPT:2/1\n\
         K:CARDNAME can't attack unless a black or green creature also attacks.",
    );
    assert!(
        color_pack.abilities[0].contains("Modifier::CantAttackUnlessCoAttackers { min_others: 1"),
        "{}",
        color_pack.abilities[0]
    );

    let hidden_grant = read(
        "Name:BlindHarness\nManaCost:1 W\nTypes:Enchantment\n\
         S:Mode$ Continuous | Affected$ Creature.YouCtrl | AddPower$ 1 | AddHiddenKeyword$ CARDNAME can't attack alone.",
    );
    assert!(
        hidden_grant
            .abilities
            .iter()
            .any(|a| a.contains("Modifier::CantAttackUnlessCoAttackers")),
        "{:?}",
        hidden_grant.abilities
    );

    let verified_end = read(
        "Name:MidnightPact\nManaCost:3 B B\nTypes:Instant\n\
         Text:Cast this spell only during your end step.\\r\\n\n\
         A:SP$ Draw | NumCards$ 2 | ActivationPhases$ End of Turn | PlayerTurn$ True",
    );
    assert_eq!(verified_end.abilities.len(), 1);
}

#[test]
fn wave28_refuses_unbacked_text_and_unmodelled_dice_or_cardname() {
    for bad in [
        // Mulligan / pregame / unbacked Text: lines MUST stay refused.
        "Name:MulliganDust\nManaCost:3\nTypes:Artifact\n\
         Text:Any time you could mulligan and CARDNAME is in your hand, you may exile all the cards from your hand.\n\
         A:AB$ Mana | Cost$ T | Produced$ C",
        "Name:FakeEndStepText\nManaCost:1 B\nTypes:Instant\n\
         Text:Cast this spell only during your end step.\n\
         A:SP$ Draw | NumCards$ 1",
        "Name:FakeBasicTextOnArtifact\nManaCost:2\nTypes:Artifact\n\
         Text:{T}: Add {W}.\n\
         A:AB$ Mana | Cost$ T | Produced$ W",
        "Name:FakeXMinText\nManaCost:X U\nTypes:Instant\n\
         Text:X can't be 0.\n\
         A:SP$ Draw | NumCards$ 1",
        // IgnoreLower$ 1 on 3 dice is sum-of-top-2, not Highest; must refuse.
        "Name:TopTwoOfThree\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ RollDice | Amount$ 3 | Sides$ 6 | IgnoreLower$ 1 | ResultSVar$ R | SubAbility$ Gain\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ R",
        // EvenResults read without EvenOddResults$ True must refuse.
        "Name:UnclaimedEven\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ RollDice | Amount$ 2 | Sides$ 6 | SubAbility$ Gain\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ EvenResults",
        // Non-contiguous comma list in RolledDie must refuse.
        "Name:OddFacesOnly\nManaCost:2 R\nTypes:Creature\nPT:2/2\n\
         T:Mode$ RolledDie | TriggerZones$ Battlefield | ValidPlayer$ You | ValidResult$ 1,3 | Execute$ Gain\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 1",
        // ChosenSVar$ / OtherSVar$ on RollDice must refuse.
        "Name:PickOneDie\nManaCost:2 U\nTypes:Instant\n\
         A:SP$ RollDice | Amount$ 2 | Sides$ 6 | ChosenSVar$ C | OtherSVar$ O | SubAbility$ Gain\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 1",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}
