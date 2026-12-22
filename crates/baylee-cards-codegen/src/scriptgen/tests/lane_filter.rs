//! Wordings of filters, targets and conditions ([`super::super::lane_filter`]).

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
fn renowned_is_asked_of_this_card() {
    let line = |valid: &str| {
        creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | IsPresent$ {valid} | Execute$ Gain\n{GAIN}"
        ))
    };
    says(
        &line("Card.Self+IsRenowned"),
        &["condition = Some(Condition::IsRenowned)"],
    );
    refused(&line("Creature.YouCtrl+IsRenowned"));
}

#[test]
fn the_alternative_cost_a_card_was_cast_for() {
    let enters = |oracle: &str| {
        creature(&format!(
            "K:Prowl:1 G\n\
             T:Mode$ ChangesZone | Origin$ Stack | Destination$ Battlefield | ValidCard$ Card.Self+prowled | Execute$ Gain\n\
             {GAIN}\nOracle:{oracle}"
        ))
    };
    says(
        &enters("When Ledger Keeper enters, if its prowl cost was paid, you gain 5 life."),
        &[
            "Trigger::ETB, &[Effect::gain_life(5)], condition = Some(Condition::AltCostPaid)",
        ],
    );
    refused(&enters("When Ledger Keeper enters, you gain 5 life."));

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
