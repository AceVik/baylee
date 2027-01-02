//! Wordings of filters, targets and conditions ([`super::super::lane_filter`]).

use super::read;

/// The statics and the abilities of a script this reader takes, as one text.
fn said(script: &str) -> String {
    let body = read(script);
    format!(
        "{}{}\n{}",
        body.statics,
        body.abilities.join("\n"),
        body.alternative_costs.join("\n")
    )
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
    format!("Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n{lines}")
}

const GAIN: &str = "SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 5";

#[test]
fn cards_you_control_in_a_graveyard_are_the_cards_of_yours() {
    says(
        &creature(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Gain | IsPresent$ Creature.YouCtrl | PresentCompare$ GE3 | PresentZone$ Graveyard\n{GAIN}"
        )),
        &[
            "Condition::AmountAtLeast(Amount::CountOf { filter: &Filter::CREATURE, zone: ZoneSel::GraveyardOf(PlayerRel::You) }, 3)",
        ],
    );
    // Somebody else's graveyard stays unread.
    refused(&creature(&format!(
        "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Gain | IsPresent$ Creature.OppCtrl | PresentCompare$ GE3 | PresentZone$ Graveyard\n{GAIN}"
    )));
}

#[test]
fn that_players_hand_on_a_step_trigger_is_the_active_players() {
    let line = |mode: &str| {
        creature(&format!(
            "T:Mode$ {mode} | IsPresent$ Card.ControlledBy TriggeredPlayer | PresentZone$ Hand | PresentCompare$ GE7 | Execute$ Gain\n{GAIN}"
        ))
    };
    says(
        &line("Phase | Phase$ Upkeep | ValidPlayer$ Opponent"),
        &["Condition::AmountAtLeast(Amount::HandSize(PlayerRel::ActivePlayer), 7)"],
    );
    // The player who drew is not the active player.
    refused(&line("Drawn | ValidCard$ Card.OppCtrl"));
}

#[test]
fn another_permanent_is_counted_from_this_card_outside_a_trigger_too() {
    says(
        &creature(
            "A:AB$ Pump | Cost$ 1 | Defined$ Self | NumAtt$ +1 | IsPresent$ Creature.YouCtrl+Other",
        ),
        &[
            "Condition::BattlefieldCount(&CHECK1, 1)",
            "Filter::ControlledByYou, Filter::Another",
        ],
    );
    says(
        &creature(
            "A:AB$ Pump | Cost$ 1 | Defined$ Self | NumAtt$ +1 | IsPresent$ Artifact.Attached | PresentCompare$ EQ0",
        ),
        &[
            "Condition::BattlefieldCountAtMost(&CHECK1, 0)",
            "Filter::AttachedToSource",
        ],
    );
    // Whose the others are is the clause; an owner beside them is not read.
    refused(&creature(
        "A:AB$ Pump | Cost$ 1 | Defined$ Self | NumAtt$ +1 | IsPresent$ Creature.YouOwn+Other",
    ));
}

#[test]
fn an_opponent_controls_one_but_two_may_be_two_opponents() {
    let line = |compare: &str| {
        creature(&format!(
            "A:AB$ Pump | Cost$ 1 | Defined$ Self | NumAtt$ +1 | IsPresent$ Artifact.OppCtrl{compare}"
        ))
    };
    says(
        &line(""),
        &[
            "Condition::BattlefieldCount(&CHECK1, 1)",
            "Filter::ControlledByOpponent",
        ],
    );
    refused(&line(" | PresentCompare$ GE2"));
}

#[test]
fn your_team_is_counted_whole() {
    says(
        &creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | IsPresent$ Wizard.Other+YourTeamCtrl | Execute$ Gain\n{GAIN}"
        )),
        &[
            "Condition::BattlefieldCount(&CHECK1, 1)",
            "Filter::Another, Filter::ControlledByYourTeam",
        ],
    );
    refused(&creature(&format!(
        "T:Mode$ Attacks | ValidCard$ Card.Self | IsPresent$ Wizard.Other+YourTeamCtrl,Goblin.OppCtrl | Execute$ Gain\n{GAIN}"
    )));
}

#[test]
fn the_defending_player_is_asked_of_an_attack_of_this_card() {
    let line = |attacker: &str| {
        creature(&format!(
            "T:Mode$ Attacks | ValidCard$ {attacker} | IsPresent$ Wizard.DefenderCtrl | PresentCompare$ EQ0 | Execute$ Gain\n{GAIN}"
        ))
    };
    says(
        &line("Card.Self"),
        &[
            "Condition::BattlefieldCountAtMost(&CHECK1, 0)",
            "Filter::ControlledByDefendingPlayer",
        ],
    );
    // This card may attack somebody else than the creature that triggered.
    refused(&line("Creature.YouCtrl"));
}

#[test]
fn an_opponent_owns_a_card_in_exile() {
    let line = |compare: &str| {
        creature(&format!(
            "S:Mode$ Continuous | Affected$ Card.Self | AddPower$ 2 | IsPresent$ Card.OppOwn | PresentZone$ Exile{compare}"
        ))
    };
    says(
        &line(""),
        &[
            "zone: ZoneSel::ExileAll }, 1)",
            "Filter::OwnedBy(PlayerRel::EachOpponent)",
        ],
    );
    refused(&line(" | PresentCompare$ GE2"));
}

#[test]
fn an_opponent_with_more_than_you_is_one_opponent() {
    let line = |oracle: &str, mine: &str| {
        format!(
            "Name:Tithe of Fields\nManaCost:1 W\nTypes:Sorcery\n\
             A:SP$ GainLife | Defined$ You | LifeAmount$ 5 | ConditionPresent$ Land.YouCtrl | ConditionCompare$ LTX\n\
             SVar:X:Count$Valid {mine}\nOracle:{oracle}"
        )
    };
    let more = "If an opponent controls more lands than you, you gain 5 life.";
    says(
        &line(more, "Land.OppCtrl"),
        &["Condition::OpponentControlsMore(&"],
    );
    // The opponents together, or two different kinds, are other sentences.
    refused(&line(
        "If your opponents control more lands than you, you gain 5 life.",
        "Land.OppCtrl",
    ));
    refused(&line(more, "Creature.OppCtrl"));
}

#[test]
fn exactly_so_many_is_at_least_and_at_most() {
    let line = |clause: &str| {
        creature(&format!(
            "T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | Execute$ Gain | IsPresent$ {clause}\n{GAIN}"
        ))
    };
    says(
        &line("Permanent.YouCtrl | PresentCompare$ EQ13"),
        &[
            "Condition::All(&[Condition::ControlCount(&Filter::ControlledByYou, 13), Condition::ControlCountAtMost(&Filter::ControlledByYou, 13)])",
        ],
    );
    refused(&line("Permanent.OppCtrl | PresentCompare$ EQ13"));
}

#[test]
fn renowned_is_asked_of_this_card_or_of_a_group() {
    let line = |valid: &str| {
        creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | IsPresent$ {valid} | Execute$ Gain\n{GAIN}"
        ))
    };
    says(
        &line("Card.Self+IsRenowned"),
        &["condition = Some(Condition::IsRenowned)"],
    );
    says(
        &line("Creature.YouCtrl+IsRenowned"),
        &["Condition::ControlCount(&CHECK1, 1)", "Filter::Renowned"],
    );
}

#[test]
fn the_alternative_cost_a_card_was_cast_for() {
    let enters = |keyword: &str, atom: &str, oracle: &str| {
        creature(&format!(
            "K:{keyword}:1 G\n\
             T:Mode$ ChangesZone | Origin$ Stack | Destination$ Battlefield | ValidCard$ Card.Self+{atom} | Execute$ Gain\n\
             {GAIN}\nOracle:{oracle}"
        ))
    };
    says(
        &enters(
            "Sneak",
            "sneaked",
            "When Ledger Keeper enters, if its sneak cost was paid, you gain 5 life.",
        ),
        &["Trigger::ETB, &[Effect::gain_life(5)], condition = Some(Condition::WasSneaked)"],
    );
    refused(&enters(
        "Sneak",
        "sneaked",
        "When Ledger Keeper enters, you gain 5 life.",
    ));
    says(
        &enters(
            "Prowl",
            "prowled",
            "When Ledger Keeper enters, if its prowl cost was paid, you gain 5 life.",
        ),
        &["Trigger::ETB, &[Effect::gain_life(5)], condition = Some(Condition::AltCostPaid)"],
    );
    says(
        &sorcery(
            "K:Prowl:1 G\n\
             A:SP$ GainLife | Defined$ You | LifeAmount$ 5 | ConditionPresent$ Card.prowled\n\
             Oracle:If this spell's prowl cost was paid, you gain 5 life.",
        ),
        &["Condition::AltCostPaid"],
    );

    let step = |present: &str| {
        creature(&format!(
            "K:Sneak:1 G\n\
             T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | Execute$ Paid\n\
             SVar:Paid:DB$ GainLife | Defined$ You | LifeAmount$ 5 | ConditionDefined$ {present}\n\
             Oracle:Whenever Ledger Keeper deals combat damage to a player, if its sneak cost was paid this turn, you gain 5 life."
        ))
    };
    says(
        &step("Self | ConditionPresent$ Card.ThisTurnEntered+sneaked | ConditionCompare$ EQ0"),
        &[
            "Condition::Not(&Condition::All(&[Condition::SourceMatches(&Filter::EnteredThisTurn), Condition::WasSneaked]))",
        ],
    );
    // Not this card but the one the damage was dealt by.
    refused(&step("TriggeredSource | ConditionPresent$ Card.sneaked"));
    // A permanent that left before its ability resolves has forgotten it.
    refused(&creature(
        "K:Prowl:1 G\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Paid\n\
         SVar:Paid:DB$ GainLife | Defined$ You | LifeAmount$ 5 | ConditionDefined$ TriggeredCard | ConditionPresent$ Card.prowled\n\
         Oracle:When Ledger Keeper enters, you gain 5 life if its prowl cost was paid.",
    ));
}

#[test]
fn a_copied_instant_or_sorcery_is_a_spell() {
    let line = |valid: &str| {
        creature(&format!(
            "A:AB$ CopySpellAbility | Cost$ 1 U | ValidTgts$ {valid} | MayChooseTarget$ True"
        ))
    };
    says(
        &line("Instant.YouCtrl,Sorcery.YouCtrl"),
        &["TargetSpec::Spell(&"],
    );
    refused(&line("Instant,Creature"));
}

/// A sorcery with one spell line and what it names.
fn sorcery(lines: &str) -> String {
    format!("Name:Even Reckoning\nManaCost:2 R\nTypes:Sorcery\n{lines}")
}

#[test]
fn one_search_finds_a_card_of_each_kind() {
    let line = |more: &str| {
        sorcery(&format!(
            "A:SP$ ChangeZone | Origin$ Library | ChangeType$ EACH Card.White & Card.Blue & Creature{more}"
        ))
    };
    says(
        &line(" | Destination$ Hand"),
        &[
            "Effect::SearchLibraryEach { filters: &[&",
            "find: &Find::HAND, optional: false",
        ],
    );
    says(
        &line(" | ChangeNum$ 1 | Destination$ Graveyard"),
        &["find: &Find::GRAVEYARD"],
    );
    // Two of each kind is another sentence.
    refused(&line(" | ChangeNum$ 2 | Destination$ Hand"));
    // A card of no kind has to be found, and this search may find none.
    refused(&sorcery(
        "A:SP$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ EACH Card & Card.Blue",
    ));
}

#[test]
fn any_other_target_is_not_the_first_one() {
    let line = |second: &str| {
        sorcery(&format!(
            "A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ 2 | SubAbility$ More\n\
             SVar:More:DB$ DealDamage | ValidTgts$ {second} | TargetUnique$ True | NumDmg$ 1"
        ))
    };
    says(
        &line("Any"),
        &[
            "TargetSpec::AnyTarget",
            "TargetConstraint::DistinctFromPriorTargetGroups",
        ],
    );
    // A player may well be the one the first damage was dealt to.
    refused(&line("Player"));
}

#[test]
fn a_creature_the_first_targets_player_controls() {
    let damage = |first: &str, second: &str| {
        format!(
            "ValidTgts$ {first} | NumDmg$ 1 | SubAbility$ More\n\
             SVar:More:DB$ DealDamage | ValidTgts$ {second} | NumDmg$ 1"
        )
    };
    let attacks = |first: &str, second: &str| {
        creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Hit\nSVar:Hit:DB$ DealDamage | {}",
            damage(first, second)
        ))
    };
    let either =
        "Creature.ControlledBy ParentTargetedController,Creature.ControlledBy ParentTarget";
    for second in ["Creature.ControlledBy TargetedOrController", either] {
        says(
            &attacks("Player,Planeswalker", second),
            &["TargetSpec::ObjectOfFirstTargetsPlayer(&"],
        );
        // Only the second target of a trigger is bound to the first one's.
        let damage = damage("Player,Planeswalker", second);
        refused(&sorcery(&format!("A:SP$ DealDamage | {damage}")));
        refused(&creature(&format!("A:AB$ DealDamage | Cost$ T | {damage}")));
    }
    // The controller of a planeswalker is not "that player".
    refused(&attacks(
        "Player,Planeswalker",
        "Creature.ControlledBy ParentTarget",
    ));
}

#[test]
fn damage_to_two_targets_in_one_sentence_is_one_event() {
    let line = |second: &str, amount: u8| {
        creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Hit\n\
             SVar:Hit:DB$ DealDamage | ValidTgts$ Any | NumDmg$ 2 | DamageMap$ True | SubAbility$ More\n\
             SVar:More:DB$ DealDamage | ValidTgts$ {second} | NumDmg$ {amount} | SubAbility$ All\n\
             SVar:All:DB$ DamageResolve"
        ))
    };
    for second in [
        "Any | TargetUnique$ True",
        "Creature.ControlledBy TargetedOrController",
    ] {
        let said = said(&line(second, 2));
        assert!(
            said.contains("DealDamageToBothTargetInstances { amount: Amount::Fixed(2) }")
                && !said.contains("Effect::DealDamage {"),
            "{said}"
        );
        // One effect has one amount: two amounts are two instructions side by
        // side, which a resolution deals together.
        says(
            &line(second, 1),
            &[
                "Effect::DealDamage { amount: Amount::Fixed(2)",
                "}, Effect::WithSecondTarget(&[Effect::DealDamage { amount: Amount::Fixed(1)",
            ],
        );
    }
}

#[test]
fn what_crewed_this_vehicle_this_turn() {
    let line = |who: &str, says: &str| {
        format!(
            "Name:Ledger Wagon\nManaCost:2\nTypes:Artifact Vehicle\nPT:2/2\nK:Crew:1\n\
             T:Mode$ Attacks | ValidCard$ {who} | Execute$ Grow\n\
             SVar:Grow:DB$ PutCounter | ValidTgts$ Creature.CrewedThisTurn | CounterType$ P1P1\n\
             Oracle:Whenever {says} attacks, put a +1/+1 counter on target creature that crewed it this turn.\\nCrew 1"
        )
    };
    says(
        &line("Card.Self", "Ledger Wagon"),
        &["Filter::TappedToPayForSourceThisTurn"],
    );
    // What crewed some other vehicle was not tapped for this one.
    refused(&line("Vehicle.YouCtrl", "a Vehicle you control"));
}

#[test]
fn another_creature_card_than_the_one_that_died() {
    let line = |mode: &str| {
        creature(&format!(
            "T:Mode$ {mode} | Execute$ Back\n\
             SVar:Back:DB$ ChangeZone | ValidTgts$ Creature.YouOwn+NotDefinedTriggeredCard | Origin$ Graveyard | Destination$ Hand"
        ))
    };
    says(
        &line(
            "ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature.YouCtrl",
        ),
        &["Filter::Not(&Filter::Reference)"],
    );
    refused(&line("Phase | Phase$ Upkeep | ValidPlayer$ You"));
}

#[test]
fn a_power_against_the_colours_spent() {
    let asked = |x: &str| {
        sorcery(&format!(
            "A:SP$ GainControl | ValidTgts$ Creature | ConditionCheckSVar$ X | ConditionSVarCompare$ EQ1\n\
             SVar:Y:{x}\nSVar:X:Targeted$Valid Creature.powerLEY\n\
             Oracle:Gain control of target creature if its power is less than or equal to the number."
        ))
    };
    says(
        &asked("Count$Converge"),
        &["Filter::PowerAtMostAmount(&Amount::ColorsOfManaSpentToCast)"],
    );
    refused(&asked("Count$TriggeredManaSpent"));
    // Nobody records the colours for what may be targeted.
    refused(&creature(
        "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Out\n\
         SVar:Out:DB$ ChangeZone | ValidTgts$ Permanent.OppCtrl+cmcLEX | Origin$ Battlefield | Destination$ Exile\n\
         SVar:X:Count$Converge",
    ));
    refused(&sorcery(
        "A:SP$ Destroy | ValidTgts$ Creature.powerLEX\nSVar:X:Count$Converge\n\
         Oracle:Destroy target creature with power less than or equal to the number.",
    ));
}

#[test]
fn a_grandeur_name_with_a_comma_is_one_name() {
    let line = |name: &str| {
        format!(
            "Name:Orrin, Ledger Keeper\nManaCost:2 G\nTypes:Legendary Creature Goblin\nPT:2/2\n\
             A:AB$ GainLife | Cost$ Discard<1/Card.named{name}> | Defined$ You | LifeAmount$ 5"
        )
    };
    says(
        &line("Orrin, Ledger Keeper"),
        &["Filter::Named(\"Orrin, Ledger Keeper\")"],
    );
    refused(&line("Orrin, Ledger Reader"));
}

#[test]
fn a_spell_cast_only_if_you_control_enough() {
    let line = |oracle: &str| {
        sorcery(&format!(
            "A:SP$ GainLife | Defined$ You | LifeAmount$ 4 | IsPresent$ Goblin.YouCtrl | PresentCompare$ GE2\n\
             Oracle:{oracle}"
        ))
    };
    says(
        &line("Cast this spell only if you control two or more Goblins.\\nYou gain 4 life."),
        &["condition = Some(Condition::"],
    );
    refused(&line(
        "If you control two or more Goblins, you gain 4 life.",
    ));
}

#[test]
fn an_alternative_cost_for_exactly_one_attacker() {
    let line = |compare: &str, printed: &str| {
        format!(
            "Name:Even Pit\nManaCost:2 W\nTypes:Instant Trap\n\
             S:Mode$ AlternativeCost | ValidSA$ Spell.Self | EffectZone$ All | Cost$ W | IsPresent$ Creature.attacking | PresentCompare$ {compare}\n\
             A:SP$ Destroy | ValidTgts$ Creature.attacking\n\
             Oracle:If {printed} is attacking, you may pay {{W}} rather than pay this spell's mana cost.\\nDestroy target attacking creature."
        )
    };
    says(
        &line("EQ1", "exactly one creature"),
        &[
            "Condition::AmountCompare {",
            "zone: ZoneSel::Battlefield",
            "op: AmountCmp::Equal, right: &Amount::Fixed(1)",
        ],
    );
    refused(&line("NE1", "exactly one creature"));
    refused(&line("EQ1", "a creature"));
}

#[test]
fn each_creature_the_chosen_player_controls() {
    let line = |target: &str| {
        sorcery(&format!(
            "A:SP$ DealDamage | ValidTgts$ {target} | NumDmg$ 3 | SubAbility$ All\n\
             SVar:All:DB$ DamageAll | NumDmg$ 1 | ValidCards$ Creature.TargetedPlayerCtrl"
        ))
    };
    says(
        &line("Player"),
        &[
            "Effect::DealDamageEach",
            "Filter::ControlledBy(PlayerRel::Chosen)",
        ],
    );
    refused(&line("Creature"));
    // One sentence is one damage event: the two stand side by side.
    says(
        &format!(
            "{} | SubAbility$ Both\nSVar:Both:DB$ DamageResolve",
            line("Player").trim_end()
        ),
        &["}, Effect::DealDamageEach"],
    );
    // The ban reaches creatures that arrive later, so the sweep beside it
    // does not make the card read.
    refused(&sorcery(
        "A:SP$ Effect | ValidTgts$ Player | StaticAbilities$ Ban | RememberObjects$ Targeted | SubAbility$ All\n\
         SVar:All:DB$ DamageAll | NumDmg$ 1 | ValidCards$ Creature.TargetedPlayerCtrl\n\
         SVar:Ban:Mode$ CantBlock | ValidCard$ Creature.RememberedPlayerCtrl",
    ));
}

#[test]
fn a_reflexive_trigger_keeps_the_damaged_player() {
    let line = |api: &str| {
        creature(&format!(
            "T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | Execute$ When\n\
             SVar:When:{api} | Execute$ Kill\n\
             SVar:Kill:DB$ Destroy | ValidTgts$ Creature.ControlledBy Spawner>TriggeredTarget"
        ))
    };
    says(
        &line("AB$ ImmediateTrigger | Cost$ Discard<1/Creature>"),
        &[
            "TargetSpec::ObjectOfEventPlayer(&",
            "remember: TriggerRemember::EventObject",
        ],
    );
    refused(&line(
        "DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You",
    ));
}

#[test]
fn an_arrival_under_your_control_this_turn() {
    let line = |oracle: &str| {
        creature(&format!(
            "S:Mode$ Continuous | Affected$ Card.Self | IsPresent$ Goblin.StrictlyOther+ThisTurnEntered+EnteredUnder You | AddKeyword$ First Strike\n\
             Oracle:{oracle}"
        ))
    };
    says(
        &line(
            "Ledger Keeper has first strike as long as another Goblin entered the battlefield under your control this turn.",
        ),
        &["Amount::EnteredThisTurn {", "exclude_source: true"],
    );
    refused(&line("Ledger Keeper has first strike."));
}

#[test]
fn a_condition_that_names_the_target_inside_its_filter() {
    let line = |atom: &str| {
        sorcery(&format!(
            "A:SP$ Tap | ValidTgts$ Creature | SubAbility$ More\n\
             SVar:More:DB$ GainLife | Defined$ You | LifeAmount$ 2 | ConditionPresent$ Creature.{atom}+attacking"
        ))
    };
    says(
        &line("targetedBy"),
        &["Condition::ObjectMatches", "Filter::ATTACKING_CREATURE"],
    );
    refused(&line("NotDefinedChosen"));
}

#[test]
fn a_sweep_of_the_mana_value_the_counters_say() {
    let line = |valid: &str| {
        format!(
            "Name:Tally Mill\nManaCost:2\nTypes:Artifact\n\
             A:AB$ DestroyAll | Cost$ 2 Sac<1/CARDNAME> | ValidCards$ {valid}\n\
             SVar:Y:Count$CardCounters.CHARGE"
        )
    };
    says(
        &line("Artifact.cmcEQY"),
        &["Effect::DestroyAllWithManaValue { filter: &Filter::ARTIFACT, value: "],
    );
    refused(&line("Land,Artifact.cmcEQY"));
}

#[test]
fn an_amount_of_this_turns_events() {
    let line = |amount: &str| sorcery(&format!("A:SP$ Draw | NumCards$ X\nSVar:X:{amount}"));
    says(
        &line("PlayerCountOpponents$HasPropertywasDealtCombatDamageThisTurn"),
        &["Amount::OpponentsDealtCombatDamageThisTurn"],
    );
    says(
        &line("Count$ThisTurnEntered_Battlefield_Card.tokenCreated+YouOwn"),
        &["Amount::TokensCreatedThisTurn {"],
    );
    refused(&line("PlayerCountOpponents$HasPropertyattackedThisTurn"));
    refused(&line("Count$ThisTurnEntered_Battlefield_Card.tokenCreated"));
}

#[test]
fn exactly_so_much_life() {
    let line = |compare: &str| {
        creature(&format!(
            "T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | LifeTotal$ You | LifeAmount$ {compare} | Execute$ Win\n\
             SVar:Win:DB$ WinsGame | Defined$ You"
        ))
    };
    says(
        &line("EQ3"),
        &[
            "Condition::AmountAtLeast(Amount::LifeTotal(PlayerRel::You), 3)",
            "Condition::LifeAtMost(3)",
        ],
    );
    refused(&line("NE3"));
}

#[test]
fn a_check_on_resolution_no_longer_knows_the_event_card() {
    let line = |target: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Goblin.YouCtrl | Execute$ Hit\n\
             SVar:Hit:DB$ DealDamage | {target} | NumDmg$ 3 | ConditionPresent$ Goblin.YouCtrl+!TriggeredCard | ConditionCompare$ GE5"
        ))
    };
    refused(&line("ValidTgts$ Any"));
    says(
        &line("ValidTgts$ Any").replace("+!TriggeredCard", ""),
        &["Effect::DealDamage"],
    );
}

#[test]
fn the_counters_among_all_players() {
    let line = |who: &str| {
        sorcery(&format!(
            "A:SP$ Draw | NumCards$ X\nSVar:X:{who}$Counters.RAD"
        ))
    };
    says(
        &line("PlayerCountPlayers"),
        &["Amount::PlayerCounters { player: PlayerRel::EachPlayer, kind: CounterKind::Rad }"],
    );
    refused(&line("PlayerCountOthers"));
}

#[test]
fn every_counter_the_dying_card_had() {
    let line = |valid: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ {valid} | Execute$ Cards\n\
             SVar:Cards:DB$ Draw | NumCards$ X\n\
             SVar:X:TriggeredCard$CardCounters.ALL"
        ))
    };
    says(&line("Card.Self"), &["Amount::TotalCountersOnSource"]);
    says(&line("Creature.YouCtrl"), &["Amount::EventCountersTotal"]);
}
