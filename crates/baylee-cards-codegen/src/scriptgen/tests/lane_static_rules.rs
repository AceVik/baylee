//! Lane "statics": sentences read as `Modifier::Rule`, the printed beam me up
//! cost, and beside each the nearest sentence that is still refused.

use super::*;

fn creature(line: &str) -> String {
    format!("Name:Odd Goblin\nManaCost:1 R\nTypes:Creature Goblin\nPT:2/2\n{line}")
}

/// The one ability of an invented creature with this line.
#[track_caller]
fn ability(line: &str) -> String {
    let body = read(&creature(line));
    assert_eq!(body.abilities.len(), 1, "{:?}", body.abilities);
    body.abilities[0].clone()
}

#[test]
fn a_static_ability_names_whom_its_rule_is_about() {
    for (line, filter, rule) in [
        (
            "S:Mode$ IgnoreLegendRule | ValidCard$ Creature",
            "Filter::CREATURE",
            "NoLegendRule",
        ),
        ("S:Mode$ IgnoreLegendRule", "Filter::Any", "NoLegendRule"),
        (
            "S:Mode$ CanBlockIfShadow | ValidAttacker$ Creature.withShadow | ValidBlocker$ Creature.Self",
            "Filter::This",
            "BlocksDespiteShadow",
        ),
        (
            "S:Mode$ CanBlockIfReach | ValidAttacker$ Creature.Goblin | ValidBlocker$ Creature.Self",
            "Filter::This",
            "BlocksAsThoughWithReach(&",
        ),
        (
            "S:Mode$ CantAttach | ValidCard$ Card.Self | Target$ Creature.nonLegendary",
            "Filter::This",
            "CantBeAttachedTo(&",
        ),
        (
            "S:Mode$ ActivateAbilityAsIfHaste | ValidCard$ Creature.YouCtrl+inZoneBattlefield",
            "",
            "ActivatesAsThoughWithHaste",
        ),
        (
            "S:Mode$ CantBeBeamedUp | ValidCard$ Card.Self",
            "Filter::This",
            "CantBeBeamedUp",
        ),
    ] {
        let read = ability(line);
        assert!(
            read.contains(filter) && read.contains(&format!("Modifier::Rule(StaticRule::{rule}")),
            "{line}: {read}"
        );
    }
}

/// "The legend rule doesn't apply to permanents you control" was read before
/// there was a filter, and its cards keep their words.
#[test]
fn the_older_sentence_keeps_its_own_modifier() {
    assert!(
        ability("S:Mode$ IgnoreLegendRule | ValidCard$ Permanent.YouCtrl")
            .contains("Modifier::LegendRuleOff")
    );
}

#[test]
fn a_rule_may_stand_under_a_condition_and_not_under_a_stray_word() {
    let two = ability(
        "S:Mode$ IgnoreLegendRule | ValidCard$ Creature.Goblin | IsPresent$ Creature.Goblin | \
         PresentCompare$ EQ2",
    );
    assert!(
        two.contains("StaticRule::NoLegendRule") && two.contains("AmountCmp::Equal"),
        "{two}"
    );
    for line in [
        "S:Mode$ IgnoreLegendRule | ValidCard$ Creature | OnlyOnce$ True",
        "S:Mode$ CanBlockIfShadow | ValidAttacker$ Creature.Goblin | ValidBlocker$ Creature.Self",
        "S:Mode$ CanBlockIfShadow | ValidAttacker$ Creature.withShadow",
        "S:Mode$ CantAttach | ValidCard$ Card.Self",
        "S:Mode$ CantAttach | ValidCard$ Creature.Goblin | Target$ Card.Self",
        "S:Mode$ CantBeBeamedUp",
    ] {
        assert!(refused(&creature(line)), "{line}");
    }
}

#[test]
fn lands_and_searches_name_their_players() {
    let everyone = ability("S:Mode$ Continuous | Affected$ Player | AdjustLandPlays$ 1");
    assert!(
        everyone.contains(
            "Modifier::Rule(StaticRule::ExtraLandPlays { who: PlayerRel::EachPlayer, count: 1 })"
        ),
        "{everyone}"
    );
    assert!(
        ability("S:Mode$ Continuous | Affected$ You | AdjustLandPlays$ 1")
            .contains("Modifier::ExtraLandDrops(1)")
    );
    let nobody = ability("S:Mode$ Continuous | Affected$ Player | AddKeyword$ CantSearchLibrary");
    assert!(
        nobody.contains(
            "Modifier::Rule(StaticRule::CantSearchLibraries { who: PlayerRel::EachPlayer })"
        ),
        "{nobody}"
    );
    assert!(
        ability("S:Mode$ Continuous | Affected$ Opponent | AddKeyword$ CantSearchLibrary")
            .contains(
                "Modifier::Rule(StaticRule::CantSearchLibraries { who: PlayerRel::EachOpponent })"
            )
    );
}

#[test]
fn another_cost_may_stand_in_for_a_keywords_own() {
    let line = |rest: &str| {
        creature(&format!(
            "S:Mode$ AlternativeCost | {rest}\n\
             SVar:X:Count$ThisTurnActivated_Activated.Equip+YouCtrl"
        ))
    };
    let instead = |rest: &str| read(&line(rest)).abilities[0].clone();
    let first = instead(
        "ValidSA$ Activated.Equip | ValidPlayer$ You | Cost$ 0 | CheckSVar$ X | \
         SVarCompare$ LT1 | Condition$ PlayerTurn | Description$ You may pay {0} instead.",
    );
    assert!(
        first.contains("kind: ActivatedAbilityKind::Equip, cost: &")
            && first.contains("first_each_turn: true")
            && first.contains("Condition::YourTurn"),
        "{first}"
    );
    let story = instead(
        "ValidSA$ Activated.PowerUp | ValidPlayer$ You | Cost$ 0 | Condition$ EnduringStory",
    );
    assert!(
        story.contains("ActivatedAbilityKind::PowerUp")
            && story.contains("first_each_turn: false")
            && story.contains("Condition::EnduringStory"),
        "{story}"
    );
    let cycled = instead(
        "ValidSA$ Activated.Cycling | ValidPlayer$ You | Cost$ Discard<1/CARDNAME> | CostDesc$ 0",
    );
    assert!(cycled.contains("cost!(DiscardSelf)"), "{cycled}");
    for rest in [
        // Counts another keyword's activations, or not the first of them.
        "ValidSA$ Activated.Crew+Vehicle | ValidPlayer$ You | Cost$ 0 | CheckSVar$ X | SVarCompare$ LT1",
        "ValidSA$ Activated.Equip | ValidPlayer$ You | Cost$ 0 | CheckSVar$ X | SVarCompare$ LT2",
        // A cycled card that would stay in the hand.
        "ValidSA$ Activated.Cycling | ValidPlayer$ You | Cost$ 0",
        "ValidSA$ Activated.Equip | ValidPlayer$ Opponent | Cost$ 0",
        "ValidSA$ Activated.Equip | ValidPlayer$ You | ValidCard$ Artifact.Clue | Cost$ 0",
        "ValidSA$ Activated.Boast | ValidPlayer$ You | Cost$ 0",
    ] {
        assert!(refused(&line(rest)), "{rest}");
    }
}

#[test]
fn a_printed_beam_cost_is_a_fact_of_the_card() {
    let spell = |types: &str, lines: &str| {
        format!(
            "Name:Odd Beam\nManaCost:1 W\nTypes:{types}\n{lines}\n\
             A:SP$ GainLife | Defined$ You | LifeAmount$ 3"
        )
    };
    let body = read(&spell("Sorcery", "K:Beam me up:2 W"));
    assert_eq!(body.beam_me_up.as_deref(), Some("Some(mana!(\"{2}{W}\"))"));
    for lines in [
        "K:Beam me up:X W",
        "K:Beam me up:2 W Sac<1/Creature>",
        "K:Beam me up",
        "K:Beam me up:2 W\nK:Beam me up:3",
    ] {
        assert!(refused(&spell("Sorcery", lines)), "{lines}");
    }
}

#[test]
fn a_commander_says_what_its_deck_can_hold() {
    let rules = |line: &str| read(&creature(&format!("DeckRule:{line}"))).deck_rules;
    assert_eq!(
        rules("ColorIdentity:Exempt$ Land | ActiveSection$ Commander | Description$ Any lands."),
        ["DeckRule::AnyIdentity(&[CardPhrase::Types(TypeSet::LAND)])"]
    );
    assert_eq!(
        rules(
            "ColorIdentity:Exempt$ Creature.cmcGE6,Artifact.Creature,Goblin,Basic.Land | \
             ActiveSection$ Commander"
        ),
        [
            "DeckRule::AnyIdentity(&[CardPhrase::TypesFromManaValue(TypeSet::CREATURE, 6), \
             CardPhrase::Types(TypeSet::ARTIFACT.union(TypeSet::CREATURE)), \
             CardPhrase::Subtype(subtypes::creature::GOBLIN), CardPhrase::BasicLand])"
        ]
    );
    assert_eq!(
        rules(
            "ColorIdentity:AllowedAdditionalColor$ 1 | AllowedAdditionalColorType$ Instant,Sorcery \
             | Exempt$ Basic.Land | ActiveSection$ Commander"
        ),
        [
            "DeckRule::OneMoreColor(&[CardPhrase::Types(TypeSet::INSTANT), \
             CardPhrase::Types(TypeSet::SORCERY)])",
            "DeckRule::AnyIdentity(&[CardPhrase::BasicLand])",
        ]
    );
    assert_eq!(
        rules("Size:AdjustMax$ Unlimited | ActiveSection$ Commander"),
        ["DeckRule::NoMaximumSize"]
    );
    for line in [
        "ColorIdentity:Exempt$ Land",
        "ColorIdentity:Exempt$ Land | ActiveSection$ Main",
        "ColorIdentity:Exempt$ Creature.powerGE4 | ActiveSection$ Commander",
        "ColorIdentity:AllowedAdditionalColor$ 2 | AllowedAdditionalColorType$ Instant | \
         ActiveSection$ Commander",
        "ColorIdentity:AllowedAdditionalColor$ 1 | ActiveSection$ Commander",
        "ColorIdentity:ActiveSection$ Commander",
        "Size:AdjustMax$ 200 | ActiveSection$ Commander",
        "Size:AdjustMax$ Unlimited | AdjustMin$ 50 | ActiveSection$ Commander",
        "Copies:AdjustMax$ Unlimited | ActiveSection$ Commander",
    ] {
        assert!(refused(&creature(&format!("DeckRule:{line}"))), "{line}");
    }
}

#[test]
fn only_so_many_creatures_attack_what_says_so() {
    assert_eq!(
        ability("S:Mode$ AttackRestrict | MaxAttackers$ 2 | ValidDefender$ You"),
        "static_ability!(Filter::Any, Modifier::Rule(StaticRule::YouAreAttackedByAtMost(2)))"
    );
    assert_eq!(
        ability("S:Mode$ AttackRestrict | MaxAttackers$ 1 | ValidDefender$ Card.Self"),
        "static_ability!(Filter::This, Modifier::Rule(StaticRule::AttackedByAtMost(1)))"
    );
    assert_eq!(
        ability("S:Mode$ AttackRestrict | MaxAttackers$ 1"),
        "static_ability!(Filter::Any, Modifier::MaxAttackersPerCombat(1))"
    );
    let granted = ability(
        "S:Mode$ Continuous | Affected$ Planeswalker.YouCtrl | AddStaticAbility$ One\n\
         SVar:One:Mode$ AttackRestrict | MaxAttackers$ 1 | ValidDefender$ Card.Self",
    );
    assert!(
        granted.contains("Modifier::GrantStatic")
            && granted.contains("Modifier::Rule(StaticRule::AttackedByAtMost(1))"),
        "{granted}"
    );
    assert!(refused(&creature(
        "S:Mode$ AttackRestrict | MaxAttackers$ 1 | ValidDefender$ Player.Opponent"
    )));
}

#[test]
fn a_power_up_ability_may_be_used_once_more() {
    let line = |least: &str| {
        format!(
            "S:Mode$ Activations | ValidCard$ Permanent.YouCtrl | ValidSA$ Activated.PowerUp | \
             MinLimit$ {least}"
        )
    };
    let more = ability(&line("2"));
    assert!(
        more.contains("Modifier::Rule(StaticRule::PowerUpOnceMore)"),
        "{more}"
    );
    assert!(refused(&creature(&line("3"))));
    assert!(refused(&creature(
        "S:Mode$ Activations | ValidSA$ Activated.Exhaust | ValidPlayer$ You | MinLimit$ -1"
    )));
}

#[test]
fn web_slinging_returns_a_tapped_creature_beside_the_mana() {
    let body = read(&creature("K:Web-slinging:1 G W"));
    let [cost] = body.alternative_costs.as_slice() else {
        panic!("one cost: {:?}", body.alternative_costs);
    };
    assert!(
        cost.starts_with("AlternativeCost { cost: cost!(\"{1}{G}{W}\", ReturnToHand(&")
            && cost.ends_with("condition: AltCondition::Always }"),
        "{cost}"
    );
    assert!(body.statics.contains("Filter::Tapped"), "{}", body.statics);
    for lines in [
        "K:Web-slinging:X G",
        "K:Web-slinging:G Sac<1/Creature>",
        "K:Web-slinging:",
        "K:Web-slinging:G\nK:Evoke:G",
    ] {
        assert!(refused(&creature(lines)), "{lines}");
    }
}

#[test]
fn a_replicate_cost_may_be_granted_with_a_number() {
    let grant = |cost: &str| {
        format!(
            "S:Mode$ Continuous | AddKeyword$ Replicate:{cost} | Affected$ Artifact.YouCtrl+wasCast \
             | AffectedZone$ Stack | EffectZone$ Battlefield"
        )
    };
    let two = ability(&grant("2 U"));
    assert!(
        two.contains("Modifier::GrantReplicate(mana!(\"{2}{U}\"))"),
        "{two}"
    );
    let own = ability(&grant("CardManaCost"));
    assert!(
        own.contains("Modifier::GrantReplicateCardManaCost"),
        "{own}"
    );
    assert!(refused(&creature(&grant("X"))));
    assert!(refused(&creature(&grant("PayLife<2>"))));
}

/// "That token gains haste" is a sentence without an end; "except it has
/// haste" is part of the copy.
#[test]
fn a_token_copy_keeps_the_haste_it_gains() {
    let copy = |riders: &str| {
        ability(&format!(
            "A:AB$ CopyPermanent | Cost$ 2 | ValidTgts$ Artifact {riders} | AtEOT$ Exile"
        ))
    };
    let kept = copy("| PumpKeywords$ Haste");
    assert!(
        kept.contains("haste_until_eot: false")
            && kept.contains("only_found: true")
            && kept.contains("keywords: KeywordSet::HASTE, duration: Duration::Indefinitely"),
        "{kept}"
    );
    let turn = copy("| PumpKeywords$ Haste | PumpDuration$ EOT");
    assert!(
        turn.contains("haste_until_eot: true") && !turn.contains("Indefinitely"),
        "{turn}"
    );
    let part = copy("| AddKeywords$ Haste");
    assert!(
        part.contains("CopyMod::AddKeyword(KeywordSet::HASTE)")
            && part.contains("haste_until_eot: false")
            && !part.contains("Indefinitely"),
        "{part}"
    );
    assert!(refused(&creature(
        "A:AB$ CopyPermanent | Cost$ 2 | ValidTgts$ Artifact | PumpKeywords$ Haste | PumpDuration$ Permanent"
    )));
}

fn sorcery(line: &str) -> String {
    format!("Name:Odd Rite\nManaCost:1 R\nTypes:Sorcery\nA:SP$ Draw\n{line}")
}

#[test]
fn harmonize_is_a_rule_of_the_card_in_its_graveyard() {
    for (script, printed) in [("X 2 G", "{X}{2}{G}"), ("5 G U R", "{5}{G}{U}{R}")] {
        let all = read(&sorcery(&format!("K:Harmonize:{script}")))
            .abilities
            .join("\n");
        let said = format!(
            "static_ability!(Filter::This, Modifier::Harmonize(mana!(\"{printed}\")), \
             zone = ZoneRef::Graveyard)"
        );
        assert!(all.contains(&said), "{all}");
    }
    assert!(refused(&sorcery("K:Harmonize:Discard<1/Card>")));
    assert!(refused(&sorcery("K:Harmonize:")));
    assert!(refused(&creature("K:Harmonize:2 G")), "no spell card");
}

#[test]
fn recover_returns_the_card_or_exiles_it() {
    let body = read(&sorcery("K:Recover:1 G"));
    let line = body.abilities.join("\n");
    for part in [
        "Trigger::Dies(&RECOVER",
        "each: mana!(\"{1}{G}\"), times: Amount::Fixed(1)",
        "unpaid: &[Effect::ExileSource]",
        "zone = TriggerZone::Graveyard",
    ] {
        assert!(line.contains(part), "{line}");
    }
    let life = ability(
        "K:Recover:PayLife<X/half your life, rounded up>\nSVar:X:Count$YourLifeTotal/HalfUp",
    );
    assert!(
        life.contains("Effect::PlayerMayPayLifeThen { player: PlayerRel::You, life: ")
            && life.contains("then: &[Effect::ExileSource]"),
        "{life}"
    );
    assert!(refused(&sorcery("K:Recover:X G")));
    assert!(refused(&sorcery("K:Recover:Sac<1/Creature>")));
}

#[test]
fn increment_asks_about_the_mana_spent() {
    assert_eq!(
        ability("K:Increment"),
        "triggered!(Trigger::SpellCast(&Filter::ControlledByYou), \
         &[Effect::AddCounter { kind: CounterKind::P1P1, amount: Amount::Fixed(1) }], \
         condition = Some(Condition::EventManaSpentAboveStats))"
    );
}

/// One keyword line stands for the sentence the card prints twice over.
#[test]
fn haunt_writes_its_effect_out() {
    let life = "\nSVar:TrigLife:DB$ GainLife | Defined$ You | LifeAmount$ 2";
    let body = read(&creature(&format!("K:Haunt:TrigLife{life}")));
    let all = body.abilities.join("\n");
    assert_eq!(body.abilities.len(), 3, "{all}");
    for part in [
        "triggered!(Trigger::Dies(&Filter::This), &[Effect::ExileSourceHaunting], \
         targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))))",
        "Trigger::ETB",
        "zone = TriggerZone::Exile",
    ] {
        assert!(all.contains(part), "{all}");
    }
    assert!(
        (all.clone() + &body.statics).contains("Filter::HauntedBySource"),
        "{all}\n{}",
        body.statics
    );

    let body = read(&format!(
        "Name:Odd Rite\nManaCost:1 R\nTypes:Sorcery\nK:Haunt:TrigLife{life}"
    ));
    let all = body.abilities.join("\n");
    assert_eq!(body.abilities.len(), 3, "{all}");
    assert!(
        all.contains("spell!(&[Effect::gain_life(2)])")
            && all.contains("Trigger::PutIntoGraveyard { origin: Some(ZoneRef::Stack)")
            && body.statics.contains("Filter::LastResolved"),
        "{all}\n{}",
        body.statics
    );
    assert!(refused(&creature("K:Haunt:TrigNone")));
}

/// Each mode carries escalate's cost, and that it is owed beyond the first.
#[test]
fn escalate_prices_every_mode_beyond_the_first() {
    let card = |cost: &str, most: u8| {
        format!(
            "Name:Odd Alliance\nManaCost:1 W\nTypes:Instant\nK:Escalate:{cost}\n\
             A:SP$ Charm | MinCharmNum$ 1 | CharmNum$ {most} | Choices$ DBGain,DBDraw\n\
             SVar:DBGain:DB$ GainLife | Defined$ You | LifeAmount$ 4\n\
             SVar:DBDraw:DB$ Draw | Defined$ You | NumCards$ 1"
        )
    };
    let body = read(&card("1 W", 2));
    let all = body.abilities.join("\n");
    assert_eq!(
        all.matches("additional_cost = Some(mana!(\"{1}{W}\")), escalate = true)")
            .count(),
        2,
        "{all}"
    );
    assert!(refused(&card("Discard<1/Card>", 2)));
    assert!(refused(&card("2", 1)));
}

/// "You may cast this as though it had flash. If you cast it any time a sorcery
/// couldn't have been cast, …": the permission and the rule about it.
#[test]
fn flash_at_the_price_of_a_sacrifice() {
    let body = read(
        "Name:Odd Armor\nManaCost:1 G\nTypes:Enchantment Aura\nK:MayFlashSac\n\
         K:Enchant:Creature\nS:Mode$ Continuous | Affected$ Creature.EnchantedBy | AddPower$ 2",
    );
    let all = body.abilities.join("\n");
    assert!(
        all.contains(
            "static_ability!(Filter::This, Modifier::GrantFlash { who: PlayerRel::You, \
             filter: &Filter::This }, zone = ZoneRef::NotBattlefield)"
        ) && all.contains("Modifier::Rule(StaticRule::SacrificedAfterFlash)"),
        "{all}"
    );
}

/// On a spell ascend is the first of its instructions (CR 702.131a).
#[test]
fn a_spell_ascends_before_it_does_anything_else() {
    let body = read(&sorcery("K:Ascend"));
    assert_eq!(
        body.abilities,
        ["spell!(&[Effect::Ascend, Effect::draw(1)])"]
    );
    assert_eq!(body.keywords, ["KeywordSet::ASCEND"]);
}

/// "The same name as this" is asked of the permanent that says it; beside a
/// target or a remembered card the word means that card's name.
#[test]
fn the_same_name_as_this_permanent() {
    let body = read(
        "Name:Test Card\nManaCost:1 G\nTypes:Creature Elf\nPT:2/2\n\
         A:AB$ PumpAll | Cost$ R | NumAtt$ +3 | NumDef$ +3 | ValidCards$ Creature.sameName",
    );
    assert!(
        body.statics.contains("Filter::SameNameAsSource"),
        "{}",
        body.statics
    );
    assert!(refused(
        "Name:Test Card\nManaCost:1 G\nTypes:Creature Elf\nPT:2/2\n\
         A:AB$ Pump | Cost$ R | NumAtt$ +3 | ValidTgts$ Creature | SubAbility$ Rest\n\
         SVar:Rest:DB$ PumpAll | NumAtt$ +3 | ValidCards$ Targeted.sameName"
    ));
}

/// The colour chosen as it entered replaces its colours; with nothing chosen
/// the word has no meaning.
#[test]
fn a_permanent_is_the_chosen_color() {
    let golem = "Name:Test Card\nManaCost:6\nTypes:Artifact Creature Golem\nPT:4/4\n\
        K:ETBReplacement:Other:ChooseColor\nSVar:ChooseColor:DB$ ChooseColor | Defined$ You\n\
        S:Mode$ Continuous | AffectedDefined$ Self | SetColor$ ChosenColor";
    assert_eq!(
        read(golem).abilities,
        ["static_ability!(Filter::This, Modifier::SetColorToChosen)"]
    );
    let nothing = golem.replace("K:ETBReplacement:Other:ChooseColor\n", "");
    assert!(refused(&nothing));
}

/// "Spend mana as though …" that names the spells or the abilities.
#[test]
fn mana_of_any_color_for_some_spells_and_abilities() {
    let ability = |line: &str| read(&creature(line)).abilities.join("");
    assert_eq!(
        ability(
            "S:Mode$ ManaConvert | ValidPlayer$ You | ValidCard$ Card.YouDontOwn+YouCtrl \
             | ValidSA$ Spell,Activated | ManaConversion$ AnyType->AnyColor"
        ),
        "static_ability!(Filter::Any, Modifier::SpendManaOn { \
         filter: &Filter::Not(&Filter::OwnedByYou), spells: true, abilities: true, \
         from: None, any_type: false })"
    );
    assert_eq!(
        ability(
            "S:Mode$ ManaConvert | ValidPlayer$ You | ValidCard$ Card.Self \
             | ValidSA$ Activated | ManaConversion$ Blue->AnyColor"
        ),
        "static_ability!(Filter::Any, Modifier::SpendManaOn { filter: &Filter::This, \
         spells: false, abilities: true, from: Some(ManaColor::Blue), any_type: false })"
    );
    assert!(refused(&creature(
        "S:Mode$ ManaConvert | ValidPlayer$ You | ManaConversion$ White->AnyColor nonWhite<-C"
    )));
}

/// What takes every ability and gives one: the loss stands first, and the
/// card types that replace the others are said as such.
#[test]
fn an_aura_that_leaves_one_ability() {
    let aura = |line: &str, svars: &str| {
        read(&format!(
            "Name:Test Card\nManaCost:2 U\nTypes:Enchantment Aura\nK:Enchant:Creature\n{line}\n{svars}"
        ))
        .abilities
    };
    let moon = aura(
        "S:Mode$ Continuous | AffectedDefined$ Enchanted | SetColor$ Colorless | AddType$ Land \
         | RemoveCardTypes$ True | RemoveAllAbilities$ True | AddAbility$ ABMana",
        "SVar:ABMana:AB$ Mana | Cost$ T | Produced$ C",
    )
    .join("\n");
    let at = |word: &str| moon.find(word).unwrap_or_else(|| panic!("{word}: {moon}"));
    at("Modifier::BecomeOnly { types: TypeSet::LAND, subtypes: &[] }");
    at("Modifier::SetColor(ColorSet::EMPTY)");
    assert!(at("Modifier::LoseAllOtherAbilities") < at("Modifier::GrantActivated"));
    let insect = aura(
        "S:Mode$ Continuous | AffectedDefined$ Enchanted | SetPower$ 0 | SetToughness$ 1 \
         | AddType$ Artifact & Creature & Wizard | RemoveCreatureTypes$ True \
         | RemoveCardTypes$ True | RemoveAllAbilities$ True | AddKeyword$ Indestructible",
        "",
    )
    .join("\n");
    assert!(
        insect.contains("subtypes: &[subtypes::creature::WIZARD]"),
        "{insect}"
    );
    assert!(insect.contains("KeywordSet::INDESTRUCTIBLE"), "{insect}");
}

/// Crewing with toughness, loyalty twice a turn, equip at instant speed, a
/// spell nobody copies: each names whom it is said of.
#[test]
fn four_more_rules() {
    let ability = |line: &str| read(&creature(line)).abilities.join("");
    for (line, says) in [
        (
            "S:Mode$ TapPowerValue | ValidSA$ Activated.Crew+Vehicle | ValidCard$ Card.Self \
             | Value$ Toughness",
            "static_ability!(Filter::This, Modifier::Rule(StaticRule::TapsWithPower { \
             uses: &[TapUse::CrewVehicle], value: TapPower::Toughness }))",
        ),
        (
            "S:Mode$ TapPowerValue | ValidSA$ Activated.Crew+Vehicle,Activated.Saddle+Mount \
             | ValidCard$ Card.Self | Value$ 2",
            "static_ability!(Filter::This, Modifier::CrewSaddlePowerBonus(2))",
        ),
        (
            "S:Mode$ NumLoyaltyAct | ValidCard$ Card.Self | Twice$ True",
            "static_ability!(Filter::This, Modifier::Rule(StaticRule::LoyaltyTwice))",
        ),
        (
            "S:Mode$ CastWithFlash | ValidSA$ Activated.Equip | Caster$ You",
            "static_ability!(Filter::Any, Modifier::Rule(StaticRule::EquipsAsAnInstant))",
        ),
    ] {
        assert_eq!(ability(line), says);
    }
    assert!(refused(&creature(
        "S:Mode$ TapPowerValue | ValidSA$ Activated.Station | ValidCard$ Card.Self \
         | Value$ Toughness"
    )));
    assert!(
        read(&sorcery(
            "S:Mode$ CantBeCopied | ValidCard$ Card.Self | EffectZone$ Stack"
        ))
        .abilities
        .contains(
            &"static_ability!(Filter::This, Modifier::Rule(StaticRule::CantBeCopied), \
              zone = ZoneRef::Stack)"
                .to_string()
        )
    );
}

/// Who can't play which land, and who can't activate which ability; the older
/// words for either keep theirs.
#[test]
fn bans_on_land_plays_and_activations() {
    let one = |line: &str| {
        let body = read(&creature(line));
        format!("{}{}", body.statics, body.abilities.join(""))
    };
    let rule = |of: &str| format!("static_ability!(Filter::Any, Modifier::Rule(StaticRule::{of}))");
    for (line, says) in [
        (
            "S:Mode$ CantPlayLand | Player$ You",
            "CantPlayLands { who: PlayerRel::You, cards: &Filter::Any }",
        ),
        (
            "S:Mode$ CantBeActivated | ValidSA$ Activated.Cycling",
            "CantActivate { who: PlayerRel::EachPlayer, sources: &Filter::Any, \
             which: Activations::Of(ActivatedAbilityKind::Cycling) }",
        ),
        (
            "S:Mode$ CantBeActivated | ValidCard$ Card | Activator$ Player.!Active",
            "CantActivate { who: PlayerRel::NonactivePlayers, sources: &Filter::Any, \
             which: Activations::Every }",
        ),
        (
            "S:Mode$ CantBeActivated | Activator$ Player | ValidCard$ Planeswalker \
             | ValidSA$ Activated.Loyalty",
            "CantActivate { who: PlayerRel::EachPlayer, sources: &Filter::PLANESWALKER, \
             which: Activations::Loyalty }",
        ),
    ] {
        assert_eq!(one(line), rule(says));
    }
    for (line, zone) in [
        (
            "S:Mode$ CantPlayLand | ValidCard$ Land | Player$ Opponent | Origin$ Graveyard",
            "Graveyard",
        ),
        ("S:Mode$ CantPlayLand | Player$ You | Origin$ Hand", "Hand"),
        (
            "S:Mode$ CantBeActivated | ValidCard$ Card | AffectedZone$ Graveyard",
            "Graveyard",
        ),
    ] {
        let said = one(line);
        assert!(
            said.contains(&format!("Filter = Filter::InZone(ZoneRef::{zone});")),
            "{said}"
        );
    }
    assert!(one("S:Mode$ CantPlayLand").contains("Modifier::PlayersCantPlay(&Filter::LAND)"));
    assert!(refused(&creature(
        "S:Mode$ CantPlayLand | Player$ Opponent.withMoreLandsThanYou"
    )));
    assert!(refused(&creature(
        "S:Mode$ CantBeActivated | ValidCard$ Card | ValidSA$ Activated.Outlast"
    )));
}

/// Three and four bans in one sentence, and a spell cast out of turn.
#[test]
fn joined_bans_and_the_players_whose_turn_it_is_not() {
    let all = |line: &str| read(&creature(line)).abilities.join("\n");
    let bound = all(
        "S:Mode$ CantAttack,CantBlock,CantCrew,CantBeActivated | ValidCard$ Creature.YouCtrl \
         | ValidSA$ Activated.!ManaAbility",
    );
    for part in [
        "KeywordSet::CANT_ATTACK.union(KeywordSet::CANT_BLOCK)",
        "Modifier::Rule(StaticRule::CantCrew)",
        "Modifier::CantActivateNonMana",
    ] {
        assert!(bound.contains(part), "{part}: {bound}");
    }
    let winds = all(
        "S:Mode$ CantAttack,CantBlock,CantBeActivated | ValidCard$ Creature.withFlying \
         | ValidSA$ Activated.hasTapCost | AffectedZone$ Battlefield",
    );
    assert!(
        winds.contains("which: Activations::WithTapSymbol"),
        "{winds}"
    );
    let own_turn = all("S:Mode$ CantBeCast | ValidCard$ Card | Caster$ Player.!Active");
    assert_eq!(
        own_turn,
        "static_ability!(Filter::Any, Modifier::PlayersCantCast { \
         who: PlayerRel::NonactivePlayers, filter: &Filter::Any })"
    );
    let watcher = read(&creature(
        "T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ Player.!Active \
         | TriggerZones$ Battlefield | Execute$ Gain\n\
         SVar:Gain:DB$ GainLife | LifeAmount$ 1",
    ));
    assert!(
        watcher
            .statics
            .contains("Filter::Not(&Filter::ControlledByActivePlayer)"),
        "{}",
        watcher.statics
    );
    let solfatara = read(
        "Name:Odd Rite\nManaCost:1 R\nTypes:Instant\n\
         A:SP$ Effect | ValidTgts$ Player | StaticAbilities$ NoLand | RememberObjects$ Targeted\n\
         SVar:NoLand:Mode$ CantPlayLand | Player$ Player.IsRemembered",
    );
    assert!(
        solfatara.abilities[0].contains("StaticRule::CantPlayLands { who: PlayerRel::Chosen"),
        "{:?}",
        solfatara.abilities
    );
}

/// Compleated on the card itself, gravestorm as the cast trigger it is, paradigm
/// behind the rest of the spell and only on one text.
#[test]
fn compleated_gravestorm_and_paradigm() {
    let walker = read(
        "Name:Odd Walker\nManaCost:1 GP\nTypes:Legendary Planeswalker Odd\nLoyalty:4\n\
         K:Compleated\n\
         A:AB$ GainLife | Cost$ AddCounter<1/LOYALTY> | Planeswalker$ True | LifeAmount$ 1",
    );
    assert!(
        walker.abilities.iter().any(|ability| ability
            == "static_ability!(Filter::This, Modifier::Rule(StaticRule::Compleated))"),
        "{:?}",
        walker.abilities
    );
    let grave = read(
        "Name:Odd Grave\nManaCost:2 B\nTypes:Sorcery\nK:Gravestorm\n\
         A:SP$ GainLife | LifeAmount$ 1",
    );
    let copies = grave
        .abilities
        .iter()
        .find(|ability| ability.contains("CopySpellOrAbility"))
        .expect("the trigger");
    for part in [
        "Trigger::SpellCast(&Filter::This)",
        "from: Some(ZoneRef::Battlefield), to: ZoneRef::Graveyard",
        "owner_or_ctrl: PlayerRel::EachPlayer",
    ] {
        assert!(copies.contains(part), "{part}: {copies}");
    }
    let lesson = |types: &str, more: &str| {
        format!(
            "Name:Odd Lesson\nManaCost:2 G\nTypes:{types}\n\
             A:SP$ GainLife | LifeAmount$ 3\nK:Paradigm{more}"
        )
    };
    assert_eq!(
        read(&lesson("Sorcery Lesson", "")).abilities,
        ["spell!(&[Effect::gain_life(3), Effect::Paradigm, Effect::ExileSource])".to_string()]
    );
    assert!(refused(&lesson(
        "Sorcery Lesson",
        "\nA:SP$ GainLife | LifeAmount$ 4"
    )));
    assert!(refused(&lesson("Creature Goblin\nPT:1/1", "")));
}

/// Cycling and typecycling given to cards in a hand are the ability the keyword
/// is, for the cards the sentence names.
#[test]
fn cycling_granted_to_cards_in_a_hand() {
    let own = read(&creature(
        "S:Mode$ Continuous | Affected$ Land.YouOwn | AffectedZone$ Hand | AddKeyword$ Cycling:R",
    ));
    let grant = own.abilities.join("\n");
    assert!(
        grant.starts_with("static_ability!(")
            && grant.contains("Filter::OwnedByYou")
            && grant.contains("Modifier::GrantActivatedDefinition(&GRANTED_ACTIVATED_"),
        "{grant}"
    );
    assert!(
        own.statics.contains("DiscardSelf")
            && own
                .statics
                .contains("&[Effect::draw(1)], zone = ActivationZone::Hand"),
        "{}",
        own.statics
    );
    let slivers = read(&creature(
        "S:Mode$ Continuous | Affected$ Goblin | EffectZone$ Battlefield | AffectedZone$ Hand \
         | AddKeyword$ TypeCycling:Goblin:3",
    ));
    assert!(
        slivers.statics.contains("Effect::SearchLibrary")
            && slivers.statics.contains("zone = ActivationZone::Hand"),
        "{}",
        slivers.statics
    );
    assert!(refused(&creature(
        "S:Mode$ Continuous | Affected$ Land.YouOwn | AffectedZone$ Hand | AddKeyword$ Cycling:R \
         | Condition$ Threshold",
    )));
}
