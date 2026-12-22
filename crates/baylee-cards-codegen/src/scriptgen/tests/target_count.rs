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
