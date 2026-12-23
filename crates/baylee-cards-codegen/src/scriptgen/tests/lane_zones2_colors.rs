//! Invented scripts for spells and permanents that take a chosen color.
use super::*;

fn tinter(line: &str, oracle: &str) -> String {
    format!(
        "Name:Tinter\nManaCost:1 U\nTypes:Creature Wizard\nPT:1/1\nA:AB$ ChooseColor | Cost$ T | Defined$ You | SubAbility$ Paint\nSVar:Paint:DB$ Animate | {line} | Colors$ ChosenColor | OverwriteColors$ True\nOracle:{oracle}"
    )
}

#[test]
fn a_spell_takes_a_chosen_color() {
    let either = tinter(
        "ValidTgts$ Card | TgtZone$ Stack,Battlefield",
        "{T}: Target spell or permanent becomes the color of your choice until end of turn.",
    );
    let card = read(&either);
    assert!(card.abilities[0].contains("TargetSpec::StackOrBattlefield(&Filter::Any)"));
    assert!(card.abilities[0].contains(
        "Effect::ChooseColors { subject: ColorSubject::Target, max: 1, duration: Duration::UntilEndOfTurn }"
    ));
    let spell = tinter(
        "ValidTgts$ Instant | TgtZone$ Stack | Duration$ Permanent",
        "{T}: Target instant spell becomes the color of your choice.",
    );
    let card = read(&spell);
    let text = format!("{}\n{}", card.statics, card.abilities[0]);
    assert!(text.contains("TargetSpec::Spell(&"), "{text}");
    assert!(text.contains("duration: Duration::Indefinitely"), "{text}");
    for (from, to) in [
        ("TgtZone$ Stack,Battlefield", "TgtZone$ Stack,Graveyard"),
        ("spell or permanent", "permanent"),
    ] {
        assert!(refused(&either.replace(from, to)), "{from} -> {to} reads");
    }
}

#[test]
fn exiled_cards_of_the_chosen_color_are_counted() {
    let script = "Name:Oracle\nManaCost:3 U\nTypes:Creature Wizard\nPT:3/3\nA:AB$ ChooseColor | Cost$ X U | Defined$ You | SubAbility$ Away\nSVar:Away:DB$ Dig | ValidTgts$ Opponent | DigNum$ X | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ Gain\nSVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ Y | SubAbility$ Forget\nSVar:Forget:DB$ Cleanup | ClearRemembered$ True\nSVar:X:Count$xPaid\nSVar:Y:Remembered$Valid Card.ChosenColor\nOracle:{X}{U}: Choose a color. Target opponent exiles the top X cards of their library. You gain 1 life for each card of the chosen color exiled this way.";
    let got = read(script).abilities[0].clone();
    let color = got.find("Effect::ChooseColor").expect("the color");
    let exile = got.find("Effect::ExileTop").expect("the exile");
    assert!(color < exile, "the color comes first: {got}");
    assert!(got.contains("Amount::RememberedMatching(&"), "{got}");
    assert!(refused(
        &script.replace("DestinationZone$ Exile", "DestinationZone$ Hand")
    ));
}
