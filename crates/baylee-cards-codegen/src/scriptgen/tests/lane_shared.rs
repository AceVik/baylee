//! Counters distributed among permanents nobody targeted
//! (`scriptgen/lane_shared.rs`).

use super::{read, refused};

#[track_caller]
fn holds(script: &str, parts: &[&str]) {
    let card = read(script);
    let text = format!("{:?}", (&card.statics, &card.abilities));
    for part in parts {
        assert!(text.contains(part), "{part} in {text}");
    }
}

fn spell(choices: &str, numbers: &str, oracle: &str) -> String {
    format!(
        "Name:Test Share\nManaCost:3 G\nTypes:Sorcery\n\
         A:SP$ PutCounter | Choices$ {choices} | ChoiceTitle$ Choose some | CounterType$ P1P1 \
         | CounterNum$ 4 | DividedAsYouChoose$ 4 {numbers}\nOracle:{oracle}"
    )
}

#[test]
fn whom_the_card_names_decides_how_few_there_may_be() {
    // The scripts give another least number for the same sentence.
    for numbers in [
        "| ChoiceAmount$ 4 | MinChoiceAmount$ 0",
        "| ChoiceAmount$ 4 | MinChoiceAmount$ 1",
        "",
    ] {
        holds(
            &spell(
                "Creature.YouCtrl",
                numbers,
                "Distribute four +1/+1 counters among any number of creatures you control.",
            ),
            &[
                "Effect::DistributeCounters { among: Recipients::AnyNumberOf(&Filter::YOUR_CREATURE), \
                 kind: CounterKind::P1P1, amount: Amount::Fixed(4) }",
            ],
        );
        holds(
            &spell(
                "Creature.YouCtrl",
                numbers,
                "Distribute four +1/+1 counters among creatures you control.",
            ),
            &["Recipients::Of(&Filter::YOUR_CREATURE)"],
        );
    }
}

#[test]
fn a_distribution_the_card_does_not_say_is_refused() {
    let said = "Distribute four +1/+1 counters among any number of creatures you control.";
    let script = spell("Creature.YouCtrl", "", said);
    assert!(refused(&script.replace("CounterNum$ 4", "CounterNum$ 3")));
    assert!(refused(&script.replace(said, "Do something else.")));
    assert!(refused(&script.replace(
        said,
        "Distribute four +1/+1 counters among it and any number of creatures you control."
    )));
    assert!(refused(&script.replace(
        said,
        "Distribute four +1/+1 counters among a creature and any number of lands."
    )));
    assert!(refused(&script.replace(
        "Choices$ Creature.YouCtrl",
        "Choices$ Card.Self,Creature.YouCtrl"
    )));
}

#[test]
fn a_trigger_names_itself_beside_the_others() {
    holds(
        "Name:Test Hydra\nManaCost:X G\nTypes:Creature Hydra\nPT:1/1\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
         | Execute$ TrigShare | TriggerDescription$ When CARDNAME enters, share.\n\
         SVar:TrigShare:DB$ PutCounter | Choices$ Card.Self,Card.IsCommander | ChoiceAmount$ X \
         | MinChoiceAmount$ 1 | CounterType$ P1P1 | CounterNum$ X | DividedAsYouChoose$ X\n\
         SVar:X:Count$xPaid\n\
         Oracle:When Test Hydra enters, distribute X +1/+1 counters among it and any number of \
         commanders.",
        &["Recipients::ThisAndAnyNumberOf(&Filter::IsCommander)"],
    );
}

#[test]
fn the_counters_of_a_creature_that_died_are_the_ones_it_had() {
    let script = "Name:Test Heir\nManaCost:X G\nTypes:Creature Hydra\nPT:0/0\n\
         T:Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Battlefield \
         | Destination$ Graveyard | Execute$ TrigShare | OptionalDecider$ TriggeredCardController \
         | TriggerDescription$ When CARDNAME dies, you may share.\n\
         SVar:TrigShare:DB$ PutCounter | Choices$ Creature.YouCtrl | CounterType$ P1P1 \
         | CounterNum$ Y | ChoiceAmount$ Y | MinChoiceAmount$ 1 | DividedAsYouChoose$ Y\n\
         SVar:Y:TriggeredCard$CardCounters.P1P1\n\
         Oracle:When Test Heir dies, you may distribute a number of +1/+1 counters equal to the \
         number of +1/+1 counters on Test Heir among any number of creatures you control.";
    holds(
        script,
        &[
            "Effect::MayDo",
            "amount: Amount::CountersOnSource(CounterKind::P1P1)",
        ],
    );
    // Another creature's counters are not this one's.
    assert!(refused(&script.replace(
        "ValidCard$ Card.Self",
        "ValidCard$ Creature.Other+YouCtrl"
    )));
}

#[test]
fn a_target_named_for_the_distribution_is_a_second_one() {
    holds(
        "Name:Test Return\nManaCost:1 W\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield \
         | ValidTgts$ Permanent.YouCtrl | SubAbility$ DBWho\n\
         SVar:DBWho:DB$ TargetOnly | ValidTgts$ Player | SubAbility$ DBShare\n\
         SVar:DBShare:DB$ PutCounter | Choices$ Creature.TargetedPlayerCtrl,Artifact.TargetedPlayerCtrl \
         | ChoiceAmount$ 4 | MinChoiceAmount$ 1 | CounterType$ P1P1 | CounterNum$ 4 \
         | DividedAsYouChoose$ 4\n\
         Oracle:Return target permanent card from your graveyard to the battlefield, then \
         distribute four +1/+1 counters among any number of creatures and/or Vehicles target \
         player controls.",
        &[
            "Effect::WithSecondTarget(&[Effect::DistributeCounters { among: \
             Recipients::AnyNumberOf(",
            "Filter::ControlledBy(PlayerRel::Chosen)",
            "TargetSpec::AnyPlayer",
        ],
    );
}

/// "You may distribute five +1/+1 counters among any number of target
/// creatures": the shares are announced with the targets, the consent comes
/// as the ability resolves (CR 601.2d, 603.3d, 603.5).
#[test]
fn a_division_behind_a_consent_is_announced_all_the_same() {
    holds(
        "Name:Test Star\nManaCost:3 G\nTypes:Creature Dragon\nPT:5/5\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard \
         | ValidCard$ Card.Self | Execute$ TrigShare | OptionalDecider$ TriggeredCardController \
         | TriggerDescription$ When CARDNAME dies, you may share.\n\
         SVar:TrigShare:DB$ PutCounter | ValidTgts$ Creature | CounterType$ P1P1 | CounterNum$ 5 \
         | TargetMin$ 0 | TargetMax$ 5 | DividedAsYouChoose$ 5\n\
         Oracle:When Test Star dies, you may distribute five +1/+1 counters among any number of \
         target creatures.",
        &["Effect::MayDo", "Effect::PutCountersDivided"],
    );
}
