mod granted_sentences;
mod modal_subsets;
mod spell_grants;
mod targeted_mana;

use super::*;
use baylee_cards_dsl::effect::{Amount, Effect};
use baylee_cards_dsl::filter::Filter;
use baylee_cards_dsl::{SpellMode, loyalty};

#[test]
fn damage_to_a_permanent_and_its_controller_matches_the_line_naming_both() {
    use baylee_cards_dsl::{TargetSpec, activated, cost};

    let ability = activated!(
        cost!("{2}"),
        &[Effect::DamagePermanentAndController {
            target: TargetSpec::Object(&Filter::CREATURE),
            permanent_amount: Amount::Fixed(3),
            controller_amount: Amount::Fixed(1),
        }],
    );
    let oracle = "{2}: This deals 3 damage to target creature.\n{2}: This deals 3 damage to target creature and 1 damage to its controller.";
    let mapping = map(&[ability], oracle);
    assert_eq!(mapping.lines, [Some(1)]);
    assert_eq!(mapping.ambiguous, 0);
}

#[test]
fn class_level_bars_with_the_same_cost_map_by_level() {
    use baylee_cards_dsl::{ActivationTiming, Condition, activated, cost};

    const DRAW: &[Effect] = &[Effect::draw(1)];
    let ordinary = activated!(cost!("{2}{R}"), DRAW);
    let level_two = activated!(
        cost!("{2}{R}"),
        &[Effect::SetClassLevel(2)],
        timing = ActivationTiming::SorcerySpeed,
        condition = Some(Condition::ClassLevelExactly(1)),
    );
    let level_three = activated!(
        cost!("{2}{R}"),
        &[Effect::SetClassLevel(3)],
        timing = ActivationTiming::SorcerySpeed,
        condition = Some(Condition::ClassLevelExactly(2)),
    );
    let oracle = "{2}{R}: Draw a card.\n{2}{R}: Level 2\n{2}{R}: Level 3";
    let mapping = map(&[level_three, ordinary, level_two], oracle);
    assert_eq!(mapping.lines, [Some(2), Some(0), Some(1)]);
    assert_eq!(mapping.ambiguous, 0);
    assert!(!content_fits(&level_three, "{1}{R}: Level 3"));
}

#[test]
fn class_level_triggers_map_by_exact_level() {
    use baylee_cards_dsl::triggered;

    const DRAW: &[Effect] = &[Effect::draw(1)];
    let ability = triggered!(Trigger::ClassLevelGained(3), DRAW);
    let oracle = "When this Class becomes level 2, draw a card.\nWhen this Class becomes level 3, draw a card.";
    let mapping = map(&[ability], oracle);
    assert_eq!(mapping.lines, [Some(1)]);
    assert_eq!(mapping.ambiguous, 0);
    assert!(!content_fits(
        &ability,
        "When this Class becomes level 30, draw a card."
    ));
}

#[test]
fn modal_activation_keeps_its_shared_cost_and_refuses_a_different_cost() {
    let ability = baylee_cards_dsl::modal_activated!(
        baylee_cards_dsl::cost!("{1}", TapSelf),
        &[SpellMode {
            effects: &[Effect::DrawCards {
                amount: Amount::Fixed(1)
            }],
            targets: None,
            second_targets: None,
            cost_override: None,
            additional_cost: None,
            escalate: false,
            pawprints: 0,
        }]
    );
    assert_eq!(ability_shape(&ability), LineShape::Activated);
    assert!(content_fits(&ability, "{1}, {T}: Choose one —"));
    assert!(!content_fits(&ability, "{2}, {T}: Choose one —"));
}

#[test]
fn crew_granted_by_a_type_change_keeps_its_printed_line_and_number() {
    use baylee_cards_dsl::{Modifier, cost, static_ability};
    let grant = static_ability!(
        Filter::AttachedToBySource,
        Modifier::GrantActivated {
            cost: cost!(Crew(5)),
            effects: &[],
            mana_ability: false,
        }
    );
    let text =
        "Enchanted permanent is a Vehicle artifact with crew 5 and it loses all other card types.";
    assert_eq!(map(&[grant], text).lines, [Some(0)]);
    assert_eq!(
        map(&[grant], &text.replace("crew 5", "crew 3")).lines,
        [None]
    );
    assert_eq!(line_shape("Crew 5"), LineShape::Activated);
}

/// "Create a token" is what one sentence does and what the next one waits for.
#[test]
fn a_trigger_on_tokens_maps_to_the_sentence_that_waits_for_one() {
    use baylee_cards_dsl::{Trigger, triggered};
    const YOURS: Filter = Filter::And(&[Filter::IsToken, Filter::ControlledByYou]);
    const DRAW: &[Effect] = &[Effect::draw(1)];
    const LIFE: &[Effect] = &[Effect::GainLife {
        amount: Amount::Fixed(1),
    }];
    let abilities = [
        triggered!(Trigger::ETB, LIFE),
        triggered!(Trigger::EntersBattlefield(&YOURS), DRAW),
    ];
    for waits in [
        "Whenever you create a token, draw a card.",
        "Whenever a token you control enters, draw a card.",
    ] {
        let text =
            format!("When this creature enters, you gain 1 life and create a token.\n{waits}");
        assert_eq!(map(&abilities, &text).lines, [Some(0), Some(1)], "{waits}");
    }
}

#[test]
fn damage_history_death_trigger_maps_to_the_death_clause() {
    use baylee_cards_dsl::{CounterKind, Trigger, triggered};
    let ability = triggered!(
        Trigger::DiesAfterDamageByThis(&Filter::CREATURE),
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }]
    );
    let text = "Flying\nWhenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.";
    assert_eq!(map(&[ability], text).lines, [Some(1)]);
    assert!(!content_fits(
        &ability,
        "Whenever this creature deals damage to a creature, put a +1/+1 counter on this creature."
    ));
}

#[test]
fn noncombat_damage_to_an_object_matches_its_own_printed_sentence() {
    use baylee_cards_dsl::{Trigger, triggered};
    let ability = triggered!(
        Trigger::DealsDamageToObject {
            source: &Filter::This,
            recipient: &Filter::CREATURE,
        },
        &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }]
    );
    assert!(content_fits(
        &ability,
        "Whenever this creature deals damage to another creature, you gain 1 life."
    ));
    assert!(!content_fits(
        &ability,
        "When this creature dies, you gain 1 life."
    ));
    assert!(!content_fits(
        &ability,
        "Whenever another creature deals damage to a creature, you gain 1 life."
    ));
}

#[test]
fn life_ward_maps_to_its_printed_sentence_for_the_client() {
    use baylee_cards_dsl::{PlayerRel, Trigger, triggered};
    let ability = triggered!(
        Trigger::Ward,
        &[Effect::PlayerMayPayLifeOr {
            player: PlayerRel::ControllerOfTarget,
            life: Amount::SourcePower,
            effect: &Effect::CounterTargetSpellOrAbility,
        }]
    );
    let oracle = "Menace, lifelink\nWard—Pay life equal to this creature's power.";
    assert_eq!(map(&[ability], oracle).lines, [Some(1)]);
    assert_eq!(
        map(&[AbilityDef::Ward { mana: 3 }], "Ward {3}").lines,
        [Some(0)]
    );
    assert!(!content_fits(
        &ability,
        "Whenever this creature attacks, draw a card."
    ));
}

/// Echo goes on the stack (CR 702.30a), and the keyword line is the sentence
/// that says what it costs. Read as the activation its `{` looks like, it
/// matched nothing, and the stack could only show the card's name.
#[test]
fn echo_maps_to_its_keyword_line_and_not_to_its_neighbour() {
    use baylee_cards_dsl::{Trigger, triggered};
    let echo = AbilityDef::Echo {
        cost: baylee_core::mana::ManaCost::parse("{2}{R}{R}"),
    };
    let enters = triggered!(Trigger::ETB, &[]);
    let oracle = "Haste\nEcho {2}{R}{R} (At the beginning of your upkeep, if this came \
                  under your control since the beginning of your last upkeep, sacrifice \
                  it unless you pay its echo cost.)\nWhen this creature enters, it deals \
                  3 damage to target player or planeswalker.";
    assert_eq!(map(&[echo, enters], oracle).lines, [Some(1), Some(2)]);
}

/// A mana ability whose "add" opens the body's second sentence is still
/// a mana line — and one that targets is not, whatever it adds.
#[test]
fn a_mana_line_may_choose_before_it_adds() {
    assert_eq!(
        line_shape(
            "{2}, {T}: Choose a color. Add an amount of mana of that color \
             equal to the number of creatures you control of the chosen type."
        ),
        LineShape::Mana,
        "Three Tree City's second ability"
    );
    assert_eq!(
        line_shape("{T}: Target player loses 1 life. Add {B}."),
        LineShape::Activated,
        "a targeting ability is not a mana ability (CR 605.1a)"
    );
    assert_eq!(
        line_shape(
            "{T}: Add one mana of any color. When that mana is spent to cast an \
             instant or sorcery spell, copy that spell and you may choose new \
             targets for the copy."
        ),
        LineShape::Mana,
        "Primal Wellspring: the \"target\" is the delayed trigger's"
    );
}

#[test]
fn mana_with_draw_or_mill_is_activated_and_keeps_its_printed_sentence() {
    use baylee_cards_dsl::{Cost, PlayerRel, activated, cost, mana_ability};
    use baylee_core::mana::ManaColor;
    const DRAW: &[Effect] = &[Effect::mana_of_any_color(), Effect::draw(1)];
    const BUNDLE_DRAW: &[Effect] = &[
        Effect::mana(ManaColor::Blue, 1),
        Effect::mana(ManaColor::Black, 1),
        Effect::draw(1),
    ];
    const OPTIONAL_DRAW: &[Effect] = &[
        Effect::mana_of_any_color(),
        Effect::MayDo {
            effects: &[Effect::draw(1)],
        },
    ];
    const MILL: &[Effect] = &[
        Effect::mana(ManaColor::Blue, 1),
        Effect::Mill {
            amount: Amount::Fixed(2),
            target: PlayerRel::You,
        },
    ];
    for (ability, text) in [
        (
            activated!(cost!("{1}", TapSelf, SacrificeSelf), DRAW),
            "{1}, {T}, Sacrifice this artifact: Add one mana of any color. Draw a card. (Activate only as an instant.)",
        ),
        (
            activated!(cost!("{2}", TapSelf, SacrificeSelf), BUNDLE_DRAW),
            "{2}, {T}, Sacrifice this artifact: Add {U}{B}. Draw a card.",
        ),
        (activated!(Cost::TAP, MILL), "{T}: Add {U}. Mill two cards."),
        (
            activated!(Cost::TAP, DRAW),
            "{T}: Draw a card. Add one mana of any color.",
        ),
        (
            mana_ability!(Cost::TAP, DRAW),
            "{T}: Add one mana of any color. Its controller draws a card.",
        ),
        (
            mana_ability!(
                Cost::TAP,
                OPTIONAL_DRAW,
                condition = Some(baylee_cards_dsl::Condition::ControlCount(
                    &Filter::ARTIFACT,
                    3
                ))
            ),
            "{T}: Add one mana of any color. You may draw a card. Activate only if you control three or more artifacts.",
        ),
    ] {
        assert_eq!(line_shape(text), LineShape::Activated, "{text}");
        assert_eq!(ability_shape(&ability), LineShape::Activated, "{text}");
        let found = map(&[ability], text);
        assert_eq!(found.lines, [Some(0)], "{text}");
        assert!(found.in_order, "{text}");
        assert_eq!(found.ambiguous, 0, "{text}");
    }
}

#[test]
fn mana_without_library_movement_stays_mana_on_both_sides() {
    use baylee_cards_dsl::{PlayerRel, TargetSpec, mana_ability};
    use baylee_core::mana::ManaColor;
    const PURE: &[Effect] = &[Effect::mana(ManaColor::Colorless, 2)];
    const DAMAGE: &[Effect] = &[
        Effect::mana(ManaColor::Colorless, 2),
        Effect::DealDamage {
            amount: Amount::Fixed(2),
            target: TargetSpec::Player(PlayerRel::You),
        },
    ];
    const DELAYED_DRAW: &[Effect] = &[
        Effect::mana(ManaColor::Colorless, 2),
        Effect::AtNextEndStep {
            effects: &[Effect::draw(1)],
        },
    ];
    const SLOWTRIP_DRAW: &[Effect] = &[
        Effect::mana_of_any_color(),
        Effect::AtNextTurnsUpkeep {
            effects: &[Effect::draw(1)],
        },
    ];
    const SCRY_SHUFFLE: &[Effect] = &[
        Effect::mana(ManaColor::Colorless, 2),
        Effect::Scry {
            amount: Amount::Fixed(1),
        },
        Effect::ShuffleLibrary {
            who: PlayerRel::You,
        },
    ];
    for (effects, text) in [
        (PURE, "{T}: Add {C}{C}."),
        (DAMAGE, "{T}: Add {C}{C}. This land deals 2 damage to you."),
        (
            DELAYED_DRAW,
            "{T}: Add {C}{C}. At the beginning of the next end step, draw a card.",
        ),
        (
            SLOWTRIP_DRAW,
            "{T}: Add one mana of any color. Draw a card at the beginning of the next turn's upkeep.",
        ),
        (
            SCRY_SHUFFLE,
            "{T}: Add {C}{C}. Scry 1. Shuffle your library.",
        ),
    ] {
        let ability = mana_ability!(effects);
        assert_eq!(line_shape(text), LineShape::Mana, "{text}");
        assert_eq!(ability_shape(&ability), LineShape::Mana, "{text}");
        assert_eq!(map(&[ability], text).lines, [Some(0)], "{text}");
    }
}

/// "… add {B} instead" prints two outputs and the ability makes one;
/// without "instead", every printed symbol still has to be made.
#[test]
fn an_instead_sentence_fits_either_of_its_outputs() {
    use baylee_core::mana::ManaColor;
    let blue = [Effect::mana(ManaColor::Blue, 1)];
    assert!(mana_fits(
        &blue,
        "{T}: Add {U}. If you played a land this turn, add {B} instead."
    ));
    assert!(
        !mana_fits(&blue, "{T}: Add {U} or {B}."),
        "a choice between two is not an ability that makes one of them"
    );
    let red = [Effect::mana(ManaColor::Red, 1)];
    assert!(
        !mana_fits(
            &red,
            "{T}: Add {U}. If you played a land this turn, add {B} instead."
        ),
        "\"instead\" widens the printed pair, not the whole wheel"
    );
    let colorless_blue = [
        Effect::mana(ManaColor::Colorless, 1),
        Effect::mana(ManaColor::Blue, 1),
    ];
    let unicorn = "{T}: Add {U} or {C}{U}. Spend this mana only to pay cumulative upkeep costs.";
    assert!(mana_fits(&blue, unicorn));
    assert!(mana_fits(&colorless_blue, unicorn));
    assert!(!mana_fits(&red, unicorn));
    assert!(
        !mana_fits(&blue, "{1}, {T}: Add {U}, {B}, or {R}."),
        "a three-colour choice is not an ability that makes one of them"
    );
}

/// Two "At the beginning" sentences are told apart by the step, not by
/// the words they share.
///
/// Mana Vault is the card that found it. It prints an upkeep sentence
/// and a draw-step one, `trigger_words` answered `["beginning"]` for
/// both, and `whose_trigger_fits` said nothing about a step at all — so
/// its draw-step trigger fitted either, took the first, and the table
/// pointed at an ability the card does not have. The reader knew it was
/// a coin toss and said so in `Mapping::ambiguous`; nothing read that
/// number.
///
/// The step is what a card cannot phrase two ways: "at the beginning of
/// your upkeep", "… of your draw step". Reading it turns the toss into
/// a decision, which is what `ambiguous == 0` here asserts — and the
/// `swapped` half is the other direction, so a reader that merely
/// preferred the later sentence would not pass.
#[test]
fn two_step_triggers_are_told_apart_by_which_step_it_is() {
    use baylee_cards_dsl::effect::PlayerRel;
    use baylee_cards_dsl::{StepKind, Trigger, triggered};
    let text = "This artifact doesn't untap during your untap step.\n\
                At the beginning of your upkeep, you may pay {4}. If you \
                do, untap this artifact.\n\
                At the beginning of your draw step, if this artifact is \
                tapped, it deals 1 damage to you.\n\
                {T}: Add {C}{C}{C}.";
    let step = |step| {
        triggered!(
            Trigger::StepBegin {
                step,
                whose: PlayerRel::You,
            },
            draw(1)
        )
    };
    let abilities = [step(StepKind::Draw)];
    let found = map(&abilities, text);
    assert_eq!(
        found.lines,
        vec![Some(2)],
        "the draw-step trigger is the draw-step sentence",
    );
    assert_eq!(
        found.ambiguous, 0,
        "the step decides it, so nothing is tossed"
    );

    let abilities = [step(StepKind::Upkeep), step(StepKind::Draw)];
    let found = map(&abilities, text);
    assert_eq!(found.lines, vec![Some(1), Some(2)]);

    let swapped = [step(StepKind::Draw), step(StepKind::Upkeep)];
    let found = map(&swapped, text);
    assert_eq!(found.lines, vec![Some(2), Some(1)]);
    assert!(!found.in_order, "the card prints them the other way round");
}

/// A quoted ability belongs to whatever the sentence grants, and the
/// sentence is the granting ability's, never the granted one's.
///
/// CR 113.10a. Chromatic Lantern is the card that found it: its own
/// mana ability claimed `Lands you control have "{T}: Add one mana of
/// any color."` — the grant, one sentence before the identical line the
/// lantern actually prints for itself — and the table said `Some(0)`
/// where the card says `Some(1)`. It was `Other` then, which no ability
/// claims; it is [`LineShape::Grant`] now, which only a grant claims
/// (#212).
///
/// The short grant is the second half and is the case the pool does not
/// print yet. Length is what kept it out of the keyword branch, not
/// punctuation: a grant ends in a quotation mark, so `!ends_with('.')`
/// is true of it, and it carries a `{` like any cost. At 26 characters
/// it would have been read as `Activated` — the same defect one branch
/// over, which is why the refusal is stated and not left to fall
/// through.
#[test]
fn a_colon_inside_quotation_marks_belongs_to_the_ability_being_granted() {
    assert_eq!(
        line_shape(r#"Lands you control have "{T}: Add one mana of any color.""#),
        LineShape::Grant,
        "the lantern's grant is a static ability, not the mana it hands out",
    );
    assert_eq!(
        line_shape(r#"Lands have "{T}: Add {C}.""#),
        LineShape::Grant,
        "a grant short enough for the keyword branch is still a grant",
    );
    // The other direction, or the assertions above are satisfied by a
    // reader that refuses every sentence carrying a quotation mark: the
    // colon a card prints outside one is still its own.
    assert_eq!(
        line_shape("{T}: Add one mana of any color."),
        LineShape::Mana,
        "the lantern's own line is unchanged",
    );
    assert_eq!(
        line_shape(r#"{2}, {T}: Target creature gains "flying" until end of turn."#),
        LineShape::Activated,
        "a quotation mark later in the line does not hide the cost's colon",
    );
}

/// "As long as …" opens a static ability, never a trigger: The World
/// Tree's conditional grant was read as `Triggered`, and once the grant
/// was built no ability could claim its sentence. "As this creature
/// enters" stays the third trigger word it is.
#[test]
fn as_long_as_opens_a_static_and_as_it_enters_a_trigger() {
    assert_eq!(
        line_shape(
            r#"As long as you control six or more lands, lands you control have "{T}: Add one mana of any color.""#
        ),
        LineShape::Grant,
    );
    assert_eq!(
        line_shape("As this creature enters, choose a creature type."),
        LineShape::Triggered,
    );
}

/// A trigger on tapping for mana that adds mana is a mana ability
/// (CR 605.1b) and is read as one on both sides, so it is not counted
/// as a stack entry. One that targets is not (CR 605.1b's first test).
#[test]
fn a_triggered_mana_ability_is_mana_on_both_sides() {
    static GREEN: [baylee_cards_dsl::Effect; 1] = [baylee_cards_dsl::Effect::mana(
        baylee_core::mana::ManaColor::Green,
        1,
    )];
    assert_eq!(
        line_shape("Whenever you tap a creature for mana, add an additional {G}."),
        LineShape::Mana,
    );
    assert_eq!(
        line_shape(
            "Whenever you tap this land for mana, target opponent creates a 1/1 colorless Spirit creature token."
        ),
        LineShape::Triggered,
    );
    let cub = baylee_cards_dsl::AbilityDef::Triggered {
        trigger: baylee_cards_dsl::Trigger::TappedForMana {
            by: baylee_cards_dsl::PlayerRel::You,
            filter: &baylee_cards_dsl::Filter::CREATURE,
        },
        effects: &GREEN,
        targets: None,
        second_targets: None,
        third_targets: None,
        zone: baylee_cards_dsl::TriggerZone::Battlefield,
        once_per_turn: false,
        condition: None,
        resolves_if_targets_illegal: false,
    };
    assert_eq!(ability_shape(&cub), LineShape::Mana);
}

/// A static that grants an ability is placed on the sentence that
/// quotes it, and the ability it grants is not (#212).
///
/// Chromatic Lantern's two abilities, as the card writes them: the grant,
/// then the Lantern's own `{T}`. Before [`LineShape::Grant`] the static
/// was `None`, so the land it gave a `{T}` to had no sentence to show
/// for it. The second half holds the placement to the cost inside the
/// quotation marks: a grant costing `{1}` is not the Lantern's.
#[test]
fn a_static_that_grants_an_ability_is_placed_on_the_sentence_quoting_it() {
    use baylee_cards_dsl::{Cost, Modifier, mana_ability, static_ability};
    use baylee_core::mana::ManaColor;
    const ANY: [Effect; 1] = [Effect::mana(ManaColor::Blue, 1)];
    let text = "Lands you control have \"{T}: Add one mana of any color.\"\n\
                {T}: Add one mana of any color.";
    let grant = |cost| {
        static_ability!(
            Filter::LAND,
            Modifier::GrantActivated {
                cost,
                effects: &ANY,
                mana_ability: true,
            }
        )
    };
    let own = mana_ability!(&ANY);
    let found = map(&[grant(Cost::TAP), own], text);
    assert_eq!(found.lines, vec![Some(0), Some(1)]);
    assert_eq!(ability_shape(&grant(Cost::TAP)), LineShape::Grant);
    assert!(!LineShape::Grant.stackable(), "a static is no stack entry");

    let dearer = Cost {
        mana: baylee_core::mana::ManaCost::parse("{1}"),
        ..Cost::TAP
    };
    assert_eq!(
        map(&[grant(dearer), own], text).lines,
        vec![None, Some(1)],
        "a grant of `{{1}}, {{T}}` is not the one quoted here"
    );
}

#[test]
fn a_copy_exception_keeps_its_quoted_activated_cost_provenance() {
    use baylee_cards_dsl::{CopyMod, Cost, TargetSpec, mana_ability};
    use baylee_core::mana::{ManaColor, ManaCost};
    const MANA: [Effect; 1] = [Effect::mana(ManaColor::Blue, 1)];
    const GRANT: AbilityDef = mana_ability!(&MANA);
    const DEARER: AbilityDef = mana_ability!(
        Cost {
            mana: ManaCost::parse("{1}"),
            ..Cost::TAP
        },
        &MANA
    );
    let text = "You may have this artifact enter as a copy of any creature on the battlefield, except it has \"{T}: Add {U}.\"\n{T}: Add {U}.";
    let copy = |mods| AbilityDef::CopyOnEnter {
        target: TargetSpec::Object(&Filter::CREATURE),
        mods,
    };
    let matching = copy(&[CopyMod::GrantAbility(&GRANT)]);
    assert_eq!(ability_shape(&matching), LineShape::Grant);
    assert_eq!(map(&[matching, GRANT], text).lines, vec![Some(0), Some(1)]);
    let wrong_cost = copy(&[CopyMod::GrantAbility(&DEARER)]);
    assert_eq!(map(&[wrong_cost, GRANT], text).lines, vec![None, Some(1)]);
}

/// A keyword line is a sentence too, and which *kind* of keyword it is
/// the card says with its own punctuation.
///
/// Station is the case that found this. `Station (Tap another creature
/// you control: Put charge counters equal to its power on this
/// Spacecraft. …)` is an **activated ability** spelled out in reminder
/// text — it has a cost, a colon and an effect — while `Flying (This
/// creature can't be blocked except by creatures with flying or reach.)`
/// describes a rule and has no colon anywhere in it. Read as
/// [`LineShape::Other`], Station was a card whose only activated ability
/// had no sentence at all, and the sheet drew the row as "Ability 1".
///
/// The colon is read from the **printed** line and not from the line with
/// its reminder stripped, which is the whole trick: strip the reminder
/// first and both of these are one bare word.
/// "Crew 2" with no reminder is still an activated ability (CR
/// 702.122a): Unlicensed Hearse prints it bare. A word that merely
/// starts the same way is not one.
#[test]
fn a_bare_crew_line_is_an_activated_one() {
    assert_eq!(line_shape("Crew 2"), LineShape::Activated);
    assert_eq!(line_shape("Saddle 1"), LineShape::Activated);
    assert_eq!(line_shape("Crew"), LineShape::Other, "no number, no cost");
    assert_eq!(
        line_shape("Crew Captain"),
        LineShape::Other,
        "a name is not a keyword"
    );
}

#[test]
fn a_keyword_whose_reminder_spells_out_an_ability_is_an_activated_one() {
    let station = "Station (Tap another creature you control: Put charge \
                   counters equal to its power on this Spacecraft. \
                   Station only as a sorcery.)";
    assert_eq!(
        line_shape(station),
        LineShape::Activated,
        "a cost and a colon in the reminder is an activated ability",
    );

    let flying = "Flying (This creature can't be blocked except by \
                  creatures with flying or reach.)";
    assert_eq!(
        line_shape(flying),
        LineShape::Other,
        "a keyword that is a bit describes a rule and names no cost",
    );

    // The counter-test for the reading itself: it is the colon that
    // decides, and it has to be found inside the brackets. A colon in the
    // prose *outside* a reminder is a line this already handled.
    assert!(reminder_spells_out_an_ability(station));
    assert!(!reminder_spells_out_an_ability(flying));
    assert!(
        !reminder_spells_out_an_ability("Trample"),
        "a keyword printed with no reminder at all spells out nothing",
    );
}

#[test]
fn a_life_cost_equip_line_keeps_its_printed_sentence() {
    let equip = "Equip—Pay 3 life. (Pay 3 life: Attach to target creature you control. \
                 Equip only as a sorcery.)";
    let ability = baylee_cards_dsl::equip!(baylee_cards_dsl::cost!(PayLife(3)));
    let oracle = format!("Equipped creature gets +1/+1 for each Swamp you control.\n{equip}");
    assert_eq!(line_shape(equip), LineShape::Activated);
    assert_eq!(map(&[ability], &oracle).lines, [Some(1)]);
}

#[test]
fn equip_keeps_its_printed_cost_without_reminder_text() {
    use baylee_cards_dsl::{activated, cost, equip};

    let printed = [
        (
            cost!(Sacrifice(&Filter::YOUR_ARTIFACT)),
            "Equip—Sacrifice an artifact.",
        ),
        (cost!("{0}"), "Equip {0}. Activate only once each turn."),
        (
            cost!(PayLife(3)),
            "Chaosbringer — Equip—Pay 3 life. Activate only once each turn.",
        ),
        (cost!("{4}"), "Lightbringer and Hero's Shield — Equip {4}"),
        (cost!("{2}", PayLife(2)), "Equip—{2}, Pay 2 life."),
    ];
    for (cost, line) in printed {
        assert_eq!(line_shape(line), LineShape::Activated, "{line}");
        assert_eq!(map(&[equip!(cost)], line).lines, [Some(0)], "{line}");
    }
    assert_eq!(
        line_shape("Equip abilities you activate cost {1} less to activate."),
        LineShape::Other
    );
    assert!(!cost_fits(&cost!(PayLife(2)), printed[2].1));
    assert!(!content_fits(
        &activated!(cost!("{4}"), &[Effect::TapSelf]),
        printed[3].1
    ));
}

#[test]
fn bare_station_names_only_its_own_activation() {
    use baylee_cards_dsl::{ActivationTiming, activated, cost};

    let station = activated!(
        cost!(TapOther(&Filter::ANOTHER_CREATURE_YOU_CONTROL)),
        &[Effect::AddCounter {
            kind: CounterKind::Charge,
            amount: Amount::TappedPower,
        }],
        timing = ActivationTiming::SorcerySpeed,
    );
    let another = activated!(
        cost!(TapOther(&Filter::ANOTHER_CREATURE_YOU_CONTROL)),
        &[Effect::TapSelf],
    );
    assert_eq!(line_shape("Station"), LineShape::Activated);
    assert_eq!(map(&[another, station], "Station").lines, [None, Some(0)]);
}

#[test]
fn energy_payments_distinguish_their_own_lines_from_crew_and_each_other() {
    use baylee_cards_dsl::{activated, cost, crew};

    const CREW: AbilityDef = crew!(4);
    let abilities = [
        CREW,
        activated!(cost!(PayEnergy(4)), &[Effect::TapSelf]),
        activated!(cost!(TapSelf, PayEnergy(3)), draw(1)),
        activated!(cost!(TapSelf, PayEnergy(2)), &[Effect::TapTarget]),
    ];
    let oracle = "{T}, Pay {E}{E}: Tap target creature.\n{T}, Pay {E}{E}{E}: Draw a card.\nPay {E}{E}{E}{E}: This Vehicle becomes an artifact creature until end of turn.\nCrew 4";
    assert_eq!(
        map(&abilities, oracle).lines,
        [Some(3), Some(2), Some(1), Some(0)]
    );
    assert!(!cost_fits(&cost!(PayEnergy(1)), "Pay X {E}: Draw X cards."));
    assert!(!cost_fits(&cost!(PayEnergyX), "Pay {E}: Draw a card."));
    assert!(!cost_fits(&cost!(Crew(2)), "Crew 4"));
    let spelled = "{T}, Pay six {E}: Draw three cards.";
    assert!(cost_fits(&cost!(TapSelf, PayEnergy(6)), spelled));
    assert!(!cost_fits(&cost!(TapSelf, PayEnergy(1)), spelled));
    assert!(cost_fits(
        &cost!(PayEnergy(8), ExileSelf),
        "Pay eight {E}, Exile this artifact: Take an extra turn after this one."
    ));
}

/// Three loyalty abilities, printed the way a walker prints them.
const WALKER: &str = "+2: Look at the top card of target player's library.\n\
                      0: Draw three cards, then put two cards back.\n\
                      −1: Return target creature to its owner's hand.";

fn draw(n: u32) -> &'static [Effect] {
    Box::leak(Box::new([Effect::DrawCards {
        amount: Amount::Fixed(n),
    }]))
}

/// The counter-test the whole content check exists for.
///
/// All three of these abilities are `LineShape::Loyalty`, so a matcher
/// reading shape alone walks the swapped pair in printed order, finds a
/// loyalty line for each, and reports the card as aligned — while the
/// table it produces points the `+2` at the `0`'s sentence. Only the
/// cost printed before the colon can tell them apart.
#[test]
fn two_loyalty_abilities_in_each_others_places_are_caught_by_their_cost() {
    let right = [
        loyalty!(2, draw(1)),
        loyalty!(0, draw(3)),
        loyalty!(-1, draw(1)),
    ];
    let found = map(&right, WALKER);
    assert_eq!(found.lines, vec![Some(0), Some(1), Some(2)]);
    assert!(found.in_order);

    let swapped = [
        loyalty!(0, draw(3)),
        loyalty!(2, draw(1)),
        loyalty!(-1, draw(1)),
    ];
    let found = map(&swapped, WALKER);
    assert_eq!(
        found.lines,
        vec![Some(1), Some(0), Some(2)],
        "each ability still finds its own sentence — backwards"
    );
    assert!(
        !found.in_order,
        "and the walk says so, which is what the report counts"
    );
}

/// One printed sentence, two compiled triggers — Sun Titan's shape.
///
/// Both abilities belong to line 1, so a bijection invariant would
/// report the DSL being more precise than the printing as a defect.
#[test]
fn one_sentence_may_be_claimed_by_two_triggers() {
    use baylee_cards_dsl::{Trigger, triggered};
    let text = "Vigilance\n\
                Whenever this creature enters or attacks, you may return \
                target permanent card from your graveyard to the battlefield.";
    let abilities = [
        triggered!(Trigger::ETB, draw(1)),
        triggered!(Trigger::Attacks(&Filter::This), draw(1)),
    ];
    assert_eq!(map(&abilities, text).lines, vec![Some(1), Some(1)]);
}

/// Evoke's sacrifice is printed as a keyword line, not as a sentence.
///
/// Mulldrifter prints two lines that both say "enters" and only one of
/// them is a sentence; a trigger that accepted either took the draw and
/// left the card looking complete with its table wrong twice over.
#[test]
fn an_ability_printed_as_a_keyword_is_honestly_lineless() {
    use baylee_cards_dsl::{Trigger, triggered};
    let text = "Flying\n\
                When this creature enters, draw two cards.\n\
                Evoke {2}{U}";
    let abilities = [
        triggered!(Trigger::ETB, draw(2)),
        triggered!(Trigger::EntersBattlefieldEvoked, &[]),
    ];
    assert_eq!(map(&abilities, text).lines, vec![Some(1), None]);
}

/// Two activations at one cost, listed in the file the other way round from
/// the card. Masticore prints the damage first and lists the regeneration
/// first, and on cost alone the walk gave each the other's sentence, so a
/// player pressed "Regenerate" and was asked for a target. The file's order
/// cannot move: stored games hold these indices.
#[test]
fn two_activations_at_one_cost_are_told_apart_by_what_they_do() {
    use baylee_cards_dsl::effect::TargetSpec;
    use baylee_cards_dsl::{activated, cost};
    static REGENERATE: [Effect; 1] = [Effect::regenerate(TargetSpec::ThisObject)];
    let text = "{2}: This creature deals 1 damage to target creature.\n\
                {2}: Regenerate this creature.";
    let regenerate = activated!(cost!("{2}"), &REGENERATE);
    let damage = activated!(
        cost!("{2}"),
        &[Effect::DealDamage {
            amount: Amount::Fixed(1),
            target: TargetSpec::Object(&Filter::CREATURE),
        }]
    );
    let found = map(&[regenerate, damage], text);
    assert_eq!(found.lines, vec![Some(1), Some(0)]);
    assert_eq!(found.ambiguous, 0);
    assert!(!found.in_order);

    let found = map(&[damage, regenerate], text);
    assert_eq!(found.lines, vec![Some(0), Some(1)]);
    assert!(found.in_order);
}

/// The same mana in two costs, told apart by the rest of the cost, and a
/// keyword line against a sentence: Lead Pipe lists its equip first and
/// prints it last, and "this Equipment" in the other sentence is no equip.
#[test]
fn a_cost_of_the_same_mana_is_told_apart_by_what_else_it_charges() {
    use baylee_cards_dsl::{activated, cost, equip};
    let text = "{2}, Sacrifice this Equipment: Draw a card.\nEquip {2}";
    let abilities = [
        equip!(cost!("{2}")),
        activated!(cost!("{2}", SacrificeSelf), draw(1)),
    ];
    let found = map(&abilities, text);
    assert_eq!(found.lines, vec![Some(1), Some(0)]);
    assert_eq!(found.ambiguous, 0);
}

/// Thaumatog's two abilities differ only in what they sacrifice, and the file
/// lists them the other way round from the card.
#[test]
fn two_sacrifices_are_told_apart_by_what_they_take() {
    use baylee_cards_dsl::{activated, cost};
    const ENCHANTMENT: Filter = Filter::And(&[Filter::ENCHANTMENT, Filter::ControlledByYou]);
    let text = "Sacrifice a land: This creature gets +1/+1 until end of turn.\n\
                Sacrifice an enchantment: This creature gets +1/+1 until end of turn.";
    let abilities = [
        activated!(cost!(Sacrifice(&ENCHANTMENT)), &[]),
        activated!(cost!(Sacrifice(&Filter::YOUR_LAND)), &[]),
    ];
    assert_eq!(map(&abilities, text).lines, vec![Some(1), Some(0)]);
}

/// Walking back, a sentence no ability holds comes before one that is held.
/// Plaza of Heroes lists its exile ability before its last mana ability, and
/// that ability read its neighbour's "any color" line.
#[test]
fn a_walk_back_takes_a_sentence_nobody_holds() {
    use baylee_cards_dsl::{activated, cost, mana_ability};
    static COLORS: [Effect; 1] = [Effect::mana_of_any_color()];
    let text = "{T}: Add one mana of any color. Spend this mana only to cast a spell.\n\
                {T}: Add one mana of any color among legendary permanents you control.\n\
                {3}, {T}: Draw a card.";
    let abilities = [
        mana_ability!(&COLORS),
        activated!(cost!("{3}", TapSelf), draw(1)),
        mana_ability!(&COLORS),
    ];
    assert_eq!(map(&abilities, text).lines, vec![Some(0), Some(2), Some(1)]);
}

/// Cumulative upkeep is a trigger (CR 702.24a), printed like a keyword with a
/// cost. Read as an activation it took the sentence of the card's real
/// `{2}` ability, and the trigger had none: Tidal Control.
#[test]
fn cumulative_upkeep_is_the_triggers_line_and_no_activations() {
    use baylee_cards_dsl::effect::PlayerRel;
    use baylee_cards_dsl::{StepKind, Trigger, activated, cost, triggered};
    let text = "Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this \
                permanent, then sacrifice it unless you pay its upkeep cost for each age counter \
                on it.)\n\
                {2}: Counter target spell.";
    assert_eq!(
        line_shape(text.lines().next().unwrap()),
        LineShape::Triggered
    );
    let abilities = [
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You,
            },
            draw(1)
        ),
        activated!(cost!("{2}"), &[Effect::CounterTargetSpell]),
    ];
    assert_eq!(map(&abilities, text).lines, vec![Some(0), Some(1)]);
}

/// Two triggers with the same verb, told apart by their subject.
///
/// "you draw" and "an opponent draws" fit each other's sentences on the
/// word alone. Whichever the walk reached first was a coin toss the
/// report printed as a hit, which is what `Mapping::ambiguous` counts.
#[test]
fn two_triggers_sharing_a_verb_are_told_apart_by_whose_event_it_is() {
    use baylee_cards_dsl::effect::PlayerRel;
    use baylee_cards_dsl::{Trigger, triggered};
    let text = "Deathtouch\n\
                Whenever you draw a card, you gain 2 life.\n\
                Whenever an opponent draws a card, they lose 2 life.";
    let abilities = [
        triggered!(Trigger::Draws(PlayerRel::You), draw(1)),
        triggered!(Trigger::Draws(PlayerRel::Opponent), draw(1)),
    ];
    let found = map(&abilities, text);
    assert_eq!(found.lines, vec![Some(1), Some(2)]);
    assert_eq!(found.ambiguous, 0, "neither fits the other's sentence");

    let swapped = [
        triggered!(Trigger::Draws(PlayerRel::Opponent), draw(1)),
        triggered!(Trigger::Draws(PlayerRel::You), draw(1)),
    ];
    let found = map(&swapped, text);
    assert_eq!(found.lines, vec![Some(2), Some(1)]);
    assert!(!found.in_order);
}

/// One sentence naming two subjects belongs to both of them.
///
/// Orcish Bowmasters prints "When this creature enters **and** whenever
/// an opponent draws a card…", and a subject test that refused either
/// half sent a correctly written card to the misses. The subject is
/// also read from the clause before the first comma only — the rest of
/// the sentence routinely names the other player without the trigger
/// being theirs.
#[test]
fn a_clause_naming_both_subjects_is_refused_to_neither() {
    use baylee_cards_dsl::effect::PlayerRel;
    use baylee_cards_dsl::{Trigger, triggered};
    let text = "Flash\n\
                When this creature enters and whenever an opponent draws a card \
                except the first one they draw in each of their draw steps, this \
                creature deals 1 damage to any target.";
    let abilities = [
        triggered!(Trigger::ETB, draw(1)),
        triggered!(Trigger::DrawsExceptFirst(PlayerRel::Opponent), draw(1)),
    ];
    let found = map(&abilities, text);
    assert_eq!(found.lines, vec![Some(1), Some(1)]);
    assert!(found.in_order, "a shared sentence is not disorder");
}

/// One mode, one bullet — the shape three of the pool's four modal
/// cards print.
#[test]
fn a_bulleted_card_gives_each_mode_its_own_bullet() {
    let text = "Choose one —\n\
                • Each opponent sacrifices a nontoken creature of their choice.\n\
                • Each opponent sacrifices a creature token of their choice.\n\
                • Each opponent sacrifices a planeswalker of their choice.";
    let modes = [mode(None), mode(None), mode(None)];
    assert_eq!(
        map_modes(&modes, text),
        vec![Some(1), Some(2), Some(3)],
        "the header is a sentence too, and no mode is it"
    );
}

/// Spree lists its modes under a plus sign, each with its own cost, and
/// the plus sign is the bullet (CR 702.172b). Final Showdown's shape:
/// the keyword line first, and no mode is it.
#[test]
fn a_spree_card_gives_each_mode_its_plus_sign() {
    let text = "Spree (Choose one or more additional costs.)\n\
                + {1} — All creatures lose all abilities until end of turn.\n\
                + {1} — Choose a creature you control. It gains indestructible \
                until end of turn.\n\
                + {3}{W}{W} — Destroy all creatures.";
    let modes = [mode(None), mode(None), mode(None)];
    assert_eq!(map_modes(&modes, text), vec![Some(1), Some(2), Some(3)]);
}

/// A bullet count that disagrees with the mode count is refused whole.
///
/// The counter-test the honesty rule exists for: walking them in step
/// places two of the three and is confidently wrong about which, and
/// the row it draws is the card's own words on the wrong mode — worse
/// than the "Mode 2" it replaced.
#[test]
fn a_printing_with_a_bullet_too_few_is_refused_whole() {
    let text = "Choose one —\n\
                • Destroy target artifact.\n\
                • Destroy target enchantment.";
    let modes = [mode(None), mode(None), mode(None)];
    assert_eq!(map_modes(&modes, text), vec![None, None, None]);
}

/// "Choose up to one" prints one bullet fewer than it has modes.
///
/// Ertai Resurrected's shape: two things to choose and a third mode
/// that does nothing, which is how a player declines. Read as an
/// ordinary bullet count it is one short, and refusing it cost the two
/// printed sentences their rows as well.
#[test]
fn a_mode_a_player_declines_with_is_printed_nowhere_and_takes_no_bullet() {
    let text = "Flash\n\
                When this creature enters, choose up to one —\n\
                • Counter target spell, activated ability, or triggered \
                ability. Its controller draws a card.\n\
                • Destroy another target creature or planeswalker. Its \
                controller draws a card.";
    let modes = [mode(None), mode(None), decline()];
    assert_eq!(
        map_modes(&modes, text),
        vec![Some(2), Some(3), None],
        "the decline is not a bullet, and the two that are keep theirs"
    );
}

/// The counter-test for the clause above, in both directions.
///
/// The reading needs the printing to say "choose up to" *and* exactly
/// one mode that does nothing. A card one bullet short without the
/// words is the ordinary disagreement and is refused whole; a card
/// that says the words while every mode does something is read
/// bullet-for-mode as any other, with nothing to spare.
#[test]
fn a_short_bullet_list_without_the_words_is_still_refused() {
    let silent = "Choose one —\n\
                  • Destroy target artifact.\n\
                  • Destroy target enchantment.";
    assert_eq!(
        map_modes(&[mode(None), mode(None), decline()], silent),
        vec![None, None, None],
        "nothing here says a mode may be declined"
    );

    let spoken = "Choose up to one —\n\
                  • Destroy target artifact.\n\
                  • Destroy target enchantment.";
    assert_eq!(
        map_modes(&[mode(None), mode(None)], spoken),
        vec![Some(1), Some(2)],
        "the words alone invent no decline"
    );
}

/// Overload prints no bullet: a body and a keyword line.
#[test]
fn an_overloaded_card_finds_its_body_and_its_keyword_line() {
    let text = "Return target nonland permanent you don't control to its \
                owner's hand.\n\
                Overload {6}{U} (You may cast this spell for its overload \
                cost. If you do, change \"target\" in its text to \"each.\")";
    let modes = [mode(None), mode(Some(baylee_core::mana!("{6}{U}")))];
    assert_eq!(map_modes(&modes, text), vec![Some(0), Some(1)]);
}

/// A second brace-free sentence leaves the plain mode two candidates.
///
/// "Flying" over a body over an overload cost is a card nobody prints
/// today, and the point is exactly that: the reader says it cannot tell
/// which of the two is the mode instead of taking the first.
#[test]
fn a_keyword_line_beside_the_body_refuses_the_plain_mode() {
    let text = "Flying and vigilance, and this creature attacks each combat \
                if able.\n\
                Return target nonland permanent you don't control to its \
                owner's hand.\n\
                Overload {6}{U}";
    let modes = [mode(None), mode(Some(baylee_core::mana!("{6}{U}")))];
    assert_eq!(map_modes(&modes, text), vec![None, None]);
}

/// A cleaved spell goes on after the sentence its cost changes: the mode is
/// the sentence with the words in square brackets.
#[test]
fn a_cleaved_card_with_a_second_sentence_finds_the_bracketed_one() {
    let text = "Cleave {3}{U} (You may cast this spell for its cleave cost. If \
                you do, remove the words in square brackets.)\n\
                Return target [Wolf or Werewolf] creature to its owner's hand.\n\
                Draw a card.";
    let modes = [mode(None), mode(Some(baylee_core::mana!("{3}{U}")))];
    assert_eq!(map_modes(&modes, text), vec![Some(1), Some(0)]);
    let plain = text.replace(['[', ']'], "");
    assert_eq!(map_modes(&modes, &plain), vec![None, None]);
}

/// The two ways a card prints an alternative cost, and a sentence that
/// is neither.
#[test]
fn an_alternative_cost_is_found_as_a_sentence_or_as_a_keyword_line() {
    let pitch = "You may pay 1 life and exile a blue card from your hand \
                 rather than pay this spell's mana cost.\n\
                 Counter target spell.";
    assert_eq!(
        map_alternatives(&[alt(life_and_pitch(), AltCondition::Always)], pitch),
        vec![Some(0)]
    );
    let evoke = "Flash\n\
                 Lifelink\n\
                 When this creature enters, exile up to one other target \
                 creature. That creature's controller gains life equal to \
                 its power.\n\
                 Evoke—Exile a white card from your hand.";
    assert_eq!(
        map_alternatives(&[alt(pitch_only(), AltCondition::Always)], evoke),
        vec![Some(3)],
        "the trigger names an exile too, and says nothing about a hand"
    );
}

/// Web-slinging prints its mana, and only the reminder names the creature that
/// is returned (Silk, Web Weaver).
#[test]
fn a_web_slinging_line_is_the_alternative_cost() {
    let cost = baylee_cards_dsl::cost!("{1}{G}{W}", ReturnToHand(&Filter::CREATURE));
    let text = "Web-slinging {1}{G}{W} (You may cast this spell for {1}{G}{W} if \
                you also return a tapped creature you control to its owner's \
                hand.)\n\
                Whenever you cast a creature spell, draw a card.";
    let of = |cost, text| map_alternatives(&[alt(cost, AltCondition::Always)], text);
    assert_eq!(of(cost, text), vec![Some(0)]);
    let other = text.replace("Web-slinging", "Evoke");
    assert_eq!(
        of(cost, &other),
        vec![None],
        "no other keyword hides a part"
    );
}

/// A nonsymbol tapping cost keeps its printed count as well as its mana.
#[test]
fn an_alternative_tapping_cost_matches_its_mana_and_count() {
    let sephara = baylee_cards_dsl::cost!(
        "{W}",
        TapN {
            filter: &Filter::Any,
            count: 4,
        }
    );
    let text = "You may pay {W} and tap four untapped creatures you control \
                with flying rather than pay this spell's mana cost.";
    assert_eq!(
        map_alternatives(&[alt(sephara, AltCondition::Always)], text),
        vec![Some(0)]
    );
    let wrong_mana = baylee_cards_dsl::Cost {
        mana: baylee_core::mana!("{U}"),
        ..sephara
    };
    assert_eq!(
        map_alternatives(&[alt(wrong_mana, AltCondition::Always)], text),
        vec![None]
    );
    let wrong_count = baylee_cards_dsl::Cost {
        parts: &[CostPart::TapN {
            filter: &Filter::Any,
            count: 3,
        }],
        ..sephara
    };
    assert_eq!(
        map_alternatives(&[alt(wrong_count, AltCondition::Always)], text),
        vec![None]
    );
}

/// "Without paying its mana cost" is the cost of nothing, and "rather
/// than pay" is a cost that was substituted.
///
/// Which is what tells a free alternative from a pitch one without
/// reading either sentence, and it is a claim about the templating that
/// a card printing the wrong one of the two would break loudly.
#[test]
fn the_two_templates_separate_a_free_cost_from_a_substituted_one() {
    let free = "If you control a commander, you may cast this spell \
                without paying its mana cost.\n\
                Counter target noncreature spell.";
    assert_eq!(
        map_alternatives(
            &[alt(
                baylee_cards_dsl::Cost::FREE,
                AltCondition::CommanderControlled
            )],
            free
        ),
        vec![Some(0)]
    );
    assert_eq!(
        map_alternatives(
            &[alt(pitch_only(), AltCondition::CommanderControlled)],
            free
        ),
        vec![None],
        "a cost that pays something cannot be the sentence that pays nothing"
    );
}

/// The condition is read, so the two free commander instants cannot
/// take Force of Negation's sentence and the other way round.
#[test]
fn a_condition_the_sentence_does_not_state_is_refused() {
    let text = "If it's not your turn, you may exile a blue card from your \
                hand rather than pay this spell's mana cost.\n\
                Counter target noncreature spell.";
    assert_eq!(
        map_alternatives(&[alt(pitch_only(), AltCondition::NotYourTurn)], text),
        vec![Some(0)]
    );
    assert_eq!(
        map_alternatives(&[alt(pitch_only(), AltCondition::Always)], text),
        vec![None],
        "the sentence opens with a condition and the cost carries none"
    );
}

/// A board-conditional alternative cost (`AltCondition::If`) matches a sentence
/// opening with "If …" and containing "you may", and refuses an unconditional
/// sentence or a keyword line.
#[test]
fn a_board_conditional_alternative_cost_matches_only_an_if_you_may_sentence() {
    static SWAMP: Filter = Filter::HasSubtype(baylee_core::generated::subtypes::land::SWAMP);
    static CONTROL_SWAMP: baylee_cards_dsl::Condition =
        baylee_cards_dsl::Condition::ControlCount(&SWAMP, 1);
    let pay_four_life = baylee_cards_dsl::Cost {
        mana: baylee_core::mana::ManaCost::ZERO,
        parts: &[CostPart::PayLife(4)],
    };
    let conditional = alt(pay_four_life, AltCondition::If(&CONTROL_SWAMP));
    let oracle = "If you control a Swamp, you may pay 4 life rather than pay \
                  this spell's mana cost.\n\
                  Destroy target nonblack creature. It can't be regenerated.";
    assert_eq!(map_alternatives(&[conditional], oracle), vec![Some(0)]);
    assert_eq!(
        map_alternatives(&[alt(pay_four_life, AltCondition::Always)], oracle),
        vec![None],
        "an unconditional alternative cost must not claim an If-gated sentence"
    );
    let unconditional = "You may pay 4 life rather than pay this spell's mana cost.\n\
                         Destroy target nonblack creature.";
    assert_eq!(
        map_alternatives(&[conditional], unconditional),
        vec![None],
        "a conditional alternative cost must not claim an unconditional sentence"
    );
    let keyword = "Evoke—Pay 4 life.";
    assert_eq!(
        map_alternatives(&[conditional], keyword),
        vec![None],
        "a keyword line never states an If condition"
    );
}

/// A sentence that fits two alternative costs names neither of them.
///
/// No card in the pool prints two, so this is the rule stated rather
/// than a case observed — and it is read out of a snapshot, because
/// striking the first one through in place would leave the second
/// holding the sentence alone and looking like a single hit.
#[test]
fn one_sentence_that_fits_two_alternatives_names_neither() {
    let text = "You may exile a blue card from your hand rather than pay \
                this spell's mana cost.\n\
                Counter target spell.";
    assert_eq!(
        map_alternatives(
            &[
                alt(pitch_only(), AltCondition::Always),
                alt(pitch_only(), AltCondition::Always),
            ],
            text
        ),
        vec![None, None],
        "the second one must not keep the sentence the first gave up"
    );
}

/// One mode with no `cost_override` and no sentence at all.
///
/// It carries an effect, and that is not decoration: [`map_modes`]
/// reads an **effect-less** mode as the one a player declines with,
/// so a stand-in that did nothing would be every test's card printing
/// "choose up to". [`decline`] is the mode that means it.
fn mode(cost_override: Option<baylee_core::mana::ManaCost>) -> SpellMode {
    SpellMode {
        effects: draw(1),
        targets: None,
        second_targets: None,
        cost_override,
        additional_cost: None,
        escalate: false,
        pawprints: 0,
    }
}

/// The mode "choose up to one" gives a player to decline with: no
/// effects, nothing to target, nothing to pay (Ertai Resurrected).
fn decline() -> SpellMode {
    SpellMode {
        effects: &[],
        targets: None,
        second_targets: None,
        cost_override: None,
        additional_cost: None,
        escalate: false,
        pawprints: 0,
    }
}

/// One alternative cost.
fn alt(cost: baylee_cards_dsl::Cost, condition: AltCondition) -> AlternativeCost {
    AlternativeCost { cost, condition }
}

/// Force of Will's: a life payment and a pitched card.
fn life_and_pitch() -> baylee_cards_dsl::Cost {
    baylee_cards_dsl::Cost {
        mana: baylee_core::mana::ManaCost::ZERO,
        parts: &[
            CostPart::PayLife(1),
            CostPart::ExileFromHand(&baylee_cards_dsl::Filter::Any),
        ],
    }
}

/// Misdirection's and evoke's: a pitched card and nothing else.
fn pitch_only() -> baylee_cards_dsl::Cost {
    baylee_cards_dsl::Cost {
        mana: baylee_core::mana::ManaCost::ZERO,
        parts: &[CostPart::ExileFromHand(&baylee_cards_dsl::Filter::Any)],
    }
}

#[test]
fn batch48_trigger_variants_keep_their_printed_event_and_subject() {
    use baylee_cards_dsl::{Trigger, triggered};
    let attack = triggered!(Trigger::AttackWithAtLeast(3), draw(1));
    assert_eq!(
        map(
            &[attack],
            "Whenever you attack with three or more creatures, draw a card."
        )
        .lines,
        [Some(0)]
    );
    assert!(!content_fits(
        &attack,
        "Whenever this creature dies, draw a card."
    ));

    let combat = triggered!(
        Trigger::OneOrMoreDealCombatDamageToPlayer(&Filter::YOUR_CREATURE),
        draw(1)
    );
    assert_eq!(map(&[combat],
        "Whenever one or more creatures you control deal combat damage to a player, draw a card."
    ).lines, [Some(0)]);
    assert!(!content_fits(
        &combat,
        "Whenever this creature deals combat damage to a player, draw a card."
    ));
    assert!(!content_fits(
        &combat,
        "Whenever a creature you control dies, draw a card."
    ));

    let death = triggered!(Trigger::DiesNotSacrificed(&Filter::YOUR_ARTIFACT), draw(1));
    assert_eq!(map(&[death],
        "Whenever an artifact you control is put into a graveyard from the battlefield, if it wasn't sacrificed, draw a card."
    ).lines, [Some(0)]);
    assert!(!content_fits(
        &death,
        "Whenever this artifact is put into a graveyard from the battlefield, draw a card."
    ));
    assert!(!content_fits(
        &death,
        "Whenever an artifact you control enters, draw a card."
    ));
}

#[test]
fn artifact_activation_observers_keep_their_combined_oracle_sentence() {
    static LEECH_LIFE: &[Effect] = &[Effect::gain_life(1)];
    use baylee_cards_dsl::{PlayerRel, TargetSpec, Trigger, triggered};
    let wind = triggered!(
        Trigger::AbilityActivated {
            filter: &Filter::ARTIFACT,
            who: PlayerRel::EachPlayer,
            tap_cost: Some(false),
            mana_ability: None,
        },
        &[Effect::DealDamage {
            amount: Amount::Fixed(1),
            target: TargetSpec::Player(PlayerRel::ControllerOfEvent),
        }],
    );
    let leech = triggered!(
        Trigger::AbilityActivated {
            filter: &Filter::ARTIFACT,
            who: PlayerRel::Opponent,
            tap_cost: Some(false),
            mana_ability: None,
        },
        LEECH_LIFE,
    );
    let possession = triggered!(
        Trigger::AbilityActivated {
            filter: &Filter::AttachedToBySource,
            who: PlayerRel::EachPlayer,
            tap_cost: Some(false),
            mana_ability: None,
        },
        &[Effect::DealDamage {
            amount: Amount::Fixed(2),
            target: TargetSpec::Player(PlayerRel::ControllerOfEvent),
        }],
    );
    for (ability, oracle) in [
        (
            wind,
            "Whenever an artifact becomes tapped or a player activates an artifact's ability without {T} in its activation cost, this enchantment deals 1 damage to that artifact's controller.",
        ),
        (
            leech,
            "Whenever an artifact an opponent controls becomes tapped or an opponent activates an artifact's ability without {T} in its activation cost, you gain 1 life.",
        ),
        (
            possession,
            "Whenever enchanted artifact becomes tapped or a player activates an ability of enchanted artifact without {T} in its activation cost, this Aura deals 2 damage to that artifact's controller.",
        ),
    ] {
        assert_eq!(map(std::slice::from_ref(&ability), oracle).lines, [Some(0)]);
        for wrong in [
            "Whenever an artifact becomes tapped, draw a card.",
            "Whenever an artifact enters, draw a card.",
            "Whenever this artifact dies, draw a card.",
            "Whenever this artifact activates an ability, draw a card.",
        ] {
            assert!(!content_fits(&ability, wrong), "accepted {wrong}");
        }
    }
}

// Append to cards-codegen/src/lines/tests.rs after root approval.
#[test]
fn frostwalk_combat_creature_damage_keeps_its_printed_line() {
    use baylee_cards_dsl::{TargetSpec, Trigger, triggered};
    static FREEZE: &[Effect] = &[
        Effect::TapEventObject,
        Effect::SuppressUntap {
            target: TargetSpec::EventObject,
            steps: 1,
        },
    ];
    let freeze = triggered!(Trigger::DealsCombatDamageToCreature(&Filter::This), FREEZE);
    assert_eq!(map(std::slice::from_ref(&freeze),
        "Whenever this land deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step."
    ).lines, [Some(0)]);
    assert!(!content_fits(
        &freeze,
        "Whenever a creature an opponent controls deals combat damage to a creature, tap that creature."
    ));
    assert!(!content_fits(
        &freeze,
        "Whenever this land enters, tap target creature."
    ));
}

#[test]
fn suppression_effect_does_not_hide_telekinesis_or_cascade_oracle_lines() {
    use baylee_cards_dsl::{TargetReq, TargetSpec, Trigger, spell, triggered};
    static CASCADE: &[Effect] = &[Effect::SuppressUntap {
        target: TargetSpec::Object(&Filter::CREATURE),
        steps: 1,
    }];
    static TELEKINESIS: &[Effect] = &[
        Effect::TapTarget,
        Effect::SuppressUntap {
            target: TargetSpec::Object(&Filter::CREATURE),
            steps: 2,
        },
    ];
    let spell = spell!(
        TELEKINESIS,
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    );
    let mapping = map(
        &[spell],
        "Tap target creature. That creature doesn't untap during its controller's next two untap steps.",
    );
    // Spell bodies use the whole card text, not an activated/triggered
    // sentence index. Suppression must preserve that existing contract.
    assert_eq!(mapping.lines, [None]);
    let trigger = triggered!(
        Trigger::ETB,
        CASCADE,
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    );
    assert_eq!(map(&[trigger], "This land enters tapped.\nWhen this land enters, target creature an opponent controls doesn't untap during its controller's next untap step.").lines, [Some(1)]);
}

#[test]
fn counted_color_mana_and_energy_costs_keep_their_printed_lines() {
    assert_eq!(
        line_shape("{T}: For each color among permanents you control, add one mana of that color."),
        LineShape::Mana
    );
    assert_eq!(
        line_shape(
            "{1}, {T}: For each color among monocolored permanents you control, add one mana of that color."
        ),
        LineShape::Mana
    );
    assert_eq!(
        line_shape(
            "{T}: For each color among target player's permanents, add one mana of that color."
        ),
        LineShape::Activated
    );
    assert!(cost_fits(
        &baylee_cards_dsl::cost!("{3}", TapSelf, PayEnergyX, SacrificeSelf),
        "{3}, {T}, Pay X {E}, Sacrifice this land: Destroy target nonland permanent with mana value X."
    ));
    assert!(!cost_fits(
        &baylee_cards_dsl::cost!("{2}", TapSelf, PayEnergyX, SacrificeSelf),
        "{3}, {T}, Pay X {E}, Sacrifice this land: Destroy target nonland permanent with mana value X."
    ));
}

#[test]
fn exert_payment_distinguishes_otherwise_identical_activation_costs() {
    use baylee_cards_dsl::{Cost, CostPart, ManaCost};
    let exert = Cost {
        mana: ManaCost::parse("{R}"),
        parts: &[CostPart::TapSelf, CostPart::ExertSelf],
    };
    let ordinary = Cost {
        mana: ManaCost::parse("{R}"),
        parts: &[CostPart::TapSelf],
    };
    let printed = "{R}, {T}, Exert this land: Add {R}{R}.";
    assert!(cost_fits(&exert, printed));
    assert!(!cost_fits(&ordinary, printed));
    assert!(!cost_fits(&exert, "{R}, {T}: Add {R}{R}."));
    assert!(parts_fit(exert.parts, "exert this land"));
    assert!(!parts_fit(exert.parts, "tap this land"));
}

#[test]
fn a_self_trigger_narrowed_by_a_condition_keeps_its_own_sentence() {
    use baylee_cards_dsl::{Trigger, counters, triggered};
    static RETURNS: Filter = Filter::And(&[
        Filter::This,
        Filter::Not(&Filter::HasCounter(counters::DEATH)),
    ]);
    static EXILES: Filter = Filter::And(&[Filter::This, Filter::HasCounter(counters::DEATH)]);
    let returns = triggered!(Trigger::Dies(&RETURNS), &[Effect::ExileSource]);
    let exiles = triggered!(Trigger::Dies(&EXILES), &[Effect::ExileSource]);
    let text = "Flying\nWhen this creature dies, exile it if it had a death counter on it. Otherwise, return it to the battlefield under your control and put a death counter on it.";
    assert_eq!(map(&[returns, exiles], text).lines, [Some(1), Some(1)]);
}

#[test]
fn life_loss_trigger_lines_keep_their_event_and_player_relation() {
    use baylee_cards_dsl::{PlayerRel, Trigger, triggered};
    let ability = triggered!(Trigger::LosesLife(PlayerRel::You), &[]);
    assert!(content_fits(
        &ability,
        "Whenever you lose life, draw a card."
    ));
    assert!(!content_fits(
        &ability,
        "Whenever you gain life, draw a card."
    ));
    assert!(!content_fits(
        &ability,
        "Whenever an opponent loses life, draw a card."
    ));
    let opponent = triggered!(Trigger::LosesLife(PlayerRel::Opponent), &[]);
    assert!(content_fits(
        &opponent,
        "Whenever an opponent loses life, draw a card."
    ));
}

/// An ability word is no part of a sentence's shape (CR 207.2c), and a modal
/// sentence's dash is not one: `Choose one — ` stays what it was.
#[test]
fn an_ability_word_does_not_hide_the_trigger_after_it() {
    let shape = |line| line_shape(line);
    assert_eq!(
        shape("Landfall — Whenever a land you control enters, you gain 1 life."),
        LineShape::Triggered
    );
    assert_eq!(
        shape("Constellation — Whenever an enchantment you control enters, scry 1."),
        LineShape::Triggered
    );
    assert_ne!(
        shape("Choose one — Target player draws a card."),
        LineShape::Triggered
    );
    assert_ne!(
        shape("{2}: Draw a card — when you do, scry 1."),
        LineShape::Triggered
    );
}

#[test]
fn conditional_alternative_costs_fit_ability_words_trailing_ifs_and_single_taps() {
    static COND: baylee_cards_dsl::Condition = baylee_cards_dsl::Condition::AttackedWithAtLeast(1);
    let raid_cost = baylee_cards_dsl::cost!("{1}{R}");
    let raid_text = "Raid \u{2014} If you attacked this turn, you may pay {1}{R} \
                     rather than pay this spell's mana cost.\nDraw a card.";
    assert_eq!(
        map_alternatives(&[alt(raid_cost, AltCondition::If(&COND))], raid_text),
        vec![Some(0)]
    );
    assert_eq!(
        map_alternatives(&[alt(raid_cost, AltCondition::Always)], raid_text),
        vec![None]
    );

    let trailing_cost = baylee_cards_dsl::cost!("{B}");
    let trailing_text = "You may pay {B} rather than pay this spell's mana cost \
                         if there are seven or more cards in your graveyard.\nDraw a card.";
    assert_eq!(
        map_alternatives(
            &[alt(trailing_cost, AltCondition::If(&COND))],
            trailing_text
        ),
        vec![Some(0)]
    );
    assert_eq!(
        map_alternatives(&[alt(trailing_cost, AltCondition::Always)], trailing_text),
        vec![None]
    );

    let single_tap = baylee_cards_dsl::cost!(
        "{U}",
        TapN {
            filter: &Filter::Any,
            count: 1,
        }
    );
    let single_tap_text = "You may pay {U} and tap an untapped artifact you control \
                           rather than pay this spell's mana cost.\nDraw a card.";
    assert_eq!(
        map_alternatives(&[alt(single_tap, AltCondition::Always)], single_tap_text),
        vec![Some(0)]
    );
}

#[test]
fn a_later_if_sentence_on_the_line_is_not_the_alternative_costs_condition() {
    static COND: baylee_cards_dsl::Condition = baylee_cards_dsl::Condition::AttackedWithAtLeast(1);
    let cost = baylee_cards_dsl::cost!("{1}{B}");
    let text = "You may pay {1}{B} rather than pay this spell's mana cost. \
                Draw a card if you control a Swamp.\nDraw a card.";
    assert_eq!(
        map_alternatives(&[alt(cost, AltCondition::Always)], text),
        vec![Some(0)],
        "the permission's own sentence states no condition"
    );
    assert_eq!(
        map_alternatives(&[alt(cost, AltCondition::If(&COND))], text),
        vec![None],
        "nor does the next sentence lend it one"
    );
}

#[test]
fn loyalty_mana_and_outlast_keyword_headers_keep_their_printed_lines() {
    use baylee_cards_dsl::cost;
    assert_eq!(line_shape("\u{2212}1: Add {R}{R}."), LineShape::Loyalty);
    assert_eq!(
        line_shape("\u{2212}2: Add {R} for each Mountain you control."),
        LineShape::Loyalty
    );
    assert!(cost_fits(
        &cost!("{W}", TapSelf),
        "Outlast {W} ({W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)"
    ));
}

#[test]
fn player_choice_mana_lines_share_mana_shape() {
    assert_eq!(
        line_shape("{T}: A player of your choice adds {C}."),
        LineShape::Mana
    );
    assert_eq!(
        line_shape("{T}, Sacrifice a Forest: Choose a player. That player adds {G}{G}{G}."),
        LineShape::Mana
    );
}

#[test]
fn add_mana_choice_for_and_player_mana_triggers_align_under_cr_605_1() {
    use baylee_cards_dsl::{
        AbilityDef, Amount, Cost, Effect, Filter, ManaColor, ManaDistribution, ManaSource,
        PlayerFilter, PlayerRel, Trigger, mana_ability, triggered,
    };

    static CHOICE_COLORS: [ManaColor; 5] = [
        ManaColor::White,
        ManaColor::Blue,
        ManaColor::Black,
        ManaColor::Red,
        ManaColor::Green,
    ];
    static CHOICE_FOR: [Effect; 1] = [Effect::AddManaChoiceFor {
        who: PlayerRel::Chosen,
        source: ManaSource::Choice(&CHOICE_COLORS),
        amount: Amount::Fixed(1),
        distribution: ManaDistribution::OneColor,
        restriction: None,
    }];
    static SEARCHLIGHT_EFFECTS: [Effect; 1] = [Effect::ChoosePlayerEx {
        chooser: PlayerRel::You,
        filter: PlayerFilter::Among(PlayerRel::EachPlayer),
        random: false,
        remember: false,
        if_none: &[],
        then: &CHOICE_FOR,
    }];
    static SEARCHLIGHT: AbilityDef = mana_ability!(Cost::TAP, &SEARCHLIGHT_EFFECTS);
    static FERTILE: AbilityDef = triggered!(
        Trigger::TappedForMana {
            by: PlayerRel::EachPlayer,
            filter: &Filter::AttachedToBySource,
        },
        &CHOICE_FOR
    );
    let searchlight_text =
        "{T}: Choose a player. That player adds one mana of any color they choose.";
    assert_eq!(line_shape(searchlight_text), LineShape::Mana);
    assert_eq!(ability_shape(&SEARCHLIGHT), LineShape::Mana);
    assert_eq!(map(&[SEARCHLIGHT], searchlight_text).lines, vec![Some(0)]);

    let fertile_text = "Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any color.";
    assert_eq!(line_shape(fertile_text), LineShape::Mana);
    assert_eq!(ability_shape(&FERTILE), LineShape::Mana);
    assert_eq!(map(&[FERTILE], fertile_text).lines, vec![Some(0)]);

    assert_eq!(
        line_shape(
            "Whenever a player taps a land for mana, that player adds one mana of any type that land produced."
        ),
        LineShape::Mana
    );
    assert_eq!(
        line_shape(
            "At the beginning of each upkeep, count the number of permanents. If the number is odd, until end of turn, red creatures get +1/+1 and whenever a player taps a Mountain for mana, that player adds an additional {R}."
        ),
        LineShape::Triggered
    );
}

/// "Whenever you gain or lose life": the sentence is found by either event.
#[test]
fn a_trigger_with_two_events_finds_its_sentence_by_either() {
    use baylee_cards_dsl::effect::PlayerRel;
    use baylee_cards_dsl::{Trigger, triggered};
    static EITHER: [Trigger; 2] = [
        Trigger::GainsLife(PlayerRel::You),
        Trigger::LosesLife(PlayerRel::You),
    ];
    let ability = triggered!(Trigger::AnyOf(&EITHER), draw(1), once_per_turn = true);
    let text = "Flying\nWhenever you gain or lose life during your turn, draw a card. This ability triggers only once each turn.";
    assert_eq!(map(&[ability], text).lines, vec![Some(1)]);
}

#[test]
fn a_modal_trigger_is_not_the_choice_made_as_the_permanent_enters() {
    use baylee_cards_dsl::{ModalRestriction, Trigger, modal_triggered};
    static ODD: Filter = Filter::ManaValueParity { odd: true };
    static EVEN: Filter = Filter::ManaValueParity { odd: false };
    let [odd, even] = [&ODD, &EVEN].map(|spell| {
        modal_triggered!(
            Trigger::SpellCast(spell),
            &[],
            restriction = ModalRestriction::OncePerPermanent
        )
    });
    let text = "As this creature enters, choose odd or even.\nWhenever an opponent casts a spell of the chosen quality, choose one —\n• Draw a card.\n• You gain 2 life.";
    assert_eq!(map(&[odd, even], text).lines, [Some(1), Some(1)]);
}

/// Milling is a cost here, so the ability uses the stack (CR 605.1a) and the
/// sentence that makes mana is still the one it prints.
#[test]
fn a_cost_that_mills_keeps_the_mana_ability_s_sentence() {
    use baylee_cards_dsl::{CostDeed, activated, cost};
    use baylee_core::mana::ManaColor;
    const MANA: &[Effect] = &[Effect::mana(ManaColor::Colorless, 1)];
    let ability = activated!(cost!(TapSelf, Do(CostDeed::Mill(1))), MANA);
    let text = "{T}, Mill a card: Add {C}. (To mill a card, put the top card of your library into your graveyard.)";
    assert_eq!(line_shape(text), LineShape::Activated);
    assert_eq!(ability_shape(&ability), LineShape::Activated);
    assert_eq!(map(&[ability], text).lines, vec![Some(0)]);
}

/// The symbols in what the mana may be spent on are none it makes.
#[test]
fn a_spending_restriction_that_names_x_hides_no_mana() {
    use baylee_cards_dsl::effect::SpendRider;
    use baylee_cards_dsl::{ALL_MANA_COLORS, mana_ability};
    use baylee_core::mana::ManaColor;
    static SPEND: Filter = Filter::Or(&[Filter::XInManaCost, Filter::CmcAtLeast(5)]);
    const FIXED: &[Effect] = &[
        Effect::mana(ManaColor::Green, 1).restricted(&SPEND, SpendRider::None),
        Effect::mana(ManaColor::Blue, 1).restricted(&SPEND, SpendRider::None),
    ];
    const CHOICE: &[Effect] = &[
        Effect::mana_choice_dynamic(ALL_MANA_COLORS, Amount::SourcePower)
            .restricted(&SPEND, SpendRider::None),
    ];
    const GREEN: &[Effect] = &[Effect::mana(ManaColor::Green, 1)];
    let text = "{T}: Add {G}{U}. Spend this mana only to cast spells with mana value 5 or greater or spells with {X} in their mana costs.";
    assert_eq!(map(&[mana_ability!(FIXED)], text).lines, vec![Some(0)]);
    let text = "{T}: Add X mana of any one color, where X is Helga's power. Spend this mana only to cast creature spells with mana value 4 or greater or creature spells with {X} in their mana costs.";
    assert_eq!(map(&[mana_ability!(CHOICE)], text).lines, vec![Some(0)]);
    let other =
        "{T}: Add {R}{G}. Spend this mana only to cast spells with {X} in their mana costs.";
    assert_eq!(map(&[mana_ability!(GREEN)], other).lines, vec![None]);
}

/// A cost told in prose may be long: the Baron's names its cards, where they are
/// and what they are counted by. Its row in the client was empty without it.
#[test]
fn a_long_prose_cost_is_still_a_cost() {
    let line = "Boast — Exile any number of black cards from your graveyard with fifteen or \
                more black mana symbols among their mana costs: Copy those exiled cards.";
    assert_eq!(line_shape(line), LineShape::Activated);
}

/// "Add {B}{B} or {G}{G}" is two abilities of one sentence (Cadaverous Bloom),
/// "Add {G} or {U}" one ability with a choice.
#[test]
fn each_arm_of_two_symbols_finds_the_one_sentence() {
    use baylee_cards_dsl::{Cost, CostFrom, CostTo, MoveCost, cost, mana_ability};
    use baylee_core::mana::ManaColor;
    const FROM_HAND: Cost = cost!(MoveCard(&MoveCost {
        from: CostFrom::YourHand,
        to: CostTo::Exile,
        filter: &Filter::Any,
    }));
    const BLACK: &[Effect] = &[Effect::mana(ManaColor::Black, 2)];
    const GREEN: &[Effect] = &[Effect::mana(ManaColor::Green, 2)];
    const RED: &[Effect] = &[Effect::mana(ManaColor::Red, 2)];
    const ONE: &[Effect] = &[Effect::mana(ManaColor::Green, 1)];
    let paid = |effects| mana_ability!(FROM_HAND, effects);
    let text = "Exile a card from your hand: Add {B}{B} or {G}{G}.";
    let lines = |effects| map(&[paid(effects)], text).lines;
    assert_eq!(
        map(&[paid(BLACK), paid(GREEN)], text).lines,
        vec![Some(0), Some(0)]
    );
    assert_eq!(lines(RED), vec![None]);
    let choice = "{T}: Add {G} or {U}.";
    assert_eq!(map(&[mana_ability!(ONE)], choice).lines, vec![None]);
}
