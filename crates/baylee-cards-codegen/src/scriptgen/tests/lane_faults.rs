//! What the readers of `lane_faults` say, and what they leave alone.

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

/// One creature with these lines.
fn body(lines: &str) -> String {
    format!("Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n{lines}")
}

#[test]
fn unspent_mana_stays_or_becomes_another_type() {
    says(
        &body("S:Mode$ UnspentMana | ValidPlayer$ You | ManaType$ Red"),
        &["Modifier::UnspentManaStays { who: PlayerRel::You, color: Some(ManaColor::Red) }"],
    );
    says(
        &body("S:Mode$ UnspentMana"),
        &["Modifier::UnspentManaStays { who: PlayerRel::EachPlayer, color: None }"],
    );
    let becomes = |who: &str, what: &str| {
        body(&format!(
            "R:Event$ LoseMana | ValidPlayer$ {who} | ReplacementResult$ Replaced | ReplaceWith$ Convert | ActiveZones$ Battlefield\n\
             SVar:Convert:DB$ ReplaceMana | ReplaceType$ {what}"
        ))
    };
    says(
        &becomes("You", "C"),
        &["Modifier::UnspentManaBecomes(ManaColor::Colorless)"],
    );
    says(
        &becomes("You", "B"),
        &["Modifier::UnspentManaBecomes(ManaColor::Black)"],
    );
    refused(&becomes("Player", "C"));
    refused(&becomes("You", "Any"));
}

#[test]
fn a_power_that_counts_unspent_mana() {
    says(
        &body(
            "S:Mode$ Continuous | AffectedDefined$ Self | AddPower$ X | AddToughness$ X\n\
             SVar:X:Count$ManaPool:green",
        ),
        &["PtCount::UnspentMana(Some(ManaColor::Green))"],
    );
}

#[test]
fn a_permanent_that_cant_become_untapped() {
    let line = |rest: &str| {
        body(&format!(
            "R:Event$ Untap | ValidCard$ Card.Self | Layer$ CantHappen{rest}\n\
             Oracle:This creature can't become untapped."
        ))
    };
    says(&line(""), &["Modifier::CantBecomeUntapped"]);
    says(
        &line(" | ValidStepTurnToController$ You"),
        &["Modifier::DoesNotUntap"],
    );
}

#[test]
fn an_enduring_story_lets_it_untap() {
    says(
        &body(
            "R:Event$ Untap | ValidCard$ Card.Self | ValidStepTurnToController$ You | Layer$ CantHappen | EnduringStory$ False",
        ),
        &[
            "Modifier::DoesNotUntap",
            "Condition::Not(&Condition::EnduringStory)",
        ],
    );
}

#[test]
fn something_else_instead_of_destruction() {
    let heal = |num: &str| {
        body(&format!(
            "R:Event$ Destroy | ValidCard$ Creature.Other+YouCtrl+counters_GE1_P1P1 | ReplaceWith$ Off | ActiveZones$ Battlefield\n\
             SVar:Off:DB$ RemoveCounter | Defined$ ReplacedCard | CounterType$ P1P1 | CounterNum$ {num} | SubAbility$ Heal\n\
             SVar:Heal:DB$ HealDamage | Defined$ ReplacedCard"
        ))
    };
    says(
        &heal("All"),
        &["DestructionInstead::RemoveCountersAndHeal(CounterKind::P1P1)"],
    );
    refused(&heal("1"));
}

#[test]
fn a_card_drawn_before_conniving() {
    let line = |num: &str| {
        body(&format!(
            "R:Event$ Connive | ActiveZones$ Battlefield | ValidCard$ Creature.YouCtrl | ReplaceWith$ Draw\n\
             SVar:Draw:DB$ Draw | NumCards$ {num} | SubAbility$ Then\n\
             SVar:Then:DB$ Connive | Defined$ ReplacedCard"
        ))
    };
    says(&line("1"), &["Modifier::DrawBeforeConniving"]);
    refused(&line("2"));
}

#[test]
fn one_of_each_token_instead() {
    let said = super::read_with_tokens(&body(
        "R:Event$ CreateToken | ActiveZones$ Battlefield | ValidPlayer$ You | ValidToken$ Goblin | ReplaceWith$ Both\n\
         SVar:Both:DB$ ReplaceToken | Type$ ReplaceToken | TokenScript$ r_1_1_goblin,u_1_1_wizard_flying",
    ))
    .abilities
    .join("\n");
    for needle in [
        "ReplacementRule::TokensBecomeOneOfEach { controller_filter: &Filter::ControlledByYou",
        "tokens: &[&generated_tokens::",
    ] {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

#[test]
fn all_but_one_damage_to_you_and_to_permanents() {
    let source = body(
        "R:Event$ DamageDone | ActiveZones$ Battlefield | ValidTarget$ You,Goblin.YouCtrl | ReplaceWith$ Less | PreventionEffect$ True\n\
         SVar:Less:DB$ ReplaceDamage | Amount$ Rest\n\
         SVar:Rest:ReplaceCount$DamageAmount/Minus.1",
    );
    says(
        &source,
        &["Modifier::PreventAllButOneDamage", "PlayerRel::You"],
    );
}

#[test]
fn a_card_with_the_name_of_a_permanent_pays() {
    says(
        &body(
            "A:AB$ Draw | Cost$ T Discard<1/Card.Legendary+sharesNameWith Valid Permanent.Legendary+YouCtrl/legendary card with the same name> | NumCards$ 2",
        ),
        &["Filter::SharesNameWithPermanent(&Filter::And(&["],
    );
}

#[test]
fn cards_put_under_the_library_pay_a_cost() {
    says(
        &body("A:AB$ Draw | Cost$ PutCardToLibFromGrave<2/-1/Sorcery;Instant> | NumCards$ 1"),
        &[
            "MoveCard(&MoveCost { from: CostFrom::YourGraveyard, to: CostTo::LibraryBottom, filter: &COST1 }), MoveCard(&MoveCost { from: CostFrom::YourGraveyard, to: CostTo::LibraryBottom, filter: &COST1 })",
        ],
    );
    says(
        &body(
            "A:AB$ GainLife | Cost$ 2 PutCardToLibFromGrave<1/-1/CARDNAME/this card> | ActivationZone$ Graveyard | Defined$ You | LifeAmount$ 2",
        ),
        &["PutSelfOnLibraryBottom"],
    );
    says(
        &body(
            "T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Pay\nSVar:Pay:DB$ Sacrifice | UnlessPayer$ You | UnlessCost$ PutCardToLibFromGrave<1/-1/Card>",
        ),
        &["Effect::PlayerMayPayCostOr", "CostTo::LibraryBottom"],
    );
    says(
        &body("A:AB$ Draw | Cost$ PutCardToLibFromHand<1/0/Card> | NumCards$ 1"),
        &["from: CostFrom::YourHand, to: CostTo::LibraryTop"],
    );
    says(
        &body("A:AB$ Draw | Cost$ T PutCardToLibFromBattlefield<1/-1/CARDNAME> | NumCards$ 1"),
        &["TapSelf, PutSelfOnLibraryBottom"],
    );
    // A permanent is not in the graveyard to pay with itself.
    refused(&body(
        "A:AB$ Draw | Cost$ PutCardToLibFromGrave<1/-1/CARDNAME> | NumCards$ 1",
    ));
}

#[test]
fn cards_leave_exile_or_a_graveyard_to_pay() {
    says(
        &body(
            "A:AB$ Draw | Cost$ 2 ExiledMoveToGrave<1/Card.OppOwn/card an opponent owns> | NumCards$ 1",
        ),
        &["from: CostFrom::Exile, to: CostTo::Graveyard"],
    );
    says(
        &body("A:AB$ Draw | Cost$ ExiledMoveToGrave<1/Creature.ExiledWithSource> | NumCards$ 1"),
        &["from: CostFrom::ExiledWithThis, to: CostTo::Graveyard"],
    );
    says(
        &body("A:AB$ Draw | Cost$ B G ExileAnyGrave<1/Creature> | NumCards$ 1"),
        &["from: CostFrom::AnyGraveyard, to: CostTo::Exile"],
    );
    // The card an event names is none of the payer's choosing.
    refused(&body(
        "A:AB$ Draw | Cost$ ExileAnyGrave<1/Card.TriggeredNewCard> | NumCards$ 1",
    ));
}

#[test]
fn several_objects_are_one_price() {
    let entering = |price: &str| {
        body(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Pay\nSVar:Pay:DB$ Sacrifice | UnlessPayer$ You | UnlessCost$ {price}"
        ))
    };
    says(
        &entering("Return<2/Forest>"),
        &[
            "Effect::PlayerMayPayTogether(&PriceTogether { player: PlayerRel::You, cost: cost!(ReturnToHand(&COST1), ReturnToHand(&COST1)), paid: &[], unpaid: &[Effect::Sacrifice",
        ],
    );
    says(
        &entering("Sac<3/Creature> PayLife<3>"),
        &[
            "cost!(Sacrifice(&Filter::YOUR_CREATURE), Sacrifice(&Filter::YOUR_CREATURE), Sacrifice(&Filter::YOUR_CREATURE), PayLife(3))",
        ],
    );
    // Two kinds of object are not one price.
    refused(&entering("Sac<1/Creature> Discard<1/Card>"));
    // Paid and not paid both have a consequence.
    says(
        &body(
            "T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Rent\nSVar:Rent:DB$ Draw | UnlessCost$ tapXType<2/Creature> | UnlessPayer$ You | UnlessSwitched$ True | UnlessResolveSubs$ WhenNotPaid | SubAbility$ Evict\nSVar:Evict:DB$ Sacrifice",
        ),
        &[
            "cost: cost!(TapOther(&Filter::",
            "), TapOther(&Filter::",
            ")), paid: &[Effect::draw(1)], unpaid: &[Effect::Sacrifice",
        ],
    );
}

#[test]
fn another_players_draw_is_part_of_the_price() {
    let price = |price: &str| {
        body(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Ask\nSVar:Ask:DB$ TargetOnly | ValidTgts$ Opponent | SubAbility$ Pay\nSVar:Pay:DB$ Sacrifice | UnlessPayer$ You | UnlessCost$ {price}"
        ))
    };
    let draw = "Effect::DrawCardsFor { amount: Amount::Fixed(3), who: PlayerRel::Chosen }";
    says(
        &price("Sac<3/Creature> PayLife<3> Draw<3/Player.targetedBy>"),
        &[
            "Sacrifice(&Filter::YOUR_CREATURE), PayLife(3)), paid: &[",
            draw,
        ],
    );
    says(
        &price("Draw<3/Player.targetedBy>"),
        &["cost: Cost::FREE, paid: &[", draw],
    );
}

#[test]
fn costs_that_ask_nothing() {
    says(
        &body("A:AB$ Draw | Cost$ 2 Mill<4> | NumCards$ 1"),
        &["Do(CostDeed::Mill(4))"],
    );
    // Milling moves cards of the library, so this is no mana ability
    // (CR 605.1a).
    let mana = said(&body("A:AB$ Mana | Cost$ T Mill<1> | Produced$ C"));
    assert!(mana.contains("TapSelf, Do(CostDeed::Mill(1))"), "{mana}");
    assert!(!mana.contains("mana_ability"), "{mana}");
    let growth = read(
        "Name:Mending Growth\nManaCost:3 G\nTypes:Instant\n\
         S:Mode$ AlternativeCost | ValidSA$ Spell.Self | EffectZone$ All | Cost$ GainLife<5/Player.Other/*> | IsPresent$ Forest.YouCtrl\n\
         A:SP$ Draw | NumCards$ 1",
    );
    assert!(
        growth
            .alternative_costs
            .iter()
            .any(|cost| cost.contains("Do(CostDeed::OthersGainLife(5))")),
        "{:?}",
        growth.alternative_costs
    );
    // Which opponent gains the life is a choice.
    refused(
        "Name:Mending Growth\nManaCost:3 G\nTypes:Instant\n\
         S:Mode$ AlternativeCost | ValidSA$ Spell.Self | EffectZone$ All | Cost$ GainLife<3/Player.Opponent> | IsPresent$ Forest.YouCtrl\n\
         A:SP$ Draw | NumCards$ 1",
    );
}

#[test]
fn an_equipment_unattached_to_pay() {
    let equipment = |lines: &str| {
        format!("Name:Bola\nManaCost:1\nTypes:Artifact Equipment\nK:Equip:1\n{lines}")
    };
    says(
        &equipment(
            "S:Mode$ Continuous | Affected$ Creature.EquippedBy | AddAbility$ Throw\n\
             SVar:Throw:AB$ Tap | Cost$ T Unattach<OriginalHost/Bola> | ValidTgts$ Creature",
        ),
        &["TapSelf, Do(CostDeed::UnattachGrantor)"],
    );
    says(
        &equipment("A:AB$ Draw | Cost$ 2 Unattach<CARDNAME/CARDNAME> | NumCards$ 1"),
        &["Do(CostDeed::UnattachSelf)"],
    );
}

#[test]
fn creatures_that_enter_tapped_and_attacking() {
    says(
        &body(
            "R:Event$ Moved | ActiveZones$ Battlefield | Destination$ Battlefield | ValidCard$ Creature.YouCtrl | IsPresent$ Creature.attacking | ReplaceWith$ Join\n\
             SVar:Join:DB$ ChangeZone | Origin$ All | Destination$ Battlefield | Defined$ ReplacedCard | Tapped$ True | Attacking$ True",
        ),
        &["ReplacementRule::EnterTappedAttacking { filter: &"],
    );
}

#[test]
fn draws_that_become_something_else() {
    says(
        &body(
            "R:Event$ Draw | ActiveZones$ Battlefield | ValidPlayer$ You | ReplaceWith$ Note | Optional$ True\n\
             SVar:Note:DB$ PutCounter | Defined$ Self | CounterType$ STUDY | CounterNum$ 1",
        ),
        &["ReplacementRule::DrawInstead { optional: true, instead: DrawInstead::Counter("],
    );
}

/// Whatever order a script names them in, the source is tapped before it goes
/// (the pool's own lint refuses the other order).
#[test]
fn the_source_leaves_after_what_needs_it() {
    for (cost, written) in [
        ("Return<1/CARDNAME> T", "cost!(TapSelf, ReturnSelfToHand)"),
        ("Sac<1/CARDNAME> T", "cost!(TapSelf, SacrificeSelf)"),
        (
            "1 T Sac<1/CARDNAME>",
            "cost!(\"{1}\", TapSelf, SacrificeSelf)",
        ),
    ] {
        says(
            &body(&format!("A:AB$ Draw | Cost$ {cost} | NumCards$ 1")),
            &[written],
        );
    }
}
