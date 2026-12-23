//! "You may exile it. If you do, …" with the card gone in response, and "put
//! that card onto the battlefield" of an instant that is a Goblin.

use super::*;
use crate::zone::Zone;
use baylee_cards_dsl::{Filter, Find, PlayerRel, SearchDest, Trigger, triggered};
use baylee_core::generated::subtypes::creature::GOBLIN;

const KEEPER: u32 = 99_760;
const BEAR: u32 = 99_761;
const DRIVER: u32 = 99_762;
const TRICK: u32 = 99_763;

/// "When this creature dies, you may exile it. If you do, reveal cards from
/// the top of your library until you reveal a creature card. Put that card
/// onto the battlefield and the rest into your graveyard."
static KEEPS: &[AbilityDef] = &[
    free(&[Effect::SacrificeSelf], None),
    triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::MayDo {
            effects: &[
                Effect::ExileSource,
                Effect::RevealUntilMatching {
                    player: PlayerRel::You,
                    filter: &Filter::CREATURE,
                    matched: SearchDest::Battlefield,
                    otherwise: SearchDest::Graveyard,
                },
            ],
        }]
    ),
];
static IS_GOBLIN: Filter = Filter::HasSubtype(GOBLIN);
/// "Search your library for a Goblin card and put it onto the battlefield."
static SEEKS: &[AbilityDef] = &[free(
    &[Effect::SearchLibrary {
        filter: &IS_GOBLIN,
        finds: &[Find::BATTLEFIELD],
        optional: false,
    }],
    None,
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let trick = FaceDef {
        subtypes: &[GOBLIN],
        ..face("Trick", "{0}", TypeSet::KINDRED.union(TypeSet::INSTANT))
    };
    vec![
        plain(KEEPER, creature_face("Keeper", "{2}", 2, 2), KEEPS),
        plain(BEAR, creature_face("Bear", "{2}", 2, 2), &[]),
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), SEEKS),
        plain(TRICK, trick, &[]),
    ]
}

/// The keeper and the driver in play, and `top` on the library.
fn table(revision: u16, seed: u64, top: u32) -> (Bench, ObjectId) {
    let mut engine = bench_at(
        revision,
        seed,
        cards(),
        [
            Seat::with(&[KEEPER, DRIVER]).holding(&[top]),
            Seat::default(),
        ],
    );
    let card = the(&engine, ZoneLocation::Hand(me()), top);
    put(&mut engine, card, ZoneLocation::Library(me()));
    to_main(&mut engine, me());
    // Drawn or not, it is on top again.
    put(&mut engine, card, ZoneLocation::Library(me()));
    (engine, card)
}

fn put(engine: &mut Bench, card: ObjectId, zone: ZoneLocation) {
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(
            card,
            zone,
            crate::zone::ZonePosition::Top,
            crate::event::Cause::DevCommand,
        )
        .expect("the move");
}

fn zone(engine: &Bench, card: ObjectId) -> Zone {
    engine.state().object(card).expect("the card").zone
}

/// The keeper has died and its trigger waits on the stack.
fn keeper_dies(revision: u16, seed: u64) -> (Bench, ObjectId, ObjectId) {
    let (mut engine, bear) = table(revision, seed, BEAR);
    let keeper = the(&engine, ZoneLocation::Battlefield, KEEPER);
    activate(&mut engine, me(), keeper, 0);
    walk_until(&mut engine, |e| zone(e, keeper) == Zone::Graveyard);
    (engine, keeper, bear)
}

fn asked(engine: &mut Bench) -> bool {
    for _ in 0..12 {
        match engine.pending().clone() {
            Pending::YesNo { .. } => return true,
            Pending::Priority { player, .. }
                if !engine.state().zones.list(ZoneLocation::Stack).is_empty() =>
            {
                engine
                    .apply(player, PlayerAction::PassPriority)
                    .expect("a pass");
            }
            _ => return false,
        }
    }
    panic!("the stack does not empty: {:?}", engine.pending())
}

#[test]
fn if_you_do_needs_the_card_where_it_died() {
    // Left alone: a yes exiles it and finds the creature, a no does nothing.
    for (yes, keeper_in, bear_in) in [
        (true, Zone::Exile, Zone::Battlefield),
        (false, Zone::Graveyard, Zone::Library),
    ] {
        let (mut engine, keeper, bear) = keeper_dies(6, 760);
        assert!(asked(&mut engine));
        engine
            .apply(me(), PlayerAction::YesNo(yes))
            .expect("an answer");
        settle(&mut engine, me());
        assert_eq!(
            (zone(&engine, keeper), zone(&engine, bear)),
            (keeper_in, bear_in)
        );
    }
    // Taken from the graveyard in response: nobody can exile it (CR 608.2d).
    let (mut engine, keeper, bear) = keeper_dies(6, 761);
    put(&mut engine, keeper, ZoneLocation::Hand(me()));
    assert!(!asked(&mut engine));
    assert_eq!(
        (zone(&engine, keeper), zone(&engine, bear)),
        (Zone::Hand, Zone::Library)
    );
    // A game of before goes on as it did.
    let (mut engine, keeper, bear) = keeper_dies(5, 761);
    put(&mut engine, keeper, ZoneLocation::Hand(me()));
    assert!(asked(&mut engine));
    engine
        .apply(me(), PlayerAction::YesNo(true))
        .expect("an answer");
    settle(&mut engine, me());
    assert_eq!(
        (zone(&engine, keeper), zone(&engine, bear)),
        (Zone::Hand, Zone::Battlefield)
    );
}

/// CR 304.4: an instant can't enter the battlefield and remains where it was.
#[test]
fn an_instant_that_is_a_goblin_stays_in_the_library() {
    for (revision, there) in [(6, Zone::Library), (5, Zone::Battlefield)] {
        let (mut engine, trick) = table(revision, 762, TRICK);
        let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
        activate(&mut engine, me(), driver, 0);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![trick],
                },
            )
            .expect("the Goblin found");
        settle(&mut engine, me());
        assert_eq!(zone(&engine, trick), there, "revision {revision}");
    }
}
