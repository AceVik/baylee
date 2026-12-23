//! `Effect::PutAllInLibrary`: a sweep onto one end of the owners' libraries,
//! each owner ordering their own cards (CR 401.4).
use super::*;
use baylee_cards_dsl::{Duration, Filter, Modifier, TargetReq, TargetSpec, TokenDef};

const BURIAL: u32 = 8670;
const OX: u32 = 8671;
const CROW: u32 = 8672;
const FENCE: u32 = 8673;

static CALF: TokenDef = TokenDef {
    name: "Calf",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};

static BURIAL_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::PutAllInLibrary {
            filter: &Filter::CREATURE,
            top: false,
        }],
        None,
    ),
    free(
        &[Effect::PutAllInLibrary {
            filter: &Filter::CREATURE,
            top: true,
        }],
        None,
    ),
    free(&[Effect::CreateToken { token: &CALF }], None),
    free(
        &[Effect::continuous(
            &Filter::This,
            Modifier::GainControl,
            Duration::Indefinitely,
        )],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
];

fn cards() -> Vec<&'static CardDef> {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let creature =
        |index, name, keywords| card(index, creature_face(name, "{2}", 2, 2), keywords, &[]);
    vec![
        artifact(BURIAL, "Burial", BURIAL_ABILITIES),
        creature(OX, "Ox", KeywordSet::INDESTRUCTIBLE),
        creature(CROW, "Crow", KeywordSet::EMPTY),
        artifact(FENCE, "Fence", &[]),
    ]
}

/// A table with two creatures for each player, a token of mine and a
/// creature of theirs under my control.
fn table(seed: u64) -> (Bench, ObjectId) {
    let mut e = bench_now(
        seed,
        cards(),
        [
            Seat::with(&[BURIAL, OX, CROW, FENCE]),
            Seat::with(&[OX, CROW]),
        ],
    );
    to_main(&mut e, me());
    let source = the(&e, ZoneLocation::Battlefield, BURIAL);
    activate(&mut e, me(), source, 2);
    settle(&mut e, me());
    activate(&mut e, me(), source, 3);
    let stolen = owned(&e, OX, them());
    e.apply(
        me(),
        PlayerAction::ChooseTargets {
            objects: vec![stolen],
            players: vec![],
        },
    )
    .unwrap();
    settle(&mut e, me());
    assert_eq!(e.state().object(stolen).unwrap().controller, me());
    (e, source)
}

fn top_down(e: &Bench, owner: PlayerId) -> Vec<ObjectId> {
    let library = e.state().zones.list(ZoneLocation::Library(owner));
    library.iter().rev().copied().collect()
}

fn owned(e: &Bench, index: u32, owner: PlayerId) -> ObjectId {
    objects(e, ZoneLocation::Battlefield, index)
        .into_iter()
        .find(|id| e.state().object(*id).unwrap().owner == owner)
        .unwrap()
}

/// Lets each owner answer with their cards the other way round, and returns
/// who was asked and what each of them answered.
fn arrange(e: &mut Bench, place: crate::choice::ArrangePlace) -> Vec<(PlayerId, Vec<ObjectId>)> {
    let mut answers = Vec::new();
    for _ in 0..2 {
        walk_until(e, |e| matches!(e.pending(), Pending::Arrange { .. }));
        let Pending::Arrange {
            player,
            mut cards,
            piles,
            ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!((piles.len(), piles[0].place), (1, place));
        cards.reverse();
        e.apply(
            player,
            PlayerAction::Arrange {
                piles: vec![cards.clone()],
            },
        )
        .unwrap();
        answers.push((player, cards));
    }
    answers
}

#[test]
fn a_sweep_onto_the_bottom_lets_each_owner_order_their_own_cards() {
    let (mut e, source) = table(8670);
    let mine = [owned(&e, OX, me()), owned(&e, CROW, me())];
    let theirs = [owned(&e, OX, them()), owned(&e, CROW, them())];
    activate(&mut e, me(), source, 0);
    let answers = arrange(&mut e, crate::choice::ArrangePlace::LibraryBottom);
    settle(&mut e, me());
    // The token is in no question, the stolen creature in its owner's.
    for ((player, cards), (seat, all)) in answers.iter().zip([(me(), mine), (them(), theirs)]) {
        assert_eq!(*player, seat, "the active player orders first");
        assert_eq!(cards.len(), 2);
        assert!(all.iter().all(|card| cards.contains(card)));
        let library = top_down(&e, seat);
        assert_eq!(
            &library[library.len() - 2..],
            cards,
            "in the order answered"
        );
    }
    let left = e.state().zones.list(ZoneLocation::Battlefield);
    assert!(
        left.iter()
            .all(|id| e.state().object(*id).unwrap().card.is_some()),
        "the token is gone"
    );
    assert_eq!(objects(&e, ZoneLocation::Battlefield, FENCE).len(), 1);
    assert!(objects(&e, ZoneLocation::Battlefield, OX).is_empty());
}

#[test]
fn a_sweep_onto_the_top_keeps_the_order_answered() {
    let (mut e, source) = table(8671);
    activate(&mut e, me(), source, 1);
    let answers = arrange(&mut e, crate::choice::ArrangePlace::LibraryTop);
    settle(&mut e, me());
    for (player, cards) in answers {
        assert_eq!(&top_down(&e, player)[..2], cards, "top first");
    }
}
