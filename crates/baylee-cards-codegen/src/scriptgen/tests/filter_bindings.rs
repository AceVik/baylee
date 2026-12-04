use super::*;

#[test]
fn filter_bindings_library_search_uses_the_targets_current_name() {
    let body = read(
        "Name:Echo Grove\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ Pump | ValidTgts$ Creature.!token | SubAbility$ Find\n\
         SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Targeted.Permanent+sameName | ChangeNum$ 1",
    );
    let ability = &body.abilities[0];
    assert!(
        body.statics.contains("Filter::SharesNameWithRemembered")
            && body
                .statics
                .contains("Filter::HasType(TypeSet::ARTIFACT.union(TypeSet::BATTLE)")
            && ability.contains("TargetSpec::Object(&Filter::NONTOKEN_CREATURE)")
            && ability.contains("Effect::RememberTargetsThen { then: &[Effect::SearchLibrary {")
            && ability.contains("finds: &[Find::BATTLEFIELD], optional: false"),
        "{}\n{ability}",
        body.statics
    );
}

#[test]
fn filter_bindings_same_name_search_preserves_cost_count_and_destination() {
    let bought = read(
        "Name:Bought Echo\nManaCost:U\nTypes:Instant\n\
         A:SP$ Pump | Cost$ U Sac<1/Creature/creature> | ValidTgts$ Creature.!token | SubAbility$ Find\n\
         SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Targeted.sameName | ChangeNum$ 1 | Hidden$ True",
    );
    assert_eq!(
        bought.mandatory_additional_costs,
        ["CostPart::Sacrifice(&Filter::YOUR_CREATURE)"]
    );
    let search = &bought.abilities[0];
    assert!(
        search.contains("filter: &Filter::SharesNameWithRemembered")
            && search.contains("finds: &[Find::BATTLEFIELD]"),
        "{search}"
    );

    let gathered = read(
        "Name:Gather Echoes\nManaCost:3 G\nTypes:Sorcery\n\
         A:SP$ Pump | ValidTgts$ Creature | SubAbility$ Find\n\
         SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Targeted.sameName | ChangeNum$ 3\n\
         Oracle:Search your library for up to three cards that share the targeted creature's name. Reveal those cards and put them into your hand, then shuffle.",
    );
    let search = &gathered.abilities[0];
    assert!(
        search.contains("Effect::RememberTargetsThen { then: &[Effect::SearchLibrary {")
            && search.contains("filter: &Filter::SharesNameWithRemembered")
            && search.contains("finds: &[Find::HAND, Find::HAND, Find::HAND], optional: true"),
        "{search}"
    );
}

#[test]
fn filter_bindings_same_name_search_can_take_from_the_targets_controller() {
    let body = read(
        "Name:Borrowed Echo\nManaCost:3 U\nTypes:Sorcery\nK:Replicate:3 U\n\
         A:SP$ Pump | ValidTgts$ Permanent.OppCtrl | IsCurse$ True | SubAbility$ Find\n\
         SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | DefinedPlayer$ TargetedController | Chooser$ You | ChangeType$ Targeted.sameName | ChangeNum$ 1 | GainControl$ True | Shuffle$ True",
    );
    assert_eq!(body.replicate.as_deref(), Some("Some(mana!(\"{3}{U}\"))"));
    let search = &body.abilities[0];
    assert!(
        search.contains("Effect::RememberTargetsThen { then: &[Effect::SearchLibraryOf {")
            && search.contains("library: PlayerRel::ControllerOfTarget, owner_searches: false")
            && search.contains("filter: &Filter::SharesNameWithRemembered")
            && search.contains("finds: &[Find::BATTLEFIELD], optional: false"),
        "{search}"
    );
}

#[test]
fn filter_bindings_name_search_refuses_ambiguous_targets_or_zones() {
    let line = "SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Targeted.sameName | ChangeNum$ 1";
    let prefix = "Name:Unbound Echo\nManaCost:2 G\nTypes:Sorcery";
    for front in [
        "A:SP$ Draw | NumCards$ 1 | SubAbility$ Find",
        "A:SP$ Pump | ValidTgts$ Creature | TargetMin$ 2 | TargetMax$ 2 | SubAbility$ Find",
        "A:SP$ Destroy | ValidTgts$ Creature | SubAbility$ Find",
    ] {
        assert!(refused(&format!("{prefix}\n{front}\n{line}")), "{front}");
    }
    let cast = "A:SP$ Pump | ValidTgts$ Creature | SubAbility$ Find";
    let graveyard = line.replace("Origin$ Library", "Origin$ Graveyard");
    assert!(refused(&format!("{prefix}\n{cast}\n{graveyard}")));
}
