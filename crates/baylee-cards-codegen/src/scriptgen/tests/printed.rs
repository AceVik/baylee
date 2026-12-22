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

#[test]
fn an_ability_that_only_offers_asks_when_it_resolves() {
    let boast = |prose: &str| {
        let body = read(&format!(
            "Name:Boast Fixture\nManaCost:2 R\nTypes:Creature Human Berserker\nPT:3/3\n\
             A:AB$ Animate | Cost$ 1 | Power$ X | Boast$ True | SpellDescription$ {prose}\n\
             SVar:X:Count$Valid Creature.Other+YouCtrl$GreatestCardPower"
        ));
        body.abilities[0].clone()
    };
    let offered = boast(
        "You may change CARDNAME's base power to the greatest power among other creatures you \
         control until end of turn. (Activate only once each turn.)",
    );
    assert!(
        offered.contains("&[Effect::MayDo { effects: &[Effect::SetDynamicPT {"),
        "{offered}"
    );
    let certain = boast(
        "CARDNAME's base power becomes the greatest power among other creatures you control until \
         end of turn.",
    );
    assert!(!certain.contains("MayDo"), "{certain}");
}

#[test]
fn a_permission_is_not_an_offer() {
    let flash = read(
        "Name:Zone Fixture\nManaCost:no cost\nTypes:Land\n\
         A:AB$ Effect | Cost$ 1 T | StaticAbilities$ STFlash | SpellDescription$ You may cast spells this turn as though they had flash.\n\
         SVar:STFlash:Mode$ CastWithFlash | ValidCard$ Card | ValidSA$ Spell | Caster$ You | EffectZone$ Command | Description$ You may cast spells this turn as though they had flash.",
    );
    assert!(!flash.abilities[0].contains("MayDo"), "{flash:?}");
}

#[test]
fn a_search_offered_after_another_step_may_be_declined() {
    let search = |offer: &str| {
        let body = read(&format!(
            "Name:Search Fixture\nManaCost:1 W\nTypes:Sorcery\n\
             A:SP$ Draw | NumCards$ 1 | SubAbility$ DBSearch\n\
             SVar:DBSearch:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Land.Basic | Tapped$ True | ChangeNum$ 1\n\
             Oracle:Draw a card, then {offer}search your library for a basic land card, put it onto \
             the battlefield tapped, then shuffle."
        ));
        body.abilities[0].clone()
    };
    assert!(search("you may ").contains("optional: true"));
    assert!(search("").contains("optional: false"));
}

#[test]
fn a_question_after_the_colon_is_asked_as_the_ability_resolves() {
    let body = read(
        "Name:Tracker Fixture\nManaCost:4 G\nTypes:Creature Giant\nPT:4/3\n\
         A:AB$ DealDamage | Cost$ 1 G T | IsPresent$ Card.Self | PresentZone$ Battlefield | ValidTgts$ Creature.attacking | NumDmg$ 2 | SpellDescription$ If CARDNAME is on the battlefield, it deals 2 damage to target attacking creature.",
    );
    let ability = &body.abilities[0];
    assert!(
        ability.contains(
            "&[Effect::IfCondition { condition: Condition::ObjectMatches { what: \
             &TargetSpec::ThisObject, filter: &Filter::InZone(ZoneRef::Battlefield) }, then: \
             &[Effect::DealDamage {"
        ),
        "{ability}"
    );
    assert!(!ability.contains("condition = "), "{ability}");
}
