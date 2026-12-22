//! A number of targets that is a count (`TargetReq::counted`): which bounds
//! are read, and which are refused because nothing knows them when the
//! targets are chosen.

use super::*;

/// The one ability of an enchantment that taps `bounds` creatures for {2}.
fn taps(bounds: &str, svars: &str) -> Option<String> {
    let script = format!(
        "Name:X\nManaCost:2\nTypes:Enchantment\n\
         A:AB$ Tap | Cost$ 2 | ValidTgts$ Creature | {bounds}\n{svars}\n"
    );
    transcode(&parse(&script), &cats(), None).map(|body| body.abilities.join("\n"))
}

#[test]
fn a_maximum_that_is_counted_reads_as_its_amount() {
    for (count, amount) in [
        (
            "Count$CardCounters.CHARGE",
            "Amount::CountersOnSource(CounterKind::Charge)",
        ),
        (
            "PlayerCountOpponents$Amount",
            "Amount::Players(PlayerRel::Opponent)",
        ),
    ] {
        let read = taps("TargetMin$ 0 | TargetMax$ X", &format!("SVar:X:{count}"))
            .unwrap_or_else(|| panic!("{count} is read"));
        assert!(
            read.contains(&format!(
                "targets = Some(TargetReq::up_to_amount(TargetSpec::Object(&Filter::CREATURE), \
                 &{amount}))"
            )),
            "{read}"
        );
    }
}

/// A number only the resolution, a payment or a target answers is no bound:
/// it would read 0 while the targets are chosen.
#[test]
fn a_count_unknown_at_announcement_is_refused() {
    for count in [
        "Count$CardPower",
        "Sacrificed$CardPower",
        "Targeted$CardPower",
        "Remembered$Amount",
    ] {
        assert_eq!(
            taps("TargetMin$ 0 | TargetMax$ X", &format!("SVar:X:{count}")),
            None,
            "{count}"
        );
    }
    // Two plain numbers stay with the ordinary reader.
    assert!(taps("TargetMin$ 0 | TargetMax$ 2", "").is_some_and(|read| {
        read.contains("TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 2)")
    }));
}

const GIFT: &str = "K:Gift\nSVar:GiftAbility:DB$ Draw | Defined$ Promised | \
                    GiftDescription$ a card\n";

#[test]
fn a_gift_changes_an_exact_number_of_targets() {
    let body = read(&format!(
        "Name:X\nManaCost:1 G\nTypes:Sorcery\n{GIFT}\
         A:SP$ Destroy | ValidTgts$ Creature | TargetMin$ X | TargetMax$ X\n\
         SVar:X:Count$PromisedGift.2.1\n"
    ));
    let read = body.abilities.join("\n");
    assert!(
        read.contains(
            "TargetReq::exactly_amount(TargetSpec::Object(&Filter::CREATURE), \
             &Amount::IfCondition { condition: &Condition::GiftWasPromised, \
             then: &Amount::Fixed(2), otherwise: &Amount::Fixed(1) })"
        ),
        "{read}"
    );
}

/// "Counter target creature spell. If the gift was promised, instead counter
/// target spell": two instances of "target", of which each cast has one.
#[test]
fn a_gift_takes_one_target_for_another() {
    let body = read(&format!(
        "Name:X\nManaCost:U U\nTypes:Instant\n{GIFT}\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Creature | TargetMin$ X | TargetMax$ X \
         | SubAbility$ Other\n\
         SVar:Other:DB$ Counter | TargetType$ Spell | ValidTgts$ Card | TargetMin$ Y | \
         TargetMax$ Y\n\
         SVar:X:Count$PromisedGift.0.1\n\
         SVar:Y:Count$PromisedGift.1.0\n"
    ));
    let read = body.abilities.join("\n");
    let bound = |then, otherwise| {
        format!(
            "&Amount::IfCondition {{ condition: &Condition::GiftWasPromised, \
             then: &Amount::Fixed({then}), otherwise: &Amount::Fixed({otherwise}) }})"
        )
    };
    let (first, second) = read
        .split_once("second_targets = ")
        .unwrap_or_else(|| panic!("two instances: {read}"));
    assert!(first.contains(&bound(0, 1)), "{read}");
    assert!(second.contains(&bound(1, 0)), "{read}");
}

/// "If you cast this spell during your main phase, up to one other": a least
/// and a most that differ, and a condition the announcement can answer.
#[test]
fn a_main_phase_adds_an_optional_target() {
    let body = read(
        "Name:X\nManaCost:2 W\nTypes:Instant\n\
         A:SP$ ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Artifact | \
         TargetMin$ 1 | TargetMax$ X\n\
         SVar:X:Count$IfCastInOwnMainPhase.2.1\n",
    );
    let read = body.abilities.join("\n");
    assert!(
        read.contains(
            "TargetReq::counted(TargetSpec::Object(&Filter::ARTIFACT), &Amount::Fixed(1)"
        ),
        "{read}"
    );
    assert!(read.contains("Condition::YourTurn"), "{read}");
    assert!(!read.contains("SourceWasCastByYou"), "{read}");
}

/// "If this spell was kicked, … another target creature": kicker keeps its own
/// requirement (`FaceDef::kicked_targets`), and an effect that remembers its
/// targets reaches every one of them.
#[test]
fn a_kicked_effect_line_reaches_both_targets() {
    let body = read(
        "Name:X\nManaCost:2 G\nTypes:Instant\nK:Kicker:2\n\
         A:SP$ Effect | ValidTgts$ Creature | TargetMin$ X | TargetMax$ X | \
         ReplacementEffects$ RPrevent | RememberObjects$ Targeted | ForgetOnMoved$ Battlefield\n\
         SVar:RPrevent:Event$ DamageDone | Prevent$ True | IsCombat$ True | \
         ValidSource$ Card.IsRemembered\n\
         SVar:X:Count$Kicked.2.1\n",
    );
    assert_eq!(
        body.kicked_targets.as_deref(),
        Some("Some(TargetReq::exactly(TargetSpec::Object(&Filter::CREATURE), 2))")
    );
    let read = body.abilities.join("\n");
    assert!(
        read.contains(
            "&[Effect::ModifyTargets { modifier: Modifier::PreventDamageFromIt, \
             duration: Duration::UntilEndOfTurn }], \
             targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))"
        ),
        "{read}"
    );
}
