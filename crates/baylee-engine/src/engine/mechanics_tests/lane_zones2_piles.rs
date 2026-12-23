//! Two piles an ability has made, and who chooses between them
//! (`Effect::ChooseGivenPile`, CR 700.3).
use super::*;
use crate::object::Status;
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Filter, GivenPile, PeekPickDest, PeekRestDest, PlayCostMode,
    PlayCount, PlaySource, PlayerRel, StateSubject, StateTransition, ZoneRef,
};

const BARGAIN: u32 = 8830;
const SHOW: u32 = 8831;
const GIANT: u32 = 8832;
const FIELD: u32 = 8833;
const TWIN: u32 = 8834;
const ROCK: u32 = 8835;

const fn face_down(count: u32, seen_by: Option<PlayerRel>) -> Effect {
    Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(count),
        reveal_all: false,
        reveal_chosen: false,
        filter: &Filter::Any,
        min_pick: u8::MAX,
        max_pick: u8::MAX,
        picked: PeekPickDest::ExileFaceDown { seen_by },
        rest: PeekRestDest::StayInOrder,
        if_picked: &[],
    }
}

const fn moved(zone: ChooseZone, filter: &'static Filter, to: ChooseMove) -> Effect {
    Effect::ChooseCardEx {
        chooser: PlayerRel::You,
        zone,
        filter,
        min: 0,
        max: Amount::Fixed(0),
        reveal_chosen: false,
        movement: ChooseMove::None,
        not_chosen_movement: to,
        then: &[],
        for_unchosen: &[],
    }
}

const fn found(transition: StateTransition) -> Effect {
    Effect::SetState {
        subject: StateSubject::Found,
        transition,
        if_cant: &[],
    }
}

/// "Exile the top two cards of your library in a face-down pile, then exile
/// the next top two cards of your library in another face-down pile. Look at
/// the cards in each pile, then turn a pile of your choice face up. An
/// opponent chooses one of those piles. Put all cards in the chosen pile into
/// your hand and the rest into your graveyard."
static BARGAINING: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[face_down(4, Some(PlayerRel::You))],
        then: &[
            Effect::ChooseGivenPile {
                pile_chooser: PlayerRel::You,
                first: GivenPile::First(2),
                chosen_pile: &[found(StateTransition::TurnFaceUp)],
                unchosen_pile: &[],
            },
            Effect::ChooseGivenPile {
                pile_chooser: PlayerRel::EachOpponent,
                first: GivenPile::FaceDown,
                chosen_pile: &[moved(ChooseZone::Found, &Filter::Any, ChooseMove::Hand)],
                unchosen_pile: &[moved(
                    ChooseZone::Found,
                    &Filter::Any,
                    ChooseMove::Graveyard,
                )],
            },
        ],
    }],
    None,
)];
static EXILED: Filter = Filter::InZone(ZoneRef::Exile);
static SPELLS: Filter = Filter::And(&[Filter::NONLAND, EXILED]);
/// "Exile the top two cards of your library in a face-down pile, then exile
/// the top two cards of your library in a face-up pile. An opponent chooses
/// one of those piles. Put that pile into your graveyard. Look at the cards in
/// the other pile. You may cast a spell from among them without paying its
/// mana cost. Put the rest into your hand."
static SHOWING: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[
            face_down(2, None),
            Effect::ExileTop {
                who: PlayerRel::You,
                count: Amount::Fixed(2),
            },
        ],
        then: &[Effect::ChooseGivenPile {
            pile_chooser: PlayerRel::EachOpponent,
            first: GivenPile::FaceDown,
            chosen_pile: &[moved(
                ChooseZone::Found,
                &Filter::Any,
                ChooseMove::Graveyard,
            )],
            unchosen_pile: &[
                found(StateTransition::LookedAt),
                Effect::Play {
                    source: PlaySource::Remembered,
                    filter: &SPELLS,
                    controller: PlayerRel::You,
                    count: PlayCount::One,
                    cost: PlayCostMode::WithoutPayingManaCost,
                    cast_only: true,
                    copy: false,
                    exile_instead_of_graveyard: false,
                    optional: true,
                },
                moved(ChooseZone::Remembered, &EXILED, ChooseMove::Hand),
            ],
        }],
    }],
    None,
)];

/// A game in my main phase with `top` on my library, the first at the top.
fn table(source: u32, top: &[u32]) -> (Bench, ObjectId, Vec<ObjectId>) {
    let sign = |index, name, abilities| {
        let front = face(name, "{0}", TypeSet::ENCHANTMENT);
        card(index, front, KeywordSet::EMPTY, abilities)
    };
    let plain = |index, front| card(index, front, KeywordSet::EMPTY, &[]);
    let cards = vec![
        sign(BARGAIN, "Bargain", BARGAINING),
        sign(SHOW, "Show", SHOWING),
        plain(GIANT, creature_face("Giant", "{4}{G}", 5, 5)),
        plain(FIELD, face("Field", "", TypeSet::LAND)),
        plain(TWIN, creature_face("Twin", "{2}{R}", 2, 2)),
        plain(ROCK, face("Rock", "{2}", TypeSet::ARTIFACT)),
    ];
    let seats = [Seat::with(&[source]).holding(top), Seat::default()];
    let mut e = bench_now(u64::from(source), cards, seats);
    to_main(&mut e, me());
    let mut deck = Vec::new();
    for &index in top.iter().rev() {
        let id = objects(&e, ZoneLocation::Hand(me()), index)[0];
        let library = ZoneLocation::Library(me());
        let cause = crate::event::Cause::Effect;
        e.state
            .move_object(id, library, ZonePosition::Top, cause)
            .unwrap();
        deck.insert(0, id);
    }
    let source = the(&e, ZoneLocation::Battlefield, source);
    (e, source, deck)
}

fn zones(e: &Bench, cards: &[ObjectId]) -> Vec<Zone> {
    let zone = |&id: &ObjectId| e.state().object(id).unwrap().zone;
    cards.iter().map(zone).collect()
}

fn hidden(e: &Bench, card: ObjectId) -> bool {
    let card = e.state().object(card).unwrap();
    card.zone == Zone::Exile && card.status.contains(Status::FACE_DOWN)
}

fn sees(e: &Bench, card: ObjectId, player: PlayerId) -> bool {
    e.state().object(card).unwrap().may_look_at_exile(player)
}

/// `player` is asked for one of `piles` and takes the one at `index`.
#[track_caller]
fn choose_pile(e: &mut Bench, player: PlayerId, piles: [&[ObjectId]; 2], index: usize) {
    walk_until(e, |e| matches!(e.pending(), Pending::ChoosePile { .. }));
    let Pending::ChoosePile {
        player: asked,
        piles: offered,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(asked, player);
    let sorted = |cards: &[ObjectId]| {
        let mut cards = cards.to_vec();
        cards.sort_unstable();
        cards
    };
    let offered: Vec<_> = offered.iter().map(|pile| sorted(pile)).collect();
    assert_eq!(offered, piles.map(sorted));
    e.apply(player, PlayerAction::ChooseMode(index)).unwrap();
}

/// The two topmost cards are the first pile. The one turned up is known to
/// everybody, the other to nobody but me, and the opponent's choice sends one
/// to my hand and the other to my graveyard.
#[test]
fn the_pile_an_opponent_chooses_goes_to_my_hand() {
    for (turned, taken) in [(0, 0), (0, 1), (1, 0)] {
        let (mut e, source, deck) = table(BARGAIN, &[GIANT, FIELD, TWIN, ROCK]);
        let piles = [&deck[..2], &deck[2..]];
        activate(&mut e, me(), source, 0);
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChoosePile { .. })
        });
        for &card in &deck {
            assert!(hidden(&e, card) && sees(&e, card, me()) && !sees(&e, card, them()));
        }
        choose_pile(&mut e, me(), piles, turned);
        let (up, down) = (piles[turned], piles[1 - turned]);
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChoosePile { .. })
        });
        assert!(up.iter().all(|&card| !hidden(&e, card)));
        assert!(
            down.iter()
                .all(|&card| hidden(&e, card) && !sees(&e, card, them()))
        );
        choose_pile(&mut e, them(), [down, up], taken);
        settle(&mut e, me());
        let (kept, buried) = if taken == 0 { (down, up) } else { (up, down) };
        assert_eq!(zones(&e, kept), [Zone::Hand; 2]);
        assert_eq!(zones(&e, buried), [Zone::Graveyard; 2]);
    }
}

/// Answers the offer to cast with `pick`; the cards that were offered.
fn offer(e: &mut Bench, pick: Option<ObjectId>) -> Vec<ObjectId> {
    let mut seen = Vec::new();
    for _ in 0..20 {
        match e.pending().clone() {
            Pending::YesNo { player, .. } => {
                assert_eq!(player, me());
                e.apply(player, PlayerAction::YesNo(pick.is_some()))
                    .unwrap();
            }
            Pending::ChooseCards {
                player, options, ..
            } => {
                assert_eq!(player, me());
                seen.extend(options);
                let objects = pick.into_iter().collect();
                e.apply(player, PlayerAction::ChooseObjects { objects })
                    .unwrap();
            }
            _ => break,
        }
    }
    seen
}

/// Nobody knows the face-down pile until it is the one left to me; then I
/// alone see it, and of its cards only the one that is a spell is offered.
#[test]
fn a_spell_of_the_other_pile_is_cast_and_the_rest_is_kept() {
    for (taken, casts) in [(1, true), (1, false), (0, true)] {
        let (mut e, source, deck) = table(SHOW, &[GIANT, FIELD, TWIN, ROCK]);
        activate(&mut e, me(), source, 0);
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChoosePile { .. })
        });
        for &card in &deck[..2] {
            assert!(hidden(&e, card) && !sees(&e, card, me()) && !sees(&e, card, them()));
        }
        assert!(deck[2..].iter().all(|&card| !hidden(&e, card)));
        choose_pile(&mut e, them(), [&deck[..2], &deck[2..]], taken);
        let (buried, left) = if taken == 0 {
            (&deck[..2], &deck[2..])
        } else {
            (&deck[2..], &deck[..2])
        };
        assert_eq!(zones(&e, buried), [Zone::Graveyard; 2]);
        if taken == 1 {
            assert!(left.iter().all(|&card| sees(&e, card, me())));
            assert!(left.iter().all(|&card| !sees(&e, card, them())));
        }
        let offered = offer(&mut e, casts.then_some(left[0]));
        assert!(
            taken == 0 || !offered.contains(&deck[1]),
            "a land is no spell"
        );
        settle(&mut e, me());
        let first = if casts { Zone::Battlefield } else { Zone::Hand };
        assert_eq!(zones(&e, left), [first, Zone::Hand]);
    }
}
