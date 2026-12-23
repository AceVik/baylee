//! What one target may do, done to a group of them
//! (`scriptgen/lane_groups.rs`).

use super::{read, refused};

#[track_caller]
fn holds(script: &str, parts: &[&str]) {
    let card = read(script);
    let text = format!("{:?}", (&card.statics, &card.abilities));
    for part in parts {
        assert!(text.contains(part), "{part} in {text}");
    }
}

#[test]
fn a_mode_of_several_exchanges_a_pair_of_its_own() {
    let script = |modes: &str| {
        format!(
            "Name:Test Swap\nManaCost:U\nTypes:Sorcery\n\
             A:SP$ Charm | Choices$ DBOne,DBTwo | MinCharmNum$ 1 | CharmNum$ {modes}\n\
             SVar:DBOne:DB$ ExchangeControl | ValidTgts$ Creature | TargetMin$ 2 | TargetMax$ 2\n\
             SVar:DBTwo:DB$ ExchangeControl | ValidTgts$ Artifact | TargetMin$ 2 | TargetMax$ 2"
        )
    };
    holds(
        &script("2"),
        &[
            "mode!(&[Effect::ExchangeControl], targets = \
             Some(TargetReq::exactly(TargetSpec::Object(&Filter::CREATURE), 2)))",
            "mode!(&[Effect::ExchangeControl], targets = \
             Some(TargetReq::exactly(TargetSpec::Object(&Filter::ARTIFACT), 2)))",
        ],
    );
    // A fight has a slot for each of the two, so its modes stay apart.
    assert!(refused(
        &script("2").replace("DB$ ExchangeControl", "DB$ Fight")
    ));
}

#[test]
fn one_chosen_color_for_every_target() {
    holds(
        "Name:Test Boon\nManaCost:X W U\nTypes:Instant\n\
         A:SP$ Protection | TargetMin$ X | TargetMax$ X | ValidTgts$ Creature | Gains$ Choice \
         | Choices$ AnyColor\nSVar:X:Count$xPaid",
        &[
            "&[Effect::ChooseColor, \
             Effect::GrantProtectionFromChosenColorUntilEot { filter: &Filter::This }]",
            "TargetReq::x_targets(TargetSpec::Object(&Filter::CREATURE))",
        ],
    );
    let recolor = |bounds: &str| {
        format!(
            "Name:Test Sway\nManaCost:1 U\nTypes:Instant\n\
             A:SP$ ChooseColor | Defined$ You | SubAbility$ DBAnimate\n\
             SVar:DBAnimate:DB$ Animate | ValidTgts$ Creature | {bounds} | Colors$ ChosenColor \
             | OverwriteColors$ True | SubAbility$ DBDraw\nSVar:DBDraw:DB$ Draw\n\
             SVar:Every:Count$Valid Creature\nSVar:Some:Count$Valid Artifact"
        )
    };
    holds(
        &recolor("TargetMin$ 0 | TargetMax$ Every"),
        &[
            "Effect::ChooseColors { subject: ColorSubject::EachTarget, max: 1, \
             duration: Duration::UntilEndOfTurn }",
            "TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 255)",
        ],
    );
    assert!(refused(&recolor("TargetMin$ 0 | TargetMax$ Some")));
}

#[test]
fn several_targets_are_exiled_until_the_source_leaves() {
    let script = |bounds: &str| {
        format!(
            "Name:Test Field\nManaCost:2 W\nTypes:Enchantment\nK:etbCounter:CHARGE:2\n\
             T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
             | Execute$ TrigExile\n\
             SVar:TrigExile:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile \
             | ValidTgts$ Creature.OppCtrl | {bounds} | Duration$ UntilHostLeavesPlay\n\
             SVar:Y:Count$CardCounters.CHARGE"
        )
    };
    let exiled = "ExileUntil::SourceLeavesBattlefield)";
    holds(
        &script("TargetMin$ 0 | TargetMax$ Y"),
        &[
            exiled,
            "TargetReq::up_to_amount(",
            "&Amount::CountersOnSource(CounterKind::Charge)",
        ],
    );
    holds(
        &script("TargetMin$ 0 | TargetMax$ 2"),
        &[exiled, "TargetReq::up_to("],
    );
}

#[test]
fn a_target_is_measured_by_its_controllers_graveyard() {
    let measured = "TargetsWithControllerProperty$ cmcLECardsInGraveyard";
    holds(
        &format!(
            "Name:Test Drown\nManaCost:U B\nTypes:Instant\nA:SP$ Charm | Choices$ DBOne,DBTwo\n\
             SVar:DBOne:DB$ Counter | TargetType$ Spell | ValidTgts$ Card | {measured}\n\
             SVar:DBTwo:DB$ Destroy | ValidTgts$ Creature | {measured}"
        ),
        &[
            "Filter::And(&[Filter::CREATURE, Filter::CmcAtMostControllersGraveyard])",
            "Effect::CounterTargetSpell",
            "TargetSpec::Spell(&",
        ],
    );
    assert!(refused(
        "Name:Test Drown\nManaCost:U B\nTypes:Instant\n\
         A:SP$ Destroy | ValidTgts$ Creature | TargetsWithControllerProperty$ powerLELifeTotal"
    ));
}

/// "Where X is one plus the number of cards named … in all graveyards as you
/// cast this spell".
#[test]
fn a_bound_counts_as_the_spell_is_cast() {
    let script = |counted: &str| {
        format!(
            "Name:Test Burst\nManaCost:1 U\nTypes:Instant\n\
             A:SP$ ChangeZone | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ X \
             | Origin$ Battlefield | Destination$ Hand\nSVar:X:Count$LastState{counted}"
        )
    };
    holds(
        &script("GraveyardWithFallback Card.namedTest_Burst/Plus.1"),
        &[
            "TargetReq::up_to_amount(TargetSpec::Object(&Filter::CREATURE), &Amount::Plus",
            "Filter::Named(\\\"Test Burst\\\")",
            "ZoneSel::GraveyardAll",
        ],
    );
    assert!(refused(&script(
        "BattlefieldWithFallback Permanent.Black+TargetedPlayerCtrl"
    )));
}

/// The bounds of one target, on the trigger's own line as well.
#[test]
fn one_target_may_be_said_on_the_line_of_the_trigger() {
    let script = |bounds: &str| {
        format!(
            "Name:Test Beast\nManaCost:6 G\nTypes:Creature Beast\nPT:7/7\n\
             T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ TrigFight | {bounds}\n\
             SVar:TrigFight:DB$ Fight | Defined$ Self | ValidTgts$ Creature.DefenderCtrl"
        )
    };
    holds(
        &script("TargetMin$ 1 | TargetMax$ 1"),
        &["Effect::Fight { fighter: TargetSlot::This, foe: TargetSlot::First }"],
    );
    assert!(refused(&script("TargetMin$ 0 | TargetMax$ 1")));
}
