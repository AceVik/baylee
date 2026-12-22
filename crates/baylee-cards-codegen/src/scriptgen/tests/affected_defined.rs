//! The upstream split of an object definition and its validity restriction.
use super::*;

fn ability(selection: &str) -> String {
    format!(
        "Name:Test\nTypes:Enchantment\nS:Mode$ Continuous | {selection} | AddPower$ -2 | AddToughness$ -1"
    )
}

#[test]
fn defined_objects_preserve_legacy_filters_and_modifiers() {
    for (defined, relation) in [
        ("Self", "Self"),
        ("Enchanted", "EnchantedBy"),
        ("Equipped", "EquippedBy"),
        ("AttachedBy Self", "AttachedBy"),
    ] {
        for base in [
            "Card",
            "Creature",
            "Land",
            "Creature.YouCtrl",
            "Creature,Artifact",
        ] {
            let old = base
                .split(',')
                .map(|part| {
                    let (base, tail) = part.split_once('.').unwrap_or((part, ""));
                    if tail.is_empty() {
                        format!("{base}.{relation}")
                    } else {
                        format!("{base}.{relation}+{tail}")
                    }
                })
                .collect::<Vec<_>>()
                .join(",");
            let legacy = read(&ability(&format!("Affected$ {old}")));
            let modern = read(&ability(&format!(
                "AffectedDefined$ {defined} | Affected$ {base}"
            )));
            assert_eq!(legacy.abilities, modern.abilities, "{defined}: {base}");
            assert_eq!(modern.abilities.len(), 1);
        }
        assert_eq!(
            read(&ability(&format!("AffectedDefined$ {defined}"))).abilities,
            read(&ability(&format!("Affected$ Card.{relation}"))).abilities,
        );
    }
    assert!(
        read(&ability("AffectedDefined$ Enchanted | Affected$ Creature")).abilities[0]
            .contains("Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource])")
    );
}

#[test]
fn unsupported_definitions_and_validity_never_widen_the_selection() {
    for defined in [
        "EffectSource",
        "AttachedBy Remembered",
        "Remembered",
        "Unknown",
    ] {
        let script = ability(&format!("AffectedDefined$ {defined} | Affected$ Creature"));
        assert!(refused(&script), "{defined}");
        assert!(format!("{:?}", refusal_reason(&parse(&script), &cats(), None)).contains(defined));
    }
    for extra in [
        " | Affected$ Player",
        " | Affected$ Creature.Unknown",
        " | Unexpected$ True",
    ] {
        assert!(refused(&ability(&format!("AffectedDefined$ Self{extra}"))));
    }
}

#[test]
fn wave23a_modified_filter_atoms_and_conditions() {
    // Positive & negated `modified` / `isModified` / `nonModified` atoms on statics.
    for atom in ["modified", "isModified", "IsModified"] {
        let out = read(&ability(&format!("Affected$ Creature.{atom}+YouCtrl")));
        assert!(
            out.abilities[0].contains("Filter::Modified"),
            "{atom}: {:?}",
            out.abilities
        );
    }
    for atom in ["!modified", "nonModified", "!isModified", "!IsModified"] {
        let out = read(&ability(&format!("Affected$ Creature.{atom}+YouCtrl")));
        assert!(
            out.abilities[0].contains("Filter::Not(&Filter::Modified)"),
            "{atom}: {:?}",
            out.abilities
        );
    }

    // Targeted spell + Aura enchant + dies trigger + `Count$Valid` with `modified`.
    let tgt = read(
        "Name:ModBolt\nManaCost:1 R\nTypes:Instant\n\
         A:SP$ DealDamage | ValidTgts$ Creature.modified | NumDmg$ 3",
    );
    assert!(
        tgt.statics.contains("Filter::Modified"),
        "{} / {:?}",
        tgt.statics,
        tgt.abilities
    );

    let dies = read(
        "Name:ModScavenger\nManaCost:2 B\nTypes:Creature Rogue\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | \
         ValidCard$ Creature.YouCtrl+modified+!token | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        dies.statics.contains("Filter::Modified") || dies.abilities[0].contains("Filter::Modified"),
        "{} / {:?}",
        dies.statics,
        dies.abilities
    );

    let count_valid = read(
        "Name:ModPulse\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ GainLife | LifeAmount$ X\n\
         SVar:X:Count$Valid Creature.modified+YouCtrl",
    );
    assert!(
        count_valid.statics.contains("Filter::Modified")
            || count_valid.abilities[0].contains("Filter::Modified"),
        "{} / {:?}",
        count_valid.statics,
        count_valid.abilities
    );

    // `ConditionPresent$ Creature.YouCtrl+modified` canonicalizes to `YOUR_MODIFIED_CREATURE`.
    for present in [
        "Creature.YouCtrl+modified",
        "Creature.modified+YouCtrl",
        "Creature.YouCtrl+isModified",
    ] {
        let cond_spell = read(&format!(
            "Name:ModFlare\nManaCost:1 R\nTypes:Instant\n\
             A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 3 | SubAbility$ DBBonus\n\
             SVar:DBBonus:DB$ DealDamage | Defined$ TargetedController | NumDmg$ 2 | \
             ConditionPresent$ {present}"
        ));
        assert!(
            cond_spell.abilities[0]
                .contains("Condition::ControlCount(&Filter::YOUR_MODIFIED_CREATURE, 1)"),
            "{present}: {:?}",
            cond_spell.abilities
        );
    }
}

#[test]
fn wave28_optional_decider_triggers() {
    // Non-You OptionalDecider$ on non-self ChangesZone -> Effect::MayDoFor(ControllerOfEvent).
    let dies_may = read(
        "Name:SharedGrief\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature | \
         TriggerZones$ Battlefield | Execute$ TrigDraw | OptionalDecider$ TriggeredCardController\n\
         SVar:TrigDraw:DB$ Draw | Defined$ TriggeredCardController | NumCards$ 1",
    );
    assert_eq!(
        dies_may.abilities,
        [
            "triggered!(Trigger::Dies(&Filter::CREATURE), &[Effect::MayDoFor { \
             player: PlayerRel::ControllerOfEvent, \
             effects: &[Effect::DrawCardsFor { amount: Amount::Fixed(1), who: PlayerRel::ControllerOfEvent }] }])"
        ]
    );

    // Single-source combat damage trigger -> TriggeredSourceController maps cleanly.
    let combat_may = read(
        "Name:SpyMaster\nManaCost:1 G U\nTypes:Creature Rogue\nPT:2/2\n\
         T:Mode$ DamageDone | ValidSource$ Creature | ValidTarget$ Opponent | CombatDamage$ True | \
         OptionalDecider$ TriggeredSourceController | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ TriggeredSourceController",
    );
    assert_eq!(
        combat_may.abilities,
        [
            "triggered!(Trigger::DealsCombatDamageToOpponent(&Filter::CREATURE), &[Effect::MayDoFor { \
             player: PlayerRel::ControllerOfEvent, \
             effects: &[Effect::DrawCardsFor { amount: Amount::Fixed(1), who: PlayerRel::EventSourceController }] }])"
        ]
    );

    // AttackersDeclared AttackedTarget$ Player.EnchantedBy + TriggeredAttackingPlayer.
    let mut rich_cats = cats();
    rich_cats.enchantment.push("Aura".into());
    rich_cats.enchantment.push("Curse".into());
    rich_cats.creature.push("Zombie".into());
    rich_cats.normalize();
    let tok_lookup = TokenLookup::held(&[(
        "b_2_2_zombie",
        "Name:Zombie\nTypes:Creature Zombie\nColors:black\nPT:2/2",
    )]);
    let curse = transcode(
        &parse(
            "Name:GraveCurse\nManaCost:2 B\nTypes:Enchantment Aura Curse\nK:Enchant:Player\n\
             T:Mode$ AttackersDeclared | Execute$ TrigToken | TriggerZones$ Battlefield | \
             AttackedTarget$ Player.EnchantedBy | OptionalDecider$ TriggeredAttackingPlayer\n\
             SVar:TrigToken:DB$ Token | TokenOwner$ TriggeredAttackingPlayer | TokenScript$ b_2_2_zombie",
        ),
        &rich_cats,
        Some(&tok_lookup),
    )
    .expect("curse token optional trigger");
    assert!(
        curse.abilities.iter().any(|a| {
            a.contains("Trigger::PlayerAttacked(PlayerRel::EnchantedPlayer)")
                && a.contains("Effect::MayDoFor { player: PlayerRel::EventPlayer,")
                && a.contains("Effect::CreateTokensFor { player: PlayerRel::EventPlayer")
        }),
        "{:?}",
        curse.abilities
    );
    // Tapped, that player's token says so; attacking under a player who is
    // not you is a sentence with no effect of its own.
    let tapped = "Name:TappedCurse\nManaCost:2 B\nTypes:Enchantment Aura Curse\nK:Enchant:Player\n\
                 T:Mode$ AttackersDeclared | Execute$ TrigToken | TriggerZones$ Battlefield | \
                 AttackedTarget$ Player.EnchantedBy | OptionalDecider$ TriggeredAttackingPlayer\n\
                 SVar:TrigToken:DB$ Token | TokenOwner$ TriggeredAttackingPlayer | TokenTapped$ True | TokenScript$ b_2_2_zombie";
    let curse = transcode(&parse(tapped), &rich_cats, Some(&tok_lookup)).expect("tapped token");
    assert!(
        curse
            .abilities
            .iter()
            .any(|a| a.contains("who: PlayerRel::EventPlayer, tapped: true, attacking: false")),
        "{:?}",
        curse.abilities
    );
    let attacking = tapped.replace("TokenTapped$ True", "TokenAttacking$ True");
    assert!(transcode(&parse(&attacking), &rich_cats, Some(&tok_lookup)).is_none());
}

#[test]
fn wave28_oath_triggers_and_refusals() {
    // Upkeep opponent-comparison triggers (`Player.OpponentToActive+withMore*ThanActive`).
    let land_oath = read(
        "Name:LandOath\nManaCost:1 W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Player | Execute$ S | TriggerZones$ Battlefield\n\
         SVar:S:DB$ ChangeZone | TargetingPlayer$ TriggeredPlayer | ValidTgts$ Player.OpponentToActive+withMoreLandsThanActive | \
         DefinedPlayer$ TriggeredPlayer | Chooser$ TriggeredPlayer | Origin$ Library | Destination$ Battlefield | \
         ChangeType$ Land.Basic | ChangeTypeDesc$ basic land | Optional$ True | ShuffleNonMandatory$ True",
    );
    assert_eq!(
        land_oath.abilities,
        [
            "triggered!(Trigger::StepBegin { step: StepKind::Upkeep, whose: PlayerRel::EachPlayer }, \
             &[Effect::SearchLibraryOf { library: PlayerRel::EventPlayer, owner_searches: true, \
             filter: &Filter::BASIC_LAND, mana_value: None, finds: &[Find::BATTLEFIELD], optional: true }], \
             targets = Some(TargetReq::one(TargetSpec::OpponentWithMoreThanActivePlayer(&Filter::LAND)).chosen_by_event_player()))"
        ]
    );

    let creature_oath = read(
        "Name:CreatureOath\nManaCost:1 G\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | Execute$ O | TriggerZones$ Battlefield\n\
         SVar:O:DB$ Pump | TargetingPlayer$ TriggeredPlayer | ValidTgts$ Player.OpponentToActive+withMoreCreaturesThanActive | \
         IsCurse$ True | SubAbility$ D\n\
         SVar:D:DB$ DigUntil | Defined$ TriggeredPlayer | Valid$ Creature | ValidDescription$ creature card | \
         FoundDestination$ Battlefield | RevealedDestination$ Graveyard | Optional$ True",
    );
    assert_eq!(
        creature_oath.abilities,
        [
            "triggered!(Trigger::StepBegin { step: StepKind::Upkeep, whose: PlayerRel::EachPlayer }, \
             &[Effect::MayDoFor { player: PlayerRel::EventPlayer, effects: &[Effect::RevealUntilThen { \
             library: PlayerRel::EventPlayer, filter: &Filter::CREATURE, count: Amount::Fixed(1), \
             max_revealed: None, exile_while_revealing: false, \
             found: RevealUntilFound::Battlefield { tapped: false, under_your_control: false }, \
             rest: RevealUntilRest::Graveyard, then: &[] }] }], \
             targets = Some(TargetReq::one(TargetSpec::OpponentWithMoreThanActivePlayer(&Filter::CREATURE)).chosen_by_event_player()))"
        ]
    );

    // Honest refusal boundaries preserved.
    for bad in [
        // DamageDone targeting a creature binds EventObject to recipient, not source.
        "Name:BadDmgTargetCtrl\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ DamageDone | ValidSource$ Creature | ValidTarget$ Creature | CombatDamage$ True | \
         OptionalDecider$ TriggeredSourceController | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ TriggeredSourceController",
        // Conflicting Optional$ No with OptionalDecider$.
        "Name:BadOptNo\nManaCost:1 G\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature | \
         OptionalDecider$ TriggeredCardController | Optional$ No | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ TriggeredCardController",
        // TargetingPlayer$ TriggeredPlayer on targeted may-trigger stays refused.
        "Name:BadTargetPlayerMay\nManaCost:3 G\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | OptionalDecider$ TriggeredPlayer | Execute$ P\n\
         SVar:P:DB$ PutCounter | ValidTgts$ Creature | CounterType$ P1P1 | CounterNum$ 1 | \
         TargetingPlayer$ TriggeredPlayer | Placer$ TriggeredPlayer",
        // Unmodeled life/graveyard comparison targets stay refused.
        "Name:BadLifeOath\nManaCost:1 R\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | OptionalDecider$ TriggeredPlayer | Execute$ D\n\
         SVar:D:DB$ DealDamage | TargetingPlayer$ TriggeredPlayer | \
         ValidTgts$ Player.OpponentToActive+hasMoreLifeThanActive | NumDmg$ 1",
        // Per-card Any -> Graveyard trigger without a DSL Trigger variant stays refused.
        "Name:BadAnyToGy\nManaCost:1 G\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Card.Black+!token+OppOwn | \
         TriggerZones$ Battlefield | OptionalDecider$ You | Execute$ D\n\
         SVar:D:DB$ Draw | Defined$ You | NumCards$ 1",
        // Filter atoms without DSL variants (`sharesNameWith TriggeredCard`, `Affected$ You` Shroud).
        "Name:BadSharesName\nManaCost:1 W W\nTypes:Enchantment\n\
         T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ Player | Execute$ G\n\
         SVar:G:DB$ GainLife | Defined$ TriggeredActivator | LifeAmount$ X\n\
         SVar:X:Count$ValidGraveyard Card.sharesNameWith TriggeredCard",
        "Name:BadYouShroud\nManaCost:2 W W\nTypes:Enchantment\n\
         S:Mode$ Continuous | Affected$ You | AddKeyword$ Shroud",
    ] {
        assert!(refused(bad), "must refuse: {bad}");
    }
}
