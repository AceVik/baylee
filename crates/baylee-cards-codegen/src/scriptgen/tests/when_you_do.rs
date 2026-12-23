//! "When you do" after a token or a counter, on small invented scripts.
use super::{read, read_with_tokens, refused, refused_with_tokens};

/// Two Wizards, then one trigger for the two of them.
const TWO_TOKENS: &str = "Name:Twin Lessons\nManaCost:3 U\nTypes:Sorcery\n\
    A:SP$ Token | TokenAmount$ 2 | TokenScript$ u_1_1_wizard_flying | RememberOriginalTokens$ True | SubAbility$ Then\n\
    SVar:Then:DB$ ImmediateTrigger | TriggerAmount$ Remembered$Amount/DivideEvenlyDown.2 | Execute$ Burn | SubAbility$ Forget | TriggerDescription$ When you do, burn.\n\
    SVar:Burn:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 2\n\
    SVar:Forget:DB$ Cleanup | ClearRemembered$ True";

/// One counter on the source, then one trigger.
const ONE_COUNTER: &str = "Name:Slow Engine\nManaCost:3\nTypes:Artifact\n\
    A:AB$ PutCounter | Cost$ T | Defined$ Self | CounterType$ CHARGE | CounterNum$ 1 | RememberAmount$ True | SubAbility$ Then\n\
    SVar:Then:DB$ ImmediateTrigger | TriggerAmount$ Count$RememberedNumber | Execute$ Burn | SubAbility$ Forget | TriggerDescription$ When you do, burn.\n\
    SVar:Burn:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 2\n\
    SVar:Forget:DB$ Cleanup | ClearRemembered$ True";

#[test]
fn tokens_made_by_one_instruction_arm_one_trigger() {
    let card = read_with_tokens(TWO_TOKENS);
    let line = &card.abilities[0];
    assert!(line.contains("Effect::CreateToken"), "{line}");
    assert!(
        line.contains(
            "Effect::ReflexiveTrigger { when: ReflexiveWhen::Always, once: true, \
             condition: None, targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))), \
             remember: TriggerRemember::EachCreatedToken, effects: &[Effect::DealDamage"
        ),
        "no token, no trigger, so the tokens are remembered though unread: {line}"
    );
    // "Whenever" is one trigger for each token, and so is a number that does
    // not divide by what the line makes, or does not divide at all.
    for (from, to) in [
        ("When you do", "Whenever you create a token this way"),
        ("DivideEvenlyDown.2", "DivideEvenlyDown.3"),
        ("/DivideEvenlyDown.2", ""),
        ("TokenAmount$ 2", "TokenAmount$ X"),
        ("Remembered$Amount/", "Remembered$CardPower/"),
        // "When you do" is about the tokens *you* created,
        (
            "TokenAmount$ 2",
            "TokenAmount$ 2 | TokenOwner$ Player.Opponent",
        ),
        // and about the ones of this instruction.
        (
            "A:SP$ Token | TokenAmount$ 2",
            "A:SP$ Token | TokenScript$ r_1_1_goblin | SubAbility$ Again\nSVar:Again:DB$ Token | TokenAmount$ 2",
        ),
    ] {
        assert!(TWO_TOKENS.contains(from));
        let other = TWO_TOKENS.replace(from, to) + "\nSVar:X:Count$Valid Creature.YouCtrl";
        assert!(refused_with_tokens(&other), "{from} -> {to}");
    }
}

#[test]
fn that_token_is_the_one_the_line_made() {
    let source = "Name:Armed Pupil\nManaCost:2 U\nTypes:Creature Wizard\nPT:1/1\n\
        T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Make\n\
        SVar:Make:DB$ Token | TokenScript$ u_1_1_wizard_flying | RememberOriginalTokens$ True | SubAbility$ Then\n\
        SVar:Then:DB$ ImmediateTrigger | TriggerAmount$ Remembered$Amount | RememberObjects$ Remembered | RememberEach$ True | Execute$ Grow | SubAbility$ Forget | TriggerDescription$ When you do, it grows.\n\
        SVar:Grow:DB$ PutCounter | Defined$ DelayTriggerRememberedLKI | CounterType$ P1P1 | CounterNum$ 1\n\
        SVar:Forget:DB$ Cleanup | ClearRemembered$ True";
    let line = &read_with_tokens(source).abilities[0];
    assert!(
        line.contains("remember: TriggerRemember::EachCreatedToken"),
        "{line}"
    );
    // One trigger holds one token, so "those tokens" is another sentence.
    let two = source
        .replace("DB$ Token |", "DB$ Token | TokenAmount$ 2 |")
        .replace(
            "Remembered$Amount |",
            "Remembered$Amount/DivideEvenlyDown.2 |",
        );
    assert!(refused_with_tokens(&two));
    assert!(refused_with_tokens(
        &source.replace("RememberObjects$ Remembered | ", "")
    ));
}

#[test]
fn a_trigger_after_a_counter_waits_for_the_counter() {
    let line = &read(ONE_COUNTER).abilities[0];
    let (put, then) = line.split_once("then: &[").expect("two halves");
    assert!(
        put.contains("Effect::CaptureAffected { first: &[Effect::")
            && put.contains("CounterKind::Charge"),
        "{line}"
    );
    assert!(
        then.starts_with(
            "Effect::IfCondition { condition: Condition::AmountCompare { \
             left: &Amount::RememberedCount, op: AmountCmp::AtLeast, right: &Amount::Fixed(1) }, \
             then: &[Effect::ReflexiveTrigger { when: ReflexiveWhen::Always, once: true, "
        ),
        "a source that left takes no counter and arms nothing: {line}"
    );
    // The words say one trigger for the instruction, however many counters it
    // puts (`values_when_you_do`).
    for (from, to) in [
        ("CounterNum$ 1", "CounterNum$ 2"),
        ("CounterNum$ 1", "CounterNum$ X"),
        ("Defined$ Self", "Defined$ Valid Artifact.YouCtrl"),
    ] {
        assert!(ONE_COUNTER.contains(from));
        let other = ONE_COUNTER.replace(from, to) + "\nSVar:X:Count$Valid Creature.YouCtrl";
        let line = &read(&other).abilities[0];
        assert!(
            line.contains(
                "when: ReflexiveWhen::ThisWay(ThisWay::CountersPut(CounterKind::Charge)), once: true"
            ),
            "{from} -> {to}: {line}"
        );
    }
    // "Whenever" says one for each.
    assert!(refused(
        &ONE_COUNTER.replace("When you do", "Whenever you put a counter this way")
    ));
    // Two counters and one trigger for the pair is the same sentence again.
    let pair = ONE_COUNTER
        .replace("CounterNum$ 1", "CounterNum$ 2")
        .replace("RememberedNumber", "RememberedNumber/DivideEvenlyDown.2");
    assert!(read(&pair).abilities[0].contains("once: true"));
}
