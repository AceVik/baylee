//! "Whenever a spell or ability you control causes one or more cards to be
//! exiled from an opponent's library, you may play those cards"
//! (`Trigger::ExiledFromLibraryBy`, `Effect::GrantFoundExilePermission`).

use super::*;
use baylee_cards_dsl::{ExilePermission, Find, PlayWindow};

const PEEL: u32 = 99_830;
const ROSE: u32 = 99_831;

const THOSE: Trigger = Trigger::ExiledFromLibraryBy {
    by: PlayerRel::You,
    whose: PlayerRel::EachOpponent,
};
static JESTER: &[AbilityDef] = &[triggered!(
    THOSE,
    &[Effect::GrantFoundExilePermission(
        ExilePermission::play(PlayWindow::ThroughYourNextTurn).spend_mana_as_any_type()
    )]
)];
const EACH_OPPONENT: u32 = 0;
const MYSELF: u32 = 1;
const SEARCH: u32 = 2;
const COST: u32 = 3;
const MOVED_ON: u32 = 4;
const fn top(who: PlayerRel, count: u32) -> Effect {
    Effect::ExileTop {
        who,
        count: Amount::Fixed(count),
    }
}
/// Ways to exile cards from a library.
static KNIFE: &[AbilityDef] = &[
    free(&[top(PlayerRel::Opponent, 2)], None),
    free(&[top(PlayerRel::You, 1)], None),
    free(
        &[Effect::SearchLibraryOf {
            library: PlayerRel::Chosen,
            owner_searches: false,
            filter: &Filter::Any,
            mana_value: None,
            finds: &[Find::EXILE],
            optional: false,
        }],
        Some(TargetReq::one(TargetSpec::AnyOpponent)),
    ),
    paid(
        baylee_cards_dsl::cost!(ExileTopOfLibrary(1)),
        &[Effect::gain_life(1)],
        None,
    ),
    free(
        &[Effect::CaptureAffected {
            first: &[top(PlayerRel::Opponent, 1)],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::ReturnToHand {
                    target: TargetSpec::EventObject,
                }],
            }],
        }],
        None,
    ),
];

fn third() -> PlayerId {
    PlayerId::new(2)
}

/// I have the watcher and a knife, everybody else a knife; a rose that costs
/// {R} is on top of the library of `them`.
fn table(revision: u16) -> Bench {
    let mut engine = bench_at(
        revision,
        7700,
        vec![
            permanent("{0}", JESTER),
            card(
                PEEL,
                face("Peel", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                KNIFE,
            ),
            card(
                ROSE,
                creature_face("Rose", "{R}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[SPELL, PEEL]),
            Seat::with(&[PEEL]).holding(&[ROSE]),
            Seat::with(&[PEEL]),
        ],
    );
    to_main(&mut engine, me());
    let rose = the(&engine, ZoneLocation::Hand(them()), ROSE);
    engine
        .state
        .move_object(
            rose,
            ZoneLocation::Library(them()),
            ZonePosition::Top,
            Cause::Effect,
        )
        .expect("onto the library");
    engine
}

fn knife(engine: &Bench, seat: PlayerId) -> ObjectId {
    objects(engine, ZoneLocation::Battlefield, PEEL)
        .into_iter()
        .find(|id| engine.state().object(*id).expect("in play").controller == seat)
        .expect("everybody has one")
}

fn exiled(engine: &Bench, seat: PlayerId) -> Vec<ObjectId> {
    engine
        .state()
        .zones
        .list(ZoneLocation::Exile(seat))
        .to_vec()
}

/// `seat` uses way `index` and everything resolves; how often the watcher
/// triggered.
#[track_caller]
fn cut(engine: &mut Bench, seat: PlayerId, index: u32) -> usize {
    let watcher = the(engine, ZoneLocation::Battlefield, SPELL);
    let before = triggered(engine, watcher);
    let source = knife(engine, seat);
    activate(engine, seat, source, index);
    settle(engine, seat);
    triggered(engine, watcher) - before
}

/// Once for each opponent, and each time about that opponent's cards: all of
/// them may be played for mana of any type until the end of my next turn.
#[test]
fn the_cards_of_each_opponent_may_be_played() {
    let mut engine = table(baylee_core::preset::RULES_REVISION);
    assert_eq!(cut(&mut engine, me(), EACH_OPPONENT), 2);
    let (theirs, others) = (exiled(&engine, them()), exiled(&engine, third()));
    assert_eq!((theirs.len(), others.len()), (2, 2));
    let rose = the(&engine, ZoneLocation::Exile(them()), ROSE);
    let playable = |engine: &Bench, id| {
        let legal = engine.compute_legal(me());
        legal.castable.contains(&id) || legal.lands.contains(&id)
    };
    for id in theirs.iter().chain(&others).filter(|id| **id != rose) {
        assert!(playable(&engine, *id), "a land of either opponent");
    }
    assert!(!playable(&engine, rose), "it costs a mana");
    add_pool(&mut engine, me(), baylee_core::mana::ManaColor::Green, 1);
    assert!(playable(&engine, rose), "green mana for a red card");
    engine
        .apply(me(), PlayerAction::CastSpell { card: rose })
        .expect("it may be cast");
    settle(&mut engine, me());
    let rose = the(&engine, ZoneLocation::Battlefield, ROSE);
    assert_eq!(engine.state().object(rose).unwrap().controller, me());

    let land = others[0];
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    assert!(playable(&engine, land), "through my next turn");
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    assert!(!playable(&engine, land), "and no longer");
}

/// My own card is not an opponent's, and what they exile I do not cause.
#[test]
fn neither_my_own_cards_nor_what_another_player_exiles() {
    let mut engine = table(baylee_core::preset::RULES_REVISION);
    assert_eq!(cut(&mut engine, me(), MYSELF), 0);
    assert_eq!(cut(&mut engine, me(), COST), 0, "a cost, and my own card");
    to_main(&mut engine, them());
    assert_eq!(cut(&mut engine, them(), MYSELF), 0, "their ability");
    assert_eq!(cut(&mut engine, them(), EACH_OPPONENT), 0);
}

/// A card the same ability puts into a hand was exiled from the library all
/// the same: the ability triggers, and there is nothing to play.
#[test]
fn a_card_that_has_left_exile_again() {
    let mut engine = table(baylee_core::preset::RULES_REVISION);
    let hands = |engine: &Bench| {
        [them(), third()].map(|seat| engine.state().zones.list(ZoneLocation::Hand(seat)).len())
    };
    let before = hands(&engine);
    assert_eq!(
        cut(&mut engine, me(), MOVED_ON),
        2,
        "once for each opponent"
    );
    assert_eq!(hands(&engine), before.map(|cards| cards + 1));
    assert!(exiled(&engine, them()).is_empty() && exiled(&engine, third()).is_empty());
    let rose = the(&engine, ZoneLocation::Hand(them()), ROSE);
    add_pool(&mut engine, me(), baylee_core::mana::ManaColor::Red, 1);
    assert!(!engine.compute_legal(me()).castable.contains(&rose));
    assert!(engine.state().per_turn.library_exiles.0.items.is_empty());
}

/// A card found by a search is exiled by the ability too, although the
/// answer to a question stands between; below revision 6 nobody exiled it.
#[test]
fn a_card_that_was_searched_for() {
    for (revision, times) in [(baylee_core::preset::RULES_REVISION, 1), (5, 0)] {
        let mut engine = table(revision);
        let source = knife(&engine, me());
        activate(&mut engine, me(), source, SEARCH);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![them()],
                },
            )
            .expect("an opponent");
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let rose = the(&engine, ZoneLocation::Library(them()), ROSE);
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![rose],
                },
            )
            .expect("any card");
        assert_eq!(exiled(&engine, them()), [rose]);
        let seen = triggered(&engine, the(&engine, ZoneLocation::Battlefield, SPELL));
        assert_eq!(seen, times, "revision {revision}");
    }
}
