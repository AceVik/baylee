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
        &["mode!(&[Effect::draw(1)])], choose = &TriggerModes::up_to(Amount::Fixed(1)))"],
    );
    // "Choose one" has no such way out.
    let one = said(&creature(&format!(
        "{enters}\nSVar:Pick:DB$ Charm | Choices$ Gain,Draw\n{modes}"
    )));
    assert!(!one.contains("choose ="), "{one}");
    // "That hasn't been chosen" would count the way out as a choice.
    refused(&creature(&format!(
        "{enters}\nSVar:Pick:DB$ Charm | Choices$ Gain,Draw | MinCharmNum$ 0 | ChoiceRestriction$ ThisGame\n{modes}"
    )));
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
        &["Condition::Any(&[Condition::ScriedThisTurn, Condition::SurveilledThisTurn])"],
    );
    says(
        &back("Count$YouSurveilThisTurn"),
        &["Condition::SurveilledThisTurn"],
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
fn the_controller_of_the_target_investigates_or_manifests_dread() {
    let tokens = super::tokens();
    let investigates = |script: &str| {
        super::transcode(&super::parse(script), &super::cats(), Some(&tokens))
            .map(|body| body.abilities.join("\n"))
    };
    let after = |line: &str| {
        instant(
            "W",
            &format!(
                "A:SP$ Destroy | ValidTgts$ Creature | SubAbility$ Next\nSVar:Next:DB$ {line}"
            ),
        )
    };
    let clue = investigates(&after("Investigate | Num$ 1 | Defined$ TargetedController"));
    assert!(
        clue.as_ref().is_some_and(|said| said.contains(
            "Effect::AsPlayer { who: PlayerRel::ControllerOfTarget, effects: &[Effect::CreateToken"
        )),
        "{clue:?}"
    );
    says(
        &after("ManifestDread | DefinedPlayer$ TargetedController"),
        &[
            "Effect::AsPlayer { who: PlayerRel::ControllerOfTarget, effects: &[Effect::ManifestDread] }",
        ],
    );
    // Whose cards are counted would change with the player.
    let counted = format!(
        "{}\nSVar:X:Count$Valid Creature.YouCtrl",
        after("Investigate | Num$ X | Defined$ TargetedController")
    );
    assert_eq!(investigates(&counted), None);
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
