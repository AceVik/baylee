//! The sentences seven hand-written cards were refused at (19.12.2026), read
//! on proxies, and what keeps a near spelling of each refused.

use super::*;

fn why(text: &str) -> String {
    let script = parse(text);
    assert!(
        transcode(&script, &cats(), Some(&tokens())).is_none(),
        "read in full: {text}"
    );
    refusal_reason(&script, &cats(), Some(&tokens())).unwrap_or_default()
}

/// "Must be blocked this turn if able", on the source, a target, every
/// creature of a pump and an animated land; beside a keyword each is its own
/// modifier.
#[test]
fn a_requirement_to_be_blocked_is_given_until_end_of_turn() {
    let must = "Modifier::MustBeBlockedByAtLeastIfAble(1), duration: Duration::UntilEndOfTurn";
    let on_self = read(
        "Types:Creature Mole\nA:AB$ Pump | Cost$ 2 G | Defined$ Self | \
         KW$ HIDDEN CARDNAME must be blocked if able.",
    );
    assert_eq!(
        on_self.abilities,
        [format!(
            "activated!(cost!(\"{{2}}{{G}}\"), &[Effect::ModifySource {{ modifier: {must} }}])"
        )]
    );
    let on_target = read(
        "Types:Sorcery\nA:SP$ Pump | ValidTgts$ Creature | NumAtt$ +2 | NumDef$ +2 | \
         KW$ Trample & HIDDEN CARDNAME must be blocked if able.",
    );
    assert!(
        on_target.abilities[0].contains("keywords: KeywordSet::TRAMPLE")
            && on_target.abilities[0]
                .contains(&format!("Effect::ModifyTargets {{ modifier: {must}")),
        "{}",
        on_target.abilities[0]
    );
    let on_all = read(
        "Types:Sorcery\nA:SP$ PumpAll | ValidCards$ Creature.YouCtrl | NumAtt$ +1 | NumDef$ +1 | \
         KW$ HIDDEN CARDNAME must be blocked if able.",
    );
    assert!(
        on_all.abilities[0].contains(
            "Effect::continuous(&Filter::YOUR_CREATURE, \
             Modifier::MustBeBlockedByAtLeastIfAble(1), Duration::UntilEndOfTurn)"
        ),
        "{}",
        on_all.abilities[0]
    );
    let on_land = read(
        "Types:Instant\nA:SP$ Animate | ValidTgts$ Land.YouCtrl | Power$ 3 | Toughness$ 3 | \
         Types$ Creature | Keywords$ Haste | \
         HiddenKeywords$ CARDNAME can't block. & CARDNAME must be blocked if able.",
    );
    for modifier in [
        "Modifier::AddKeyword(KeywordSet::HASTE)",
        "Modifier::AddKeyword(KeywordSet::CANT_BLOCK)",
        "Modifier::MustBeBlockedByAtLeastIfAble(1)",
    ] {
        assert!(
            on_land.abilities[0].contains(modifier),
            "{modifier}: {}",
            on_land.abilities[0]
        );
    }
}

/// "Return it to your hand unless target opponent pays …": the target only
/// pays, and the card that moves is the one that died.
#[test]
fn a_returning_card_may_be_paid_for_by_a_target_opponent() {
    let card = |cost: &str, rest: &str| {
        format!(
            "Types:Enchantment\n\
             T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | \
             ValidCard$ Creature.YouOwn+Other | TriggerZones$ Battlefield | Execute$ Back\n\
             SVar:Back:DB$ ChangeZone | Defined$ TriggeredNewCardLKICopy | Origin$ Graveyard | \
             Destination$ Hand | UnlessCost$ {cost} | UnlessPayer$ Targeted | \
             ValidTgts$ Opponent | {rest}"
        )
    };
    let hidden = "Hidden$ True | DefinedPlayer$ You";
    let life = read(&card("PayLife<2>", hidden));
    assert!(
        life.abilities[0].contains(
            "&[Effect::PlayerMayPayLifeOr { player: PlayerRel::Chosen, life: Amount::Fixed(2), \
             effect: &Effect::GraveyardToHand { target: TargetSpec::EventObject } }], \
             targets = Some(TargetReq::one(TargetSpec::AnyOpponent))"
        ),
        "{}",
        life.abilities[0]
    );
    let damage = read(&card("DamageYou<2>", hidden));
    assert!(
        damage.abilities[0].contains("cost: &CostPart::DealDamageToYou(2)"),
        "{}",
        damage.abilities[0]
    );
    let another_hand = why(&card(
        "PayLife<2>",
        "Hidden$ True | DefinedPlayer$ Opponent",
    ));
    assert!(another_hand.contains("ChangeZone.Hidden"), "{another_hand}");
}

/// "Whenever a creature with a coin counter on it dies or is put into exile,
/// return that card": the script names both zones it may be in.
#[test]
fn a_card_that_died_or_was_exiled_returns_from_either_zone() {
    let card = |destination: &str| {
        format!(
            "Types:Enchantment\n\
             T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard,Exile | \
             TriggerZones$ Battlefield | ValidCard$ Creature.counters_GE1_COIN | Execute$ Back\n\
             SVar:Back:DB$ ChangeZone | Origin$ Graveyard,Exile | Destination$ {destination} | \
             Defined$ TriggeredNewCardLKICopy | GainControl$ True"
        )
    };
    let body = read(&card("Battlefield"));
    assert!(
        body.abilities[0].starts_with("triggered!(Trigger::DiesOrExiled(&TRIGGER1), &[Effect::MoveAndModify { subject: MoveSubject::Target(TargetSpec::EventObject), expected_origin: None, blink: false, owner_control: false,"),
        "{}",
        body.abilities[0]
    );
    let hand = why(&card("Hand"));
    assert!(hand.contains("graveyard or exile to `Hand`"), "{hand}");
}

/// The reveal of a first draw is a static, each "whenever you reveal" a
/// trigger; "each of your turns" and "each turn" are different statics, and
/// "you may reveal" is none of them.
#[test]
fn a_first_draw_is_revealed_by_a_static_and_seen_by_triggers() {
    let card = |line: &str| {
        format!(
            "Types:Enchantment\n\
             T:Mode$ Drawn | ValidCard$ Card.YouOwn | Number$ 1 | Static$ True | ForReveal$ True | \
             Execute$ Show | TriggerZones$ Battlefield{line}\n\
             SVar:Show:DB$ Reveal | Defined$ You | RevealDefined$ TriggeredCard | \
             RememberRevealed$ True | SubAbility$ WhenLand\n\
             SVar:WhenLand:DB$ ImmediateTrigger | ConditionDefined$ Remembered | \
             ConditionPresent$ Card.Land+YouCtrl | SubAbility$ WhenSpell | Execute$ Draw\n\
             SVar:WhenSpell:DB$ ImmediateTrigger | ConditionDefined$ Remembered | \
             ConditionPresent$ Instant,Sorcery | SubAbility$ Forget | Execute$ Hurt\n\
             SVar:Draw:DB$ Draw\n\
             SVar:Hurt:DB$ DealDamage | ValidTgts$ Any | NumDmg$ 2\n\
             SVar:Forget:DB$ Cleanup | ClearRemembered$ True"
        )
    };
    for (line, modifier) in [
        ("", "Modifier::RevealsFirstDrawEachTurn"),
        (
            " | PlayerTurn$ True",
            "Modifier::RevealsFirstDrawOnOwnTurns",
        ),
    ] {
        let body = read(&card(line));
        assert_eq!(body.abilities.len(), 3);
        assert_eq!(
            body.abilities[0],
            format!("static_ability!(Filter::This, {modifier})")
        );
        assert_eq!(
            body.abilities[1],
            "triggered!(Trigger::DrawRevealed(&Filter::LAND), &[Effect::draw(1)])"
        );
        assert!(
            body.abilities[2]
                .starts_with("triggered!(Trigger::DrawRevealed(&Filter::INSTANT_OR_SORCERY), ")
                && body.abilities[2]
                    .ends_with("targets = Some(TargetReq::one(TargetSpec::AnyTarget)))"),
            "{}",
            body.abilities[2]
        );
    }
    assert_eq!(
        why(&card(" | OptionalDecider$ You")),
        "an optional reveal of the first card drawn"
    );
}

/// "If it's a [filter] card, put it into your hand. Otherwise, you may put it
/// into your graveyard": the first move is nobody's choice, the second is.
#[test]
fn a_revealed_top_card_may_stay_on_top() {
    let card = |rest: &str| {
        format!(
            "Types:Artifact\nA:AB$ Dig | Cost$ 1 T | DigNum$ 1 | Reveal$ True | ChangeNum$ All | \
             ChangeValid$ Creature.cmcLE3 | DestinationZone$ Hand | DestinationZone2$ {rest} | \
             DestZone2Optional$ True"
        )
    };
    let body = read(&card("Graveyard"));
    let ability = &body.abilities[0];
    assert!(
        ability.contains("filter: &REVEALED1, min: 0, max: Amount::Fixed(0), reveal_chosen: false, movement: ChooseMove::None, not_chosen_movement: ChooseMove::Hand")
            && ability.contains("filter: &REVEALED2, min: 0, max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::Graveyard, not_chosen_movement: ChooseMove::None"),
        "{ability}"
    );
    assert!(
        body.statics
            .contains("static REVEALED2: Filter = Filter::And(&[Filter::Not(&"),
        "{}",
        body.statics
    );
    assert!(why(&card("Exile")).contains("no `DestinationZone2$ Graveyard`"));
}

/// "You may spend mana as though it were mana of any color" is the
/// controller's; spent only on some spells, it is another sentence.
#[test]
fn any_color_mana_is_one_players_unless_it_names_what_it_pays_for() {
    let body = read(
        "Types:Artifact\nS:Mode$ ManaConvert | ValidPlayer$ You | ManaConversion$ AnyType->AnyColor",
    );
    assert_eq!(
        body.abilities,
        ["static_ability!(Filter::Any, Modifier::SpendManaAsAnyColor)"]
    );
    let only = read(
        "Types:Enchantment\nS:Mode$ ManaConvert | ValidPlayer$ You | ValidCard$ Planeswalker.YouCtrl | \
         ValidSA$ Spell | ManaConversion$ AnyType->AnyColor",
    );
    assert!(
        only.abilities[0].contains("Modifier::SpendManaOn"),
        "{:?}",
        only.abilities
    );
}

/// A card found face down is linked to its source, and the lines that speak
/// of it play it, put it into the hand when it was not played, or let it be
/// played for as long as it stays exiled.
#[test]
fn a_card_found_face_down_is_the_linked_exile_of_its_source() {
    let search = |next: &str| {
        format!(
            "DB$ ChangeZone | Origin$ Library | Destination$ Exile | ExileFaceDown$ True | \
             ChangeType$ Card | ChangeNum$ 1 | Mandatory$ True | RememberChanged$ True | \
             SubAbility$ {next}"
        )
    };
    let found = "Effect::SearchLibrary { filter: &Filter::Any, finds: &[Find::EXILE_FACE_DOWN], optional: false }";
    let spell = |cap: &str| {
        format!(
            "Types:Sorcery\nK:Bargain\nA:{}\n\
             SVar:Cast:DB$ Play | Defined$ Remembered | ValidSA$ {cap} | Condition$ Bargain | \
             ImprintPlayed$ True | Controller$ You | WithoutManaCost$ True | Optional$ True | \
             Amount$ All | SubAbility$ Else\n\
             SVar:Else:DB$ ChangeZone | Origin$ Exile | Destination$ Hand | Defined$ Remembered | \
             Hidden$ True | ConditionDefined$ Imprinted | ConditionPresent$ Card | \
             ConditionCompare$ EQ0 | SubAbility$ Forget\n\
             SVar:Forget:DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True",
            search("Cast").replacen("DB$", "SP$", 1)
        )
    };
    let body = read(&spell("Spell.cmcLE3"));
    assert_eq!(
        body.abilities[0],
        format!(
            "spell!(&[{found}, Effect::IfCondition {{ condition: Condition::Bargained, then: \
             &[Effect::Play {{ source: PlaySource::LinkedExile, filter: &Filter::Any, \
             controller: PlayerRel::You, count: PlayCount::One, \
             cost: PlayCostMode::WithoutPayingIfManaValueAtMost(3), cast_only: true, copy: false, \
             exile_instead_of_graveyard: false, optional: true }}], otherwise: &[] }}, \
             Effect::ReturnLinkedExile {{ to: ZoneRef::Hand }}])"
        )
    );
    assert!(why(&spell("Spell.Creature")).contains("a play of `ValidSA$ Spell.Creature`"));

    let permanent = read(&format!(
        "Types:Creature Dragon\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | \
         Execute$ Seek\nSVar:Seek:{}\n\
         SVar:Allow:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ May | \
         Duration$ Permanent | ForgetOnMoved$ Exile | SubAbility$ Forget\n\
         SVar:May:Mode$ Continuous | MayPlay$ True | MayLookAt$ You | \
         Affected$ Card.IsRemembered | AffectedZone$ Exile\n\
         SVar:Forget:DB$ Cleanup | ClearRemembered$ True",
        search("Allow")
    ));
    assert_eq!(
        permanent.abilities[0],
        format!(
            "triggered!(Trigger::ETB, &[{found}, Effect::GrantLinkedExilePermission {{ \
             permission: ExilePermission::play(PlayWindow::WhileExiled) }}])"
        )
    );
    let pile = why(&format!(
        "Types:Sorcery\nA:{}",
        search("Forget\nSVar:Forget:DB$ Cleanup | ClearRemembered$ True")
            .replacen("DB$", "SP$", 1)
            .replace("ChangeNum$ 1", "ChangeNum$ 5")
    ));
    assert!(pile.contains("finding 5 cards face down"), "{pile}");
}
