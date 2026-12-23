//! The cards of one look dealt with in rounds: each choice is about the cards
//! the ones before it left.
use super::*;
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Filter, PeekPickDest, PeekRestDest, PlayerFilter, PlayerRel,
    ZoneRef,
};

const DIGGER: u32 = 8795;
const BARGAIN: u32 = 8796;
const FIELD: u32 = 8797;
const BEAR: u32 = 8798;
const ROD: u32 = 8799;
const CENSUS: u32 = 8800;
const MOLE: u32 = 8801;

const fn turned_over(count: u32, public: bool) -> Effect {
    Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(count),
        reveal_all: public,
        reveal_chosen: false,
        filter: &Filter::Any,
        min_pick: 0,
        max_pick: 0,
        picked: PeekPickDest::StayOnTop,
        rest: PeekRestDest::StayInOrder,
        if_picked: &[],
    }
}

const fn choice(
    (chooser, zone): (PlayerRel, ChooseZone),
    filter: &'static Filter,
    (min, max): (u8, u32),
    (movement, not_chosen_movement): (ChooseMove, ChooseMove),
    for_unchosen: &'static [Effect],
) -> Effect {
    Effect::ChooseCardEx {
        chooser,
        zone,
        filter,
        min,
        max: Amount::Fixed(max),
        reveal_chosen: false,
        movement,
        not_chosen_movement,
        then: &[],
        for_unchosen,
    }
}

static LEFT: Filter = Filter::InZone(ZoneRef::Library);
static LANDS: Filter = Filter::And(&[Filter::LAND, Filter::InZone(ZoneRef::Library)]);
const MINE: (PlayerRel, ChooseZone) = (PlayerRel::You, ChooseZone::Remembered);

/// "Look at the top four cards of your library. You may put one of them into
/// your hand. Then put any number of land cards from among them onto the
/// battlefield tapped and the rest into your graveyard."
static DIGGING: &[Effect] = &[Effect::CaptureAffected {
    first: &[turned_over(4, false)],
    then: &[
        choice(
            MINE,
            &LEFT,
            (0, 1),
            (ChooseMove::Hand, ChooseMove::None),
            &[],
        ),
        choice(
            MINE,
            &LANDS,
            (0, 255),
            (ChooseMove::Battlefield { tapped: true }, ChooseMove::None),
            &[],
        ),
        choice(
            MINE,
            &LEFT,
            (0, 0),
            (ChooseMove::None, ChooseMove::Graveyard),
            &[],
        ),
    ],
}];

const FOUND: ChooseZone = ChooseZone::Found;
/// "Reveal the top five cards of your library. Put one of them into your
/// hand. Then choose an opponent. They put one on the bottom of your library.
/// Then you put one into your hand. Then they put one on the bottom of your
/// library. Put the other into your hand."
static TURNS: &[Effect] = &[Effect::CaptureAffected {
    first: &[turned_over(5, true)],
    then: &[choice(
        MINE,
        &Filter::Any,
        (1, 1),
        (ChooseMove::Hand, ChooseMove::None),
        &[Effect::ChoosePlayerEx {
            chooser: PlayerRel::You,
            filter: PlayerFilter::Among(PlayerRel::EachOpponent),
            random: false,
            remember: false,
            if_none: &[],
            then: &[choice(
                (PlayerRel::Chosen, FOUND),
                &Filter::Any,
                (1, 1),
                (ChooseMove::BottomOfLibrary, ChooseMove::None),
                &[choice(
                    (PlayerRel::You, FOUND),
                    &Filter::Any,
                    (1, 1),
                    (ChooseMove::Hand, ChooseMove::None),
                    &[choice(
                        (PlayerRel::Chosen, FOUND),
                        &Filter::Any,
                        (1, 1),
                        (ChooseMove::BottomOfLibrary, ChooseMove::Hand),
                        &[],
                    )],
                )],
            )],
        }],
    )],
}];
/// "Look at the top card of your library. If it's a creature card, you may
/// pay 2 life. If you do, put it into your graveyard."
static THROWING: &[Effect] = &[Effect::CaptureAffected {
    first: &[turned_over(1, false)],
    then: &[Effect::ForEachRemembered {
        filter: &Filter::CREATURE,
        effects: &[Effect::PlayerMayPayLifeThen {
            player: PlayerRel::You,
            life: Amount::Fixed(2),
            effects: &[choice(
                MINE,
                &LEFT,
                (0, 0),
                (ChooseMove::None, ChooseMove::Graveyard),
                &[],
            )],
        }],
    }],
}];

/// "Choose a color. Exile the top three cards of your library. You gain 1
/// life for each card of the chosen color exiled this way."
static COUNTING: &[Effect] = &[
    Effect::ChooseColor,
    Effect::CaptureAffected {
        first: &[Effect::ExileTop {
            who: PlayerRel::You,
            count: Amount::Fixed(3),
        }],
        then: &[Effect::GainLife {
            amount: Amount::RememberedMatching(&Filter::ChosenColor),
        }],
    },
];
static ROD_ABILITIES: &[AbilityDef] = &[free(THROWING, None)];
static CENSUS_ABILITIES: &[AbilityDef] = &[free(COUNTING, None)];
static DIGGER_ABILITIES: &[AbilityDef] = &[free(DIGGING, None)];
static BARGAIN_ABILITIES: &[AbilityDef] = &[free(TURNS, None)];

/// A game in my main phase with `top` on my library, the first at the top.
fn table(source: u32, top: &[u32]) -> (Bench, ObjectId, Vec<ObjectId>) {
    let sign = |index, name, abilities| {
        let front = face(name, "{0}", TypeSet::ENCHANTMENT);
        card(index, front, KeywordSet::EMPTY, abilities)
    };
    let cards = vec![
        sign(DIGGER, "Digger", DIGGER_ABILITIES),
        sign(BARGAIN, "Bargain", BARGAIN_ABILITIES),
        sign(ROD, "Rod", ROD_ABILITIES),
        sign(CENSUS, "Census", CENSUS_ABILITIES),
        card(
            MOLE,
            creature_face("Mole", "{B}{G}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            FIELD,
            face("Field", "", TypeSet::LAND),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            BEAR,
            creature_face("Bear", "{2}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let seats = [Seat::with(&[source]).holding(top), Seat::default()];
    let mut e = bench_now(u64::from(source), cards, seats);
    to_main(&mut e, me());
    let mut deck = Vec::new();
    for &index in top.iter().rev() {
        let id = objects(&e, ZoneLocation::Hand(me()), index)[0];
        e.state
            .move_object(
                id,
                ZoneLocation::Library(me()),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        deck.insert(0, id);
    }
    let source = the(&e, ZoneLocation::Battlefield, source);
    (e, source, deck)
}

/// Who is asked about which cards, and how many of them.
#[track_caller]
fn asked(e: &mut Bench) -> (PlayerId, Vec<ObjectId>, u8, u8) {
    walk_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    (player, options, min, max)
}

#[track_caller]
fn answer(e: &mut Bench, seat: PlayerId, objects: &[ObjectId]) {
    let objects = objects.to_vec();
    e.apply(seat, PlayerAction::ChooseObjects { objects })
        .unwrap();
}

fn zones(e: &Bench, cards: &[ObjectId]) -> Vec<Zone> {
    let zone = |&id: &ObjectId| e.state().object(id).unwrap().zone;
    cards.iter().map(zone).collect()
}

#[test]
fn a_card_is_taken_and_the_lands_left_are_put_down() {
    let (mut e, source, deck) = table(DIGGER, &[FIELD, BEAR, FIELD, BEAR]);
    activate(&mut e, me(), source, 0);
    assert_eq!(asked(&mut e), (me(), deck.clone(), 0, 1));
    answer(&mut e, me(), &deck[..1]);
    let (_, lands, min, _) = asked(&mut e);
    assert_eq!((lands, min), (vec![deck[2]], 0), "the land taken is gone");
    answer(&mut e, me(), &deck[2..3]);
    settle(&mut e, me());
    assert_eq!(
        zones(&e, &deck),
        [
            Zone::Hand,
            Zone::Graveyard,
            Zone::Battlefield,
            Zone::Graveyard
        ]
    );
    let field = e.state().object(deck[2]).unwrap();
    assert!(field.status.contains(crate::object::Status::TAPPED));
}

/// Each choice is about the cards still left, the opponent's never about the
/// card they have put away.
#[test]
fn you_and_an_opponent_take_turns() {
    let (mut e, source, deck) = table(BARGAIN, &[BEAR, FIELD, BEAR, FIELD, BEAR]);
    activate(&mut e, me(), source, 0);
    assert_eq!(asked(&mut e), (me(), deck.clone(), 1, 1));
    answer(&mut e, me(), &deck[..1]);
    for (seat, at) in [(them(), 1), (me(), 2), (them(), 3)] {
        assert_eq!(asked(&mut e), (seat, deck[at..].to_vec(), 1, 1));
        answer(&mut e, seat, &deck[at..=at]);
    }
    settle(&mut e, me());
    assert_eq!(
        zones(&e, &deck),
        [
            Zone::Hand,
            Zone::Library,
            Zone::Hand,
            Zone::Library,
            Zone::Hand
        ]
    );
    let library = e.state().zones.list(ZoneLocation::Library(me()));
    assert_eq!(library[..2], [deck[3], deck[1]], "the last one lowest");
}

/// With fewer cards the rounds end when none is left.
#[test]
fn a_library_that_runs_out_ends_the_rounds() {
    let (mut e, source, deck) = table(BARGAIN, &[BEAR, FIELD]);
    let library = ZoneLocation::Library(me());
    let others: Vec<ObjectId> = e.state().zones.list(library).to_vec();
    for id in others.into_iter().filter(|id| !deck.contains(id)) {
        e.state
            .move_object(
                id,
                ZoneLocation::Exile(me()),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
    }
    activate(&mut e, me(), source, 0);
    assert_eq!(asked(&mut e), (me(), deck.clone(), 1, 1));
    answer(&mut e, me(), &deck[..1]);
    for _ in 0..4 {
        if let Pending::ChooseCards {
            player, options, ..
        } = e.pending().clone()
        {
            assert_eq!((player, options), (them(), deck[1..].to_vec()));
            answer(&mut e, them(), &deck[1..]);
        }
    }
    assert!(!matches!(e.pending(), Pending::ChooseCards { .. }));
    assert_eq!(zones(&e, &deck), [Zone::Hand, Zone::Library]);
}

/// Life is asked for only where the card is what the line speaks of.
#[test]
fn life_is_paid_for_the_card_looked_at() {
    for (top, pays) in [(BEAR, true), (BEAR, false), (FIELD, false)] {
        let (mut e, source, deck) = table(ROD, &[top]);
        let before = life(&e, me());
        activate(&mut e, me(), source, 0);
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::YesNo { .. }) || e.state().zones.stack_is_empty()
        });
        let asked = matches!(e.pending(), Pending::YesNo { .. });
        assert_eq!(asked, top == BEAR);
        if asked {
            e.apply(me(), PlayerAction::YesNo(pays)).unwrap();
        }
        settle(&mut e, me());
        let (zone, paid) = if pays {
            (Zone::Graveyard, 2)
        } else {
            (Zone::Library, 0)
        };
        assert_eq!(zones(&e, &deck), [zone]);
        assert_eq!(life(&e, me()), before - paid);
    }
}

#[test]
fn exiled_cards_of_the_chosen_color_count() {
    let (mut e, source, deck) = table(CENSUS, &[MOLE, BEAR, MOLE]);
    let before = life(&e, me());
    activate(&mut e, me(), source, 0);
    walk_until(&mut e, |e| !matches!(e.pending(), Pending::Priority { .. }));
    assert_eq!(
        zones(&e, &deck),
        [Zone::Library; 3],
        "the color comes first"
    );
    let green = PlayerAction::ChooseColor(baylee_core::mana::ManaColor::Green);
    e.apply(me(), green).unwrap();
    settle(&mut e, me());
    assert_eq!(zones(&e, &deck), [Zone::Exile; 3]);
    assert_eq!(life(&e, me()), before + 2);
}
