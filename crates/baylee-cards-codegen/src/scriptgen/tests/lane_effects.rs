//! Wordings of effects, modes and choices ([`super::super::lane_effects`]).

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

/// An instant with a rules line and what it names.
fn instant(cost: &str, lines: &str) -> String {
    format!("Name:Ledger Entry\nManaCost:{cost}\nTypes:Instant\n{lines}")
}

/// A creature with a rules line and what it names.
fn creature(lines: &str) -> String {
    format!("Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n{lines}")
}

#[test]
fn a_spell_for_the_player_under_attack_asks_both_clauses() {
    let gain = |count: &str| {
        instant(
            "W",
            &format!(
                "A:SP$ GainLife | LifeAmount$ 3 | CheckSVar$ X | ActivationPhases$ Declare Attackers\nSVar:X:{count}"
            ),
        )
    };
    says(
        &gain("PlayerCountPropertyYou$HasPropertyBeenAttackedThisCombat"),
        &[
            "condition = Some(Condition::All(&[Condition::DuringStep(StepKind::DeclareAttackers), Condition::YouWereAttackedThisCombat]))",
        ],
    );
    // An opponent under attack is somebody else's clause.
    refused(&gain(
        "PlayerCountPropertyOpponent$HasPropertyBeenAttackedThisCombat",
    ));
}

#[test]
fn choosing_up_to_one_mode_on_a_trigger_adds_a_mode_that_does_nothing() {
    let modes = "SVar:Gain:DB$ GainLife | LifeAmount$ 5\nSVar:Draw:DB$ Draw";
    let enters = "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Pick";
    says(
        &creature(&format!(
            "{enters}\nSVar:Pick:DB$ Charm | Choices$ Gain,Draw | MinCharmNum$ 0\n{modes}"
        )),
        &["mode!(&[Effect::draw(1)]), mode!(&[])]"],
    );
    // "Choose one" has no such way out.
    let one = said(&creature(&format!(
        "{enters}\nSVar:Pick:DB$ Charm | Choices$ Gain,Draw\n{modes}"
    )));
    assert!(!one.contains("mode!(&[])"), "{one}");
    // "That hasn't been chosen" would count the way out as a choice, so there
    // it is a number of its own.
    let once_each = said(&creature(&format!(
        "{enters}\nSVar:Pick:DB$ Charm | Choices$ Gain,Draw | MinCharmNum$ 0 | ChoiceRestriction$ ThisGame\n{modes}"
    )));
    assert!(
        once_each.contains("choose = &TriggerModes::up_to(Amount::Fixed(1))")
            && !once_each.contains("mode!(&[])"),
        "{once_each}"
    );
}

#[test]
fn an_announced_x_on_a_modal_spell_is_the_one_in_its_cost() {
    let charm = |x: &str| {
        instant(
            "X G",
            &format!(
                "A:SP$ Charm | Choices$ Gain,Draw | Announce$ X\nSVar:Gain:DB$ GainLife | LifeAmount$ X\nSVar:Draw:DB$ Draw\nSVar:X:{x}"
            ),
        )
    };
    says(&charm("Count$xPaid"), &["Amount::X"]);
    refused(&charm("Count$Valid Creature.YouCtrl"));
}

#[test]
fn a_scry_of_target_player_is_not_the_controllers() {
    let scry = |who: &str| instant("U", &format!("A:SP$ Scry | ScryNum$ 2{who}"));
    says(&scry(""), &["Effect::scry(2)"]);
    says(
        &scry(" | ValidTgts$ Player"),
        &["Effect::ScryFor { player: PlayerRel::Chosen, amount: Amount::Fixed(2) }"],
    );
}

const ENTERS: &str = "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Go";
const END_STEP: &str = "T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Go";

#[test]
fn the_turn_and_the_combat_phase_end_where_the_line_says_so() {
    says(&instant("U", "A:SP$ EndTurn"), &["&[Effect::EndTheTurn]"]);
    says(
        &instant(
            "U",
            "A:SP$ Draw | SubAbility$ End\nSVar:End:DB$ EndTurn | ConditionPlayerTurn$ True",
        ),
        &[
            "Effect::IfCondition { condition: Condition::YourTurn, then: &[Effect::EndTheTurn], otherwise: &[] }",
        ],
    );
    says(
        &creature("A:AB$ EndTurn | Cost$ T | Defined$ ActivePlayer | Optional$ True"),
        &["Effect::MayDoFor { player: PlayerRel::ActivePlayer, effects: &[Effect::EndTheTurn] }"],
    );
    // Only the player whose turn it is may be asked.
    refused(&creature(
        "A:AB$ EndTurn | Cost$ T | Defined$ Opponent | Optional$ True",
    ));
    says(
        &instant("W", "A:SP$ EndCombatPhase"),
        &["&[Effect::EndCombatPhase]"],
    );
    says(
        &instant(
            "W",
            "A:SP$ Draw | SubAbility$ End\nSVar:End:DB$ EndCombatPhase | ConditionPhases$ BeginCombat->EndCombat | Optional$ True",
        ),
        &[
            "Effect::IfCondition { condition: Condition::DuringCombat, then: &[Effect::MayDo { effects: &[Effect::EndCombatPhase] }], otherwise: &[] }",
        ],
    );
    refused(&instant(
        "W",
        "A:SP$ EndCombatPhase | ConditionPhases$ Main1",
    ));
}

#[test]
fn everything_goes_home_to_its_owner() {
    let home = |which: &str, to: &str| {
        creature(&format!(
            "{END_STEP}\nSVar:Go:DB$ GainControlVariant | AllValid$ {which} | ChangeController$ {to}"
        ))
    };
    says(
        &home("Creature", "CardOwner"),
        &["Effect::AllCreaturesToOwner"],
    );
    says(
        &home("Permanent.!token", "CardOwner"),
        &[
            "Effect::PermanentsToOwners { filter: &GOING_HOME",
            "Filter::IsToken",
        ],
    );
    refused(&home("Creature", "NextPlayerInChosenDirection"));
}

#[test]
fn the_permanent_a_trigger_is_about_connives() {
    let connive = |trigger: &str, who: &str| {
        creature(&format!(
            "T:{trigger} | TriggerZones$ Battlefield | Execute$ Go\nSVar:Go:DB$ Connive | Defined$ {who}"
        ))
    };
    let entering = "Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Goblin.Other+YouCtrl";
    says(
        &connive(entering, "TriggeredCardLKICopy"),
        &["Effect::ConniveObject { target: TargetSpec::EventObject, amount: Amount::Fixed(1) }"],
    );
    says(
        &connive(
            "Mode$ Attacks | ValidCard$ Creature.YouCtrl",
            "TriggeredAttackerLKICopy",
        ),
        &["Effect::ConniveObject { target: TargetSpec::EventObject, amount: Amount::Fixed(1) }"],
    );
    says(
        &connive(entering, "Self"),
        &["Effect::Connive { amount: Amount::Fixed(1) }"],
    );
    // Nobody attacks in an event of a permanent entering.
    refused(&connive(entering, "TriggeredAttackerLKICopy"));
}

#[test]
fn an_enchanted_creature_becomes_unprepared() {
    let aura = |line: &str| {
        format!(
            "Name:Ledger Chain\nManaCost:2 U\nTypes:Enchantment Aura\nK:Enchant:Creature\n{ENTERS}\nSVar:Go:DB$ AlterAttribute | {line}"
        )
    };
    says(
        &aura("Defined$ Enchanted | Attributes$ Prepared | Activate$ False"),
        &["Effect::BecomeUnprepared { target: TargetSpec::Object(&Filter::AttachedToBySource) }"],
    );
    says(
        &instant(
            "U",
            "A:SP$ AlterAttribute | ValidTgts$ Creature | Attributes$ Prepared | Activate$ False",
        ),
        &["Effect::BecomeUnprepared { target: TargetSpec::Object(&Filter::CREATURE) }"],
    );
    refused(&aura(
        "Defined$ Enchanted | Attributes$ Saddled | Activate$ False",
    ));
}

#[test]
fn odd_or_even_is_a_choice_between_two_sentences() {
    let choose = |line: &str| {
        instant(
            "3 B",
            &format!(
                "A:SP$ ChooseEvenOdd | SubAbility$ Next\nSVar:Next:DB$ {line}\nSVar:Draw:DB$ Draw"
            ),
        )
    };
    let odd = said(&choose(
        "DestroyAll | ValidCards$ Creature.cmcChosenEvenOdd | SubAbility$ Draw",
    ));
    for part in [
        "Effect::ChooseOne { choices: &[Effect::destroy_all(",
        "Filter::ManaValueParity { odd: true }",
        "Filter::ManaValueParity { odd: false }",
        "Effect::draw(1)",
    ] {
        assert!(odd.contains(part), "no `{part}` in\n{odd}");
    }
    let (first, second) = (odd.find("odd: true"), odd.find("odd: false"));
    assert!(
        first < second,
        "odd is offered first, as it is printed:\n{odd}"
    );
    // The choice has to be about something, and only about that sentence.
    refused(&choose("DestroyAll | ValidCards$ Creature"));
    refused(&instant(
        "3 B",
        "A:SP$ ChooseEvenOdd | SubAbility$ Next\nSVar:Next:DB$ DestroyAll | ValidCards$ Creature.cmcChosenEvenOdd | SubAbility$ More\nSVar:More:DB$ DestroyAll | ValidCards$ Artifact.cmcChosenEvenOdd",
    ));
}

#[test]
fn a_surveilled_card_may_come_to_the_hand() {
    let surveil = |amount: &str, line: &str| {
        creature(&format!(
            "{END_STEP}\nSVar:Go:DB$ Surveil | Amount$ {amount} | RememberMoved$ True | SubAbility$ Take\nSVar:Take:DB$ ChangeZoneAll | {line} | SubAbility$ Done\nSVar:Done:DB$ Cleanup | ClearRemembered$ True\nSVar:X:Count$LifeYouGainedThisTurn"
        ))
    };
    let take = "Origin$ Graveyard | Destination$ Hand | ChangeType$ Card.IsRemembered";
    says(
        &surveil("1", &format!("{take}+cmcLEX")),
        &[
            "Effect::CaptureAffected { first: &[Effect::surveil(1)], then: &[Effect::GraveyardAllToHand { filter: &SURVEILLED",
            "Filter::And(&[Filter::IsRemembered, Filter::CmcAtMostAmount(&Amount::LifeGainedThisTurn(PlayerRel::You))])",
        ],
    );
    // Of two cards "that card" is one, and the line does not say which.
    refused(&surveil("2", take));
    refused(&surveil(
        "1",
        "Origin$ Graveyard | Destination$ Hand | ChangeType$ Card",
    ));
}

#[test]
fn having_looked_ahead_this_turn_is_a_scry_or_a_surveil() {
    let back = |count: &str| {
        creature(&format!(
            "A:AB$ Draw | Cost$ 2 | CheckSVar$ X\nSVar:X:{count}\nSVar:Y:Count$YouSurveilThisTurn"
        ))
    };
    says(
        &back("Count$YouScryThisTurn/Plus.Y"),
        &[
            "Condition::AmountAtLeast(Amount::TimesDoneThisTurn(PlayerRel::You, &[TurnDeed::Scry, TurnDeed::Surveil]), 1)",
        ],
    );
    says(
        &back("Count$YouSurveilThisTurn"),
        &[
            "Condition::AmountAtLeast(Amount::TimesDoneThisTurn(PlayerRel::You, &[TurnDeed::Surveil]), 1)",
        ],
    );
}

#[test]
fn assimilating_a_card_from_a_graveyard() {
    says(
        &instant(
            "2 B",
            "A:SP$ Assimilate | TgtZone$ Graveyard | ValidTgts$ Creature | ValidTgtsDesc$ creature card in a graveyard",
        ),
        &[
            "Effect::Assimilate { target: TargetSpec::CardInGraveyard(&",
            "PlayerRel::EachPlayer)",
        ],
    );
    let each = said(&instant(
        "2 B",
        "A:SP$ Assimilate | TgtZone$ Graveyard | ValidTgts$ Creature.OppOwn+ThisTurnEnteredFrom_Battlefield | TargetMin$ 0 | TargetMax$ Each | TargetsForEachPlayer$ True | ValidTgtsDesc$ creature card in an opponent's graveyard\nSVar:Each:PlayerCountOpponents$Amount",
    ));
    for part in [
        "Filter::EnteredCurrentZoneThisTurn(Some(ZoneRef::Battlefield))",
        "TargetConstraint::OnePerPlayer",
        "Effect::Assimilate { target: TargetSpec::CardInGraveyard(&",
    ] {
        assert!(each.contains(part), "no `{part}` in\n{each}");
    }
    // A creature on the battlefield changes hands, which is another effect.
    refused(&instant(
        "2 B",
        "A:SP$ Assimilate | ValidTgts$ Creature.OppCtrl",
    ));
}

#[test]
fn a_token_is_attached_to_the_creature_that_made_it() {
    let make = |host: &str| {
        creature(&format!(
            "{ENTERS}\nSVar:Go:DB$ Token | TokenScript$ r_1_1_goblin | TokenOwner$ You | RememberTokens$ True | SubAbility$ Fix\nSVar:Fix:DB$ Attach | Object$ Remembered | Defined$ {host} | SubAbility$ Done\nSVar:Done:DB$ Cleanup | ClearRemembered$ True"
        ))
    };
    let body = super::read_with_tokens(&make("Self"));
    assert!(
        body.abilities[0].contains(
            "Effect::CreateTokenAttached { token: &generated_tokens::GOBLIN_1_1_RED, amount: Amount::Fixed(1), host: AttachHost::Spec(TargetSpec::ThisObject) }"
        ),
        "{:?}",
        body.abilities
    );
    assert!(super::refused_with_tokens(&make("Targeted")));
}

#[test]
fn another_player_amasses_a_number_that_is_not_about_them() {
    let mut cats = super::cats();
    cats.creature.push("Army".to_string());
    cats.normalize();
    let tokens = super::TokenLookup::held(&[(
        "b_0_0_goblin_army",
        "Name:Goblin Army Token\nColors:black\nTypes:Creature Goblin Army\nPT:0/0",
    )]);
    let amass = |count: &str| {
        let script = instant(
            "2 B",
            &format!(
                "A:SP$ Destroy | ValidTgts$ Creature | SubAbility$ Next\nSVar:Next:DB$ Amass | Type$ Goblin | Num$ X | Defined$ TargetedController\nSVar:X:{count}"
            ),
        );
        super::transcode(&super::parse(&script), &cats, Some(&tokens))
    };
    let body = amass("Targeted$CardPower").expect("its power is the same for everybody");
    assert!(
        body.abilities[0].contains(
            "Effect::AsPlayer { who: PlayerRel::ControllerOfTarget, effects: &[Effect::Amass { token: &generated_tokens::GOBLIN_ARMY_0_0_BLACK, subtype: subtypes::creature::GOBLIN, amount: Amount::TargetPower }] }"
        ),
        "{:?}",
        body.abilities
    );
    // "The number of creatures you control" would become the other player's.
    assert!(amass("Count$Valid Creature.YouCtrl").is_none());
}

#[test]
fn who_an_attacker_attacks_is_reselected() {
    let reselect =
        |line: &str| creature(&format!("{ENTERS}\nSVar:Go:DB$ ChangeCombatants | {line}"));
    says(
        &reselect("ValidTgts$ Creature.attacking | Attacking$ True"),
        &[
            "Effect::ReselectAttacked { creatures: ReselectedAttackers::Targets, players_only: false }",
        ],
    );
    says(
        &reselect(
            "ValidTgts$ Creature.attacking | TargetMin$ 0 | TargetMax$ 3 | Optional$ True | Attacking$ True",
        ),
        &[
            "Effect::ReselectAttacked { creatures: ReselectedAttackers::Targets, players_only: false }",
        ],
    );
    says(
        &reselect("Defined$ Valid Creature.attacking | Optional$ True | Attacking$ True"),
        &["creatures: ReselectedAttackers::All(&Filter::ATTACKING_CREATURE), players_only: false"],
    );
    says(
        &reselect("Defined$ Self | Attacking$ Player.OpponentOf CardController"),
        &["Effect::ReselectAttacked { creatures: ReselectedAttackers::This, players_only: true }"],
    );
    // The answer "as it is" is the "you may": it is asked once.
    let optional = said(&creature(&format!(
        "{ENTERS} | OptionalDecider$ You | TriggerDescription$ When this enters, you may reselect which player or permanent target attacking creature is attacking.\nSVar:Go:DB$ ChangeCombatants | ValidTgts$ Creature.attacking | Attacking$ True"
    )));
    assert!(!optional.contains("Effect::MayDo"), "{optional}");
    // One given player, and a creature an earlier instruction made.
    refused(&reselect(
        "ValidTgts$ Creature.attacking | Attacking$ TargetedPlayer",
    ));
    refused(&reselect("Defined$ Remembered | Attacking$ True"));
}

#[test]
fn loyalty_abilities_at_instant_speed_for_a_turn() {
    let effect = |line: &str| {
        instant(
            "U",
            &format!("A:SP$ Effect | StaticAbilities$ Now\nSVar:Now:Mode$ CastWithFlash | {line}"),
        )
    };
    says(
        &effect("ValidCard$ Planeswalker.YouCtrl | ValidSA$ Activated.Loyalty | Caster$ You"),
        &[
            "Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByYou])",
            "Modifier::MayActivateLoyaltyAsInstant { who: PlayerRel::You }, Duration::UntilEndOfTurn)",
        ],
    );
    refused(&effect(
        "ValidCard$ Planeswalker.YouCtrl | ValidSA$ Activated.Loyalty | Caster$ Opponent",
    ));
}

#[test]
fn a_target_gains_a_static_ability_of_its_own() {
    says(
        &creature(
            "A:AB$ Animate | Cost$ T | ValidTgts$ Artifact.YouCtrl | staticAbilities$ Keep | Duration$ UntilYourNextTurn\n\
             SVar:Keep:Mode$ CantSacrifice | ValidCard$ Card.Self",
        ),
        &["Modifier::GrantStatic { filter: &Filter::This, \
             modifier: &Modifier::CantBeSacrificed { opponents_only: false } }, Duration::UntilYourNextTurn"],
    );
}

#[test]
fn a_lock_on_even_spells_waits_for_what_x_becomes() {
    let lock = |valid: &str| {
        creature(&format!(
            "S:Mode$ CantBeCast | ValidCard$ {valid} | Caster$ Opponent"
        ))
    };
    says(&lock("Card.nonCreature"), &["Modifier::OpponentsCantCast("]);
    refused(&lock("Card.cmcEven"));
    refused(&lock("Card.cmcOdd"));
}

#[test]
fn a_bar_without_its_spaces_still_separates_parameters() {
    let spaced = said(&creature(
        "A:AB$ Draw | Cost$ T | NumCards$ 2 | Defined$ You",
    ));
    assert!(spaced.contains("Effect::draw(2)"), "{spaced}");
    for line in [
        "A:AB$ Draw |Cost$ T | NumCards$ 2 | Defined$ You",
        "A:AB$ Draw | Cost$ T| NumCards$ 2|Defined$ You",
    ] {
        assert_eq!(said(&creature(line)), spaced);
    }
}

#[test]
fn a_condition_raises_how_many_modes_are_chosen() {
    let modes = "SVar:Gain:DB$ GainLife | LifeAmount$ 5\nSVar:Draw:DB$ Draw\nSVar:Look:DB$ Scry | ScryNum$ 2";
    let charm =
        |line: &str, svars: &str| instant("W", &format!("A:SP$ Charm | {line}\n{modes}\n{svars}"));
    let commander = "SVar:X:Count$Valid Card.IsCommander+YouCtrl";
    let both = "AdditionalDescription$ . If you control a commander as you cast this spell, you may choose both.";
    for script in [
        charm(
            &format!(
                "MinCharmNum$ 1 | CharmNum$ Count$Compare X GE1.2.1 | Choices$ Gain,Draw | {both}"
            ),
            commander,
        ),
        charm(
            &format!("MinCharmNum$ 1 | CharmNum$ N | Choices$ Gain,Draw | {both}"),
            &format!("{commander}\nSVar:N:Count$Compare X GE1.2.1"),
        ),
    ] {
        let body = read(&script);
        let instead = body.modes_instead.expect("a higher count");
        assert!(instead.contains("Condition::ControlCount("), "{instead}");
        assert!(
            instead.contains("choose: ModeCount { min: 1, max: 2 }"),
            "{instead}"
        );
        assert!(body.abilities.join("").contains("choose: ModeCount::ONE"));
    }
    let delirium = read(&charm(
        "MinCharmNum$ 1 | CharmNum$ Count$Delirium.3.1 | Choices$ Gain,Draw,Look | \
         AdditionalDescription$ . If there are four or more card types among cards in your graveyard, choose one or more instead.",
        "",
    ));
    assert_eq!(
        delirium.modes_instead.as_deref(),
        Some(
            "Some(ModesInstead { condition: Condition::GraveyardTypesAtLeast(4), choose: ModeCount { min: 1, max: 3 } })"
        )
    );
    // Both or nothing, a header that says something else, more than there are.
    for line in [
        format!("CharmNum$ Count$Compare X GE1.2.1 | Choices$ Gain,Draw | {both}"),
        "MinCharmNum$ 1 | CharmNum$ Count$Compare X GE1.2.1 | Choices$ Gain,Draw | AdditionalDescription$ . If you do, draw a card.".to_string(),
        format!("MinCharmNum$ 1 | CharmNum$ Count$Compare X GE1.3.1 | Choices$ Gain,Draw | {both}"),
    ] {
        refused(&charm(&line, commander));
    }
}
