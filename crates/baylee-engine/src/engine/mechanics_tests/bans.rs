//! What a static ability keeps players from doing: playing lands
//! (`StaticRule::CantPlayLands`), activating abilities
//! (`StaticRule::CantActivate`), crewing (`StaticRule::CantCrew`), and all of
//! it on another player's turn (`PlayerRel::NonactivePlayers`).

use super::*;
use baylee_cards_dsl::prelude::{crew, mana_ability, saddle, spell, static_ability};
use baylee_cards_dsl::{
    ActivatedAbilityKind, ActivationZone, Activations, Cost, CostPart, Duration, Filter, Modifier,
    PlayerRel, StaticRule, TargetSpec, ZoneRef,
};
use baylee_core::generated::subtypes;

const STONE: u32 = 9901;
const WALKER: u32 = 9902;
const CYCLER: u32 = 9903;
const RELIC: u32 = 9904;
const RITE: u32 = 9905;
const PILOT: u32 = 9906;
const CART: u32 = 9907;
const MOUNT: u32 = 9908;
const GROUNDED: u32 = 9909;
const SOLITUDE: u32 = 9910;
const MINER: u32 = 9911;
/// The first card of a ban on activations; the others follow in order.
const BAN: u32 = 9920;
/// The first card of a ban on land plays.
const NO_LAND: u32 = 9930;

static STONE_AB: &[AbilityDef] = &[
    mana_ability!(&[Effect::mana_of_any_color()]),
    free(&[Effect::gain_life(1)], None),
];
static WALKER_AB: &[AbilityDef] = &[AbilityDef::Loyalty {
    cost: 1,
    effects: &[Effect::gain_life(1)],
    targets: None,
    second_targets: None,
    third_targets: None,
}];
static CYCLER_AB: &[AbilityDef] = &[baylee_cards_dsl::prelude::activated!(
    Cost {
        mana: ManaCost::ZERO,
        parts: &[CostPart::DiscardSelf],
    },
    &[Effect::draw(1)],
    zone = ActivationZone::Hand
)];
static RELIC_AB: &[AbilityDef] = &[baylee_cards_dsl::prelude::activated!(
    Cost::FREE,
    &[Effect::gain_life(1)],
    zone = ActivationZone::Graveyard
)];
static RITE_AB: &[AbilityDef] = &[spell!(&[Effect::gain_life(1)])];
static CART_AB: &[AbilityDef] = &[crew!(3)];
static MOUNT_AB: &[AbilityDef] = &[saddle!(3)];
static GROUNDED_AB: &[AbilityDef] = &[static_ability!(
    Filter::CREATURE,
    Modifier::Rule(StaticRule::CantCrew)
)];
static SOLITUDE_AB: &[AbilityDef] = &[
    ban(
        PlayerRel::NonactivePlayers,
        &Filter::Any,
        Activations::Every,
    ),
    static_ability!(
        Filter::Any,
        Modifier::PlayersCantCast {
            who: PlayerRel::NonactivePlayers,
            filter: &Filter::Any,
        }
    ),
];
static MINER_AB: &[AbilityDef] = &[free(
    &[Effect::continuous(
        &Filter::Any,
        Modifier::Rule(StaticRule::CantPlayLands {
            who: PlayerRel::Chosen,
            cards: &Filter::Any,
        }),
        Duration::UntilEndOfTurn,
    )],
    Some(TargetReq::one(TargetSpec::AnyPlayer)),
)];

const fn ban(who: PlayerRel, sources: &'static Filter, which: Activations) -> AbilityDef {
    static_ability!(
        Filter::Any,
        Modifier::Rule(StaticRule::CantActivate {
            who,
            sources,
            which,
        })
    )
}

const fn no_land(who: PlayerRel, cards: &'static Filter) -> AbilityDef {
    static_ability!(
        Filter::Any,
        Modifier::Rule(StaticRule::CantPlayLands { who, cards })
    )
}

const IN_GRAVEYARD: Filter = Filter::InZone(ZoneRef::Graveyard);
const IN_HAND: Filter = Filter::InZone(ZoneRef::Hand);

/// A ban, and which of the five abilities still stand under it: the walker's,
/// the stone's mana ability, its other one, cycling, the one from a graveyard.
/// The last is a basic land's mana.
static BANS: &[(&[AbilityDef], [bool; 6])] = &[
    (
        &[ban(
            PlayerRel::EachPlayer,
            &IN_GRAVEYARD,
            Activations::Every,
        )],
        [true, true, true, true, false, true],
    ),
    (
        &[ban(
            PlayerRel::EachPlayer,
            &Filter::Any,
            Activations::Loyalty,
        )],
        [false, true, true, true, true, true],
    ),
    (
        &[ban(
            PlayerRel::You,
            &Filter::Any,
            Activations::Of(ActivatedAbilityKind::Cycling),
        )],
        [true, true, true, false, true, true],
    ),
    (
        &[ban(
            PlayerRel::You,
            &Filter::Any,
            Activations::WithTapSymbol,
        )],
        [true, false, true, true, true, false],
    ),
    (
        &[ban(PlayerRel::You, &Filter::Any, Activations::NotMana)],
        [false, true, false, false, false, true],
    ),
    (
        &[ban(
            PlayerRel::You,
            &Filter::Any,
            Activations::NeitherManaNorLoyalty,
        )],
        [true, true, false, false, false, true],
    ),
    (
        &[ban(PlayerRel::EachPlayer, &Filter::Any, Activations::Every)],
        [false; 6],
    ),
    (
        &[ban(
            PlayerRel::EachOpponent,
            &Filter::Any,
            Activations::Every,
        )],
        [true; 6],
    ),
];

/// A ban on land plays, and whether a land in hand is still played.
static NO_LANDS: &[(&[AbilityDef], bool)] = &[
    (&[no_land(PlayerRel::You, &Filter::Any)], false),
    (&[no_land(PlayerRel::EachPlayer, &IN_HAND)], false),
    (&[no_land(PlayerRel::EachPlayer, &IN_GRAVEYARD)], true),
    (&[no_land(PlayerRel::EachOpponent, &Filter::Any)], true),
];

fn cards() -> Vec<&'static CardDef> {
    let artifact = |index, name, kinds: &'static [_], abilities| {
        card(
            index,
            FaceDef {
                subtypes: kinds,
                ..face(name, "{0}", TypeSet::ARTIFACT)
            },
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut cards = vec![
        artifact(STONE, "Stone", &[], STONE_AB),
        artifact(CYCLER, "Cycler", &[], CYCLER_AB),
        artifact(RELIC, "Relic", &[], RELIC_AB),
        artifact(CART, "Cart", &[subtypes::artifact::VEHICLE], CART_AB),
        artifact(GROUNDED, "Grounded", &[], GROUNDED_AB),
        artifact(SOLITUDE, "Solitude", &[], SOLITUDE_AB),
        artifact(MINER, "Miner", &[], MINER_AB),
        card(
            WALKER,
            FaceDef {
                loyalty: Some(3),
                ..face("Walker", "{0}", TypeSet::PLANESWALKER)
            },
            KeywordSet::EMPTY,
            WALKER_AB,
        ),
        card(
            RITE,
            face("Rite", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            RITE_AB,
        ),
        card(
            PILOT,
            creature_face("Pilot", "{0}", 3, 3),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            MOUNT,
            FaceDef {
                subtypes: &[subtypes::creature::MOUNT],
                ..creature_face("Mount", "{0}", 1, 1)
            },
            KeywordSet::EMPTY,
            MOUNT_AB,
        ),
    ];
    for (index, (abilities, _)) in (BAN..).zip(BANS) {
        cards.push(artifact(index, "Ban", &[], abilities));
    }
    for (index, (abilities, _)) in (NO_LAND..).zip(NO_LANDS) {
        cards.push(artifact(index, "No Land", &[], abilities));
    }
    cards
}

fn board(mine: &[u32], hand: &[u32], theirs: &[u32], their_hand: &[u32]) -> Bench {
    let mut engine = bench(
        9_901,
        cards(),
        [
            Seat::with(mine).holding(hand),
            Seat::with(theirs).holding(their_hand),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Each ban names the abilities it forbids and leaves the others, wherever the
/// card is that has them.
#[test]
fn each_ban_forbids_what_it_names() {
    for (index, (_, stand)) in (BAN..).zip(BANS) {
        let mut engine = board(
            &[STONE, WALKER, RELIC, forest(), index],
            &[CYCLER],
            &[],
            &[],
        );
        let relic = the(&engine, ZoneLocation::Battlefield, RELIC);
        move_to_graveyard(&mut engine, me(), relic);
        engine.refresh_offer();
        let (_, legal) = offer(&engine);
        let at = |card| the(&engine, ZoneLocation::Battlefield, card);
        let relic = the(&engine, ZoneLocation::Graveyard(me()), RELIC);
        let cycler = the(&engine, ZoneLocation::Hand(me()), CYCLER);
        let offered = [
            legal.abilities.contains(&(at(WALKER), 0)),
            legal.abilities.contains(&(at(STONE), 0)),
            legal.abilities.contains(&(at(STONE), 1)),
            legal.abilities.contains(&(cycler, 0)),
            legal.abilities.contains(&(relic, 0)),
            legal.mana_abilities.contains(&at(forest())),
        ];
        assert_eq!(offered, *stand, "ban {}", index - BAN);
    }
}

/// Of the player it names and of the zone it names.
#[test]
fn a_land_stays_where_it_is() {
    for (index, (_, played)) in (NO_LAND..).zip(NO_LANDS) {
        let engine = board(&[index], &[forest()], &[], &[]);
        let (_, legal) = offer(&engine);
        assert_eq!(!legal.lands.is_empty(), *played, "ban {}", index - NO_LAND);
    }
}

/// "Target player can't play lands this turn" is said of that player alone.
#[test]
fn the_target_plays_no_land_this_turn() {
    for (target, played) in [(me(), false), (them(), true)] {
        let mut engine = board(&[MINER], &[forest()], &[], &[]);
        assert!(!offer(&engine).1.lands.is_empty());
        let miner = the(&engine, ZoneLocation::Battlefield, MINER);
        activate(&mut engine, me(), miner, 0);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![target],
                },
            )
            .expect("a player is a legal target");
        settle(&mut engine, me());
        assert_eq!(!offer(&engine).1.lands.is_empty(), played);
    }
}

/// A creature that can't crew is no crew, and saddles a Mount all the same.
#[test]
fn a_creature_that_cant_crew_still_saddles() {
    for (mine, crews) in [
        (&[PILOT, CART, MOUNT][..], true),
        (&[PILOT, CART, MOUNT, GROUNDED], false),
    ] {
        let engine = board(mine, &[], &[], &[]);
        let (_, legal) = offer(&engine);
        let at = |card| the(&engine, ZoneLocation::Battlefield, card);
        assert_eq!(legal.abilities.contains(&(at(CART), 0)), crews);
        assert!(legal.abilities.contains(&(at(MOUNT), 0)));
    }
}

/// The player whose turn it is casts and activates; the other does neither.
#[test]
fn only_during_their_own_turn() {
    for (mine, answers) in [(&[STONE][..], true), (&[STONE, SOLITUDE], false)] {
        let mut engine = board(mine, &[RITE], &[RELIC, CYCLER], &[RITE]);
        let (_, legal) = offer(&engine);
        assert!(!legal.castable.is_empty());
        let stone = the(&engine, ZoneLocation::Battlefield, STONE);
        assert!(legal.abilities.contains(&(stone, 0)));
        activate(&mut engine, me(), stone, 1);
        engine
            .apply(me(), PlayerAction::PassPriority)
            .expect("priority");
        let (player, legal) = offer(&engine);
        assert_eq!(player, them());
        assert_eq!(!legal.castable.is_empty(), answers);
    }
}
