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
fn choosing_up_to_one_mode_on_a_trigger_is_its_own_choice() {
    let modes = "SVar:Gain:DB$ GainLife | LifeAmount$ 5\nSVar:Draw:DB$ Draw";
    let enters = "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Pick";
    says(
        &creature(&format!(
            "{enters}\nSVar:Pick:DB$ Charm | Choices$ Gain,Draw | MinCharmNum$ 0\n{modes}"
        )),
        &["mode!(&[Effect::draw(1)]), mode!(&[])])"],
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
    refused(&scry(" | Defined$ Opponent"));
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

#[test]
fn airbending_targets_everything_else_and_the_event_permanent() {
    let one = read(&instant(
        "W",
        "A:SP$ Airbend | ValidTgts$ Permanent.nonLand | SubAbility$ Next\nSVar:Next:DB$ Draw",
    ));
    let one = one.abilities.join("");
    assert!(
        one.contains("Effect::Airbend { what: MoveSubject::Target(TargetSpec::Object("),
        "{one}"
    );
    let others = read(&instant(
        "W",
        "A:SP$ TargetOnly | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ 1 | SubAbility$ Bend\n\
         SVar:Bend:DB$ Airbend | Defined$ Valid Creature.NotDefinedTargeted",
    ));
    let (statics, others) = (others.statics, others.abilities.join(""));
    assert!(
        others.contains("MoveSubject::AllInZone { zone: ZoneSel::Battlefield"),
        "{others}"
    );
    assert!(
        statics.contains("Filter::Not(&Filter::Reference)"),
        "{statics}"
    );
    // Cards that are not on the battlefield, and somebody nobody named.
    for who in ["Remembered", "TopOfLibrary"] {
        refused(&instant("W", &format!("A:SP$ Airbend | Defined$ {who}")));
    }
}

#[test]
fn the_controller_of_the_target_manifests_dread() {
    says(
        &instant(
            "W",
            "A:SP$ Destroy | ValidTgts$ Creature | SubAbility$ Next\n\
             SVar:Next:DB$ ManifestDread | DefinedPlayer$ TargetedController",
        ),
        &[
            "Effect::AsPlayer { who: PlayerRel::ControllerOfTarget, effects: &[Effect::ManifestDread] }",
        ],
    );
}

#[test]
fn a_creature_loses_all_creature_types() {
    let lose = |line: &str| {
        creature(&format!(
            "A:AB$ Animate | Cost$ T | ValidTgts$ Creature | RemoveCreatureTypes$ True{line}"
        ))
    };
    let said = said(&lose(" | Types$ Creature"));
    assert!(said.contains("Modifier::LoseAllCreatureTypes"), "{said}");
    assert!(
        !said.contains("Modifier::AddType"),
        "it is a creature already, and no effect keeps it one:\n{said}"
    );
    says(&lose(""), &["Modifier::LoseAllCreatureTypes"]);
    refused(&lose(" | Types$ Creature | Power$ 1 | Toughness$ 1"));
}

#[test]
fn a_spell_changes_hands_and_may_be_aimed_anew() {
    let take = |line: &str| {
        instant(
            "4 U U",
            &format!(
                "A:SP$ ControlSpell | ValidTgts$ Card.nonCreature | TargetType$ Spell | {line} | SubAbility$ Aim\nSVar:Aim:DB$ ChangeTargets | Defined$ Targeted | Optional$ True"
            ),
        )
    };
    says(
        &take("Mode$ Gain"),
        &[
            "Effect::GainControlOfSpell { target: TargetSpec::Spell(",
            "Effect::MayDo { effects: &[Effect::ChooseNewTargets] }",
        ],
    );
    refused(&take("Mode$ Exchange"));
}

#[test]
fn life_is_exchanged_with_a_creatures_own_size() {
    let swap = |line: &str| creature(&format!("A:AB$ ExchangeLifeVariant | Cost$ T | {line}"));
    says(
        &swap("ValidTgts$ Opponent | Mode$ Toughness"),
        &["Effect::ExchangeLifeWithSource { player: PlayerRel::Chosen, toughness: true }"],
    );
    says(
        &swap("Defined$ You | Mode$ Power"),
        &["Effect::ExchangeLifeWithSource { player: PlayerRel::You, toughness: false }"],
    );
    refused(&swap("Defined$ You | Mode$ Loyalty"));
}

#[test]
fn what_a_life_total_becomes() {
    let set = |line: &str| instant("B", &format!("A:SP$ SetLife | {line}"));
    says(
        &set("Defined$ Player | LifeAmount$ X\nSVar:X:PlayerCountPlayers$LowestLifeTotal"),
        &[
            "Effect::SetLifeTotal { who: PlayerRel::EachPlayer, amount: Amount::LifeTotal(PlayerRel::LeastLifeOrTied) }",
        ],
    );
    says(
        &set("ValidTgts$ Player | LifeAmount$ X\nSVar:X:TargetedPlayer$StartingLife/HalfDown"),
        &[
            "who: PlayerRel::Chosen, amount: Amount::Half { base: &Amount::StartingLifeTotal(PlayerRel::Chosen), round_up: false }",
        ],
    );
    // Somebody else's starting life total is another number.
    refused(&set(
        "Defined$ You | LifeAmount$ X\nSVar:X:TargetedPlayer$StartingLife/HalfDown",
    ));
}

#[test]
fn a_counter_is_put_on_it_or_taken_from_it() {
    let line = |line: &str| {
        creature(&format!(
            "A:AB$ AddOrRemoveCounter | Cost$ 1 | Defined$ Self | CounterType$ P1P1 | {line}"
        ))
    };
    says(
        &line("CounterNum$ 1"),
        &[
            "Effect::IfCondition { condition: Condition::CountersOnSelf(CounterKind::P1P1, 1), then: &[Effect::ChooseOne { choices: &[",
        ],
    );
    refused(&line("CounterNum$ 2"));
    refused(&line("RemoveConditionSVar$ X\nSVar:X:Count$YourLifeTotal"));
}

#[test]
fn each_opponent_sacrifices_their_strongest() {
    let each = |choices: &str| {
        instant(
            "B",
            &format!(
                "A:SP$ RepeatEach | RepeatPlayers$ Player.Opponent | RepeatSubAbility$ Pick | SubAbility$ All\n\
                 SVar:Pick:DB$ ChooseCard | Defined$ Player.IsRemembered | Choices$ {choices} | Mandatory$ True | RememberChosen$ True\n\
                 SVar:All:DB$ SacrificeAll | ValidCards$ Card.IsRemembered | SubAbility$ Done\n\
                 SVar:Done:DB$ Cleanup | ClearRemembered$ True"
            ),
        )
    };
    says(
        &each("Creature.greatestPowerControlledByRemembered"),
        &[
            "Effect::SacrificeFilter { who: PlayerRel::EachOpponent, filter: &Filter::GreatestPowerOfItsController(&Filter::CREATURE) }",
        ],
    );
    refused(&each("Creature.greatestCMC_CreatureControlledByRemembered"));
}

#[test]
fn one_target_is_changed() {
    says(
        &creature(
            "A:AB$ ChangeTargets | Cost$ 1 | TargetType$ Spell,Activated,Triggered | ValidTgts$ Card,Emblem | DefinedMagnet$ Self | ChangeSingleTarget$ True",
        ),
        &["Effect::ChangeOneTarget { from: &Filter::Any, to: &Filter::This, sole: false }"],
    );
    let meddle = |of: &str, to: &str| {
        instant(
            "1 U",
            &format!(
                "A:SP$ ChangeTargets | TargetType$ Spell | ValidTgts$ Card | ConditionTargetValidTargeting$ {of} | ConditionTargetsSingleTarget$ True | TargetRestriction$ {to}"
            ),
        )
    };
    says(
        &meddle("Creature.inZoneBattlefield", "Creature.Other"),
        &[
            "from: &Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::CREATURE])",
            "sole: true",
        ],
    );
    refused(&meddle("Artifact.inZoneBattlefield", "Creature.Other"));
    refused(&meddle("Creature.inZoneBattlefield", "Artifact.Other"));
}

#[test]
fn that_spell_gets_new_targets() {
    let when = |mode: &str, line: &str| {
        creature(&format!(
            "T:Mode$ {mode} | TriggerZones$ Battlefield | Execute$ Aim | TriggerDescription$ Whenever a player casts a spell that targets CARDNAME, you may choose new targets for that spell.\nSVar:Aim:DB$ ChangeTargets | Defined$ TriggeredSpellAbility | {line}"
        ))
    };
    says(
        &when("SpellCast | TargetsValid$ Card.Self", "Optional$ True"),
        &["Effect::ChooseNewTargetsOfEvent"],
    );
    refused(&when(
        "SpellCast | TargetsValid$ Card.Self",
        "Optional$ True | RandomTarget$ True",
    ));
}

#[test]
fn any_opponent_may_pay() {
    let enters = |payer: &str, cost: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Go | TriggerDescription$ When CARDNAME enters, somebody may pay. If a player does, sacrifice CARDNAME.\nSVar:Go:DB$ Sacrifice | UnlessCost$ {cost} | UnlessPayer$ {payer} | UnlessSwitched$ True"
        ))
    };
    says(
        &enters("Opponent", "DamageYou<4>"),
        &[
            "Effect::AnyPlayerMayPayCost { cost: AnyPlayerCost::OfOpponents(&AnyPlayerCost::DamageToYou(4)), on_payment: true, effects: &[Effect::SacrificeSelf] }",
        ],
    );
    says(
        &enters("Player", "PayLife<5>"),
        &["Effect::AnyPlayerMayPayCost { cost: AnyPlayerCost::PayLife(5), on_payment: true"],
    );
    says(
        &enters("Player", "Discard<3/Card>"),
        &["cost: AnyPlayerCost::Discard(3)"],
    );
    says(
        &enters("Player.Opponent", "tapXType<1/Creature>"),
        &["AnyPlayerCost::OfOpponents(&AnyPlayerCost::Tap { filter: "],
    );
    // Mana offered to the opponents only has no price here yet.
    refused(&enters("Player.Opponent", "2"));
}

#[test]
fn time_travel_as_often_as_printed() {
    says(
        &instant("2 U", "A:SP$ TimeTravel"),
        &["&[Effect::TimeTravel]"],
    );
    says(
        &instant("2 U", "A:SP$ TimeTravel | Amount$ 3"),
        &["&[Effect::TimeTravel, Effect::TimeTravel, Effect::TimeTravel]"],
    );
    refused(&instant("2 U", "A:SP$ TimeTravel | Amount$ 0"));
}

#[test]
fn a_second_target_waits_for_the_kicker() {
    let kicked = |second: &str| {
        instant(
            "1 U",
            &format!(
                "K:Kicker:1 R\nA:SP$ ChangeZone | ValidTgts$ Creature | TargetUnique$ True | Origin$ Battlefield | Destination$ Hand | SubAbility$ Then\n\
                 SVar:Then:DB$ DealDamage | Condition$ Kicked | ValidTgts$ Creature | TargetUnique$ True | NumDmg$ 2{second}\n\
                 SVar:X:Count$Kicked.1.0\nSVar:Y:Count$Kicked.2.0"
            ),
        )
    };
    says(
        &kicked(" | TargetMin$ X | TargetMax$ X"),
        &[
            "second_targets = Some(TargetReq::times_kicked_plus(TargetSpec::Object(&Filter::CREATURE), 0).with_constraint(TargetConstraint::DistinctFromPriorTargetGroups))",
            "Effect::WithSecondTarget(&[Effect::IfKicked { then: &[Effect::DealDamage",
        ],
    );
    says(&kicked(""), &["TargetReq::times_kicked_plus("]);
    refused(&kicked(" | TargetMin$ Y | TargetMax$ Y"));
    refused(&kicked(" | TargetMin$ 0 | TargetMax$ X"));
}

#[test]
fn a_delayed_trigger_watches_the_second_target() {
    says(
        &instant(
            "1 G",
            "A:SP$ PutCounter | ValidTgts$ Creature.YouCtrl | CounterType$ P1P1 | CounterNum$ 1 | SubAbility$ Brawl\n\
             SVar:Brawl:DB$ Fight | Defined$ ParentTarget | ValidTgts$ Creature.OppCtrl | SubAbility$ Wait\n\
             SVar:Wait:DB$ DelayedTrigger | Mode$ ChangesZone | RememberObjects$ ParentTarget | ValidCard$ Card.IsTriggerRemembered | Origin$ Battlefield | Destination$ Graveyard | ThisTurn$ True | Execute$ Crown\n\
             SVar:Crown:DB$ BecomeMonarch",
        ),
        &[
            "Effect::WithSecondTarget(&[Effect::RegisterDelayedTrigger { when: DelayedTriggerWhen::OnTrigger { trigger: &Trigger::Dies(&Filter::This), watch: TriggerRemember::FirstTarget",
        ],
    );
}

#[test]
fn a_process_repeats_while_the_milled_cards_are_alike() {
    let mills = |valid: &str| {
        instant(
            "1 U",
            &format!(
                "A:SP$ Repeat | ValidTgts$ Player | RepeatSubAbility$ Clean | MaxRepeat$ Bound | RepeatCheckSVar$ Same | RepeatSVarCompare$ GE2 | SubAbility$ Done\n\
                 SVar:Clean:DB$ Cleanup | ClearRemembered$ True | SubAbility$ Grind\n\
                 SVar:Grind:DB$ Mill | NumCards$ 2 | Defined$ Targeted | RememberMilled$ True\n\
                 SVar:Bound:TargetedPlayer$CardsInLibrary\n\
                 SVar:Same:Remembered$Valid Card.{valid}SharesColorWithOther Remembered\n\
                 SVar:Done:DB$ Cleanup | ClearRemembered$ True"
            ),
        )
    };
    says(
        &mills(""),
        &[
            "max_times: None",
            "Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Alike { of: &ThisWay::Milled(&Filter::Any), by: Likeness::Color }), 2)",
        ],
    );
    says(
        &mills("nonLand+"),
        &["ThisWay::Alike { of: &ThisWay::Milled(&Filter::NONLAND), by: Likeness::Color }), 2)"],
    );
}

#[test]
fn a_card_revealed_and_put_away_repeats_the_process() {
    says(
        &instant(
            "1 G",
            "A:SP$ Repeat | RepeatSubAbility$ Top | RepeatDefined$ Remembered | RepeatPresent$ Card | RepeatSVarCompare$ EQ1\n\
             SVar:Top:DB$ Dig | DigNum$ 1 | ChangeValid$ Land | ChangeNum$ All | Reveal$ True | DestinationZone$ Graveyard | LibraryPosition2$ 0 | RememberChanged$ True",
        ),
        &["picked: PeekPickDest::Graveyard", "ThisWay::Revealed(&"],
    );
}

#[test]
fn a_chosen_card_type_is_written_out_for_every_type() {
    let digs = |types: &str| {
        instant(
            "1 G",
            &format!(
                "A:SP$ ChooseType | Defined$ You | Type$ Card{types} | SubAbility$ Look\n\
                 SVar:Look:DB$ Dig | DigNum$ 4 | Reveal$ True | ChangeNum$ All | ChangeValid$ Card.ChosenType | DestinationZone2$ Graveyard"
            ),
        )
    };
    says(
        &digs(" | ValidTypes$ Creature,Land"),
        &["Effect::ChooseCardType { types: &[TypeSet::CREATURE, TypeSet::LAND], choices: &["],
    );
    says(
        &digs(" | InvalidTypes$ Instant,Sorcery,Kindred"),
        &[
            "types: &[TypeSet::ARTIFACT, TypeSet::BATTLE, TypeSet::CREATURE, TypeSet::ENCHANTMENT, TypeSet::LAND, TypeSet::PLANESWALKER]",
        ],
    );
}

#[test]
fn it_becomes_day_night_or_the_other() {
    for (value, what) in [("Day", "Day"), ("Night", "Night"), ("Switch", "TheOther")] {
        says(
            &instant("1 G", &format!("A:SP$ DayTime | Value$ {value}")),
            &[&format!("Effect::BecomeDayOrNight(DayOrNight::{what})")],
        );
    }
}

#[test]
fn a_line_of_a_chain_has_a_condition_of_its_own() {
    let then_scry = |first: &str, condition: &str| {
        instant(
            "1 U",
            &format!(
                "A:SP$ {first} | SubAbility$ Look\n\
                 SVar:Look:DB$ Scry | ScryNum$ 2 | {condition}"
            ),
        )
    };
    says(
        &then_scry("Destroy | ValidTgts$ Creature", "Condition$ Foretold"),
        &["Effect::IfCondition { condition: Condition::WasForetold, then: &[Effect::"],
    );
    says(
        &then_scry(
            "Counter | TargetType$ Spell | ValidTgts$ Card.Blue",
            "ConditionDefined$ Targeted | ConditionPresent$ Spell.Legendary",
        ),
        &["Condition::ObjectMatches { what: &TargetSpec::Object(&Filter::Any), filter: &"],
    );
}

#[test]
fn an_ability_waits_for_three_lands_of_one_name() {
    says(
        "Name:Ledger Atlas\nManaCost:2\nTypes:Artifact\n\
         A:AB$ Draw | Cost$ 2 T | CheckSVar$ X | SVarCompare$ GE3\n\
         SVar:X:Count$MostCardName Land.YouCtrl",
        &["Condition::ControlSameName(&", ", 3)"],
    );
}

#[test]
fn up_to_two_modes_share_one_instruction() {
    let salvage = |head: &str| {
        said(&format!(
            "Name:Ledger Salvage\nManaCost:1 G\nTypes:Sorcery\n\
             A:SP$ Charm | Choices$ Relic,Beast | {head}\n\
             SVar:Relic:DB$ TargetOnly | ValidTgts$ Artifact.YouOwn | TgtZone$ Graveyard | SubAbility$ Back\n\
             SVar:Beast:DB$ TargetOnly | ValidTgts$ Creature.YouOwn | TgtZone$ Graveyard | SubAbility$ Back\n\
             SVar:Back:DB$ ChangeZone | Origin$ Graveyard | Destination$ Hand | Defined$ Targeted"
        ))
    };
    let text = salvage(
        "MinCharmNum$ 0 | CharmNum$ 2 | \
         AdditionalDescription$ . Return those cards from your graveyard to your hand.",
    );
    assert!(
        text.contains("choose: ModeCount { min: 0, max: 2 }"),
        "{text}"
    );
    assert_eq!(
        text.matches("mode!(&[Effect::WithAllTargets(&[").count(),
        2,
        "{text}"
    );
}

#[test]
fn a_copy_is_of_a_permanent_or_a_card_in_a_graveyard() {
    let copy = |zones: &str, valid: &str| {
        format!(
            "Name:Ledger Loom\nManaCost:3\nTypes:Artifact\n\
             A:AB$ CopyPermanent | Cost$ 6 T | ValidTgts$ {valid} | TgtZone$ {zones} | NumCopies$ 3"
        )
    };
    says(
        &copy("Battlefield,Graveyard", "Artifact"),
        &[
            "Effect::CreateTokenCopy { target: TargetSpec::ObjectOrCardInAnyGraveyard(&",
            "amount: Amount::Fixed(3)",
        ],
    );
    // Whose it is means two things in two zones.
    refused(&copy("Battlefield,Graveyard", "Artifact.YouCtrl"));
}

#[test]
fn a_named_card_is_conjured() {
    let conjure = |line: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Make\n\
             SVar:Make:DB$ MakeCard | {line}"
        ))
    };
    says(
        &conjure("Conjure$ True | Name$ Ledger, the Kept | Zone$ Library | Amount$ 4"),
        &[
            "Effect::Conjure(&Conjure { cards: &[index::LEDGER_THE_KEPT], count: Amount::Fixed(4), to: ConjureTo::Library, reveal: false })",
        ],
    );
    says(
        &conjure("Conjure$ True | Name$ Inkblot | AttachedTo$ Creature.OppCtrl"),
        &["cards: &[index::INKBLOT], count: Amount::Fixed(1), to: ConjureTo::AttachedToEach(&"],
    );
    says(
        &conjure(
            "Conjure$ True | Choices$ Inkblot,Ledger; the Kept | AtRandom$ True | Zone$ Hand | Reveal$ True",
        ),
        &[
            "cards: &[index::INKBLOT, index::LEDGER_THE_KEPT]",
            "to: ConjureTo::Hand, reveal: true",
        ],
    );
    // A choice among several is a question, and a name of the moment no card.
    refused(&conjure(
        "Conjure$ True | Choices$ Inkblot,Ledger | Zone$ Hand",
    ));
    refused(&conjure("Name$ ChosenName | Zone$ None"));
}

#[test]
fn a_vote_to_planeswalk_is_a_vote_and_nothing_more() {
    says(
        &instant(
            "3 G",
            "A:SP$ Draw | NumCards$ 2 | SubAbility$ Gap\n\
             SVar:Gap:DB$ BlankLine | SubAbility$ Ballot\n\
             SVar:Ballot:DB$ Vote | Defined$ Player | Choices$ Walk,Chaos | VoteTiedAbility$ Chaos\n\
             SVar:Walk:DB$ Planeswalk\n\
             SVar:Chaos:DB$ ChaosEnsues",
        ),
        &[
            "VoteOption { name: \"planeswalk\", effects: &[] }",
            "VoteOutcome::MajorityOrTied { tied_option: 1 }",
        ],
    );
}

#[test]
fn what_a_line_moved_is_spoken_of_one_by_one() {
    says(
        &instant(
            "W",
            "A:SP$ ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Creature | \
             TargetMin$ 0 | TargetMax$ 3 | SubAbility$ Each\n\
             SVar:Each:DB$ RepeatEach | RepeatSubAbility$ Gain | DefinedCards$ Targeted\n\
             SVar:Gain:DB$ GainLife | Defined$ RememberedController | LifeAmount$ Was\n\
             SVar:Was:RememberedLKI$CardPower",
        ),
        &[
            "Effect::CaptureAffected { first: &[Effect::exile(",
            "then: &[Effect::ForEachRemembered { filter: &Filter::Any, effects: \
             &[Effect::GainLifeFor { amount: Amount::EventPower, who: PlayerRel::EventPlayer }] }]",
        ],
    );
}

#[test]
fn a_permanent_given_away_is_what_if_they_do_asks_about() {
    let gift = |after: &str| {
        creature(&format!(
            "A:AB$ TargetOnly | Cost$ 2 T | ValidTgts$ Opponent | SubAbility$ Give\n\
                 SVar:Give:DB$ GainControl | ValidTgts$ Permanent.Other+YouCtrl | \
                 NewController$ ParentTarget | RememberControlled$ True | SubAbility$ Then\n\
                 {after}\n\
                 SVar:Clean:DB$ Cleanup | ClearRemembered$ True"
        ))
    };
    says(
        &gift(
            "SVar:Then:DB$ Draw | ConditionDefined$ Remembered | ConditionPresent$ Card | \
             SubAbility$ Clean",
        ),
        &["left: &Amount::ThisWay(ThisWay::ControlChanged)"],
    );
    says(
        &gift(
            "SVar:Then:DB$ ImmediateTrigger | Execute$ Life | ConditionDefined$ Remembered | \
             ConditionPresent$ Card | SubAbility$ Clean\n\
             SVar:Life:DB$ GainLife | LifeAmount$ 2",
        ),
        &["when: ReflexiveWhen::ThisWay(ThisWay::ControlChanged)"],
    );
}

#[test]
fn earth_is_bent_by_a_count_and_twice() {
    let bends = |num: &str, then: &str| {
        instant(
            "2 G",
            &format!(
                "A:SP$ Earthbend | Num$ {num}{then}\n\
                 SVar:Again:DB$ Earthbend | Num$ 1 | SubAbility$ Life\n\
                 SVar:Life:DB$ GainLife | LifeAmount$ 3\n\
                 SVar:X:Count$Valid Forest.YouCtrl"
            ),
        )
    };
    says(
        &bends("X", ""),
        &["Effect::EarthbendAmount(Amount::CountOf"],
    );
    says(
        &bends("1", " | SubAbility$ Again"),
        &[
            "Effect::Earthbend(1), Effect::WithSecondTarget(&[Effect::Earthbend(1)])",
            "second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_LAND)))",
        ],
    );
    refused(&bends("0", ""));
    refused(&bends("Y", ""));
}

#[test]
fn every_land_of_mine_becomes_the_chosen_type() {
    let flask = |line: &str| {
        creature(&format!(
            "A:AB$ ChooseType | Cost$ 1 | Type$ Basic Land | SubAbility$ Turn\n\
             SVar:Turn:DB$ AnimateAll | ValidCards$ Land.YouCtrl | Types$ ChosenType{line}"
        ))
    };
    says(
        &flask(" | RemoveLandTypes$ True"),
        &["Effect::BecomeChosenBasicLandType { target: TargetSpec::Object(&"],
    );
    // "In addition to its other types" is another effect.
    refused(&flask(""));
}

#[test]
fn a_mode_not_chosen_before() {
    let kit = |limit: &str| {
        creature(&format!(
            "A:AB$ Charm | Cost$ 1 | Choices$ One,Two | ChoiceRestriction$ {limit}\n\
             SVar:One:DB$ Draw\nSVar:Two:DB$ GainLife | LifeAmount$ 3"
        ))
    };
    says(
        &kit("ThisTurn"),
        &["limit = ActivationLimit::EachModeOncePerTurn"],
    );
    says(
        &kit("ThisGame"),
        &["limit = ActivationLimit::EachModeOncePerPermanent"],
    );
    refused(&kit("YourLastCombat"));
    refused(&kit("ThisTurn | ActivationLimit$ 1"));
}

#[test]
fn any_number_of_modes_if_it_was_kicked() {
    let ruin = |least: &str, said: &str| {
        format!(
            "Name:Ledger Entry\nManaCost:2 B\nTypes:Sorcery\nK:Kicker:2 B B\n\
             A:SP$ Charm | MinCharmNum$ X | CharmNum$ Y | Choices$ One,Two,Three | \
             AdditionalDescription$ . If this spell was kicked, {said}.\n\
             SVar:One:DB$ Draw\nSVar:Two:DB$ GainLife | LifeAmount$ 3\n\
             SVar:Three:DB$ Destroy | ValidTgts$ Creature\n\
             SVar:X:Count$Kicked.{least}.1\nSVar:Y:Count$Kicked.3.1"
        )
    };
    let body = super::read(&ruin("0", "choose any number instead"));
    assert_eq!(
        body.modes_instead.as_deref(),
        Some(
            "Some(ModesInstead { condition: Condition::KickedWith(0), \
             choose: ModeCount { min: 0, max: u8::MAX } })"
        )
    );
    says(
        &ruin("0", "choose any number instead"),
        &["choose: ModeCount::ONE"],
    );
    refused(&ruin("1", "choose any number instead"));
    refused(&ruin("0", "choose two instead"));
}

#[test]
fn phases_and_steps_are_added_where_the_card_says() {
    let at_main = |line: &str| {
        creature(&format!(
            "T:Mode$ Phase | Phase$ Main2 | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ More\n\
             SVar:More:DB$ AddPhase | {line}"
        ))
    };
    says(
        &at_main("ExtraPhase$ Beginning"),
        &[
            "Effect::AddPhases(&PhasesAdded { phases: &[AddedPhase::Beginning], times: Amount::Fixed(1), after: PhasesAfter::ThisPhase, that_combat: ThatCombat::Plain })",
        ],
    );
    // One upkeep after a combat phase is a phase, one after an upkeep a step.
    says(
        &creature(
            "T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | Execute$ More\n\
             SVar:More:DB$ AddPhase | ConditionPlayerTurn$ True | NumPhases$ TriggerCount$DamageAmount | ExtraPhase$ Upkeep | AfterPhase$ EndCombat",
        ),
        &[
            "Effect::IfCondition { condition: Condition::YourTurn, then: &[Effect::AddPhases(",
            "phases: &[AddedPhase::Upkeep], times: Amount::Event",
        ],
    );
    says(
        &creature(
            "T:Mode$ Phase | FirstUpkeep$ True | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ More\n\
             SVar:More:DB$ AddPhase | ExtraPhase$ Upkeep",
        ),
        &[
            "Effect::AdditionalStep(StepKind::Upkeep)",
            "Condition::TriggerOnly(&Condition::FirstOfThisStep)",
        ],
    );
    says(
        &creature(
            "T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ More\n\
             SVar:More:DB$ AddPhase | ExtraPhase$ End of Turn | AfterPhase$ End of Turn | ConditionCheckSVar$ X | ConditionSVarCompare$ LT1\n\
             SVar:X:Count$FinishedEndOfTurnsThisTurn",
        ),
        &["condition: Condition::FirstOfThisStep, then: &[Effect::AdditionalStep(StepKind::End)]"],
    );
    refused(&at_main("ExtraPhase$ Ending"));
    refused(&at_main("ExtraPhase$ Beginning | AfterPhase$ Main1"));
    refused(&at_main("ExtraPhase$ Combat | AfterPhase$ Main2"));
}

#[test]
fn that_combat_is_the_added_one() {
    let war = |delayed: &str, body: &str| {
        instant(
            "3 R R",
            &format!(
                "A:SP$ AddPhase | ExtraPhase$ Combat | AfterPhase$ Main2 | FollowedBy$ Main2 | BeforeFirstPostCombatMainEnd$ True | ExtraPhaseDelayedTrigger$ When | ExtraPhaseDelayedTriggerExecute$ Then\n\
                 SVar:When:Mode$ Phase | {delayed}\nSVar:Then:DB$ {body}\n\
                 SVar:No:Mode$ CantAttack | ValidCard$ Creature.nonLand\n\
                 SVar:Chosen:Mode$ CantAttack | ValidCard$ Creature.nonChosenCard"
            ),
        )
    };
    says(
        &war("Phase$ BeginCombat", "GainLife | LifeAmount$ 2"),
        &[
            "phases: &[AddedPhase::Combat, AddedPhase::Main], times: Amount::Fixed(1), after: PhasesAfter::SecondMain, that_combat: ThatCombat::Begins(&[Effect::gain_life(2)])",
        ],
    );
    says(
        &war(
            "Static$ True | Phase$ BeginCombat",
            "Effect | StaticAbilities$ No | Duration$ UntilEndOfCombat",
        ),
        &["Filter::Not(&", "that_combat: ThatCombat::OnlyMatching(&"],
    );
    // Nobody has been chosen, a longer rule, another moment.
    refused(&war(
        "Static$ True | Phase$ BeginCombat",
        "Effect | StaticAbilities$ Chosen | Duration$ UntilEndOfCombat",
    ));
    refused(&war(
        "Static$ True | Phase$ BeginCombat",
        "Effect | StaticAbilities$ No",
    ));
    refused(&war("Phase$ Upkeep", "GainLife | LifeAmount$ 2"));
}

#[test]
fn all_the_targets_are_the_chosen_creatures() {
    let night = |amount: &str| {
        instant(
            "3 R",
            &format!(
                "A:SP$ ChooseCard | Mandatory$ True | ValidTgts$ Creature | TgtPrompt$ Choose two | TargetMin$ 2 | TargetMax$ 2 | Amount$ {amount} | Defined$ You | DefinedCards$ Targeted | SubAbility$ Up\n\
                 SVar:Up:DB$ Untap | Defined$ Targeted | SubAbility$ More\n\
                 SVar:More:DB$ AddPhase | ExtraPhase$ Combat | ExtraPhaseDelayedTrigger$ When | ExtraPhaseDelayedTriggerExecute$ Then | ConditionPhases$ Main1,Main2\n\
                 SVar:When:Mode$ Phase | Static$ True | Phase$ BeginCombat\n\
                 SVar:Then:DB$ Effect | StaticAbilities$ Rule | Duration$ UntilEndOfCombat\n\
                 SVar:Rule:Mode$ CantAttack | ValidCard$ Creature.nonChosenCard"
            ),
        )
    };
    says(
        &night("2"),
        &[
            "that_combat: ThatCombat::OnlyTargets",
            "Condition::DuringStep(StepKind::PostcombatMain)",
        ],
    );
    refused(&night("1"));
}

#[test]
fn the_player_with_the_most_of_something_takes_it() {
    says(
        &creature(
            "T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | APlayerHasMostCardsInHand$ True | Execute$ Goes\n\
             SVar:Goes:DB$ GainControl | Defined$ Self | NewController$ Player.withMostCardsInHand",
        ),
        &[
            "Effect::ChangeController { new_controller: PlayerRel::HasTheMost(MostOf::CardsInHand) }",
            "Condition::APlayerHasTheMost(MostOf::CardsInHand)",
        ],
    );
    let goblins = |asked: &str, taken: &str| {
        creature(&format!(
            "T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | CheckDefinedPlayer$ Player.withMostTypeGoblin{asked} | Execute$ Goes\n\
             SVar:Goes:DB$ GainControl | Defined$ Self | NewController$ Player.withMostTypeGoblin{taken}"
        ))
    };
    says(
        &goblins("Only", "Only"),
        &[
            "PlayerRel::HasTheMost(MostOf::Controlled(&",
            "Condition::APlayerHasTheMost(MostOf::Controlled(&",
        ],
    );
    // Without the word everybody tied is meant, and one permanent has one
    // controller.
    refused(&goblins("Only", ""));
    refused(&goblins("", "Only"));
}

#[test]
fn everybody_who_has_as_much_as_anybody() {
    says(
        &creature(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Lose\n\
             SVar:Lose:DB$ Sacrifice | Amount$ 2 | SacValid$ Land | Defined$ Player.withMostTypeLand",
        ),
        &["who: PlayerRel::HasTheMostOrTied(MostOf::Controlled(&Filter::LAND))"],
    );
    says(
        &instant(
            "1 G",
            "A:SP$ Investigate | Num$ 1 | Defined$ Player.withMostTypeCreature",
        ),
        &[
            "Effect::ForEachPlayer { players: PlayerRel::HasTheMostOrTied(MostOf::Controlled(&Filter::CREATURE)), effects: &[Effect::AsPlayer { who: PlayerRel::EventPlayer",
        ],
    );
}

#[test]
fn the_player_attacked_has_the_most_life() {
    says(
        &creature(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Attacked$ Player.withMostLife | Execute$ Gain\n\
             SVar:Gain:DB$ GainLife | LifeAmount$ 1",
        ),
        &["Filter::AttackingPlayer(PlayerRel::MostLifeOrTied)"],
    );
    says(
        &creature(
            "T:Mode$ Attacks | ValidCard$ Card.Self | NoResolvingCheck$ True | CheckDefinedPlayer$ You.withMostLife | Execute$ Gain\n\
             SVar:Gain:DB$ GainLife | LifeAmount$ 1",
        ),
        &[
            "Condition::TriggerOnly(&Condition::AmountCompare { left: &Amount::LifeTotal(PlayerRel::You)",
        ],
    );
    says(
        &creature(
            "T:Mode$ Attacks | ValidCard$ Card.Self | CheckDefinedPlayer$ TriggeredDefender.withMostLife | Execute$ Gain\n\
             SVar:Gain:DB$ GainLife | LifeAmount$ 1",
        ),
        &["Condition::SourceMatches(&Filter::AttackingPlayer(PlayerRel::MostLifeOrTied))"],
    );
}

#[test]
fn control_goes_both_ways_at_once() {
    let trade = |back: &str| {
        instant(
            "4 R",
            &format!(
                "A:SP$ GainControl | ValidTgts$ Opponent | AllValid$ Artifact.TargetedPlayerCtrl | NewController$ You | LoseControl$ EOT | RememberControlled$ True | SubAbility$ Back\n\
                 SVar:Back:DB$ GainControl | AllValid$ {back} | NewController$ Targeted | LoseControl$ EOT | RememberControlled$ True | SubAbility$ Up\n\
                 SVar:Up:DB$ UntapAll | ValidCards$ Artifact.IsRemembered | SubAbility$ Fast\n\
                 SVar:Fast:DB$ PumpAll | ValidCards$ Artifact.IsRemembered | KW$ Haste | SubAbility$ Forget\n\
                 SVar:Forget:DB$ Cleanup | ClearRemembered$ True"
            ),
        )
    };
    says(
        &trade("Artifact.!IsRemembered+YouCtrl"),
        &[
            "Effect::TradeAll(&TradedPermanents { with: PlayerRel::Chosen",
            "untap: true, haste_until_eot: true",
        ],
    );
    refused(&trade("Creature.!IsRemembered+YouCtrl"));
}

#[test]
fn a_permanent_is_exchanged_for_the_spell_just_cast() {
    let chimera = |least: &str| {
        creature(&format!(
            "T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ Opponent | OptionalDecider$ You | Execute$ Swap | TriggerZones$ Battlefield\n\
             SVar:Swap:DB$ ControlSpell | Defined$ TriggeredSpellAbility | Mode$ Exchange | Remember$ True | SubAbility$ Aim\n\
             SVar:Aim:DB$ ChangeTargets | Defined$ TriggeredSpellAbility | Optional$ True | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ {least} | SubAbility$ Forget\n\
             SVar:Forget:DB$ Cleanup | ClearRemembered$ True"
        ))
    };
    says(
        &chimera("GE2"),
        &[
            "Effect::ExchangeControlWithSpell { spell: TargetSpec::EventObject }",
            "then: &[Effect::ChooseNewTargetsOfEvent]",
        ],
    );
    refused(&chimera("GE1"));
}

#[test]
fn a_card_for_each_permanent_they_were_given() {
    let gift = |drawn: &str| {
        creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Who\n\
             SVar:Who:DB$ TargetOnly | ValidTgts$ Opponent | SubAbility$ Give\n\
             SVar:Give:DB$ GainControl | ValidTgts$ Artifact.YouCtrl | TargetMin$ 0 | TargetMax$ All | NewController$ ParentTarget | RememberControlled$ True | SubAbility$ Cards\n\
             SVar:Cards:DB$ Draw | NumCards$ Many | SubAbility$ Forget\n\
             SVar:Forget:DB$ Cleanup | ClearRemembered$ True\n\
             SVar:All:Count$Valid Artifact.YouCtrl\nSVar:Many:{drawn}"
        ))
    };
    says(
        &gift("Remembered$Amount"),
        &[
            "to: PlayerRel::FirstTargetPlayerOrController",
            "Effect::DrawCards { amount: Amount::ThisWay(ThisWay::ControlChanged) }",
        ],
    );
    refused(&gift("Remembered$CardPower"));
}

#[test]
fn what_came_back_goes_when_this_is_lost() {
    let angel = |whose: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | ValidCard$ Creature.DamagedBy | Origin$ Battlefield | Destination$ Graveyard | Execute$ Later | TriggerZones$ Battlefield\n\
             SVar:Later:DB$ DelayedTrigger | Mode$ Phase | Phase$ End Of Turn | Execute$ Raise | RememberObjects$ TriggeredNewCardLKICopy\n\
             SVar:Raise:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Graveyard | Destination$ Battlefield | GainControl$ True | RememberChanged$ True | SubAbility$ Left\n\
             SVar:Left:DB$ DelayedTrigger | Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | ValidCard$ Card.StrictlySelf | RememberObjects$ RememberedLKI | Execute$ Gone | SubAbility$ Lost\n\
             SVar:Lost:DB$ DelayedTrigger | Mode$ ChangesController | ValidCard$ Card.StrictlySelf | ValidOriginalController$ {whose} | RememberObjects$ RememberedLKI | Execute$ Gone | SubAbility$ Forget\n\
             SVar:Gone:DB$ SacrificeAll | Defined$ DelayTriggerRememberedLKI | Controller$ You | SubAbility$ Done\n\
             SVar:Forget:DB$ Cleanup | ClearRemembered$ True\nSVar:Done:DB$ Cleanup | ClearTriggered$ True"
        ))
    };
    says(
        &angel("You"),
        &[
            "Effect::CreateDelayedObserver { watch: TargetSpec::ThisObject, when: DelayedObservation::YouLoseControl, about: TargetSpec::EventObject, effects: &[Effect::SacrificeEvent] }",
        ],
    );
    refused(&angel("Opponent"));
}

#[test]
fn a_borrowed_attachment_comes_off_again() {
    let loan = |worn: &str| {
        instant(
            "R",
            &format!(
                "A:SP$ TargetOnly | ValidTgts$ Creature.YouCtrl | RememberObjects$ ThisTargetedCard | SubAbility$ Take\n\
                 SVar:Take:DB$ GainControl | ValidTgts$ Equipment | LoseControl$ EOT | SubAbility$ Wear\n\
                 SVar:Wear:DB$ Attach | Object$ ParentTarget | Defined$ Remembered | SubAbility$ Watch\n\
                 SVar:Watch:DB$ DelayedTrigger | Mode$ ChangesController | ValidCard$ Card.IsTriggerRemembered | IsPresent$ Card.IsTriggerRemembered{worn} | ValidOriginalController$ You | RememberObjects$ ParentTarget | ThisTurn$ True | Execute$ Off | SubAbility$ Forget\n\
                 SVar:Off:DB$ Unattach | Defined$ DelayTriggerRememberedLKI\n\
                 SVar:Forget:DB$ Cleanup | ClearRemembered$ True"
            ),
        )
    };
    says(
        &loan("+AttachedTo Creature.YouCtrl"),
        &[
            "Effect::AttachSlot { object: TargetSlot::Second, to: TargetSlot::First, optional: false }",
            "observation: DelayedObservation::YouLoseControl, this_turn_only: true",
            "effects: &[Effect::Unattach { target: TargetSpec::EventObject }]",
            "second_targets = Some(",
        ],
    );
    refused(&loan(""));
}

#[test]
fn a_captive_for_as_long_as_the_crown_stays() {
    let captor = |crowned: &str| {
        creature(&format!(
            "T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Opponent | TriggerZones$ Battlefield | Execute$ Take\n\
             SVar:Take:DB$ Effect | ImprintCards$ Targeted | ValidTgts$ Creature.OppCtrl | RememberObjects$ TriggeredPlayer | Triggers$ End | StaticAbilities$ Hold | Duration$ Permanent\n\
             SVar:Hold:Mode$ Continuous | Affected$ Card.IsImprinted | CheckSVar$ N | SVarCompare$ EQ1 | GainControl$ You\n\
             SVar:End:Mode$ Always | Static$ True | Execute$ Out | CheckSVar$ N | SVarCompare$ EQ0\n\
             SVar:Out:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile\n\
             SVar:N:PlayerCountRememberedPlayer${crowned}"
        ))
    };
    says(
        &captor("HasPropertyisMonarch"),
        &[
            "condition: Condition::IsMonarch(PlayerRel::EventPlayer), then: &[Effect::GainControlEx {",
            "duration: Duration::UntilTheMonarchChanges",
        ],
    );
    refused(&captor("HasPropertyhasInitiative"));
}

#[test]
fn a_clash_names_the_other_player_where_the_card_does() {
    says(
        &creature(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Duel\nSVar:Duel:DB$ Clash | Defined$ TriggeredDefendingPlayer",
        ),
        &["Effect::ClashWith { who: PlayerRel::DefendingPlayer, on_win: &[], on_loss: &[] }"],
    );
    let aura = |other: &str| {
        format!(
            "Name:Ledger Bond\nManaCost:2 U\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
             T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Duel\n\
             SVar:Duel:DB$ Clash | WinSubAbility$ Mine | OtherwiseSubAbility$ Theirs | RememberClasher$ True | SubAbility$ Forget\n\
             SVar:Mine:DB$ GainControl | Defined$ Enchanted | NewController$ You\n\
             SVar:Theirs:DB$ GainControl | Defined$ Enchanted | NewController$ {other}\n\
             SVar:Forget:DB$ Cleanup | ClearRemembered$ True"
        )
    };
    says(
        &aura("Remembered"),
        &[
            "Effect::ChoosePlayerFrom { among: PlayerRel::EachOpponent }, Effect::ClashWith { who: PlayerRel::Chosen, on_win: &[Effect::AttachedGainControlBy { new_controller: PlayerRel::You }], on_loss: &[Effect::AttachedGainControlBy { new_controller: PlayerRel::Chosen }] }",
        ],
    );
    refused(&aura("Opponent"));
}

#[test]
fn a_clash_with_a_target_keeps_it_in_both_branches() {
    says(
        &instant(
            "B",
            "A:SP$ Clash | ValidTgts$ Player | WinSubAbility$ Two | OtherwiseSubAbility$ One\n\
             SVar:One:DB$ Discard | Defined$ Targeted | NumCards$ 1 | Mode$ TgtChoose\n\
             SVar:Two:DB$ Discard | Defined$ Targeted | NumCards$ 2 | Mode$ TgtChoose",
        ),
        &[
            "Effect::Clash { on_win: &[Effect::Discard",
            "], on_loss: &[Effect::Discard",
            "targets = Some(TargetReq::one(TargetSpec::AnyPlayer))",
        ],
    );
    let instead = |chooser: &str| {
        instant(
            "U",
            &format!(
                "A:SP$ Clash | ValidTgts$ Creature | WinSubAbility$ Top | SubAbility$ Back\n\
                 SVar:Top:DB$ ChangeZone | DefinedPlayer$ TargetedController | Origin$ Battlefield | Destination$ Library | LibraryPosition$ 0 | RememberChanged$ True | ChangeType$ Card.targetedBy | Hidden$ True | Chooser$ {chooser}\n\
                 SVar:Back:DB$ ChangeZone | Defined$ Targeted | Origin$ Battlefield | Destination$ Hand | ConditionCheckSVar$ N | ConditionSVarCompare$ EQ0 | SubAbility$ Forget\n\
                 SVar:Forget:DB$ Cleanup | ClearRemembered$ True\nSVar:N:Remembered$Amount"
            ),
        )
    };
    says(
        &instead("You"),
        &[
            "Effect::Clash { on_win: &[Effect::MayDo { effects: &[Effect::PutTargetOnTopOfLibrary] }], on_loss: &[] }, Effect::bounce(TargetSpec::Object(&Filter::CREATURE))",
        ],
    );
    refused(&instead("Targeted"));
}

#[test]
fn a_process_is_repeated_while_the_clash_is_won() {
    let greed = |lost: &str| {
        instant(
            "B",
            &format!(
                "A:SP$ Repeat | RepeatCheckSVar$ Won | RepeatSVarCompare$ GT0 | RepeatSubAbility$ Pay\n\
                 SVar:Pay:DB$ LoseLife | Defined$ You | LifeAmount$ 2 | SubAbility$ Take\n\
                 SVar:Take:DB$ Draw | Defined$ You | NumCards$ 2 | SubAbility$ Duel\n\
                 SVar:Duel:DB$ Clash | WinSubAbility$ Yes | OtherwiseSubAbility$ No\n\
                 SVar:Yes:DB$ StoreSVar | SVar$ Won | Type$ Number | Expression$ 1\n\
                 SVar:No:DB$ StoreSVar | SVar$ Won | Type$ Number | Expression$ {lost}\nSVar:Won:Number$0"
            ),
        )
    };
    says(
        &greed("0"),
        &[
            "Effect::Clash { on_win: &[], on_loss: &[] }], max_times: None",
            "post_condition: Some(Condition::AmountAtLeast(Amount::ThisWay(ThisWay::ClashesWon), 1)), optional: false",
            "per_pass_this_way: true",
        ],
    );
    refused(&greed("1"));
}

#[test]
fn what_a_player_controls_stays_tapped_for_one_untap_step() {
    let frost = |affected: &str| {
        instant(
            "U",
            &format!(
                "A:SP$ Effect | ValidTgts$ Opponent | IsCurse$ True | StaticAbilities$ Stay | Triggers$ Once | RememberObjects$ Targeted | Duration$ Permanent\n\
                 SVar:Stay:Mode$ Continuous | AffectedZone$ Battlefield | Affected$ {affected} | AddHiddenKeyword$ This card doesn't untap during your next untap step.\n\
                 SVar:Once:Mode$ Phase | Phase$ Untap | ValidPlayer$ Player.IsRemembered | TriggerZones$ Command | Static$ True | Execute$ Out\n\
                 SVar:Out:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile"
            ),
        )
    };
    says(
        &frost("Artifact.RememberedPlayerCtrl,Land.RememberedPlayerCtrl"),
        &[
            "Effect::DontUntapNextUntap { who: PlayerRel::Chosen, filter: &STAYS_TAPPED",
            "Filter::ControlledByYou",
        ],
    );
    // Creatures alone keep the reading they had.
    says(
        &frost("Creature.RememberedPlayerCtrl"),
        &["Effect::TargetPlayersCreaturesDontUntapNextUntap"],
    );
    refused(&frost("Land.RememberedPlayerCtrl+Basic"));
}

#[test]
fn a_card_exiled_at_random_is_copied_and_a_land_goes_on() {
    let sin = |repeats: &str| {
        creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Again\n\
             SVar:Again:DB$ Repeat | RepeatSubAbility$ Out | RepeatDefined$ Remembered | RepeatPresent$ {repeats} | RepeatSVarCompare$ EQ1 | SubAbility$ Forget\n\
             SVar:Out:DB$ ChangeZone | Origin$ Graveyard | Destination$ Exile | AtRandom$ True | ChangeType$ Permanent.YouOwn | ChangeNum$ 1 | RememberChanged$ True | ForgetOtherRemembered$ True | Hidden$ True | SubAbility$ Copy\n\
             SVar:Copy:DB$ CopyPermanent | Defined$ Remembered | TokenTapped$ True\n\
             SVar:Forget:DB$ Cleanup | ClearRemembered$ True"
        ))
    };
    says(
        &sin("Land"),
        &[
            "at_random: true",
            "movement: ChooseMove::Exile, then: &[Effect::CreateTokenCopy { target: TargetSpec::EventObject",
            "tapped: true",
            "post_condition: Some(Condition::AmountAtLeast(Amount::ThisWay(ThisWay::ExiledFromGraveyard(&",
            "per_pass_this_way: true",
        ],
    );
}

#[test]
fn a_reflexive_trigger_with_two_targets_asks_for_both() {
    let when_you_do = |second: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Any | Destination$ Battlefield | Execute$ Then\n\
             SVar:Then:AB$ ImmediateTrigger | Cost$ 2 | Execute$ One\n\
             SVar:One:DB$ TargetOnly | ValidTgts$ Goblin.YouCtrl | SubAbility$ Two\n\
             SVar:Two:DB$ DealDamage | ValidTgts$ Creature{second} | NumDmg$ X | DamageSource$ ParentTarget\nSVar:X:ParentTargeted$CardPower"
        ))
    };
    says(
        &when_you_do(" | TargetUnique$ True"),
        &[
            "targets: Some(TargetReq::one(TargetSpec::Object(&",
            "effects: &[Effect::AlsoTarget(TargetReq::one(",
        ],
    );
}

#[test]
fn tokens_attack_where_the_sneak_cost_was_paid() {
    says(
        "Name:Ledger Rite\nManaCost:2 W W\nTypes:Sorcery\nK:Sneak:1 W\n\
         A:SP$ Branch | BranchConditionSVar$ X | BranchConditionSVarCompare$ GE1 | TrueSubAbility$ In | FalseSubAbility$ Out\n\
         SVar:Out:DB$ Token | TokenAmount$ 3 | TokenScript$ w_1_1_soldier | TokenOwner$ You\n\
         SVar:In:DB$ Token | TokenAmount$ 3 | TokenScript$ w_1_1_soldier | TokenOwner$ You | TokenTapped$ True | TokenAttacking$ True\n\
         SVar:X:Count$ValidStack Card.Self+sneaked\n\
         Oracle:Create three tokens. If this spell's sneak cost was paid, they enter tapped and attacking.",
        &["Effect::IfCondition { condition: Condition::WasSneaked, then: &["],
    );
}

#[test]
fn a_creature_you_tap_is_not_one_that_becomes_tapped() {
    let taps = |player: &str| {
        creature(&format!(
            "T:Mode$ Taps | ValidCard$ Creature.OppCtrl{player} | TriggerZones$ Battlefield | Execute$ Life\n\
             SVar:Life:DB$ GainLife | LifeAmount$ 1"
        ))
    };
    says(
        &taps(" | ValidPlayer$ You"),
        &["Trigger::Taps { who: PlayerRel::You, filter: &Filter::OPPONENT_CREATURE }"],
    );
    says(
        &taps(""),
        &["Trigger::BecomesTapped(&Filter::OPPONENT_CREATURE)"],
    );
}

#[test]
fn a_color_nobody_is_named_for_is_yours_to_choose() {
    says(
        &creature(
            "A:AB$ ChooseColor | Cost$ T | SubAbility$ Mana\n\
             SVar:Mana:DB$ Mana | Produced$ Chosen | Amount$ X | SubAbility$ Forget\n\
             SVar:Forget:DB$ Cleanup | ClearChosenColor$ True\n\
             SVar:X:Count$Devotion.Chosen",
        ),
        &[
            "mana_ability!(Cost::TAP, &[Effect::AddMana {",
            "Amount::DevotionToManaColor",
            "ManaDistribution::OneColor",
        ],
    );
    says(
        &creature(
            "A:AB$ ChooseColor | Cost$ T | SubAbility$ Damage\n\
             SVar:Damage:DB$ DamageAll | NumDmg$ 2 | ValidCards$ Creature.ChosenColor",
        ),
        &["Effect::ChooseColor", "Filter::ChosenColor"],
    );
}

#[test]
fn a_land_played_is_told_by_its_zone_and_its_kind() {
    let played = |what: &str| {
        creature(&format!(
            "T:Mode$ LandPlayed | {what} | TriggerZones$ Battlefield | Execute$ Gain\n\
             SVar:Gain:DB$ GainLife | LifeAmount$ 2"
        ))
    };
    says(
        &played("Origin$ Exile | ValidCard$ Land.YouCtrl"),
        &[
            "Trigger::PlaysLandFrom { who: PlayerRel::You, from: &[ZoneRef::Exile], filter: &Filter::LAND }",
        ],
    );
    says(
        &played("ValidCard$ Land.YouCtrl | Origin$ Ante,Command,Exile,Graveyard,Library"),
        &["from: &[ZoneRef::Command, ZoneRef::Exile, ZoneRef::Graveyard, ZoneRef::Library]"],
    );
    says(
        &played("ValidCard$ Land.Legendary+YouCtrl | ValidActivatingPlayer$ You"),
        &["who: PlayerRel::You, from: &[], filter: &TRIGGER"],
    );
    // What was read before is read as before.
    says(
        &played("ValidCard$ Land.YouCtrl"),
        &["Trigger::PlaysLand(PlayerRel::You)"],
    );
    refused(&played(
        "ValidCard$ Land.OppCtrl | ValidActivatingPlayer$ You",
    ));
}

#[test]
fn face_down_creatures_somebody_may_look_at() {
    says(
        &creature(
            "S:Mode$ Continuous | Affected$ Creature.faceDown+YouDontCtrl | AffectedZone$ Battlefield | MayLookAt$ You",
        ),
        &["Modifier::MayLookAtFaceDown"],
    );
    says(
        &creature(
            "S:Mode$ Continuous | Affected$ Card.TopLibrary+YouCtrl,Creature.faceDown+YouDontCtrl | AffectedZone$ Library,Battlefield | MayLookAt$ You",
        ),
        &[
            "Modifier::MayLookAtTopOfLibrary { who: PlayerRel::You }",
            "Modifier::MayLookAtFaceDown",
        ],
    );
    says(
        &creature(
            "A:AB$ Effect | Cost$ 2 | StaticAbilities$ Look\n\
             SVar:Look:Mode$ Continuous | Affected$ Creature.faceDown+YouDontCtrl | AffectedZone$ Battlefield | MayLookAt$ You",
        ),
        &["Modifier::MayLookAtFaceDown, Duration::UntilEndOfTurn"],
    );
    says(
        &creature("A:AB$ LookAt | Cost$ 1 U | ValidTgts$ Creature.faceDown"),
        &["modifier: Modifier::MayLookAtFaceDown, duration: Duration::Indefinitely"],
    );
    says(
        &instant(
            "2 G",
            "A:SP$ Fog | SubAbility$ Again\n\
             SVar:Again:DB$ Repeat | RepeatSubAbility$ Fresh | RepeatDefined$ Remembered | RepeatPresent$ Card | SubAbility$ Forget\n\
             SVar:Fresh:DB$ Cleanup | ClearRemembered$ True | SubAbility$ Choose\n\
             SVar:Choose:DB$ ChooseCard | Choices$ Creature.faceDown+attacking,Creature.faceDown+blocking | RememberChosen$ True | SubAbility$ Look\n\
             SVar:Look:DB$ LookAt | Defined$ Remembered\n\
             SVar:Forget:DB$ Cleanup | ClearRemembered$ True",
        ),
        &[
            "Effect::ForEachMatching",
            "target: TargetSpec::EventObject, modifier: Modifier::MayLookAtFaceDown",
        ],
    );
}

#[test]
fn one_permanent_you_control_is_chosen_and_changes_its_state() {
    let line = |what: &str| creature(&format!("A:AB$ SetState | Cost$ 3 | {what}"));
    says(
        &line("Optional$ True | Choices$ Permanent.faceDown+YouCtrl | Mode$ TurnFaceUp"),
        &[
            "min: 0, max: Amount::Fixed(1)",
            "transition: StateTransition::TurnFaceUp",
        ],
    );
    says(
        &line("Choices$ Incubator.token+YouCtrl | Mandatory$ True | Mode$ Transform"),
        &[
            "min: 1, max: Amount::Fixed(1)",
            "transition: StateTransition::Transform",
        ],
    );
    refused(&line("Choices$ Creature.OppCtrl | Mode$ TurnFaceUp"));
    refused(&line(
        "MinAmount$ 0 | Amount$ 2 | Choices$ Human.YouCtrl | Mode$ Transform",
    ));
}

#[test]
fn spells_from_anywhere_but_hands_and_two_tapped_for_a_discovery() {
    says(
        &instant(
            "2 W W",
            "A:SP$ Effect | StaticAbilities$ Lock | Duration$ UntilYourNextTurn\n\
             SVar:Lock:Mode$ CantBeCast | ValidCard$ Card.!wasCastFromTheirHand | Caster$ Opponent",
        ),
        &["Modifier::OpponentsCantCast(&Filter::Not(&Filter::InZone(ZoneRef::Hand)))"],
    );
    says(
        &creature(
            "T:Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ Find\n\
             SVar:Find:AB$ Discover | Cost$ tapXType<2/Artifact;Creature/artifacts and/or creatures> | Num$ 3",
        ),
        &[
            "cost: &CostPart::TapN {",
            "count: 2",
            "Effect::Discover { mana_value: 3 }",
        ],
    );
}

#[test]
fn everybody_keeps_a_total_power_and_sacrifices_the_rest() {
    let spell = |rest: &str| {
        instant(
            "W",
            &format!(
                "A:SP$ ChooseCard | Defined$ Player | WithTotalPower$ 4 | Reveal$ True | SubAbility$ Rest\n\
                 SVar:Rest:DB$ SacrificeAll | ValidCards$ {rest}"
            ),
        )
    };
    says(
        &spell("Creature.!ChosenCard"),
        &["Effect::KeepTotalPowerAndSacrificeRest { filter: &Filter::CREATURE, at_most: 4 }"],
    );
    refused(&spell("Permanent.!ChosenCard"));
}

#[test]
fn a_waterbend_cost_with_x_may_have_a_least_x() {
    says(
        &creature(
            "A:AB$ AnimateAll | Cost$ Waterbend<X> | XMin$ 1 | ValidCards$ Creature.YouCtrl | PlayerTurn$ True | Power$ X | Toughness$ X\n\
             SVar:X:Count$xPaid",
        ),
        &["CostPart::WaterbendX", "x_value = ActivationX::AtLeast(1)"],
    );
}
