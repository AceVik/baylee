use super::*;

#[test]
fn filter_bindings_plain_battlefield_search_keeps_order_across_prepare() {
    let spell = "Name:Find the Coast\nManaCost:1 G\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Library | Destination$ Battlefield | Tapped$ True | ChangeType$ Land.Basic\n\
         Oracle:Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.";
    let plain = read(spell);
    let prepared = read(&format!(
        "Name:Coast Surveyor\nManaCost:G\nTypes:Creature Human\nPT:1/1\n\
         K:ETBReplacement:Other:Ready\nSVar:Ready:DB$ AlterAttribute | Attributes$ Prepared\n\
         AlternateMode:Prepare\nALTERNATE\n{spell}"
    ));
    assert!(prepared.back_is_prepare);
    let back = prepared.back.unwrap();
    assert_eq!(plain.abilities, back.abilities);
    let effect = &plain.abilities[0];
    // A plain single find keeps the shuffle-first reading (see the reader).
    assert!(
        effect.starts_with("spell!(&[Effect::SearchLibrary {")
            && effect.contains("finds: &[Find::BATTLEFIELD_TAPPED], optional: false }")
            && !effect.contains("Effect::ShuffleLibrary"),
        "{effect}"
    );
}

#[test]
fn filter_bindings_battlefield_alternative_keeps_an_earlier_shuffle() {
    let body = read(
        "Name:Coast Illusionist\nManaCost:2 U\nTypes:Creature Human Wizard\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Route | OptionalDecider$ You\n\
         SVar:Route:DB$ Branch | BranchConditionSVar$ X | BranchConditionSVarCompare$ GE1 | TrueSubAbility$ Shore | FalseSubAbility$ Chart\n\
         SVar:Chart:DB$ ChangeZone | Origin$ Library | Destination$ Library | LibraryPosition$ 0 | ChangeType$ Land.Basic | ShuffleNonMandatory$ True\n\
         SVar:Shore:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Land.Basic | Tapped$ True | ShuffleNonMandatory$ True\n\
         SVar:X:Count$Valid Wizard.YouCtrl\n\
         Oracle:When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put it on top. If you control a Wizard, put it onto the battlefield tapped instead.",
    );
    let effect = &body.abilities[0];
    assert!(
        effect.contains("then: &[Effect::SearchLibrary {")
            && effect.contains("finds: &[Find::BATTLEFIELD_TAPPED]")
            && effect.contains("otherwise: &[Effect::SearchLibrary {")
            && effect.contains("finds: &[Find::TOP_OF_LIBRARY]")
            && !effect.contains("Effect::ShuffleLibrary"),
        "{effect}"
    );
}

#[test]
fn filter_bindings_library_search_uses_the_targets_current_name() {
    let body = read(
        "Name:Echo Grove\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ Pump | ValidTgts$ Creature.!token | SubAbility$ Find\n\
         SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Targeted.Permanent+sameName | ChangeNum$ 1\n\
         Oracle:Search your library for a permanent card that shares target nontoken creature's name, put it onto the battlefield, then shuffle.",
    );
    let ability = &body.abilities[0];
    assert!(
        body.statics.contains("Filter::SharesNameWithRemembered")
            && body
                .statics
                .contains("Filter::HasType(TypeSet::ARTIFACT.union(TypeSet::BATTLE)")
            && ability.contains("TargetSpec::Object(&Filter::NONTOKEN_CREATURE)")
            && ability.contains("Effect::RememberTargetsThen { then: &[Effect::SearchLibraryBeforeShuffle {")
            && ability.contains("finds: &[Find::BATTLEFIELD], optional: false }, Effect::ShuffleLibrary { who: PlayerRel::You }]"),
        "{}\n{ability}",
        body.statics
    );
}

#[test]
fn filter_bindings_same_name_search_preserves_cost_count_and_destination() {
    let bought = read(
        "Name:Bought Echo\nManaCost:U\nTypes:Instant\n\
         A:SP$ Pump | Cost$ U Sac<1/Creature/creature> | ValidTgts$ Creature.!token | SubAbility$ Find\n\
         SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Targeted.sameName | ChangeNum$ 1 | Hidden$ True\n\
         Oracle:Search your library for a card that shares target nontoken creature's name, put it onto the battlefield, then shuffle.",
    );
    assert_eq!(
        bought.mandatory_additional_costs,
        ["CostPart::Sacrifice(&Filter::YOUR_CREATURE)"]
    );
    let search = &bought.abilities[0];
    assert!(
        search.contains("Effect::SearchLibraryBeforeShuffle { filter: &Filter::SharesNameWithRemembered")
            && search.contains("finds: &[Find::BATTLEFIELD], optional: false }, Effect::ShuffleLibrary { who: PlayerRel::You }]"),
        "{search}"
    );

    let gathered = read(
        "Name:Gather Echoes\nManaCost:3 G\nTypes:Sorcery\n\
         A:SP$ Pump | ValidTgts$ Creature | SubAbility$ Find\n\
         SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Targeted.sameName | ChangeNum$ 3\n\
         Oracle:Search your library for up to three cards that share the targeted creature's name, reveal those cards, put them into your hand, then shuffle.",
    );
    let search = &gathered.abilities[0];
    assert!(
        search.contains("Effect::RememberTargetsThen { then: &[Effect::SearchLibraryBeforeShuffle {")
            && search.contains("filter: &Filter::SharesNameWithRemembered")
            && search.contains("finds: &[Find::HAND, Find::HAND, Find::HAND], optional: true }, Effect::ShuffleLibrary { who: PlayerRel::You }]"),
        "{search}"
    );
}

#[test]
fn filter_bindings_same_name_battlefield_search_can_shuffle_first() {
    let body = read(
        "Name:Echo Trail\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ Pump | ValidTgts$ Creature | SubAbility$ Find\n\
         SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Targeted.sameName\n\
         Oracle:Search your library for a card that shares target creature's name, reveal it, then shuffle and put it onto the battlefield.",
    );
    let effect = &body.abilities[0];
    assert!(
        effect.contains("Effect::RememberTargetsThen { then: &[Effect::SearchLibrary {")
            && effect.contains("finds: &[Find::BATTLEFIELD], optional: false")
            && !effect.contains("Effect::ShuffleLibrary"),
        "{effect}"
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
