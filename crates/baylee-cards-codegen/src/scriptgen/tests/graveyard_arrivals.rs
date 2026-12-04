use super::*;

#[test]
fn graveyard_arrivals_exile_the_arriving_card() {
    let body = read(
        "Name:Ossuary Seal\nManaCost:B\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | TriggerZones$ Battlefield | ValidCard$ Card.!token+Other | Execute$ Seal\n\
         SVar:Seal:DB$ ChangeZone | Defined$ TriggeredCardLKICopy | Origin$ Graveyard | Destination$ Exile",
    );
    assert!(body.abilities[0].starts_with("triggered!(Trigger::CardPutIntoGraveyard("));
    assert!(body.abilities[0].contains("Effect::ExileEventFromGraveyard"));
    assert!(body.statics.contains("Filter::Another"));
}

#[test]
fn graveyard_arrivals_may_draw_for_cards_owned_by_opponents() {
    let body = read(
        "Name:Ossuary Clerk\nManaCost:G\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | TriggerZones$ Battlefield | ValidCard$ Card.Black+!token+OppOwn | Execute$ Count | OptionalDecider$ You\n\
         SVar:Count:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(body.abilities[0].starts_with("triggered!(Trigger::CardPutIntoGraveyard("));
    assert!(body.abilities[0].contains("Effect::MayDo"));
    assert!(
        body.statics
            .contains("Filter::OwnedBy(PlayerRel::EachOpponent)")
    );
    assert!(body.statics.contains("Filter::HasColor"));
}

#[test]
fn graveyard_arrivals_match_land_cards_in_your_graveyard() {
    let body = read(
        "Name:Peatkeeper\nManaCost:1 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Land.!token+YouOwn | \
         TriggerZones$ Battlefield | Execute$ Count\n\
         SVar:Count:DB$ GainLife | LifeAmount$ 1",
    );
    assert!(body.abilities[0].starts_with("triggered!(Trigger::CardPutIntoGraveyard("));
    assert!(body.statics.contains("Filter::LAND"));
    assert!(body.statics.contains("Filter::OwnedByYou"));
}

#[test]
fn graveyard_arrivals_accept_command_emblems_and_refuse_delayed_watches() {
    let emblem = read(
        "Name:Archive Mark\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ Effect | Name$ Emblem — Archive Mark | Triggers$ Watch | Duration$ Permanent\n\
         SVar:Watch:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Card.YouOwn | TriggerZones$ Command | OptionalDecider$ You | Execute$ Return\n\
         SVar:Return:DB$ ChangeZone | Defined$ TriggeredCardLKICopy | Origin$ Graveyard | Destination$ Hand",
    );
    assert!(emblem.abilities[0].contains("Effect::CreateEmblem"));
    assert!(emblem.abilities[0].contains("Trigger::CardPutIntoGraveyard"));
    assert!(emblem.abilities[0].contains("zone = TriggerZone::Command"));
    assert!(emblem.abilities[0].contains("Effect::MayDo"));
    assert!(
        emblem.abilities[0].contains("Effect::GraveyardToHand { target: TargetSpec::EventObject }")
    );

    let recurring = "Name:The Archive Seal\nManaCost:2 B\nTypes:Enchantment\n\
         A:AB$ Effect | Cost$ B | Triggers$ Watch | Duration$ UntilEndOfTurn\n\
         SVar:Watch:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Card.OppOwn | Execute$ Mark\n\
         SVar:Mark:DB$ GainLife | LifeAmount$ 1";
    let once = "Name:Last Mark\nManaCost:B\nTypes:Instant\n\
         A:SP$ DelayedTrigger | Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Card.OppOwn | ThisTurn$ True | Execute$ Mark\n\
         SVar:Mark:DB$ GainLife | LifeAmount$ 1";
    for (name, delayed) in [
        ("recurring Effect", recurring),
        ("one-shot DelayedTrigger", once),
    ] {
        assert_eq!(
            refusal_reason(&parse(delayed), &cats(), None).as_deref(),
            Some("a delayed trigger on a graveyard arrival"),
            "{name}",
        );
    }
}

#[test]
fn graveyard_arrivals_refuse_an_optional_copy_of_the_arriving_card() {
    let script = "Name:Ossuary Mimic\nManaCost:2 U B\nTypes:Creature Shapeshifter\nPT:2/2\n\
                  T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Creature.OppOwn | TriggerZones$ Battlefield | OptionalDecider$ You | Execute$ Mimic\n\
                  SVar:Mimic:DB$ Clone | Defined$ TriggeredCardLKICopy | GainThisAbility$ True | Optional$ True";
    assert!(refused(script));
}

#[test]
fn graveyard_arrivals_refuse_intervening_counters_that_need_last_known_information() {
    let script = "Name:Ossuary Beacon\nManaCost:B\nTypes:Enchantment\n\
                  T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Card.OppOwn | TriggerZones$ Battlefield | IsPresent$ Card.Self+counters_GE3_QUEST | Execute$ Light\n\
                  SVar:Light:DB$ GainLife | LifeAmount$ 1";
    assert_eq!(
        refusal_reason(&parse(script), &cats(), None).as_deref(),
        Some("a graveyard arrival that rechecks counters on a departed source"),
    );
    let trigger_only = script.replace("Execute$ Light", "NoResolvingCheck$ True | Execute$ Light");
    let body = read(&trigger_only);
    assert!(body.abilities[0].contains("Condition::TriggerOnly"));
}

#[test]
fn graveyard_arrivals_refuse_transforming_an_unbound_source_incarnation() {
    let script = "Name:Ossuary Tablet\nManaCost:1 U\nTypes:Artifact\nK:etbCounter:OMEN:3\n\
                  T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Card.Creature+YouOwn | TriggerZones$ Battlefield | Execute$ Mark\n\
                  SVar:Mark:DB$ RemoveCounter | Defined$ Self | CounterType$ OMEN | CounterNum$ 1 | SubAbility$ Open\n\
                  SVar:Open:DB$ SetState | ConditionPresent$ Card.Self+counters_EQ0_OMEN | Defined$ Self | Mode$ Transform\n\
                  AlternateMode:DoubleFaced\n\nALTERNATE\n\n\
                  Name:Tablet Ghost\nManaCost:no cost\nColors:blue\nTypes:Creature Spirit\nPT:2/2\nK:Flying";
    assert_eq!(
        refusal_reason(&parse(script), &cats(), None).as_deref(),
        Some("a graveyard arrival that can transform a later source incarnation"),
    );
}

#[test]
fn graveyard_arrivals_self_trigger_works_in_graveyard_and_shuffles_the_owner() {
    let body = read(
        "Name:Roaming Seed\nManaCost:2 G\nTypes:Creature Plant\nPT:1/1\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Card.Self | Execute$ Sow\n\
         SVar:Sow:DB$ ChangeZone | Defined$ TriggeredCardLKICopy | Origin$ Graveyard | Destination$ Library | Shuffle$ True",
    );
    assert!(body.abilities[0].starts_with("triggered!(Trigger::SelfPutIntoGraveyard,"));
    assert!(body.abilities[0].contains("zone = TriggerZone::Graveyard"));
    assert!(
        body.abilities[0].contains("Effect::GraveyardToTop { target: TargetSpec::EventObject }")
    );
    assert!(body.abilities[0].contains("Effect::ShuffleLibrary { who: PlayerRel::OwnerOfSource }"));
}
