//! What the readers of `lane_faults` say, and what they leave alone.

use super::read;

/// The statics and the abilities of a script this reader takes, as one text.
#[track_caller]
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
            "A:AB$ Draw | Cost$ T Discard<1/Card.Legendary+sharesNameWith Valid Permanent.Legendary+YouCtrl/legendary card with the same name>| NumCards$ 2",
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
    says(
        &entering("Sac<1/Creature> Discard<1/Card>"),
        &["cost!(Sacrifice(&Filter::YOUR_CREATURE), Discard(&Filter::Any)), paid: &[]"],
    );
    refused(&entering("Sac<1/Creature> SubCounter<1/P1P1>"));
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

#[test]
fn a_trigger_asks_for_a_price_of_several_parts() {
    let entering = |cost: &str| {
        body(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Pay\nSVar:Pay:AB$ GainLife | Cost$ {cost} | LifeAmount$ 2"
        ))
    };
    let price = "Effect::PlayerMayPayTogether(&PriceTogether { player: PlayerRel::You, cost: ";
    for (cost, read) in [
        (
            "1 Discard<1/Card>",
            "cost!(\"{1}\", Discard(&Filter::Any)), paid",
        ),
        (
            "Discard<2/Card>",
            "cost!(Discard(&Filter::Any), Discard(&Filter::Any)), paid",
        ),
        (
            "ExileFromHand<1/Card>",
            "cost: &CostPart::ExileFromHand(&Filter::Any)",
        ),
        ("CollectEvidence<4>", "cost!(CollectEvidence(4)), paid"),
        ("Mill<4>", "cost!(Do(CostDeed::Mill(4))), paid"),
        (
            "3 Sac<1/CARDNAME>",
            "cost!(\"{3}\"), paid: &[Effect::SacrificeSelf, ",
        ),
        (
            "Draw<2/You> PayLife<2>",
            "cost!(PayLife(2)), paid: &[Effect::draw(2), ",
        ),
    ] {
        assert!(!super::refused(&entering(cost)), "{cost} is refused");
        let said = said(&entering(cost));
        assert!(
            said.contains(price) || said.contains("PlayerMayPayCostThen"),
            "{cost}: {said}"
        );
        assert!(said.contains(read), "{cost}: {said}");
    }
    // The card says "other" where its script does not.
    let others = said(&body(
        "T:Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ Pay\nSVar:Pay:AB$ Draw | Cost$ tapXType<2/Creature>\nOracle:Whenever this creature attacks, you may tap two other untapped creatures you control. If you do, draw a card.",
    ));
    assert!(
        others.contains("cost: cost!(TapOther(&") && others.to_uppercase().contains("ANOTHER"),
        "{others}"
    );
    // The card the event names goes with the price, and only where one died.
    says(
        &body(
            "T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature.Other+YouCtrl | TriggerZones$ Battlefield | Execute$ Pay\nSVar:Pay:AB$ GainLife | Cost$ PayLife<2> ExileAnyGrave<1/Card.TriggeredNewCard> | LifeAmount$ 2",
        ),
        &["cost: cost!(PayLife(2)), paid: &[Effect::ExileEventCardFromGraveyard, "],
    );
    // What it buys copies the creature as it died and not the card in exile.
    says(
        &body(
            "T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature.Other+YouCtrl | TriggerZones$ Battlefield | Execute$ Pay\nSVar:Pay:AB$ CopyPermanent | Cost$ PayLife<2> ExileAnyGrave<1/Card.TriggeredNewCard> | Defined$ TriggeredCardLKICopy | SetPower$ 1 | SetToughness$ 1\nOracle:Whenever another creature you control dies, you may pay 2 life and exile it. If you do, create a token that's a copy of that creature, except it's 1/1.",
        ),
        &[
            "paid: &[Effect::ExileEventCardFromGraveyard, Effect::CreateTokenCopyOfDeparted { amount: Amount::Fixed(1), mods: &[CopyMod::SetPT(1, 1)] }]",
        ],
    );
    refused(&entering("SubCounter<X/P1P1>"));
}

/// One sorcery with these lines.
fn spell(lines: &str) -> String {
    format!("Name:Ledger Fire\nManaCost:2 R\nTypes:Sorcery\n{lines}")
}

#[test]
fn each_of_a_group_deals_damage() {
    says(
        &spell(
            "A:SP$ EachDamage | ValidCards$ Creature | EachToItself$ True | NumDmg$ Count$CardPower",
        ),
        &[
            "Effect::ForEachMatching { filter: &",
            "effects: &[Effect::EventObjectDealsDamageEqualToPower { target: TargetSpec::EventObject }] }",
        ],
    );
    says(
        &spell(
            "A:SP$ EachDamage | ValidTgts$ Creature.YouDontCtrl | DefinedDamagers$ Valid Creature.YouCtrl | Defined$ Targeted | NumDmg$ 1",
        ),
        &[
            "effects: &[Effect::EventObjectDealsDamage { amount: Amount::Fixed(1), target: TargetSpec::Object(&",
        ],
    );
    // Within the iteration the event's object is the one that deals damage.
    refused(&body(
        "T:Mode$ Attacks | ValidCard$ Creature | TriggerZones$ Battlefield | Execute$ Hit\nSVar:Hit:DB$ EachDamage | ValidCards$ Goblin.YouCtrl | NumDmg$ 1 | Defined$ TriggeredAttackerLKICopy",
    ));
}

#[test]
fn a_target_deals_damage_to_a_group() {
    let from_target = |rest: &str| {
        spell(&format!(
            "A:SP$ TargetOnly | ValidTgts$ Creature.YouCtrl | SubAbility$ Blast\nSVar:Blast:DB$ DamageAll | {rest} | NumDmg$ X | DamageSource$ ParentTarget\nSVar:X:ParentTargeted$CardPower"
        ))
    };
    says(
        &from_target("ValidCards$ Creature.NotDefinedTargeted | ValidPlayers$ Player.Opponent"),
        &[
            "Effect::ForEachTarget { effects: &[Effect::EventObjectDealsDamageEach { amount: Amount::TargetPower, filter: &",
            "players: Some(PlayerRel::EachOpponent), exclude_event_object: true }] }",
        ],
    );
    says(
        &from_target("ValidPlayers$ Opponent"),
        &[
            "Effect::ForEachTarget { effects: &[Effect::EventObjectDealsDamage { amount: Amount::TargetPower, target: TargetSpec::Player(PlayerRel::EachOpponent) }] }",
        ],
    );
}

#[test]
fn a_player_and_what_they_control_are_dealt_damage_as_one() {
    says(
        &spell(
            "A:SP$ DamageAll | ValidTgts$ Player | NumDmg$ 2 | ValidPlayers$ Targeted | ValidCards$ Creature.TargetedPlayerCtrl",
        ),
        &[
            "Effect::DealDamage { amount: Amount::Fixed(2), target: TargetSpec::Player(PlayerRel::Chosen) }, Effect::DealDamageEach { amount: Amount::Fixed(2), filter: &",
        ],
    );
}

#[test]
fn what_follows_for_each_destroyed_this_way() {
    let loop_over = |first: &str, inner: &str| {
        spell(&format!(
            "A:SP$ {first} | SubAbility$ Each\nSVar:Each:DB$ RepeatEach | UseImprinted$ True | DefinedCards$ DirectRemembered.Land | RepeatSubAbility$ One | SubAbility$ {inner}\nSVar:Done:DB$ Cleanup | ClearRemembered$ True"
        ))
    };
    says(
        &loop_over(
            "SacrificeAll | ValidCards$ Artifact,Land.nonBasic | RememberSacrificed$ True",
            "Mix\nSVar:One:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Land.Basic | Tapped$ True | RememberSearcher$ True | DefinedPlayer$ ImprintedController | Chooser$ ImprintedController | NoShuffle$ True | Optional$ True\nSVar:Mix:DB$ Shuffle | Defined$ Player.IsRemembered | SubAbility$ Done",
        ),
        &[
            "then: &[Effect::ForEachRemembered { filter: &",
            "effects: &[Effect::OptionalBasicLandSearchFor { player: PlayerRel::EventPlayer }] }, Effect::ShuffleSearched] }",
        ],
    );
    let tempest = |amount: &str| {
        spell(&format!(
            "A:SP$ DestroyAll | ValidCards$ Creature | RememberDestroyed$ True | SubAbility$ Each\nSVar:Each:DB$ RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ One | SubAbility$ Done\nSVar:One:DB$ LoseLife | LifeAmount$ X | Defined$ Player.IsRemembered\nSVar:Done:DB$ Cleanup | ClearRemembered$ True\nSVar:X:{amount}"
        ))
    };
    says(
        &tempest("RememberedLKI$Valid Card.RememberedPlayerCtrl"),
        &[
            "Effect::LoseLife { amount: Amount::ThisWayBy { what: ThisWay::Destroyed(&Filter::Any), who: PlayerRel::Recipient }, target: PlayerRel::EachPlayer }",
        ],
    );
    refused(&tempest(
        "RememberedLKI$Valid Card.nonBlack+RememberedPlayerCtrl",
    ));
}

#[test]
fn what_a_tapped_land_produces_instead() {
    let line = |line: &str, made: &str| {
        body(&format!(
            "R:Event$ ProduceMana | ActiveZones$ Battlefield | {line} | ReplaceWith$ Made\nSVar:Made:DB$ ReplaceMana | {made}"
        ))
    };
    says(
        &line("ValidCard$ Land | ManaAmount$ GE2", "ReplaceMana$ C"),
        &[
            "Modifier::TappedManaInstead(TappedProduction::One { color: ManaColor::Colorless, at_least: 2 })",
        ],
    );
    says(
        &line("ValidCard$ Forest | Secondary$ True", "ReplaceType$ W"),
        &["Modifier::TappedManaInstead(TappedProduction::Type(ManaColor::White))"],
    );
    says(
        &line("ValidCard$ Land.Basic+YouCtrl", "ReplaceType$ Any"),
        &["Modifier::TappedManaInstead(TappedProduction::ColorOfChoice)"],
    );
    says(
        &line(
            "ValidActivator$ You | ValidCard$ Permanent",
            "ReplaceAmount$ 3",
        ),
        &["Modifier::TappedManaInstead(TappedProduction::Times(3))"],
    );
    refused(&line(
        "ValidActivator$ Opponent | ValidCard$ Land",
        "ReplaceMana$ B",
    ));
    refused(&line("ValidCard$ Land | ManaAmount$ GE2", "ReplaceType$ B"));
}

#[test]
fn what_being_turned_face_up_does_and_what_forbids_it() {
    let line = |line: &str| {
        body(&format!(
            "R:Event$ TurnFaceUp | ActiveZones$ Battlefield | {line}\nSVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ X\nSVar:X:Count$Valid Creature.YouCtrl"
        ))
    };
    says(
        &line("ValidCard$ Card.Self | ReplaceWith$ Grow | Secondary$ True"),
        &["ReplacementRule::TurnedFaceUpWithCounters { kind: CounterKind::P1P1, amount: Amount::"],
    );
    says(
        &line(
            "ValidCard$ Permanent.OppCtrl+inZoneBattlefield | Layer$ CantHappen | PlayerTurn$ True",
        ),
        &["Modifier::CantBeTurnedFaceUp, condition = Some("],
    );
    says(
        &line("ValidCard$ Card.EnchantedBy+faceDown | Layer$ CantHappen"),
        &["Filter::And(&[Filter::AttachedToBySource, Filter::FaceDown])"],
    );
    refused(&line("ValidCard$ Creature.YouCtrl | ReplaceWith$ Grow"));
}

#[test]
fn a_player_who_cant_attack_another() {
    let banned = |owner: &str, target: &str| {
        body(&format!(
            "T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Opponent | TriggerZones$ Battlefield | CombatDamage$ True | Execute$ TrigDraw\n\
             SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1 | SubAbility$ DBEffect\n\
             SVar:DBEffect:DB$ Effect | UnlessCost$ Draw<1/Player.TriggeredTarget> | UnlessPayer$ TriggeredTarget | UnlessSwitched$ True | EffectOwner$ {owner} | RememberObjects$ You | StaticAbilities$ Ban | Duration$ UntilTheEndOfYourNextTurn | SubAbility$ DBCleanup\n\
             SVar:Ban:Mode$ CantAttack | ValidCard$ Creature.YouCtrl | Target$ {target}\n\
             SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True"
        ))
    };
    says(
        &banned(
            "TriggeredTarget",
            "Player.IsRemembered,Permanent.RememberedPlayerCtrl",
        ),
        &[
            "Effect::PlayerMayPayTogether(&PriceTogether { player: PlayerRel::DamagedPlayer",
            "Effect::DrawCardsFor { amount: Amount::Fixed(1), who: PlayerRel::DamagedPlayer }, \
             Effect::CantAttackPlayer { who: PlayerRel::DamagedPlayer, player: PlayerRel::You, \
             permanents: true, duration: Duration::UntilEndOfYourNextTurn }",
        ],
    );
    says(
        &banned("TriggeredTarget", "Player.IsRemembered"),
        &["permanents: false"],
    );
    refused(&banned("You", "Player.IsRemembered"));
    refused(&banned("TriggeredTarget", "Permanent.RememberedPlayerCtrl"));
}

#[test]
fn a_spell_exiled_to_pay() {
    says(
        &body(
            "A:AB$ PutCounter | Cost$ ExileFromStack<1/Spell.Instant+YouCtrl;Spell.Sorcery+YouCtrl/instant or sorcery spell> | CounterType$ P1P1 | CounterNum$ 2",
        ),
        &[
            "MoveCard(&MoveCost { from: CostFrom::YourSpells, to: CostTo::Exile, filter: &",
            "Filter::Or(&[Filter::INSTANT, Filter::SORCERY])",
        ],
    );
    refused(&body(
        "A:AB$ PutCounter | Cost$ ExileFromStack<1/Card.Self> | CounterType$ P1P1 | CounterNum$ 2",
    ));
    let approach = |cost: &str| {
        format!(
            "Name:Ledger Approach\nManaCost:1 R\nTypes:Sorcery\n\
             A:SP$ Draw | NumCards$ 2 | SubAbility$ DBSearch\n\
             SVar:DBSearch:DB$ ChangeZone | UnlessCost$ {cost} | UnlessSwitched$ True | UnlessPayer$ You | Origin$ Library | Destination$ Battlefield | ChangeType$ Creature.Goblin | ChangeNum$ 1"
        )
    };
    says(
        &approach("ExileFromGrave<2/Card.namedLedger Approach> ExileFromStack<1/Card.Self>"),
        &[
            "Effect::PlayerMayPayTogether(&PriceTogether { player: PlayerRel::You",
            "paid: &[Effect::ExileSource, Effect::SearchLibrary",
            "unpaid: &[]",
        ],
    );
}

#[test]
fn what_happens_instead_of_losing() {
    let exiled = |life: &str| {
        body(&format!(
            "R:Event$ GameLoss | ActiveZones$ Battlefield | ValidPlayer$ You | ReplaceWith$ Leave\n\
             SVar:Leave:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | Defined$ Self | SubAbility$ Life\n\
             SVar:Life:DB$ SetLife | Defined$ You | LifeAmount$ {life}\n\
             SVar:X:Count$YourStartingLife"
        ))
    };
    says(
        &exiled("1"),
        &["Modifier::InsteadOfLosing(LossInstead::ExileSource { life: Some(1) })"],
    );
    says(
        &exiled("X"),
        &["Modifier::InsteadOfLosing(LossInstead::ExileSource { life: None })"],
    );
    refused(&exiled("Y"));
    let over = |zone: &str| {
        body(&format!(
            "R:Event$ GameLoss | ActiveZones$ Battlefield | ValidPlayer$ You | ReplaceWith$ One\n\
             SVar:One:DB$ ChangeZoneAll | ChangeType$ Card.YouOwn | Origin$ Battlefield | Destination$ Library | Shuffle$ True | SubAbility$ Two\n\
             SVar:Two:DB$ ChangeZoneAll | ChangeType$ Card.YouOwn | Origin$ {zone} | Destination$ Library | Shuffle$ True | SubAbility$ Three\n\
             SVar:Three:DB$ ChangeZoneAll | ChangeType$ Card.YouOwn | Origin$ Graveyard | Destination$ Library | Shuffle$ True | SubAbility$ Four\n\
             SVar:Four:DB$ Draw | Defined$ You | NumCards$ 7 | SubAbility$ Life\n\
             SVar:Life:DB$ SetLife | Defined$ You | LifeAmount$ 20"
        ))
    };
    says(
        &over("Hand"),
        &["Modifier::InsteadOfLosing(LossInstead::StartOver { draw: 7, life: 20 })"],
    );
    refused(&over("Exile"));
}

#[test]
fn a_gain_of_life_becomes_a_loss() {
    let lost = |who: &str, amount: &str| {
        body(&format!(
            "R:Event$ GainLife | ActiveZones$ Battlefield | ValidPlayer$ {who} | ReplaceWith$ RLoseLife\n\
             SVar:RLoseLife:DB$ LoseLife | LifeAmount$ X | Defined$ ReplacedPlayer\n\
             SVar:X:ReplaceCount$LifeGained{amount}"
        ))
    };
    says(
        &lost("Opponent", ""),
        &["Modifier::ModifyLifeGain { who: PlayerRel::EachOpponent, op: LifeGainOp::Lose }"],
    );
    refused(&lost("Opponent", "/Twice"));
}

#[test]
fn with_the_same_name() {
    let count = |valid: &str| {
        body(&format!(
            "T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ Player | TriggerZones$ Battlefield | Execute$ TrigGainLife\n\
             SVar:TrigGainLife:DB$ GainLife | Defined$ TriggeredActivator | LifeAmount$ X\n\
             SVar:X:Count$ValidGraveyard Card.sharesNameWith {valid}"
        ))
    };
    says(
        &count("TriggeredCard"),
        &["Filter::SharesNameWithReference"],
    );
    refused(&count("TriggeredTarget"));
    says(
        &body(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigChange\n\
             SVar:TrigChange:DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Instant.sharesNameWith YourGraveyard,Sorcery.sharesNameWith YourGraveyard | ChangeNum$ 1",
        ),
        &["Filter::SharesNameWithCardInGraveyard(&Filter::OwnedBy(PlayerRel::You))"],
    );
    says(
        &body("S:Mode$ CantBeCast | ValidCard$ Card.sharesNameWith NonToken"),
        &["Filter::SharesNameWithPermanent(&Filter::Not(&Filter::IsToken))"],
    );
    says(
        &body(
            "T:Mode$ SpellCast | ValidCard$ Card.Blue | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ ExileTop\n\
             SVar:ExileTop:DB$ Dig | DigNum$ 1 | ChangeNum$ All | ValidTgts$ Player | DestinationZone$ Exile\n\
             S:Mode$ CantBeCast | ValidCard$ Card.nonLand+sharesNameWith ValidExile Card.ExiledWithSource | Caster$ Opponent",
        ),
        &["Filter::SameNameAsLinkedExile"],
    );
}

/// Parts of a flashback cost that name an X or several cards.
#[test]
fn a_flashback_cost_with_x_and_with_several_cards() {
    let flashback = |cost: &str| {
        let script = format!(
            "Name:Ledger Blaze\nManaCost:X X R\nTypes:Sorcery\nK:Flashback:{cost}\n\
             A:SP$ GainLife | LifeAmount$ X\nSVar:X:Count$xPaid"
        );
        super::transcode(&super::parse(&script), &super::cats(), None)
            .map(|card| card.flashback_parts)
    };
    let said = |cost: &str| format!("{:?}", flashback(cost).expect("it is read"));
    assert!(
        said("R R Discard<X/Card>").contains("DiscardX(&Filter::Any)"),
        "{}",
        said("R R Discard<X/Card>")
    );
    let three = said("Behold<3/Goblin>");
    assert_eq!(three.matches("Behold(").count(), 3, "{three}");
    assert!(flashback("Behold<9/Goblin>").is_none());
}

#[test]
fn life_and_untapping_as_an_abilitys_price() {
    let ability = |cost: &str, x: &str| {
        body(&format!(
            "A:AB$ Draw | Cost$ {cost} | NumCards$ 1\nSVar:X:Count${x}"
        ))
    };
    says(&ability("PayLife<X>", "xPaid"), &["cost!(PayLifeX)"]);
    says(
        &ability("PayLife<X/half your life>", "YourLifeTotal/HalfUp"),
        &["cost!(Do(CostDeed::PayLife(&Amount::Half {"],
    );
    says(
        &ability(
            "untapYType<2/Creature.YouCtrl/tapped creatures you control>",
            "xPaid",
        ),
        &["cost!(UntapOther(&", "), UntapOther(&"],
    );
    refused(&ability("untapYType<2/Creature>", "xPaid"));
}

/// "Sacrifice it unless you pay its mana cost", and a price with a name of
/// its own.
#[test]
fn a_price_that_is_the_mana_cost_or_counted() {
    let upkeep = |cost: &str| {
        body(&format!(
            "T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Tax\n\
             SVar:Tax:DB$ Sacrifice | UnlessPayer$ You | UnlessCost$ {cost}\n\
             SVar:Owed:Count$Valid Land.YouCtrl"
        ))
    };
    says(
        &upkeep("DefinedCost_Self"),
        &[
            "Effect::PlayerMayPayItsManaCostOr { player: PlayerRel::You, effect: &Effect::SacrificeSelf }",
        ],
    );
    says(
        &upkeep("Owed"),
        &["Effect::PlayerMayPayOr { player: PlayerRel::You, mana: Amount::Count"],
    );
    refused(&upkeep("DefinedCost_Targeted"));
}

#[test]
fn the_card_names_an_opponent_where_its_script_names_a_player() {
    let familiar = |oracle: &str| {
        format!(
            "Name:Ledger Familiar\nManaCost:1 R\nTypes:Creature\nPT:1/1\n\
             T:Mode$ DamageDone | ValidSource$ Creature.YouCtrl | ValidTarget$ Player | CombatDamage$ True | Execute$ TrigDraw | TriggerZones$ Battlefield\n\
             SVar:TrigDraw:DB$ Draw\n\
             Oracle:Whenever a creature you control deals combat damage to {oracle}, draw a card."
        )
    };
    says(
        &familiar("an opponent"),
        &["Trigger::DealsCombatDamageToOpponent(&Filter::YOUR_CREATURE)"],
    );
    says(
        &familiar("a player"),
        &["Trigger::DealsCombatDamageToPlayer(&Filter::YOUR_CREATURE)"],
    );
}

#[test]
fn a_loyalty_ability_of_an_opponent_or_by_its_price() {
    let activated = |words: &str| {
        body(&format!(
            "T:Mode$ AbilityCast | ValidSA$ Activated.Loyalty{words} | TriggerZones$ Battlefield | Execute$ TrigDamage\n\
             SVar:TrigDamage:DB$ DealDamage | NumDmg$ 1 | Defined$ TriggeredActivator"
        ))
    };
    says(
        &activated("+OppCtrl"),
        &[
            "Trigger::LoyaltyAbilityActivated { filter: &Filter::Any, who: PlayerRel::EachOpponent }",
            "PlayerRel::EventPlayer",
        ],
    );
    says(
        &activated("+CountersRemovedToPayGE2 | ValidActivatingPlayer$ You"),
        &[
            "Trigger::LoyaltyAbilityActivatedFor { filter: &Filter::Any, who: PlayerRel::You, removed: 2 }",
        ],
    );
    refused(&activated("+OppCtrl | ValidActivatingPlayer$ You"));
    refused(&activated("+CountersRemovedToPayLE2"));
}

#[test]
fn a_search_for_each_player_who_lost_something() {
    let sweep = |count: &str, chosen: &str| {
        body(&format!(
            "A:SP$ DestroyAll | ValidCards$ Artifact | RememberDestroyed$ True | SubAbility$ DBSearch\n\
             SVar:DBSearch:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ {chosen} | Tapped$ True | ChangeNum$ X | SubAbility$ DBCleanup\n\
             SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
             SVar:X:{count}"
        ))
    };
    says(
        &sweep("PlayerCountRememberedController$Amount", "Land.Basic"),
        &[
            "Effect::SearchLibraryFor { library: PlayerRel::You, receiver: PlayerRel::You, \
             count: Amount::PlayersThisWay(ThisWay::Destroyed(&Filter::Any)), ",
            "find: &Find::BATTLEFIELD_TAPPED, optional: false }",
        ],
    );
    refused(&sweep(
        "PlayerCountRememberedController$LifeTotal",
        "Land.Basic",
    ));
}

#[test]
fn a_deed_is_done_another_way() {
    let line = |event: &str, rest: &str, made: &str| {
        body(&format!(
            "R:Event$ {event} | ActiveZones$ Battlefield | {rest}\nSVar:Made:DB$ {made}\n\
             SVar:X:ReplaceCount$Num/Plus.1\nSVar:N:ReplaceCount$Num\nSVar:M:ReplaceCount$Amount/Plus.1\n\
             Oracle:You may choose new targets for the additional copy."
        ))
    };
    let becomes =
        |name: &str, value: &str| format!("ReplaceEffect | VarName$ {name} | VarValue$ {value}");
    let with = "ReplaceWith$ Made";
    for (event, rest, made, read) in [
        (
            "LifeReduced",
            "ValidPlayer$ Opponent | PlayerTurn$ True | ReplaceWith$ Made".to_string(),
            becomes("Amount", "ReplaceCount$Amount/Twice"),
            "static_ability!(Filter::Any, Modifier::DoesInstead(DeedInstead::LoseTwiceTheLife { \
             who: PlayerRel::EachOpponent }), condition = Some(Condition::YourTurn))",
        ),
        (
            "LifeReduced",
            "ValidPlayer$ You | IsDamage$ True | Monarch$ True | Layer$ CantHappen".to_string(),
            "Draw".to_string(),
            "Modifier::DoesInstead(DeedInstead::DamageCostsNoLife { who: PlayerRel::You }), \
             condition = Some(Condition::IsMonarch(PlayerRel::You))",
        ),
        (
            "Proliferate",
            format!("ValidPlayer$ You | {with}"),
            becomes("Num", "ReplaceCount$Num/Twice"),
            "Modifier::DoesInstead(DeedInstead::ProliferateTwice)",
        ),
        (
            "Scry",
            format!("ValidPlayer$ You | {with}"),
            becomes("Num", "X"),
            "Modifier::DoesInstead(DeedInstead::ScryMore(1))",
        ),
        (
            "Scry",
            format!("ValidPlayer$ You | {with}"),
            "Draw | Defined$ You | NumCards$ N".to_string(),
            "Modifier::DoesInstead(DeedInstead::DrawInsteadOfScry)",
        ),
        (
            "Explore",
            format!("ValidExplorer$ Creature.YouCtrl | {with}"),
            "Explore | Defined$ ReplacedCard | Num$ 2".to_string(),
            "static_ability!(Filter::YOUR_CREATURE, Modifier::DoesInstead(DeedInstead::ExploreTwice))",
        ),
        (
            "CopySpell",
            format!("ValidPlayer$ You | ValidSpell$ Spell | {with}"),
            becomes("Amount", "M"),
            "Modifier::DoesInstead(DeedInstead::CopySpellOnceMore)",
        ),
        (
            "BeginTurn",
            "ValidPlayer$ Opponent | ExtraTurn$ True | Skip$ True".to_string(),
            "Draw".to_string(),
            "Modifier::SkipExtraTurns { who: PlayerRel::EachOpponent }",
        ),
        (
            "BeginPhase",
            "ValidPlayer$ You | Phase$ Upkeep | Skip$ True | Hellbent$ True".to_string(),
            "Draw".to_string(),
            "Modifier::SkipUpkeepStep { who: PlayerRel::You }, \
             condition = Some(Condition::HandSizeAtMost(0))",
        ),
    ] {
        says(&line(event, &rest, &made), &[read]);
    }
    // Other words of the same events.
    refused(&line(
        "Proliferate",
        &format!("ValidPlayer$ Opponent | {with}"),
        &becomes("Num", "ReplaceCount$Num/Twice"),
    ));
    refused(&line(
        "LifeReduced",
        &format!("ValidPlayer$ Opponent | {with}"),
        &becomes("Amount", "ReplaceCount$Amount/Thrice"),
    ));
    refused(&line(
        "BeginPhase",
        "ValidPlayer$ You | Phase$ Main1 | Skip$ True",
        "Draw",
    ));
    refused(&line("BeginTurn", "ValidPlayer$ You | Skip$ True", "Draw"));
}

#[test]
fn a_price_that_is_done_first() {
    // The Slumbering Walker's and Sanctuary Warden's shape.
    let upkeep = |cost: &str| {
        body(&format!(
            "T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Pay\nSVar:Pay:AB$ GainLife | Cost$ {cost} | LifeAmount$ 2"
        ))
    };
    says(
        &upkeep("RemoveAnyCounter<1/Any/CARDNAME/this creature>"),
        &[
            "cost: Cost::FREE, paid: &[Effect::RemoveCounters { subject: RemoveCounterSubject::Source, kind: None, count: RemoveCounterCount::Exact(Amount::Fixed(1)) }, Effect::gain_life(2)]",
        ],
    );
    let mine = said(&upkeep("RemoveAnyCounter<1/Any/Creature;Planeswalker>"));
    assert!(
        mine.contains("RemoveCounterSubject::Choice(&") && mine.contains("ControlledByYou"),
        "{mine}"
    );
    refused(&upkeep("RemoveAnyCounter<2/Any/CARDNAME>"));
    says(
        &upkeep("RemoveAnyCounter<1/P1P1/CARDNAME>"),
        &[
            "CostPart::RemoveAnyCounter { count: 1, kind: Some(CounterKind::P1P1), filter: &Filter::This }",
        ],
    );
    // "You may sacrifice it" where it dealt combat damage, and nowhere else.
    let hit = "T:Mode$ DamageDone | ValidSource$ Creature.YouCtrl | ValidTarget$ Player | CombatDamage$ True | TriggerZones$ Battlefield | Execute$ Pay\nSVar:Pay:AB$ GainLife | Cost$ Sac<1/Card.TriggeredSource> | LifeAmount$ 2";
    says(
        &body(hit),
        &["cost: Cost::FREE, paid: &[Effect::SacrificeEvent, Effect::gain_life(2)]"],
    );
    refused(&upkeep("Sac<1/Card.TriggeredSource>"));
}

#[test]
fn a_price_that_buys_nothing() {
    let entering = |cost: &str| {
        body(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Pay\nSVar:Pay:AB$ Nothing | Cost$ {cost} | AILogic$ Always"
        ))
    };
    says(
        &entering("CollectEvidence<4>"),
        &["cost: cost!(CollectEvidence(4)), paid: &[], unpaid: &[]"],
    );
}

#[test]
fn a_disguise_cost_with_hybrid_mana() {
    assert_eq!(
        read(&body("K:Disguise:3 GW GW")).disguise.as_deref(),
        Some("Some(mana!(\"{3}{G/W}{G/W}\"))")
    );
}

#[test]
fn unless_a_counter_is_removed() {
    let line = "T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Go\nSVar:Go:DB$ Sacrifice | UnlessPayer$ You | UnlessCost$ RemoveAnyCounter<1/Any/Permanent>";
    says(
        &body(&format!(
            "{line}\nOracle:At the beginning of your upkeep, sacrifice this creature unless you remove a counter from a permanent you control."
        )),
        &[
            "unpaid: &[Effect::SacrificeSelf]",
            "RemoveCounterSubject::Choice(&",
        ],
    );
}

/// The effect asks about the permanent as it was, a trigger's condition about
/// the battlefield.
#[test]
fn what_it_wore_as_an_effect_asks() {
    let trigger =
        "T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self";
    let zone = "Filter::InZone(ZoneRef::Battlefield)";
    let asks = said(&body(&format!(
        "{trigger} | Execute$ Go\nSVar:Go:DB$ Draw | ConditionPresent$ Card.Self+enchanted | ConditionCompare$ GE1"
    )));
    assert!(
        asks.contains("Filter::And(&[Filter::This, Filter::Enchanted])") && !asks.contains(zone),
        "{asks}"
    );
    says(
        &body(&format!(
            "{trigger} | IsPresent$ Card.Self+enchanted | Execute$ Go\nSVar:Go:DB$ Draw"
        )),
        &[zone],
    );
}

/// The scripts count the attackers the same way for both sentences.
#[test]
fn creatures_attacked_or_you_attacked_with_them() {
    let at_your_end_step = |sentence: &str| {
        body(&format!(
            "T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ X | SVarCompare$ GE3 | TriggerZones$ Battlefield | Execute$ Gain\nSVar:Gain:DB$ GainLife | LifeAmount$ 2\nSVar:X:Count$AttackersDeclared\nOracle:At the beginning of your end step, if {sentence} this turn, you gain 2 life."
        ))
    };
    says(
        &at_your_end_step("three or more creatures attacked"),
        &[
            "Condition::AmountAtLeast(Amount::CreaturesAttackedThisTurn { filter: &Filter::Any, controller: PlayerRel::EachPlayer }, 3)",
        ],
    );
    says(
        &at_your_end_step("you attacked with three or more creatures"),
        &["Condition::AttackedWithAtLeast(3)"],
    );
    says(
        &at_your_end_step("you attacked with three or more Goblins"),
        &[
            "Condition::AmountAtLeast(Amount::CreaturesAttackedThisTurn { filter: &Filter::HasSubtype(subtypes::creature::GOBLIN), controller: PlayerRel::You }, 3)",
        ],
    );
    refused(&at_your_end_step(
        "you attacked with three or more blue creatures",
    ));
}

/// "Search your library and/or graveyard" is no offer, though its script
/// marks it like one: only the search of the library may find nothing.
#[test]
fn only_a_card_that_says_may_offers_the_search() {
    let search = |sentence: &str| {
        spell(&format!(
            "A:SP$ ChangeZone | Origin$ Library | OriginAlternative$ Graveyard | Destination$ Hand | ChangeType$ Creature.Goblin+YouOwn | Optional$ True\nOracle:{sentence} your library and/or graveyard for a Goblin creature card, reveal it, and put it into your hand. If you search your library this way, shuffle."
        ))
    };
    let told = said(&search("Search"));
    assert!(
        told.contains("spell!(&[Effect::SearchLibraryOrGraveyard {") && !told.contains("MayDo"),
        "{told}"
    );
    says(
        &search("You may search"),
        &["Effect::MayDo { effects: &[Effect::SearchLibraryOrGraveyard {"],
    );
}

/// "A copy of that creature" and "copies of it" are what died, wherever the
/// card is and whether there is one.
#[test]
fn a_copy_of_what_died_is_no_copy_of_its_card() {
    let dying = |whom: &str, said: &str| {
        body(&format!(
            "T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ {whom} | Execute$ Copy\nSVar:Copy:DB$ CopyPermanent | Defined$ TriggeredCardLKICopy | NumCopies$ 2 | AddTypes$ Artifact\nOracle:{said}, except they're artifacts in addition to their other types."
        ))
    };
    for script in [
        dying(
            "Creature.Other+YouCtrl",
            "Whenever another creature you control dies, create two tokens that are copies of that creature",
        ),
        dying(
            "Card.Self",
            "When this creature dies, create two tokens that are copies of it",
        ),
    ] {
        says(
            &script,
            &[
                "Effect::CreateTokenCopyOfDeparted { amount: Amount::Fixed(2), mods: &[CopyMod::AddType(TypeSet::ARTIFACT)] }",
            ],
        );
    }
}
