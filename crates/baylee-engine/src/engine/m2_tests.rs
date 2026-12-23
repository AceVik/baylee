use super::*;
use baylee_cards_dsl::{
    AbilityDef, CardDef, CommanderRule, Coverage, Effect, FaceDef, Filter, KeywordSet, Layer,
    Modifier, PartnerKind, StaticAbility, TargetReq, TargetSpec,
};
use baylee_core::ids::{CardIndex, PrintRef};
use baylee_core::preset::{
    AIProfile, DeckEntry, Finish, FormatId, GamePreset, PrintInfo, SeatController, SeatSpec,
};
use baylee_core::types::{SupertypeSet, TypeSet};

// ---------------------------------------------------------------- fixtures
// Synthetic cards injected via the CardLookup seam (indexes 1000+).

const ANTHEM_LORD: u32 = 1000;
const FAKE_LATTICE: u32 = 1001;
const TEST_BEAR: u32 = 1002;
const PUMP_SPELL: u32 = 1003;
const STEAL_SPELL: u32 = 1004;
const KROSA_SPELL: u32 = 1005;
const BOLT_SPELL: u32 = 1006;
const CONDITIONAL_CYCLER: u32 = 1007;
const LIMITED_FONT: u32 = 1008;

static CREATURE_F: Filter = Filter::HasType(TypeSet::CREATURE);
static CREATURE_YOU: Filter =
    Filter::And(&[Filter::HasType(TypeSet::CREATURE), Filter::ControlledByYou]);
static THIS_F: Filter = Filter::This;

fn face(name: &'static str, cost: &'static str, types: TypeSet, pt: Option<(i16, i16)>) -> FaceDef {
    FaceDef {
        name,
        mana_cost: baylee_core::mana::ManaCost::parse(cost),
        x_mana_color: None,
        x_mana_colors: None,
        extra_target_cost: 0,
        types,
        supertypes: SupertypeSet::EMPTY,
        subtypes: &[],
        power: pt.map(|(p, _)| p),
        toughness: pt.map(|(_, t)| t),
        loyalty: None,
        defense: None,
        alternative_costs: &[],
        prototype: None,
        freerunning: None,
        disguise: None,
        replicate: None,
        multikicker: None,
        buyback: None,
        additional_costs: &[],
        kicked_targets: None,
        mandatory_additional_costs: &[],
        enter_modifiers: &[],
        abilities: &[],
        keywords: KeywordSet::EMPTY,
        color_indicator: baylee_core::color::ColorSet::EMPTY,
        castable_from_hand: true,
        foretell: None,
        miracle: None,
        madness: None,
        entwine: None,
        modes_instead: None,
        flashback: None,
        flashback_parts: &[],
        beam_me_up: None,
        delve: false,
        convoke: false,
        improvise: false,
        waterbend: false,
        cost_reduction: None,
        disturb: false,
        adventure: false,
        flip: false,
        omen: false,
        meld_partner: None,
        chosen_costs: &[],
        dash: None,
        blitz: None,
        mutate: None,
        morph: None,
        megamorph: None,
        morph_parts: &[],
        bestow: None,
        jump_start: false,
        aftermath: false,
        escape: None,
        behold_or_pay: None,
        bargain: false,
        emerge: None,
        squad: None,
        offspring: None,
        plot: None,
        casualty: None,
        impending: None,
        gift: None,
        warp: None,
        mayhem: None,
        optional_cost: None,
        optional_cost_grants_flash: false,
    }
}

fn def(index: u32, face: FaceDef, abilities: &'static [AbilityDef]) -> CardDef {
    CardDef {
        index: CardIndex::new(index),
        oracle_id: "test",
        scryfall_id: "test",
        faces: Box::leak(Box::new([face])),
        color_identity: baylee_core::color::ColorSet::EMPTY,
        keywords: KeywordSet::EMPTY,
        commander: CommanderRule::NotEligible,
        partner: PartnerKind::None,
        coverage: Coverage::Implemented,
        abilities,
        ..CardDef::DEFAULT
    }
}

fn card_index(oracle_id: &str) -> CardIndex {
    baylee_cards::by_oracle_id(oracle_id)
        .expect("card exists")
        .index
}

struct TestLookup {
    anthem_lord: &'static CardDef,
    fake_lattice: &'static CardDef,
    test_bear: &'static CardDef,
    pump_spell: &'static CardDef,
    steal_spell: &'static CardDef,
    krosa_spell: &'static CardDef,
    bolt_spell: &'static CardDef,
    conditional_cycler: &'static CardDef,
    limited_font: &'static CardDef,
}

static ANTHEM_ABILITIES: &[AbilityDef] = &[AbilityDef::Static(StaticAbility {
    source_zone: baylee_cards_dsl::ZoneRef::Battlefield,
    layer: Layer::PtModify,
    filter: CREATURE_YOU,
    modifier: Modifier::ModifyPT(1, 1),
    condition: None,
})];

static LATTICE_ABILITIES: &[AbilityDef] = &[AbilityDef::Static(StaticAbility {
    source_zone: baylee_cards_dsl::ZoneRef::Battlefield,
    layer: Layer::Type,
    filter: Filter::Any,
    modifier: Modifier::AddType(TypeSet::ARTIFACT),
    condition: None,
})];

static PUMP_EFFECTS: &[Effect] = &[Effect::CreateContinuousEffect {
    layer: Layer::PtModify,
    filter: &THIS_F,
    modifier: Modifier::ModifyPT(3, 3),
    duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
}];

static PUMP_ABILITIES: &[AbilityDef] = &[AbilityDef::Spell {
    effects: PUMP_EFFECTS,
    targets: Some(TargetReq::one(TargetSpec::Object(&CREATURE_F))),
    second_targets: None,
    third_targets: None,
    condition: None,
}];

/// Act of Treason without the haste: a layer-2 control change that ends
/// with the turn.
static STEAL_EFFECTS: &[Effect] = &[Effect::CreateContinuousEffect {
    layer: Layer::Control,
    filter: &THIS_F,
    modifier: Modifier::GainControl,
    duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
}];

static STEAL_ABILITIES: &[AbilityDef] = &[AbilityDef::Spell {
    effects: STEAL_EFFECTS,
    targets: Some(TargetReq::one(TargetSpec::Object(&CREATURE_F))),
    second_targets: None,
    third_targets: None,
    condition: None,
}];

/// Might of Old Krosa's shape: one effect that both pumps and grants a
/// keyword, bound to the spell's target rather than to a filter.
static KROSA_EFFECTS: &[Effect] = &[Effect::PumpTarget {
    power: baylee_cards_dsl::Amount::Fixed(4),
    toughness: baylee_cards_dsl::Amount::Fixed(4),
    keywords: KeywordSet::TRAMPLE,
    duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
}];

static KROSA_ABILITIES: &[AbilityDef] = &[AbilityDef::Spell {
    effects: KROSA_EFFECTS,
    targets: Some(TargetReq::one(TargetSpec::Object(&CREATURE_F))),
    second_targets: None,
    third_targets: None,
    condition: None,
}];

/// Lightning Bolt: "any target" (CR 115.4), which is a set spanning
/// objects and players.
static BOLT_EFFECTS: &[Effect] = &[Effect::DealDamage {
    amount: baylee_cards_dsl::Amount::Fixed(3),
    target: TargetSpec::AnyTarget,
}];

static BOLT_ABILITIES: &[AbilityDef] = &[AbilityDef::Spell {
    effects: BOLT_EFFECTS,
    targets: Some(TargetReq::one(TargetSpec::AnyTarget)),
    second_targets: None,
    third_targets: None,
    condition: None,
}];

/// Cycling behind a precondition: no card in the pool prints one, and the
/// hand-zone scan in `abilities.rs` read `Activated` alone until it did.
static LAND_F: Filter = Filter::HasType(TypeSet::LAND);

static CYCLER_EFFECTS: &[Effect] = &[Effect::DrawCards {
    amount: baylee_cards_dsl::Amount::Fixed(1),
}];

static CYCLER_ABILITIES: &[AbilityDef] = &[AbilityDef::ActivatedConditional {
    cost: baylee_cards_dsl::Cost {
        mana: baylee_core::mana::ManaCost::ZERO,
        parts: &[baylee_cards_dsl::CostPart::DiscardSelf],
    },
    effects: CYCLER_EFFECTS,
    targets: None,
    second_targets: None,
    third_targets: None,
    timing: baylee_cards_dsl::ActivationTiming::InstantSpeed,
    mana_ability: false,
    zone: baylee_cards_dsl::ActivationZone::Hand,
    condition: baylee_cards_dsl::Condition::ControlCount(&LAND_F, 1),
    limit: baylee_cards_dsl::ActivationLimit::Unlimited,
    x_value: baylee_cards_dsl::ActivationX::Any,
    cost_reduction: None,
}];

/// A limit on the *conditional* twin, which no card in the pool prints
/// either: Wall of Roots' "activate only once each turn" sits on a plain
/// `Activated`, so the arm beside it in both offer scans has nothing to hold
/// it. The two arms are four lines apart and were written in one edit, which
/// is exactly the shape that goes wrong later — `ActivatedConditional` has
/// been a forgotten twin here before, in six readers at once.
///
/// Free, because the cost is not what this is about, and a draw so that
/// taking it is visible.
static FONT_ABILITIES: &[AbilityDef] = &[AbilityDef::ActivatedConditional {
    cost: baylee_cards_dsl::Cost::FREE,
    effects: CYCLER_EFFECTS,
    targets: None,
    second_targets: None,
    third_targets: None,
    timing: baylee_cards_dsl::ActivationTiming::InstantSpeed,
    mana_ability: false,
    zone: baylee_cards_dsl::ActivationZone::Battlefield,
    condition: baylee_cards_dsl::Condition::ControlCount(&LAND_F, 1),
    limit: baylee_cards_dsl::ActivationLimit::PerTurn(1),
    x_value: baylee_cards_dsl::ActivationX::Any,
    cost_reduction: None,
}];

impl TestLookup {
    fn new() -> Self {
        let anthem_lord: &'static CardDef = Box::leak(Box::new(def(
            ANTHEM_LORD,
            face("Anthem Lord", "{1}{W}", TypeSet::CREATURE, Some((2, 2))),
            ANTHEM_ABILITIES,
        )));
        let fake_lattice: &'static CardDef = Box::leak(Box::new(def(
            FAKE_LATTICE,
            face("Fake Lattice", "{6}", TypeSet::ARTIFACT, None),
            LATTICE_ABILITIES,
        )));
        let test_bear: &'static CardDef = Box::leak(Box::new(def(
            TEST_BEAR,
            face("Test Bear", "{1}{G}", TypeSet::CREATURE, Some((2, 2))),
            &[],
        )));
        let pump_spell: &'static CardDef = Box::leak(Box::new(def(
            PUMP_SPELL,
            face("Pump Spell", "{G}", TypeSet::SORCERY, None),
            PUMP_ABILITIES,
        )));
        let steal_spell: &'static CardDef = Box::leak(Box::new(def(
            STEAL_SPELL,
            face("Steal Spell", "{G}", TypeSet::SORCERY, None),
            STEAL_ABILITIES,
        )));
        let krosa_spell: &'static CardDef = Box::leak(Box::new(def(
            KROSA_SPELL,
            face("Krosa Spell", "{G}", TypeSet::SORCERY, None),
            KROSA_ABILITIES,
        )));
        let bolt_spell: &'static CardDef = Box::leak(Box::new(def(
            BOLT_SPELL,
            face("Bolt Spell", "{G}", TypeSet::INSTANT, None),
            BOLT_ABILITIES,
        )));
        let limited_font: &'static CardDef = Box::leak(Box::new(def(
            LIMITED_FONT,
            face("Limited Font", "{1}", TypeSet::ARTIFACT, None),
            FONT_ABILITIES,
        )));
        let conditional_cycler: &'static CardDef = Box::leak(Box::new(def(
            CONDITIONAL_CYCLER,
            face(
                "Conditional Cycler",
                "{2}{G}",
                TypeSet::CREATURE,
                Some((1, 1)),
            ),
            CYCLER_ABILITIES,
        )));
        Self {
            anthem_lord,
            fake_lattice,
            test_bear,
            pump_spell,
            steal_spell,
            krosa_spell,
            bolt_spell,
            conditional_cycler,
            limited_font,
        }
    }
}

impl CardLookup for TestLookup {
    fn card(&self, index: CardIndex) -> Option<&'static CardDef> {
        match index.get() {
            ANTHEM_LORD => Some(self.anthem_lord),
            FAKE_LATTICE => Some(self.fake_lattice),
            TEST_BEAR => Some(self.test_bear),
            PUMP_SPELL => Some(self.pump_spell),
            STEAL_SPELL => Some(self.steal_spell),
            KROSA_SPELL => Some(self.krosa_spell),
            BOLT_SPELL => Some(self.bolt_spell),
            CONDITIONAL_CYCLER => Some(self.conditional_cycler),
            LIMITED_FONT => Some(self.limited_font),
            _ => baylee_cards::by_index(index),
        }
    }
}

fn entry(card: u32) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: CardIndex::new(card),
        print: PrintRef::new(0),
    }
}

fn preset_bf(seed: u64, bf0: &[u32], hand0: &[u32]) -> GamePreset {
    let forest = card_index("b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6").get();
    let deck: Vec<DeckEntry> = (0..60).map(|_| entry(forest)).collect();
    let mk = |bf: &[u32], hand: &[u32]| SeatSpec {
        controller: SeatController::Ai(AIProfile::default()),
        capabilities: baylee_core::preset::SeatCapabilities {
            dev_commands: true,
            see_hidden: false,
        },
        deck: deck.clone(),
        sideboard: vec![],
        commanders: vec![],
        starting_life: None,
        starting_hand: Some(hand.iter().map(|c| entry(*c)).collect()),
        starting_battlefield: bf.iter().map(|c| entry(*c)).collect(),
        emblems: vec![],
        team: None,
    };
    GamePreset {
        rules: baylee_core::card_metadata::RulesMetadata::default(),
        format: FormatId::Freeform,
        seed,
        house_rules: HouseRules {
            starting_player: Some(0),
            ..Default::default()
        },
        modifiers: vec![],
        prints: vec![PrintInfo {
            scryfall_id: uuid::Uuid::nil(),
            lang: "EN".into(),
            finish: Finish::Normal,
        }],
        seats: vec![mk(bf0, hand0), mk(&[], &[])],
    }
}

/// Like [`preset_bf`], but seat 1 starts with a board of its own — which
/// is what a control-change test needs something to steal from.
fn preset_duel(seed: u64, bf0: &[u32], hand0: &[u32], bf1: &[u32]) -> GamePreset {
    let mut preset = preset_bf(seed, bf0, hand0);
    preset.seats[1].starting_battlefield = bf1.iter().map(|c| entry(*c)).collect();
    preset
}

fn keep_mulligans(engine: &mut Engine<TestLookup>) {
    for _ in 0..2 {
        match engine.pending().clone() {
            Pending::Mulligan { player, .. } => {
                engine.apply(player, PlayerAction::MulliganKeep).unwrap();
            }
            other => panic!("expected mulligan, got {other:?}"),
        }
    }
}

fn bear(engine: &Engine<TestLookup>) -> ObjectId {
    engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index.get() == TEST_BEAR))
        })
        .expect("bear on battlefield")
}

fn power_toughness(engine: &Engine<TestLookup>, id: ObjectId) -> (i16, i16) {
    let c = engine.state().object(id).unwrap().characteristics();
    (c.power.unwrap(), c.toughness.unwrap())
}

#[test]
fn anthem_grants_and_structurally_removes() {
    let lookup = TestLookup::new();
    let mut engine = Engine::new(&preset_bf(7, &[ANTHEM_LORD, TEST_BEAR], &[]), lookup).unwrap();
    keep_mulligans(&mut engine);
    let bear = bear(&engine);
    assert_eq!(power_toughness(&engine, bear), (3, 3), "anthem applies");

    // Destroy the anthem lord → the effect deregisters structurally.
    let lord = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index.get() == ANTHEM_LORD))
        })
        .unwrap();
    sba::destroy(
        engine
            .dev_state_mut(PlayerId::new(0))
            .expect("the test preset grants dev commands"),
        lord,
    );
    // Force the machine to sync (any action works; concession is too
    // destructive, so pass priority).
    let Pending::Priority { player, .. } = engine.pending().clone() else {
        panic!("expected priority")
    };
    engine.apply(player, PlayerAction::PassPriority).unwrap();
    assert_eq!(power_toughness(&engine, bear), (2, 2), "anthem removed");
}

#[test]
fn lattice_turns_everything_into_artifacts() {
    let lookup = TestLookup::new();
    let mut engine = Engine::new(&preset_bf(8, &[FAKE_LATTICE, TEST_BEAR], &[]), lookup).unwrap();
    keep_mulligans(&mut engine);
    let bear = bear(&engine);
    assert!(
        engine
            .state()
            .object(bear)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::ARTIFACT)
    );
    assert!(
        engine
            .state()
            .object(bear)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE)
    );
}

#[test]
fn nexus_makes_library_cards_allies() {
    let lookup = TestLookup::new();
    let nexus = card_index("9b2cdbed-c733-409b-b0e4-2c8960c25111").get();
    let chupacabra = card_index("7b459306-149b-4f43-abc1-2dd70c748c0e").get();
    // Deck: chupacabras (NOT Allies) mixed with forests.
    let forest = card_index("b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6").get();
    let deck: Vec<DeckEntry> = (0..60)
        .map(|i| entry(if i % 2 == 0 { chupacabra } else { forest }))
        .collect();
    let mut preset = preset_bf(11, &[nexus], &[]);
    preset.seats[0].deck = deck;
    preset.seats[1].deck = preset.seats[0].deck.clone();
    let mut engine = Engine::new(&preset, lookup).unwrap();
    keep_mulligans(&mut engine);
    let p0 = PlayerId::new(0);

    // Every chupacabra card in p0's library is an Ally now (cross-zone
    // projection), so a Tazri-style Ally search may offer it.
    let lib = engine.state().zones.list(ZoneLocation::Library(p0)).clone();
    let chup = lib
        .iter()
        .copied()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index.get() == chupacabra))
        })
        .expect("chupacabra in library");
    let c = engine.state().object(chup).unwrap().characteristics();
    assert!(
        c.subtypes
            .contains(baylee_core::generated::subtypes::creature::ALLY),
        "library card must be an Ally under Maskwood Nexus"
    );

    // And the same search restricted to actual allies of the deck owner
    // would offer the card too (filter evaluated against projection).
    let matches_ally = crate::eval::matches(
        &Filter::And(&[
            Filter::HasSubtype(baylee_core::generated::subtypes::creature::ALLY),
            Filter::HasType(TypeSet::CREATURE),
        ]),
        engine.state(),
        engine.state().object(chup).unwrap(),
        p0,
        chup,
    );
    assert!(matches_ally);
    let nexus_object = engine
        .state
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            engine
                .state
                .object(*id)
                .unwrap()
                .card
                .is_some_and(|c| c.index.get() == nexus)
        })
        .unwrap();
    engine
        .state
        .move_object(
            nexus_object,
            ZoneLocation::Graveyard(p0),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .unwrap();
    engine.sync_static_effects();
    engine.state.refresh_characteristics();
    assert!(
        !engine
            .state
            .object(chup)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ALLY),
        "#120: library projection expires with Nexus"
    );
}

#[test]
fn pump_lasts_until_end_of_turn() {
    let lookup = TestLookup::new();
    let forest = card_index("b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6").get();
    let mut engine =
        Engine::new(&preset_bf(9, &[TEST_BEAR, forest], &[PUMP_SPELL]), lookup).unwrap();
    keep_mulligans(&mut engine);
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let bear = bear(&engine);

    // Walk to p0's main, tap the forest, cast the pump on the bear.
    let mut guard = 0;
    while !(matches!(engine.state().turn.phase, Phase::FirstMain)
        && engine.state().turn.active == p0)
    {
        let Pending::Priority { player, .. } = engine.pending().clone() else {
            panic!()
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
        guard += 1;
        assert!(guard < 20);
    }
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!()
    };
    for source in legal.mana_abilities.clone() {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source })
            .unwrap();
    }
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!()
    };
    let pump = engine.state().zones.list(ZoneLocation::Hand(p0))[0];
    assert!(legal.castable.contains(&pump));
    engine
        .apply(p0, PlayerAction::CastSpell { card: pump })
        .unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected targets")
    };
    assert_eq!(options, vec![bear]);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bear],
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    assert_eq!(power_toughness(&engine, bear), (5, 5), "pump applied");

    // Walk until the turn ends (cleanup passes through instantly when no
    // discard is needed) — then the pump must be gone.
    let turn_before = engine.state().turn.number;
    let mut guard = 0;
    while engine.state().turn.number == turn_before {
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected: {other:?}"),
        }
        guard += 1;
        assert!(guard < 100, "turn never ended");
    }
    assert_eq!(
        power_toughness(&engine, bear),
        (2, 2),
        "pump expired at cleanup"
    );
}

/// Layer 2 (CR 613.1b): a control-changing continuous effect moves the
/// permanent for exactly as long as it lasts, and every rule that asks
/// "who controls this" sees the new answer — without the effect having to
/// touch the permanent at all.
#[test]
fn control_change_lasts_only_as_long_as_the_effect() {
    let lookup = TestLookup::new();
    let forest = card_index("b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6").get();
    let mut engine = Engine::new(
        &preset_duel(31, &[forest], &[STEAL_SPELL], &[TEST_BEAR]),
        lookup,
    )
    .unwrap();
    keep_mulligans(&mut engine);
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let bear = bear(&engine);
    assert_eq!(
        engine.state().object(bear).unwrap().controller,
        p1,
        "the bear did not start on seat 1's side"
    );

    // p0's main phase: tap the forest and steal the bear.
    let mut guard = 0;
    while !(matches!(engine.state().turn.phase, Phase::FirstMain)
        && engine.state().turn.active == p0)
    {
        let Pending::Priority { player, .. } = engine.pending().clone() else {
            panic!("expected priority, got {:?}", engine.pending())
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
        guard += 1;
        assert!(guard < 20, "never reached p0's main phase");
    }
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority")
    };
    for source in legal.mana_abilities.clone() {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source })
            .unwrap();
    }
    let steal = engine.state().zones.list(ZoneLocation::Hand(p0))[0];
    engine
        .apply(p0, PlayerAction::CastSpell { card: steal })
        .unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected a target choice, got {:?}", engine.pending())
    };
    assert_eq!(options, vec![bear], "the only creature is the bear");
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bear],
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();

    assert_eq!(
        engine.state().object(bear).unwrap().controller,
        p0,
        "the control effect did not move the bear"
    );
    assert_eq!(
        engine.state().object(bear).unwrap().base_controller,
        p1,
        "a continuous effect overwrote the permanent's own controller"
    );
    // CR 302.6: freshly gained control means freshly summoning-sick.
    assert!(
        !combat::can_attack(engine.state(), p0, bear),
        "a stolen creature attacked the turn it changed hands"
    );

    // Play on until p0's turn ends; the effect expires and the bear goes home.
    let turn = engine.state().turn.number;
    let mut guard = 0;
    while engine.state().turn.number == turn {
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected while finishing the turn: {other:?}"),
        }
        guard += 1;
        assert!(guard < 60, "the turn never ended");
    }
    assert_eq!(
        engine.state().object(bear).unwrap().controller,
        p1,
        "the bear never went home"
    );
}

fn keywords_of(engine: &Engine<TestLookup>, id: ObjectId) -> KeywordSet {
    engine
        .state()
        .object(id)
        .unwrap()
        .characteristics()
        .keywords
}

/// Walks to seat 0's first main, taps the CR 305.6 shortcut for mana and
/// casts the single card in hand at `target`.
///
/// `legal.mana_abilities` and not `legal.abilities`: a printed `{T}: Add …`
/// is left standing, which is right for this module's synthetic boards and
/// would be wrong on a board with one. `testkit::tap_all_mana` is the helper
/// that takes both lists (#159).
fn cast_at(engine: &mut Engine<TestLookup>, target: ObjectId) {
    let p0 = PlayerId::new(0);
    let mut guard = 0;
    while !(matches!(engine.state().turn.phase, Phase::FirstMain)
        && engine.state().turn.active == p0)
    {
        let Pending::Priority { player, .. } = engine.pending().clone() else {
            panic!()
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
        guard += 1;
        assert!(guard < 20);
    }
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!()
    };
    for source in legal.mana_abilities.clone() {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source })
            .unwrap();
    }
    let spell = engine.state().zones.list(ZoneLocation::Hand(p0))[0];
    engine
        .apply(p0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    let Pending::ChooseTargets { .. } = engine.pending().clone() else {
        panic!("expected targets")
    };
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![target],
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine
        .apply(PlayerId::new(1), PlayerAction::PassPriority)
        .unwrap();
}

/// `Effect::PumpTarget` binds to what the spell targeted, and carries its
/// keyword grant with it.
///
/// The two halves land in different layers — the keyword in 6, the P/T in
/// 7c (CR 613.1) — so this is the test that they are nonetheless one
/// effect from the card's point of view: both arrive together and both
/// leave together.
#[test]
fn a_pump_reaches_its_target_and_brings_its_keyword() {
    let lookup = TestLookup::new();
    let forest = card_index("b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6").get();
    let mut engine =
        Engine::new(&preset_bf(11, &[TEST_BEAR, forest], &[KROSA_SPELL]), lookup).unwrap();
    keep_mulligans(&mut engine);
    let bear = bear(&engine);
    assert!(
        !keywords_of(&engine, bear).contains(KeywordSet::TRAMPLE),
        "the bear starts without trample"
    );

    cast_at(&mut engine, bear);
    assert_eq!(power_toughness(&engine, bear), (6, 6), "pump applied");
    assert!(
        keywords_of(&engine, bear).contains(KeywordSet::TRAMPLE),
        "the same effect granted trample"
    );

    let turn_before = engine.state().turn.number;
    let mut guard = 0;
    while engine.state().turn.number == turn_before {
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected: {other:?}"),
        }
        guard += 1;
        assert!(guard < 100, "turn never ended");
    }
    assert_eq!(power_toughness(&engine, bear), (2, 2), "pump expired");
    assert!(
        !keywords_of(&engine, bear).contains(KeywordSet::TRAMPLE),
        "the keyword expired with it, not after it"
    );
}

/// "Any target" (CR 115.4) is one choice over a set that spans objects and
/// players, and a burn spell may point at either half.
///
/// The half that had never worked is the player: the engine's target list
/// was `Vec<ObjectId>`, so `TargetSpec::Object(&Filter::Any)` — which is
/// what the transcoder used to write here — enumerated the battlefield and
/// nothing else. The card looked implemented and could not point at a face.
#[test]
fn any_target_can_be_a_creature_or_a_face() {
    let forest = card_index("b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6").get();
    let mut engine = Engine::new(
        &preset_bf(12, &[TEST_BEAR, forest], &[BOLT_SPELL]),
        TestLookup::new(),
    )
    .unwrap();
    keep_mulligans(&mut engine);
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let bear = bear(&engine);

    let mut guard = 0;
    while !(matches!(engine.state().turn.phase, Phase::FirstMain)
        && engine.state().turn.active == p0)
    {
        let Pending::Priority { player, .. } = engine.pending().clone() else {
            panic!()
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
        guard += 1;
        assert!(guard < 20);
    }
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!()
    };
    for source in legal.mana_abilities.clone() {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source })
            .unwrap();
    }
    let spell = engine.state().zones.list(ZoneLocation::Hand(p0))[0];
    engine
        .apply(p0, PlayerAction::CastSpell { card: spell })
        .unwrap();

    let Pending::ChooseTargets {
        options,
        player_options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected targets")
    };
    assert!(options.contains(&bear), "the creature is on offer");
    assert!(
        player_options.contains(&p0) && player_options.contains(&p1),
        "both faces are on offer: {player_options:?}"
    );
    assert_eq!((min, max), (1, 1), "exactly one target, from either half");

    // CR 601.2c: a seat named twice is not two targets. The spell stores its
    // players as a set, so an answer that counts as two and resolves as one
    // has to be refused here rather than silently deduplicated.
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![p1, p1],
                },
            )
            .is_err(),
        "the same face twice is not two targets"
    );

    let life_before = engine.state().players[p1.get() as usize].life;
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    assert_eq!(
        engine.state().players[p1.get() as usize].life,
        life_before - 3,
        "three to the face"
    );
    assert_eq!(
        power_toughness(&engine, bear),
        (2, 2),
        "and the creature it could have hit is untouched"
    );
}

/// The cycler in seat 0's hand.
fn cycler(engine: &Engine<TestLookup>, seat: PlayerId) -> ObjectId {
    engine
        .state()
        .zones
        .list(ZoneLocation::Hand(seat))
        .iter()
        .copied()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index.get() == CONDITIONAL_CYCLER))
        })
        .expect("cycler in hand")
}

/// Passes until `seat` holds priority, and hands back what it was offered.
#[track_caller]
fn offer_to(engine: &mut Engine<TestLookup>, seat: PlayerId) -> LegalActions {
    for _ in 0..20 {
        let Pending::Priority { player, legal, .. } = engine.pending().clone() else {
            panic!("expected priority, got {:?}", engine.pending())
        };
        if player == seat {
            return *legal;
        }
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }
    panic!("{seat:?} never held priority");
}

/// A hand-zone ability with a precondition on it is offered exactly when
/// the precondition holds — and then activates.
///
/// The battlefield scan in `abilities.rs` has read both `Activated` and
/// `ActivatedConditional` since conditional abilities existed; the
/// hand-zone scan beside it read only the first, so an ability like this
/// one appeared nowhere, however plainly its condition was met.
/// `start_activation` would have taken it: it checks the condition and the
/// zone and had every arm it needed. Nothing in the pool prints cycling
/// behind a condition today, which is why the sweep in `offer_tests` — and
/// every game ever played here — could not have found it.
#[test]
fn a_conditional_hand_ability_is_offered_once_its_condition_holds() {
    let p0 = PlayerId::new(0);
    let forest = card_index("b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6").get();

    // No land, no offer.
    let mut bare = Engine::new(
        &preset_bf(31, &[], &[CONDITIONAL_CYCLER]),
        TestLookup::new(),
    )
    .unwrap();
    keep_mulligans(&mut bare);
    let held = cycler(&bare, p0);
    let legal = offer_to(&mut bare, p0);
    assert!(
        !legal.abilities.iter().any(|(id, _)| *id == held),
        "the condition is unmet, so the ability is not offered"
    );

    // One land and the same card is offered.
    let mut ready = Engine::new(
        &preset_bf(31, &[forest], &[CONDITIONAL_CYCLER]),
        TestLookup::new(),
    )
    .unwrap();
    keep_mulligans(&mut ready);
    let held = cycler(&ready, p0);
    let legal = offer_to(&mut ready, p0);
    let (_, ability_index) = legal
        .abilities
        .iter()
        .copied()
        .find(|(id, _)| *id == held)
        .expect("a land is on the battlefield, so the ability is offered");

    // And what was offered is accepted: the card is discarded to its own
    // cost and the ability draws.
    let hand_before = ready.state().zones.list(ZoneLocation::Hand(p0)).len();
    ready
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: held,
                ability_index,
            },
        )
        .expect("the engine takes the ability it offered");
    for _ in 0..10 {
        if ready.state().zones.stack_is_empty() {
            break;
        }
        let Pending::Priority { player, .. } = ready.pending().clone() else {
            panic!("expected priority, got {:?}", ready.pending())
        };
        ready.apply(player, PlayerAction::PassPriority).unwrap();
    }
    assert!(
        ready
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p0))
            .contains(&held),
        "the cycler discarded itself to pay"
    );
    assert_eq!(
        ready.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before,
        "one card left the hand as a cost and one was drawn"
    );
}

/// The activation limit on the conditional twin, and the tally keyed by
/// object rather than by card.
///
/// Wall of Roots holds the plain `Activated` arm in `card_tests`. This holds
/// the one beside it, which no printed card reaches: the two were written in
/// one edit and sit four lines apart, which is the shape a later edit gets
/// half of — `ActivatedConditional` has been a forgotten twin in this repo
/// before, in six readers at once.
///
/// Two copies, because "once each turn" is a sentence about the *permanent*
/// and not about the card: `GameState::ability_fires` is keyed on the object
/// id, so one Font being spent must leave the other alone. A tally keyed on
/// the card index would pass every assertion above this one.
#[test]
fn an_activation_limit_is_spent_per_permanent_and_not_per_card() {
    let p0 = PlayerId::new(0);
    let forest = card_index("b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6").get();
    let mut engine = Engine::new(
        &preset_bf(37, &[forest, LIMITED_FONT, LIMITED_FONT], &[]),
        TestLookup::new(),
    )
    .unwrap();
    keep_mulligans(&mut engine);

    let fonts: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index.get() == LIMITED_FONT))
        })
        .collect();
    assert_eq!(fonts.len(), 2, "two Fonts on the battlefield");

    let legal = offer_to(&mut engine, p0);
    for font in &fonts {
        assert!(
            legal.abilities.contains(&(*font, 0)),
            "a land is out, so the condition holds and both are offered"
        );
    }

    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: fonts[0],
                ability_index: 0,
            },
        )
        .expect("the engine takes the ability it offered");
    for _ in 0..10 {
        if engine.state().zones.stack_is_empty() {
            break;
        }
        let Pending::Priority { player, .. } = engine.pending().clone() else {
            panic!("expected priority, got {:?}", engine.pending())
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }

    let legal = offer_to(&mut engine, p0);
    assert!(
        !legal.abilities.contains(&(fonts[0], 0)),
        "the one that was used is spent for the turn"
    );
    assert!(
        legal.abilities.contains(&(fonts[1], 0)),
        "and the other one has not been used at all"
    );
}
