use super::read;

/// The cost of the second ability of a mana rock whose script forgot a part.
fn second_cost(cost: &str, oracle: &str) -> String {
    let body = read(&format!(
        "Name:Rock Fixture\nManaCost:3\nTypes:Artifact\n\
         A:AB$ Mana | Cost$ T | Produced$ C\n\
         A:AB$ Draw | Cost$ {cost} | NumCards$ 1\n\
         Oracle:{{T}}: Add {{C}}.\\n{oracle}"
    ));
    body.abilities[1].clone()
}

#[test]
fn a_cost_takes_the_tap_symbol_its_own_printed_line_has() {
    assert_eq!(
        second_cost(
            "2 Sac<1/CARDNAME>",
            "{2}, {T}, Sacrifice Rock Fixture: Draw a card."
        ),
        "activated!(cost!(\"{2}\", TapSelf, SacrificeSelf), &[Effect::draw(1)])"
    );
    assert_eq!(
        second_cost(
            "WB WB Sac<1/CARDNAME>",
            "{W/B}{W/B}, {T}, Sacrifice Rock Fixture: Draw a card."
        ),
        "activated!(cost!(\"{W/B}{W/B}\", TapSelf, SacrificeSelf), &[Effect::draw(1)])"
    );
}

#[test]
fn a_cost_stays_as_written_where_no_one_printed_line_must_be_its_own() {
    let untapped = "activated!(cost!(\"{2}\", SacrificeSelf), &[Effect::draw(1)])";
    // Printed without the symbol, with other mana, and printed both ways.
    for oracle in [
        "{2}, Sacrifice Rock Fixture: Draw a card.",
        "{3}, {T}, Sacrifice Rock Fixture: Draw a card.",
        "{2}, Sacrifice Rock Fixture: Draw a card.\\n{2}, {T}, Discard a card: Draw a card.",
    ] {
        assert_eq!(
            second_cost("2 Sac<1/CARDNAME>", oracle),
            untapped,
            "{oracle}"
        );
    }
}

#[test]
fn counters_you_put_are_not_counters_anybody_puts() {
    let by = |sentence: &str| {
        let body = read(&format!(
            "Name:Counter Fixture\nManaCost:1 U\nTypes:Creature Human\nPT:2/2\n\
             T:Mode$ CounterAddedOnce | ValidCard$ Permanent.YouCtrl+inZoneBattlefield | TriggerZones$ Battlefield | CounterType$ TIME | Execute$ TrigDraw\n\
             SVar:TrigDraw:DB$ Draw | NumCards$ 1\n\
             Oracle:Whenever {sentence}, draw a card."
        ));
        body.abilities[0].clone()
    };
    let yours = by("you put one or more time counters on a permanent you control");
    assert!(yours.contains("by: PlayerRel::You,"), "{yours}");
    let anyones = by("one or more time counters are put on a permanent you control");
    assert!(anyones.contains("by: PlayerRel::EachPlayer,"), "{anyones}");
}
