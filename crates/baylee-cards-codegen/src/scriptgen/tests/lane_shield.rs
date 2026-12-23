//! What `scriptgen/lane_shield.rs` reads: divided prevention, and divisions
//! behind a kicker or a price.

use super::{read, refused};

const ANY_FIVE: &str = "ValidTgts$ Any | Amount$ 5 | TargetMin$ 0 | TargetMax$ 5 \
                        | DividedAsYouChoose$ 5";
const FIVE: &str = "Effect::PreventDamageDivided { amount: DivisionAmount::Fixed(5) }";

fn abilities(script: &str) -> String {
    let card = read(script);
    format!("{:?}", card.abilities)
}

/// As a spell, as a trigger and as an activated ability whose total is counted
/// before its cost is paid.
#[test]
fn a_prevention_is_divided_as_damage_is() {
    let spell = abilities(&format!(
        "Name:Test Remedy\nManaCost:1 W\nTypes:Instant\nA:SP$ PreventDamage | {ANY_FIVE}"
    ));
    assert!(
        spell.contains(&format!(
            "spell!(&[{FIVE}], targets = Some(TargetReq::up_to("
        )),
        "{spell}"
    );

    let trigger = abilities(&format!(
        "Name:Test Angel\nManaCost:6 W W\nTypes:Creature Angel\nPT:5/5\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
         | Execute$ TrigPrevent | TriggerDescription$ When this enters, prevent the next 5 damage \
         that would be dealt this turn to any number of targets, divided as you choose.\n\
         SVar:TrigPrevent:DB$ PreventDamage | {ANY_FIVE}"
    ));
    assert!(
        trigger.contains(FIVE) && trigger.contains("TargetReq::up_to(TargetSpec::AnyTarget, 5)"),
        "{trigger}"
    );

    let activated = abilities(
        "Name:Test Hymn\nManaCost:W\nTypes:Enchantment\n\
         A:AB$ PreventDamage | Cost$ Sac<1/CARDNAME> | ValidTgts$ Any | Amount$ X \
         | TargetMin$ 0 | TargetMax$ MaxTgts | DividedAsYouChoose$ X\n\
         SVar:X:Count$CardCounters.VERSE\n\
         SVar:MaxTgts:PlayerCountPlayers$Amount/Plus.MaxPermanents\n\
         SVar:MaxPermanents:Count$Valid Any",
    );
    assert!(
        activated.contains("Effect::PreventDamageDivided { amount: DivisionAmount::Counted(&")
            && activated.contains("Amount::CountersOnSource("),
        "{activated}"
    );
    assert!(!activated.contains("DealDamage"), "{activated}");
}

/// "… 3 damage … If this spell was kicked, prevent the next 6 damage this way
/// instead", and 5 damage to one creature that a kicker makes 10 divided among
/// any targets.
#[test]
fn a_kicker_settles_a_division() {
    let total = abilities(
        "Name:Test Pollen\nManaCost:W\nTypes:Instant\nK:Kicker:Sac<1/Land>\n\
         A:SP$ PreventDamage | ValidTgts$ Any | Amount$ X | TargetMin$ 0 | TargetMax$ X \
         | DividedAsYouChoose$ X\n\
         SVar:X:Count$Kicked.6.3",
    );
    assert!(
        total.contains(
            "Effect::IfKicked { then: &[Effect::PreventDamageDivided { amount: \
             DivisionAmount::Fixed(6) }], otherwise: &[Effect::PreventDamageDivided { amount: \
             DivisionAmount::Fixed(3) }] }"
        ) && total.contains("targets = Some(TargetReq::up_to(TargetSpec::AnyTarget, u8::MAX))"),
        "{total}"
    );

    let blaze = "Name:Test Blaze\nManaCost:2 R\nTypes:Sorcery\nK:Kicker:5 R\n\
         A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 5 | TargetMin$ X | TargetMax$ X \
         | SubAbility$ DBKicked\n\
         SVar:DBKicked:DB$ DealDamage | Condition$ Kicked | ValidTgts$ Any | NumDmg$ 10 \
         | TargetMin$ 0 | TargetMax$ Z | DividedAsYouChoose$ Z\n\
         SVar:X:Count$Kicked.0.1\n\
         SVar:Z:Count$Kicked.10.0";
    let card = read(blaze);
    let text = format!("{:?}", (&card.kicked_targets, &card.abilities));
    assert!(
        text.contains("Some(TargetReq::up_to(TargetSpec::AnyTarget, 10))")
            && text.contains(
                "Effect::IfKicked { then: &[Effect::DealDamageDivided { amount: \
                 DivisionAmount::Fixed(10) }], otherwise: &[Effect::DealDamage {"
            ),
        "{text}"
    );
    // Divided where the spell is not kicked either: another sentence.
    assert!(refused(&blaze.replace("Kicked.10.0", "Kicked.10.2")));
}

/// "You may sacrifice an artifact. If you do, …": the division stands behind
/// the price it is paid with.
#[test]
fn a_price_stands_before_a_division() {
    let trigger = |cost: &str| {
        format!(
            "Name:Test Fiend\nManaCost:4 R R\nTypes:Creature Giant\nPT:4/4\n\
             T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
             | OptionalDecider$ You | Execute$ TrigDamage | TriggerDescription$ When this enters, \
             you may {cost}. If you do, it deals 4 damage divided as you choose among any number \
             of targets.\n\
             SVar:TrigDamage:AB$ DealDamage | Cost$ {cost} | ValidTgts$ Any | NumDmg$ 4 \
             | TargetMin$ 0 | TargetMax$ 4 | DividedAsYouChoose$ 4"
        )
    };
    let paid = abilities(&trigger("Sac<1/Artifact>"));
    assert!(
        paid.contains(
            "Effect::PlayerMayPayCostThen { player: PlayerRel::You, cost: &CostPart::Sacrifice("
        ) && paid
            .contains("effect: &Effect::DealDamageDivided { amount: DivisionAmount::Fixed(4) } }")
            && paid.contains("TargetReq::up_to(TargetSpec::AnyTarget, 4)"),
        "{paid}"
    );
}
