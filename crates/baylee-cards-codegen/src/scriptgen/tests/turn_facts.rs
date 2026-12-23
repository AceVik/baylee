//! Step triggers that ask what was done this turn, who controls the most or
//! none of something, or for a prime number
//! ([`super::super::lane_triggers`]).

use super::read;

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

/// A creature that pays out at a step where `N` compares as `compare` says.
fn asks(whose: &str, compare: &str, svars: &[&str]) -> String {
    format!(
        "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ {whose} | CheckSVar$ N{compare} | \
         TriggerZones$ Battlefield | Execute$ Do\n\
         SVar:Do:DB$ GainLife | Defined$ You | LifeAmount$ 5\nSVar:{}",
        svars.join("\nSVar:")
    )
}

#[test]
fn damage_dealt_this_turn_names_its_sources_and_what_was_dealt_it() {
    let damage = |compare: &str, what: &str| {
        asks(
            "You",
            compare,
            &[&format!("N:Count$NumDamageThisTurn {what}")],
        )
    };
    says(
        &damage(
            " | SVarCompare$ GE2",
            "Card.YouCtrl,Emblem.YouCtrl Player,Permanent",
        ),
        &[
            "Condition::DamageDealtThisTurn { by: &",
            "to: DealtTo::Anything, combat: None, sources: 2, each: 1 }",
        ],
    );
    says(
        &damage("", "Card.Self Creature.Other"),
        &[
            "Condition::DamageDealtThisTurn { by: &Filter::This, to: DealtTo::Permanent(&",
            "sources: 1, each: 1 }",
        ],
    );
    // None at all is another question, and who controls what was dealt the
    // damage is not known any more.
    refused(&damage(" | SVarCompare$ EQ0", "Card.Self Creature.Other"));
    refused(&damage("", "Card.Self Creature.OppCtrl"));
}

/// The two that are written as a flag of the trigger.
#[test]
fn one_source_s_damage_and_permanents_that_left_are_flags() {
    let line = |flag: &str| {
        format!(
            "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
             T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | {flag} | \
             TriggerZones$ Battlefield | Execute$ Do\nSVar:Do:DB$ GainLife | LifeAmount$ 5"
        )
    };
    says(
        &line("CheckDefinedPlayer$ You.damageDoneSingleSource GE5"),
        &[
            "Condition::DamageDealtThisTurn { by: &Filter::ControlledByYou, \
             to: DealtTo::Anything, combat: None, sources: 1, each: 5 }",
        ],
    );
    says(
        &line("Revolt$ None"),
        &[
            "Condition::Not(&Condition::AmountAtLeast(Amount::LeftZoneThisTurn {",
            "owner_or_ctrl: PlayerRel::EachPlayer }, 1))",
        ],
    );
    refused(&line("CheckDefinedPlayer$ You.damageDoneSingleSource LE5"));
}

#[test]
fn a_player_dealt_combat_damage_by_a_kind_of_creature() {
    let by = |what: &str| {
        asks(
            "You",
            "",
            &[&format!(
                "N:PlayerCountDefinedRegistered$HasPropertywasDealtCombatDamageThisTurnBy {what}"
            )],
        )
    };
    says(
        &by("Goblin GE1"),
        &["to: DealtTo::Player(PlayerRel::EachPlayer), combat: Some(true), sources: 1, each: 1 }"],
    );
    refused(&by("Goblin GE2"));
}

#[test]
fn the_active_player_who_controls_the_most() {
    let most = |compare: &str, counted: &str, others: &str| {
        asks(
            "Player",
            &format!(" | SVarCompare$ {compare}"),
            &[
                &format!("N:Count$Valid {counted}.ControlledBy TriggeredPlayer"),
                &format!("Most:PlayerCountDefinedNonTriggeredPlayer$HighestValid {others}"),
            ],
        )
    };
    says(
        &most("GTMost", "Land", "Land.YouCtrl"),
        &["Condition::ControlsMoreThanEachOther { who: PlayerRel::ActivePlayer, filter: &"],
    );
    refused(&most("GEMost", "Land", "Land.YouCtrl"));
    refused(&most("GTMost", "Land", "Creature.YouCtrl"));
}

#[test]
fn a_player_who_controls_none() {
    let none = |compare: &str| {
        asks(
            "You",
            &format!(" | SVarCompare$ {compare}"),
            &["N:PlayerCountPlayers$LowestValid Creature.YouCtrl"],
        )
    };
    says(
        &none("EQ0"),
        &["Condition::APlayerControlsAtMost(&", ", 0)"],
    );
    says(
        &none("LT3"),
        &["Condition::APlayerControlsAtMost(&", ", 2)"],
    );
    refused(&none("GE1"));
}

#[test]
fn a_prime_number_and_something_else() {
    let prime = |parts: &str| {
        asks(
            "You",
            "",
            &[
                &format!("N:Count$IsPrime {parts}"),
                "Lands:Count$Valid Land.YouCtrl+!IsRemembered",
                "Gained:Count$LifeYouGainedThisTurn",
            ],
        )
    };
    says(
        &prime("Lands.Gained.0"),
        &[
            "Condition::All(&[Condition::AmountIsPrime(Amount::",
            "LifeGainedThisTurn",
        ],
    );
    refused(&prime("Lands.Gained.1"));
}

#[test]
fn a_card_played_from_somewhere_else_is_a_land_or_a_spell() {
    let played = |compare: &str, spells: &str, lands: &str| {
        asks(
            "You",
            compare,
            &[
                &format!("N:Count$ThisTurnCast_Card.YouCtrl+{spells}/Plus.Fields"),
                &format!("Fields:PlayerCountPropertyYou$LandsPlayed Card.{lands}"),
            ],
        )
    };
    says(
        &played(
            "",
            "!wasCastFromYourHand",
            "!inRealZoneHand,Card.YouDontOwn",
        ),
        &["Some(Condition::PlayedThisTurnFrom(PlayedFrom::AnywhereButYourHand))"],
    );
    says(
        &played(" | SVarCompare$ EQ0", "wasCastFromExile", "inRealZoneExile"),
        &["Some(Condition::Not(&Condition::PlayedThisTurnFrom(PlayedFrom::Exile)))"],
    );
    refused(&played(
        "",
        "wasCastFromExile",
        "!inRealZoneHand,Card.YouDontOwn",
    ));
    refused(&played(
        " | SVarCompare$ GE2",
        "wasCastFromExile",
        "inRealZoneExile",
    ));
}

#[test]
fn as_many_as_the_dilemmas_faced_this_turn() {
    let script = "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
                  T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | \
                  TriggerZones$ Battlefield | Execute$ Do\n\
                  SVar:Do:DB$ GainLife | Defined$ You | LifeAmount$ N\n\
                  SVar:N:Count$YouFaceDilemmaThisTurn";
    says(
        script,
        &["amount: Amount::DilemmasFacedThisTurn(PlayerRel::You)"],
    );
}

#[test]
fn a_trigger_about_a_card_asks_of_that_card() {
    let watcher = |line: &str, count: &str| {
        format!(
            "Name:Test Ledger\nManaCost:2\nTypes:Creature Goblin\nPT:2/2\n\
             T:Mode$ ChangesZone | {line} | Execute$ Hail\n\
             SVar:Hail:DB$ GainLife | Defined$ You | LifeAmount$ 5\n\
             SVar:N:{count}"
        )
    };
    let dies = "Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self";
    let land = "Origin$ Any | Destination$ Battlefield | ValidCard$ Land.OppCtrl | \
                TriggerZones$ Battlefield";
    let entered = "Count$ThisTurnEntered_Battlefield_Land.ControlledBy CardController";
    says(
        &watcher(
            &format!("{dies} | CheckOnTriggeredCard$ N GE4"),
            "Count$TotalDamageReceivedThisTurn",
        ),
        &[
            "Trigger::Dies(&Filter::This)",
            "Condition::ObjectMatches { what: &TargetSpec::EventObject, \
             filter: &Filter::DealtDamageThisTurnAtLeast(4) }",
        ],
    );
    says(
        &watcher(&format!("{land} | CheckOnTriggeredCard$ N GT1"), entered),
        &[
            "Filter::ControllerHadEnterThisTurn { filter: &",
            "at_least: 2 }",
        ],
    );
    refused(&watcher(
        &format!("{dies} | CheckOnTriggeredCard$ N EQ4"),
        "Count$TotalDamageReceivedThisTurn",
    ));
    refused(&watcher(
        &format!("{land} | CheckOnTriggeredCard$ N GE4"),
        "Count$TotalDamageReceivedThisTurn",
    ));
}

#[test]
fn entering_with_greater_stats_or_for_three_mana_of_a_color() {
    let enters = |line: &str| {
        format!(
            "Name:Test Rookie\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
             T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | {line} | \
             Execute$ Hail\n\
             SVar:Hail:DB$ GainLife | Defined$ You | LifeAmount$ 5"
        )
    };
    says(
        &enters(
            "ValidCard$ Creature.YouCtrl+Other | Condition$ Evolve | TriggerZones$ Battlefield",
        ),
        &["condition = Some(Condition::EvolveFromEvent)"],
    );
    says(
        &enters("ValidCard$ Card.Self | Adamant$ Any"),
        &["Amount::ManaColorSpentToCast(ManaColor::Green), 3)"],
    );
    refused(&enters(
        "ValidCard$ Creature.YouCtrl+Other | Adamant$ Any | TriggerZones$ Battlefield",
    ));
}

#[test]
fn deeds_of_the_turn_are_counted() {
    for (count, amount) in [
        (
            "Count$LastTurnEntered_Battlefield_Creature.YouCtrl+Other",
            "Amount::TurnDeeds(TurnDeed::OtherCreatureEnteredLastTurn)",
        ),
        (
            "Count$LifeYourTeamGainedThisTurn",
            "Amount::TeamLifeGainedThisTurn",
        ),
        (
            "Count$NumDamageThisTurn Card Creature.OppCtrl+wasDealtExcessDamageThisTurn,\
             Planeswalker.OppCtrl+wasDealtExcessDamageThisTurn",
            "Amount::TurnDeeds(TurnDeed::OpponentsPermanentDealtExcess)",
        ),
        (
            "Count$RegeneratedThisTurn",
            "Amount::TurnDeeds(TurnDeed::ItRegenerated)",
        ),
    ] {
        says(
            &asks("Player", "", &[&format!("N:{count}")]),
            &[&format!(
                "Condition::AmountCompare {{ left: &{amount}, op: AmountCmp::AtLeast, \
                 right: &Amount::Fixed(1) }}"
            )],
        );
    }
    refused(&asks(
        "Player",
        "",
        &["N:Count$LastTurnEntered_Battlefield_Creature.OppCtrl"],
    ));
}

#[test]
fn a_spell_may_have_been_cast_without_colored_mana() {
    let hears = |extra: &str| {
        format!(
            "Name:Dull Glass\nManaCost:2\nTypes:Artifact\n\
             T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ Player | {extra} | \
             TriggerZones$ Battlefield | Execute$ Do\n\
             SVar:Do:DB$ GainLife | Defined$ You | LifeAmount$ 5"
        )
    };
    says(
        &hears("NoColoredMana$ True"),
        &["Filter::Not(&Filter::ManaFromSpentAtLeast(SpentManaSource::Colored, 1))"],
    );
    refused(&hears("NoColoredMana$ False"));
}
