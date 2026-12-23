//! "Separate them into a face-down pile and a face-up pile"
//! (`Effect::SeparateFaceDownAndFaceUp`, CR 700.3, 701.20e).
use super::*;
use crate::choice::ChoicePrompt;
use crate::event::GameEvent;
use crate::zone::Zone;
use baylee_cards_dsl::prelude::spell;
use baylee_cards_dsl::{Amount, ChooseMove, ChooseZone, Filter, PlayerRel};

const RIDDLE: u32 = 8150;
const RANSOM: u32 = 8151;

const fn put(to: ChooseMove) -> Effect {
    Effect::ChooseCardEx {
        chooser: PlayerRel::You,
        zone: ChooseZone::Found,
        filter: &Filter::Any,
        min: 0,
        max: Amount::Fixed(0),
        reveal_chosen: false,
        movement: ChooseMove::None,
        not_chosen_movement: to,
        then: &[],
        for_unchosen: &[],
    }
}

const fn piles(separator: PlayerRel, pile_chooser: PlayerRel) -> Effect {
    Effect::SeparateFaceDownAndFaceUp {
        separator,
        pile_chooser,
        library: PlayerRel::You,
        count: Amount::Fixed(4),
        chosen_pile: const { &[put(ChooseMove::Hand)] },
        unchosen_pile: const { &[put(ChooseMove::Graveyard)] },
    }
}

static RIDDLES: &[AbilityDef] = &[spell!(&[
    piles(PlayerRel::You, PlayerRel::Opponent),
    Effect::gain_life(1)
])];
static RANSOMS: &[AbilityDef] = &[spell!(&[
    piles(PlayerRel::Opponent, PlayerRel::You),
    Effect::gain_life(1)
])];

fn seat(n: u8) -> PlayerId {
    PlayerId::new(n)
}

/// Three players, the sorcery cast by the first and the second named for
/// whatever "an opponent" does; the top four cards, the top one first.
fn cast(index: u32) -> (Bench, Vec<ObjectId>) {
    let sorcery = |index, abilities| {
        card(
            index,
            face("Riddle", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut e = bench_now(
        index.into(),
        vec![sorcery(RIDDLE, RIDDLES), sorcery(RANSOM, RANSOMS)],
        [
            Seat::default().holding(&[index]),
            Seat::default(),
            Seat::default(),
        ],
    );
    to_main(&mut e, me());
    let card = the(&e, ZoneLocation::Hand(me()), index);
    e.apply(me(), PlayerAction::CastSpell { card })
        .expect("a free sorcery");
    let top = e.state().zones.list(ZoneLocation::Library(me()));
    let top = top.iter().rev().take(4).copied().collect();
    (e, top)
}

/// The controller says which opponent, if they are asked.
fn name_the_opponent(e: &mut Bench) {
    walk_until(e, |e| !matches!(e.pending(), Pending::Priority { .. }));
    if let Pending::ChoosePlayer { player, options } = e.pending().clone() {
        assert_eq!((player, options), (me(), vec![seat(1), seat(2)]));
        e.apply(me(), PlayerAction::ChoosePlayer(seat(1)))
            .expect("an opponent");
    }
}

fn separate(e: &mut Bench, who: PlayerId, top: &[ObjectId], down: &[ObjectId]) {
    name_the_opponent(e);
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = e.pending().clone()
    else {
        panic!("the piles, got {:?}", e.pending())
    };
    assert_eq!((player, options.as_slice()), (who, top));
    assert_eq!((min, max, prompt), (0, 4, ChoicePrompt::FirstPile));
    e.apply(
        who,
        PlayerAction::ChooseObjects {
            objects: down.to_vec(),
        },
    )
    .expect("any of them");
    name_the_opponent(e);
}

/// Every id the journal wrote since `from`, as text, and the cards shown to
/// everybody.
fn told(e: &Bench, from: usize) -> (String, Vec<Vec<ObjectId>>) {
    let entries = &e.journal().entries()[from..];
    let shown = entries
        .iter()
        .filter_map(|entry| match &entry.event {
            GameEvent::Revealed { cards, .. } => Some(cards.clone()),
            _ => None,
        })
        .collect();
    (format!("{entries:?}"), shown)
}

fn asked_for_a_pile(e: &Bench, who: PlayerId) -> [Vec<ObjectId>; 2] {
    let Pending::ChoosePile {
        player,
        piles,
        label: None,
    } = e.pending().clone()
    else {
        panic!("a pile, got {:?}", e.pending())
    };
    assert_eq!(player, who);
    piles.try_into().expect("two piles")
}

/// The one who chooses is shown the face-up pile and told how many cards the
/// other has. Neither the question nor the journal names one of those.
#[test]
fn the_pile_chooser_is_told_only_how_many_cards_lie_face_down() {
    for (chosen, to) in [
        (0, [Zone::Hand, Zone::Graveyard]),
        (1, [Zone::Graveyard, Zone::Hand]),
    ] {
        let (mut e, top) = cast(RIDDLE);
        let from = e.journal().entries().len();
        let (down, up) = ([top[0], top[2], top[3]], [top[1]]);
        separate(&mut e, me(), &top, &down);
        let piles = asked_for_a_pile(&e, seat(1));
        assert_eq!(piles[1], up);
        assert_eq!(piles[0].len(), 3);
        for id in &piles[0] {
            assert!(id.is_face_down_in_pile());
            assert!(e.state().object(*id).is_none(), "it names no object");
        }
        let (journal, shown) = told(&e, from);
        assert_eq!(shown, [up.to_vec()]);
        for id in down {
            assert!(!journal.contains(&format!("{id:?}")), "{id:?} in {journal}");
        }
        let life_before = life(&e, me());
        e.apply(seat(1), PlayerAction::ChooseMode(chosen))
            .expect("either pile");
        for (pile, zone) in [&down[..], &up[..]].into_iter().zip(to) {
            for id in pile {
                assert_eq!(e.state().object(*id).expect("a card").zone, zone);
            }
        }
        let (_, shown) = told(&e, from);
        assert_eq!(shown, [up.to_vec()], "nobody is shown the face-down pile");
        assert_eq!(life(&e, me()), life_before + 1, "the spell goes on");
    }
}

/// "They look at the top four cards of your library and separate them": the
/// opponent separates the controller's cards and the controller chooses.
#[test]
fn an_opponent_separates_the_controllers_cards() {
    let (mut e, top) = cast(RANSOM);
    separate(&mut e, seat(1), &top, &top[..2]);
    let piles = asked_for_a_pile(&e, me());
    assert_eq!((piles[0].len(), &piles[1][..]), (2, &top[2..]));
    e.apply(me(), PlayerAction::ChooseMode(0)).expect("a pile");
    let hand = e.state().zones.list(ZoneLocation::Hand(me()));
    assert!(top[..2].iter().all(|id| hand.contains(id)));
}

/// Either pile may have no cards (CR 700.3d), and with nothing face up
/// nothing is shown.
#[test]
fn either_pile_may_be_empty() {
    for down in [0, 4] {
        let (mut e, top) = cast(RIDDLE);
        let from = e.journal().entries().len();
        separate(&mut e, me(), &top, &top[..down]);
        let piles = asked_for_a_pile(&e, seat(1));
        assert_eq!((piles[0].len(), &piles[1][..]), (down, &top[down..]));
        assert_eq!(told(&e, from).1.len(), usize::from(down == 0));
        let hand = e.state().zones.list(ZoneLocation::Hand(me())).len();
        e.apply(seat(1), PlayerAction::ChooseMode(0))
            .expect("the face-down pile");
        let now = e.state().zones.list(ZoneLocation::Hand(me())).len();
        assert_eq!(now, hand + down);
    }
}

/// A player leaves while the piles are on offer: the face-down pile keeps
/// its number of cards.
#[test]
fn the_face_down_pile_keeps_its_count_when_somebody_leaves() {
    let (mut e, top) = cast(RIDDLE);
    separate(&mut e, me(), &top, &top[..3]);
    e.apply(seat(2), PlayerAction::Concede).expect("anytime");
    let piles = asked_for_a_pile(&e, seat(1));
    assert_eq!((piles[0].len(), &piles[1][..]), (3, &top[3..]));
}
