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
fn graveyard_arrivals_refuse_an_optional_copy_of_the_arriving_card() {
    let script = "Name:Ossuary Mimic\nManaCost:2 U B\nTypes:Creature Shapeshifter\nPT:2/2\n\
                  T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Creature.OppOwn | TriggerZones$ Battlefield | OptionalDecider$ You | Execute$ Mimic\n\
                  SVar:Mimic:DB$ Clone | Defined$ TriggeredCardLKICopy | GainThisAbility$ True | Optional$ True";
    assert!(refused(script));
}

#[test]
fn graveyard_arrivals_self_trigger_works_in_graveyard_and_shuffles_the_owner() {
    let body = read(
        "Name:Roaming Seed\nManaCost:2 G\nTypes:Creature Plant\nPT:1/1\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Card.Self | Execute$ Sow\n\
         SVar:Sow:DB$ ChangeZone | Defined$ TriggeredCardLKICopy | Origin$ Graveyard | Destination$ Library | Shuffle$ True",
    );
    assert!(body.abilities[0].contains("Trigger::CardPutIntoGraveyard(&Filter::This)"));
    assert!(body.abilities[0].contains("zone = TriggerZone::Graveyard"));
    assert!(
        body.abilities[0].contains("Effect::GraveyardToTop { target: TargetSpec::EventObject }")
    );
    assert!(body.abilities[0].contains("Effect::ShuffleLibrary { who: PlayerRel::OwnerOfSource }"));
}
