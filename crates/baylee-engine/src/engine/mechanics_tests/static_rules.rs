//! Static abilities that change one rule of the game
//! (`Modifier::Rule`, CR 604.1, 613.11), played by permanents nobody printed.
//!
//! Every board has the permanent the rule names and its neighbour it does not
//! name, so an exception that reached too far would fail here as well as one
//! that did nothing.

use super::*;
use baylee_cards_dsl::prelude::{equip, static_ability};
use baylee_cards_dsl::{
    Amount, AmountCmp, Condition, Filter, Find, Modifier, PlayerRel, StaticRule, ZoneSel,
};
use baylee_core::generated::subtypes;
use baylee_core::types::SupertypeSet;

const LEGEND: u32 = 9701;
const OTHER_LEGEND: u32 = 9702;
const GALLERY: u32 = 9703;
const BROTHER: u32 = 9704;
const SHADE: u32 = 9705;
const BIRD: u32 = 9706;
const DRAGON: u32 = 9707;
const DRYAD: u32 = 9708;
const SHADE_WALL: u32 = 9709;
const HUNTER: u32 = 9710;
const BEAR: u32 = 9711;
const BANNER: u32 = 9712;
const BLADE: u32 = 9713;
const BRAWLER: u32 = 9714;
const CAULDRON: u32 = 9715;
const RITES: u32 = 9716;
const ORB: u32 = 9717;
const SEEKER: u32 = 9718;
const ELIXIR: u32 = 9719;
const TAPPER: u32 = 9720;
const ARTIFACT_LEGEND: u32 = 9721;
const BEAM: u32 = 9722;
const MAROONED: u32 = 9723;

static LEGENDARY: Filter = Filter::HasSupertype(SupertypeSet::LEGENDARY);
static NOT_LEGENDARY: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&LEGENDARY)]);
static DRAGONS: Filter = Filter::HasSubtype(subtypes::creature::DRAGON);
static YOUR_CREATURES: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]);
static EQUIPMENT: Filter = Filter::HasSubtype(subtypes::artifact::EQUIPMENT);
static SHADOWED: Filter = Filter::HasKeyword(KeywordSet::SHADOW);
static BROTHERS: Filter = Filter::HasSubtype(subtypes::creature::SAMURAI);

static GALLERY_AB: &[AbilityDef] = &[static_ability!(
    Filter::CREATURE,
    Modifier::Rule(StaticRule::NoLegendRule)
)];
static TWO_BROTHERS: Condition = Condition::AmountCompare {
    left: &Amount::CountOf {
        filter: &BROTHERS,
        zone: ZoneSel::Battlefield,
    },
    op: AmountCmp::Equal,
    right: &Amount::Fixed(2),
};
static BROTHER_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::Rule(StaticRule::NoLegendRule),
    condition = Some(TWO_BROTHERS)
)];
static DRYAD_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::Rule(StaticRule::BlocksDespiteShadow)
)];
static SHADE_WALL_AB: &[AbilityDef] = &[
    static_ability!(
        Filter::This,
        Modifier::Rule(StaticRule::BlocksDespiteShadow)
    ),
    static_ability!(Filter::This, Modifier::CantBlock(&SHADOWED)),
];
static HUNTER_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::Rule(StaticRule::BlocksAsThoughWithReach(&DRAGONS))
)];
static BANNER_AB: &[AbilityDef] = &[
    equip!("{0}"),
    static_ability!(
        Filter::This,
        Modifier::Rule(StaticRule::CantBeAttachedTo(&NOT_LEGENDARY))
    ),
];
static BLADE_AB: &[AbilityDef] = &[equip!("{0}")];
static BRAWLER_AB: &[AbilityDef] = &[static_ability!(
    EQUIPMENT,
    Modifier::Rule(StaticRule::CantBeAttachedTo(&Filter::This))
)];
static CAULDRON_AB: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::Rule(StaticRule::ExtraLandPlays {
        who: PlayerRel::EachPlayer,
        count: 1,
    })
)];
static RITES_AB: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::Rule(StaticRule::ExtraLandPlays {
        who: PlayerRel::EachOpponent,
        count: 1,
    })
)];
static ORB_AB: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::Rule(StaticRule::CantSearchLibraries {
        who: PlayerRel::EachPlayer,
    })
)];
static SEEKER_AB: &[AbilityDef] = &[free(
    &[Effect::SearchLibrary {
        filter: &Filter::Any,
        finds: &[Find::HAND],
        optional: false,
    }],
    None,
)];
static ELIXIR_AB: &[AbilityDef] = &[static_ability!(
    YOUR_CREATURES,
    Modifier::Rule(StaticRule::ActivatesAsThoughWithHaste)
)];
static TAPPER_AB: &[AbilityDef] = &[paid(Cost::TAP, &[Effect::gain_life(1)], None)];
static MAROONED_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::Rule(StaticRule::CantBeBeamedUp)
)];

fn creature(
    index: u32,
    keywords: KeywordSet,
    (power, toughness): (i16, i16),
    abilities: &'static [AbilityDef],
) -> &'static CardDef {
    card(
        index,
        creature_face("Creature", "{0}", power, toughness),
        keywords,
        abilities,
    )
}

fn relic(index: u32, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        index,
        face("Relic", "{1}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        abilities,
    )
}

/// A legendary card of these types, with a subtype where the rule reads one.
fn legend(
    index: u32,
    name: &'static str,
    types: TypeSet,
    subtypes: &'static [baylee_core::ids::SubtypeId],
    abilities: &'static [AbilityDef],
) -> &'static CardDef {
    let face = FaceDef {
        supertypes: SupertypeSet::LEGENDARY,
        types,
        subtypes,
        ..creature_face(name, "{1}", 2, 2)
    };
    card(index, face, KeywordSet::EMPTY, abilities)
}

fn equipment(index: u32, abilities: &'static [AbilityDef]) -> &'static CardDef {
    let face = FaceDef {
        subtypes: &[subtypes::artifact::EQUIPMENT],
        ..face("Equipment", "{1}", TypeSet::ARTIFACT)
    };
    card(index, face, KeywordSet::EMPTY, abilities)
}

fn cards() -> Vec<&'static CardDef> {
    use subtypes::creature::{DRAGON as DRAGON_TYPE, SAMURAI};
    let (no, shadow, flying) = (KeywordSet::EMPTY, KeywordSet::SHADOW, KeywordSet::FLYING);
    let dragon = FaceDef {
        subtypes: &[DRAGON_TYPE],
        ..creature_face("Dragon", "{1}", 4, 4)
    };
    let beam = FaceDef {
        rare: rare(FaceRare {
            beam_me_up: Some(ManaCost::ZERO),
            ..FaceRare::NONE
        }),
        ..face("Beam", "{9}", TypeSet::SORCERY)
    };
    vec![
        legend(LEGEND, "Legend", TypeSet::CREATURE, &[], &[]),
        legend(OTHER_LEGEND, "Other Legend", TypeSet::CREATURE, &[], &[]),
        legend(
            ARTIFACT_LEGEND,
            "Legendary Relic",
            TypeSet::ARTIFACT,
            &[],
            &[],
        ),
        legend(
            BROTHER,
            "Brother",
            TypeSet::CREATURE,
            &[SAMURAI],
            BROTHER_AB,
        ),
        creature(BEAR, no, (2, 2), &[]),
        creature(SHADE, shadow, (2, 2), &[]),
        creature(BIRD, flying, (2, 2), &[]),
        card(DRAGON, dragon, flying, &[]),
        creature(DRYAD, no, (2, 1), DRYAD_AB),
        creature(SHADE_WALL, shadow, (0, 4), SHADE_WALL_AB),
        creature(HUNTER, no, (2, 2), HUNTER_AB),
        creature(BRAWLER, no, (2, 2), BRAWLER_AB),
        creature(TAPPER, no, (1, 1), TAPPER_AB),
        creature(MAROONED, no, (1, 1), MAROONED_AB),
        equipment(BANNER, BANNER_AB),
        equipment(BLADE, BLADE_AB),
        relic(GALLERY, GALLERY_AB),
        relic(CAULDRON, CAULDRON_AB),
        relic(RITES, RITES_AB),
        relic(ORB, ORB_AB),
        relic(SEEKER, SEEKER_AB),
        relic(ELIXIR, ELIXIR_AB),
        card(BEAM, beam, no, &[]),
    ]
}

fn asks_for_a_legend(engine: &Bench) -> bool {
    matches!(engine.pending(), Pending::LegendChoice { .. })
}

/// "The legend rule doesn't apply to creatures": both players' creatures are
/// spared, and a legendary artifact beside them is not (CR 704.5j).
#[test]
fn the_legend_rule_passes_over_what_the_ability_names() {
    let spared = bench(
        1,
        cards(),
        [
            Seat::with(&[GALLERY, OTHER_LEGEND, OTHER_LEGEND]),
            Seat::with(&[LEGEND, LEGEND]),
        ],
    );
    assert!(!asks_for_a_legend(&spared), "{:?}", spared.pending());
    let zone = ZoneLocation::Battlefield;
    assert_eq!(objects(&spared, zone, OTHER_LEGEND).len(), 2);
    assert_eq!(objects(&spared, zone, LEGEND).len(), 2);

    let ordinary = bench(1, cards(), [Seat::with(&[LEGEND, LEGEND]), Seat::default()]);
    assert!(asks_for_a_legend(&ordinary), "{:?}", ordinary.pending());

    let artifacts = bench(
        1,
        cards(),
        [
            Seat::with(&[GALLERY, ARTIFACT_LEGEND, ARTIFACT_LEGEND]),
            Seat::default(),
        ],
    );
    assert!(asks_for_a_legend(&artifacts), "{:?}", artifacts.pending());
}

/// "If there are exactly two on the battlefield, the legend rule doesn't apply
/// to them": the third brings the rule back for its controller, and the count
/// is of both players' permanents.
#[test]
fn the_exception_ends_with_its_condition() {
    let two = bench(
        2,
        cards(),
        [Seat::with(&[BROTHER, BROTHER]), Seat::default()],
    );
    assert!(!asks_for_a_legend(&two), "{:?}", two.pending());
    let three = bench(
        2,
        cards(),
        [Seat::with(&[BROTHER, BROTHER]), Seat::with(&[BROTHER])],
    );
    assert!(asks_for_a_legend(&three), "{:?}", three.pending());
}

/// Who may block whom: the first of each pair is the blocker.
#[test]
fn a_blocker_reads_the_attacker_by_its_own_rule() {
    let engine = bench(
        3,
        cards(),
        [
            Seat::with(&[SHADE, BIRD, DRAGON, BEAR]),
            Seat::with(&[DRYAD, SHADE_WALL, HUNTER, BRAWLER]),
        ],
    );
    let on = |index| the(&engine, ZoneLocation::Battlefield, index);
    let may = |blocker, attacker| {
        crate::combat::can_block(engine.state(), them(), on(blocker), on(attacker))
    };
    // "As though it had shadow" takes nothing away: the Dryad still blocks a
    // creature without shadow (CR 609.4).
    assert!(may(DRYAD, SHADE) && may(DRYAD, BEAR));
    assert!(!may(BRAWLER, SHADE) && may(BRAWLER, BEAR));
    // "As though they didn't have shadow", with shadow of its own: neither.
    assert!(!may(SHADE_WALL, SHADE) && !may(SHADE_WALL, BEAR));
    // Reach for Dragons only.
    assert!(may(HUNTER, DRAGON) && !may(HUNTER, BIRD) && may(HUNTER, BEAR));
    assert!(!may(BRAWLER, DRAGON));
}

/// The ability of an Equipment that can't be attached to a creature may target
/// it and then moves nothing (CR 301.5c, 701.3b); one that is there anyway
/// becomes unattached (CR 704.5n).
#[test]
fn an_equipment_stays_off_what_its_rule_names() {
    let mut engine = bench(
        4,
        cards(),
        [
            Seat::with(&[BANNER, BLADE, LEGEND, BEAR, BRAWLER]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let on = |engine: &Bench, index| the(engine, ZoneLocation::Battlefield, index);
    let host = |engine: &Bench, index| {
        engine
            .state()
            .object(on(engine, index))
            .unwrap()
            .attached_to
    };
    let equip = |engine: &mut Bench, what: u32, whom: u32| {
        let (source, target) = (on(engine, what), on(engine, whom));
        activate(engine, me(), source, 0);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![target],
                    players: vec![],
                },
            )
            .expect("any creature you control is a legal target");
        settle(engine, me());
    };
    let (legend, bear, brawler) = (on(&engine, LEGEND), on(&engine, BEAR), on(&engine, BRAWLER));
    equip(&mut engine, BANNER, BEAR);
    assert_eq!(host(&engine, BANNER), None);
    equip(&mut engine, BANNER, LEGEND);
    assert_eq!(host(&engine, BANNER), Some(legend));
    equip(&mut engine, BANNER, BEAR);
    assert_eq!(host(&engine, BANNER), Some(legend), "it stays where it is");

    equip(&mut engine, BLADE, BEAR);
    equip(&mut engine, BLADE, BRAWLER);
    assert_eq!(host(&engine, BLADE), Some(bear), "it can't be equipped");

    let (banner, blade) = (on(&engine, BANNER), on(&engine, BLADE));
    let state = engine.dev_state_mut(me()).expect("a dev seat");
    state.attach(banner, bear);
    state.attach(blade, brawler);
    engine
        .apply(me(), PlayerAction::PassPriority)
        .expect("priority passes");
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { .. })
    });
    assert_eq!((host(&engine, BANNER), host(&engine, BLADE)), (None, None));
}

fn lands_this_turn(engine: &mut Bench, seat: PlayerId) -> usize {
    to_main(engine, seat);
    let mut played = 0;
    loop {
        let (player, legal) = offer(engine);
        assert_eq!(player, seat);
        let Some(&land) = legal.lands.first() else {
            return played;
        };
        engine
            .apply(seat, PlayerAction::PlayLand { card: land })
            .expect("an offered land is played");
        played += 1;
    }
}

/// "Each player may play an additional land on each of their turns", twice, and
/// the same sentence about the opponents alone (CR 305.2).
#[test]
fn additional_lands_are_for_the_players_named() {
    let hand = [forest(); 5];
    let mut engine = bench(
        5,
        cards(),
        [
            Seat::with(&[CAULDRON, CAULDRON, RITES]).holding(&hand),
            Seat::default().holding(&hand),
        ],
    );
    assert_eq!(lands_this_turn(&mut engine, me()), 3);
    assert_eq!(lands_this_turn(&mut engine, them()), 4);

    let mut plain = bench(
        5,
        cards(),
        [Seat::default().holding(&hand), Seat::default()],
    );
    assert_eq!(lands_this_turn(&mut plain, me()), 1);
}

/// "Players can't search libraries": the search asks nothing and finds nothing,
/// and the rest of the ability happens (CR 101.3, 609.3).
#[test]
fn nobody_searches_under_the_prohibition() {
    let mut engine = bench(
        6,
        cards(),
        [Seat::with(&[SEEKER, ORB]), Seat::with(&[SEEKER])],
    );
    for seat in [me(), them()] {
        to_main(&mut engine, seat);
        let source = *objects(&engine, ZoneLocation::Battlefield, SEEKER)
            .iter()
            .find(|id| engine.state().object(**id).unwrap().controller == seat)
            .expect("each player has one");
        let before = engine.state().zones.list(ZoneLocation::Hand(seat)).len();
        activate(&mut engine, seat, source, 0);
        settle(&mut engine, seat);
        let after = engine.state().zones.list(ZoneLocation::Hand(seat)).len();
        assert_eq!(before, after);
    }

    let mut free_search = bench(6, cards(), [Seat::with(&[SEEKER]), Seat::default()]);
    to_main(&mut free_search, me());
    let source = the(&free_search, ZoneLocation::Battlefield, SEEKER);
    activate(&mut free_search, me(), source, 0);
    walk_until(&mut free_search, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
}

/// "You may activate abilities of creatures you control as though those
/// creatures had haste": the ability is offered on the turn the creature comes,
/// and the creature still can't attack (CR 302.6).
#[test]
fn abilities_come_early_and_attacks_do_not() {
    for (helper, offered) in [(ELIXIR, true), (GALLERY, false)] {
        let mut engine = bench(
            7,
            cards(),
            [Seat::with(&[helper]).holding(&[TAPPER]), Seat::default()],
        );
        to_main(&mut engine, me());
        let card = the(&engine, ZoneLocation::Hand(me()), TAPPER);
        engine
            .apply(me(), PlayerAction::CastSpell { card })
            .expect("a free creature");
        settle(&mut engine, me());
        let tapper = the(&engine, ZoneLocation::Battlefield, TAPPER);
        let (_, legal) = offer(&engine);
        assert_eq!(legal.abilities.contains(&(tapper, 0)), offered);
        assert!(!crate::combat::can_attack(engine.state(), me(), tapper));
        let taken = engine.apply(
            me(),
            PlayerAction::ActivateAbility {
                source: tapper,
                ability_index: 0,
            },
        );
        assert_eq!(taken.is_ok(), offered, "the check is the offer's");
    }
}

/// "Can't be beamed up": the creature is no answer to the cost, and where it is
/// the only one the card can't be cast from the graveyard at all.
#[test]
fn a_creature_that_cant_be_beamed_up_pays_for_nothing() {
    let offered = |board: &[u32]| {
        let mut engine = bench(
            8,
            cards(),
            [Seat::with(board).holding(&[BEAM]), Seat::default()],
        );
        let beam = the(&engine, ZoneLocation::Hand(me()), BEAM);
        engine
            .dev_state_mut(me())
            .expect("a dev seat")
            .move_object(
                beam,
                ZoneLocation::Graveyard(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("the card moves");
        to_main(&mut engine, me());
        let (_, legal) = offer(&engine);
        let options = crate::casting::beam_return_options(engine.state(), me(), beam);
        let on_board: Vec<u32> = options
            .iter()
            .filter_map(|id| engine.state().object(*id)?.card)
            .map(|card| card.index.get())
            .collect();
        (legal.castable.contains(&beam), on_board)
    };
    assert_eq!(offered(&[MAROONED, BEAR]), (true, vec![BEAR]));
    assert_eq!(offered(&[MAROONED]), (false, vec![]));
}
