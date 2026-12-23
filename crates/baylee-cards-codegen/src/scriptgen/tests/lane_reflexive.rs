//! "When you do" that keeps a number or looks at an earlier step
//! ([`super::super::lane_reflexive`]).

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

/// A creature that does the first of `steps` as it enters.
fn enters(steps: &[&str]) -> String {
    format!(
        "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | \
         Execute$ Do\nSVar:{}",
        steps.join("\nSVar:")
    )
}

#[test]
fn a_price_paid_any_number_of_times_and_that_many() {
    let pays = |more: &str| {
        enters(&[
            &format!(
                "Do:AB$ ImmediateTrigger | Cost$ Mana<1 W\\Times> | Announce$ Times{more} | \
                 RememberSVarAmount$ Times | Execute$ Mark"
            ),
            "Mark:DB$ PutCounter | CounterType$ P1P1 | CounterNum$ N | SubAbility$ Hail",
            "Hail:DB$ GainLife | Defined$ You | LifeAmount$ SVar$N/Twice",
            "N:Count$TriggerRememberAmount",
        ])
    };
    says(
        &pays(" | ConditionCheckSVar$ Times"),
        &[
            "Effect::PayAnyNumberOfTimes { cost: mana!(\"{1}{W}\"), most: None, then: \
             &[Effect::ReflexiveTrigger { when: \
             ReflexiveWhen::Number(Amount::ResolutionChosenNumber), once: true",
            "amount: Amount::EventAmount",
        ],
    );
    says(
        &pays(" | AnnounceMax$ 3 | ConditionCheckSVar$ Times"),
        &["most: Some(3)"],
    );
    // A trigger that also fires for nought, and one that counts something
    // else, are not these words.
    refused(&pays(""));
    refused(&pays(" | ConditionCheckSVar$ Other"));
}

#[test]
fn the_result_of_a_roll_is_kept() {
    says(
        &enters(&[
            "Do:DB$ RollDice | ResultSVar$ Rolled | Sides$ 20 | SubAbility$ When",
            "When:DB$ ImmediateTrigger | Execute$ Mark | RememberSVarAmount$ Rolled",
            "Mark:DB$ PutCounter | ValidTgts$ Creature | CounterType$ P1P1 | CounterNum$ N",
            "N:Count$TriggerRememberAmount",
        ]),
        &[
            "ReflexiveWhen::Number(Amount::LastDieRoll)",
            "Amount::EventAmount",
        ],
    );
}

#[test]
fn a_when_you_do_looks_past_a_draw_at_the_card_discarded() {
    let discards = |compare: &str, more: &str| {
        enters(&[
            &format!(
                "Do:DB$ Discard | Defined$ You | Mode$ TgtChoose | NumCards$ 1{more} | \
                 RememberDiscarded$ True | SubAbility$ Draw"
            ),
            "Draw:DB$ Draw | NumCards$ 1 | SubAbility$ When",
            &format!(
                "When:DB$ ImmediateTrigger | ConditionDefined$ Remembered | \
                 ConditionPresent$ Card.nonLand{compare} | RememberObjects$ Remembered | \
                 Execute$ Burn | SubAbility$ Forget"
            ),
            "Burn:DB$ DealDamage | ValidTgts$ Any | NumDmg$ N",
            "Forget:DB$ Cleanup | ClearRemembered$ True",
            "N:TriggerRemembered$CardManaCost",
        ])
    };
    for compare in ["", " | ConditionCompare$ GE1", " | ConditionCompare$ EQ1"] {
        says(
            &discards(compare, ""),
            &[
                "ReflexiveWhen::ThisWay(ThisWay::DiscardedMatching(&",
                "Effect::DealDamage { amount: Amount::EventManaValue",
            ],
        );
    }
    refused(&discards(" | ConditionCompare$ GE2", ""));
}

#[test]
fn excess_damage_of_a_spell_is_kept() {
    says(
        "Name:Ledger Fire\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 7 | ExcessSVar$ Over | \
         SubAbility$ When\n\
         SVar:When:DB$ ImmediateTrigger | ConditionCheckSVar$ Over | \
         RememberSVarAmount$ Over | Execute$ Hail\n\
         SVar:Hail:DB$ GainLife | Defined$ You | LifeAmount$ N\n\
         SVar:N:Count$TriggerRememberAmount",
        &["ReflexiveWhen::Number(Amount::ThisWay(ThisWay::ExcessDamage))"],
    );
}

#[test]
fn a_reflexive_trigger_with_modes_stands_after_the_one_that_makes_it() {
    let script = |step: &str, more: &str| {
        format!(
            "Name:Test Tinkerer\nManaCost:1 R\nTypes:Creature Human\nPT:2/2\n\
             T:Mode$ Taps | ValidCard$ Card.Self | Execute$ Pay\n\
             SVar:Pay:{step} | Execute$ Modes\n\
             SVar:Modes:DB$ Charm | Choices$ Life,Burn{more}\n\
             SVar:Life:DB$ GainLife | LifeAmount$ 3\n\
             SVar:Burn:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 2"
        )
    };
    let read = read(&script("AB$ ImmediateTrigger | Cost$ 1", ""));
    assert_eq!(read.abilities.len(), 2, "{:?}", read.abilities);
    assert!(
        read.abilities[0].contains("Effect::ReflexiveAbility { when: ReflexiveWhen::Always"),
        "{}",
        read.abilities[0]
    );
    assert!(
        read.abilities[1].starts_with("modal_triggered!(Trigger::WhenYouDo, &[")
            && !read.abilities[1].contains("choose"),
        "{}",
        read.abilities[1]
    );
    let up_to = script(
        "AB$ ImmediateTrigger | Cost$ Mana<G\\NumTimes> | Announce$ NumTimes | AnnounceMax$ 3 | \
         ConditionCheckSVar$ NumTimes | RememberSVarAmount$ NumTimes",
        " | MinCharmNum$ 0 | CharmNum$ Count$TriggerRememberAmount",
    );
    let read = super::read(&up_to);
    assert!(
        read.abilities[0].contains("most: Some(3), then: &[Effect::ReflexiveAbility {")
            && read.abilities[1].contains("choose = &TriggerModes::up_to(Amount::EventAmount)"),
        "{:?}",
        read.abilities
    );
    // A spell has no list of its own abilities on the stack to keep it in.
    refused(
        "Name:Test Rite\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ Draw | SubAbility$ Do\n\
         SVar:Do:DB$ ImmediateTrigger | Execute$ Modes\n\
         SVar:Modes:DB$ Charm | Choices$ Life,Card\n\
         SVar:Life:DB$ GainLife | LifeAmount$ 3\n\
         SVar:Card:DB$ Draw",
    );
}

#[test]
fn a_price_paid_again_and_again_is_offered_without_another_question() {
    let script = |decider: &str| {
        format!(
            "Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n\
             T:Mode$ Taps | ValidCard$ Card.Self{decider} | Execute$ Do\n\
             SVar:Do:AB$ ImmediateTrigger | Cost$ Mana<1\\Times> | Announce$ Times \
             | AnnounceMax$ 3 | ConditionCheckSVar$ Times | RememberSVarAmount$ Times \
             | Execute$ Heal\n\
             SVar:Heal:DB$ GainLife | Defined$ You | LifeAmount$ 2"
        )
    };
    for decider in ["", " | OptionalDecider$ You"] {
        let said = said(&script(decider));
        assert!(said.contains(", &[Effect::PayAnyNumberOfTimes {"), "{said}");
    }
}

/// A script that leaves open what the card does not.
#[test]
fn a_discard_the_card_does_not_leave_open_is_refused() {
    let script = |printed: &str| {
        format!(
            "{}\nOracle:When this enters, draw a card, then {printed} a card. When you discard a \
             creature card this way, you gain 2 life.",
            enters(&[
                "Do:DB$ Draw | NumCards$ 1 | SubAbility$ Drop",
                "Drop:DB$ Discard | Defined$ You | Mode$ TgtChoose | Optional$ True | NumCards$ 1 \
                 | RememberDiscarded$ True | SubAbility$ Then",
                "Then:DB$ ImmediateTrigger | ConditionDefined$ Remembered \
                 | ConditionPresent$ Creature | ConditionCompare$ EQ1 | Execute$ Heal \
                 | SubAbility$ Done",
                "Heal:DB$ GainLife | Defined$ You | LifeAmount$ 2",
                "Done:DB$ Cleanup | ClearRemembered$ True",
            ])
        )
    };
    says(
        &script("you may discard"),
        &["Effect::MayDo", "Effect::ReflexiveTrigger"],
    );
    refused(&script("discard"));
}
