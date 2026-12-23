//! Cards put onto the battlefield face down (`Effect::PutFaceDown`).
use super::*;
use crate::choice::{ChoicePrompt, TURN_FACE_UP};
use crate::object::Status;
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::prelude::triggered as triggers;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, DefinedObjects, FaceDownAs, FaceDownCards, FaceDownSpec,
    Filter, PeekPickDest, PeekRestDest, PlayerRel, StateSubject, StateTransition, TargetSpec,
    Trigger, ZoneRef, ZoneSel,
};
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes::{creature, land};
use baylee_core::mana::ManaColor;

const CLOAK: u32 = 8760;
const THEIRS: u32 = 8761;
const EACH: u32 = 8762;
const HAND: u32 = 8763;
const CYBER: u32 = 8764;
const GARDEN: u32 = 8765;
const ROAR: u32 = 8766;
const VAULT: u32 = 8767;
const BEAR: u32 = 8768;
const PHOENIX: u32 = 8769;
const CHARM: u32 = 8770;
const SEAL: u32 = 8771;
const HERMIT: u32 = 8772;
const SIGHT: u32 = 8773;

const YOU: Option<PlayerRel> = Some(PlayerRel::You);
static CYBERMEN: FaceDownSpec = FaceDownSpec {
    types: TypeSet::ARTIFACT.union(TypeSet::CREATURE),
    subtypes: &[creature::ZOMBIE],
    power: Some(2),
    toughness: Some(3),
};
static FOREST: FaceDownSpec = FaceDownSpec {
    types: TypeSet::LAND,
    subtypes: &[land::FOREST],
    power: None,
    toughness: None,
};

const fn face_down(
    cards: FaceDownCards,
    only: &'static Filter,
    under: Option<PlayerRel>,
    how: FaceDownAs,
    tapped: bool,
) -> Effect {
    Effect::PutFaceDown {
        cards,
        only,
        under,
        how,
        tapped,
    }
}

const fn top(library: PlayerRel, count: u32) -> FaceDownCards {
    FaceDownCards::Top {
        library,
        count: Amount::Fixed(count),
    }
}

/// "Cloak the top two cards of your library."
static CLOAKING: &[Effect] = &[face_down(
    top(PlayerRel::You, 2),
    &Filter::Any,
    YOU,
    FaceDownAs::Cloaked,
    false,
)];
/// "Manifest the top card of each opponent's library."
static STEALING: &[Effect] = &[face_down(
    top(PlayerRel::EachOpponent, 1),
    &Filter::Any,
    YOU,
    FaceDownAs::Manifested,
    false,
)];
/// "Each player cloaks the top card of their library."
static SHARING: &[Effect] = &[face_down(
    top(PlayerRel::EachPlayer, 1),
    &Filter::Any,
    None,
    FaceDownAs::Cloaked,
    false,
)];
/// "Cloak a card from your hand."
static HOLDING: &[Effect] = &[Effect::ChooseCardEx {
    chooser: PlayerRel::You,
    zone: ChooseZone::Hand(PlayerRel::You),
    filter: &Filter::Any,
    min: 1,
    max: Amount::Fixed(1),
    reveal_chosen: false,
    movement: ChooseMove::None,
    not_chosen_movement: ChooseMove::None,
    then: &[face_down(
        FaceDownCards::Of(DefinedObjects::Found),
        &Filter::Any,
        YOU,
        FaceDownAs::Cloaked,
        false,
    )],
    for_unchosen: &[],
}];
/// "Each player mills two cards. Put all creature cards milled this way onto
/// the battlefield face down and tapped under your control."
static MILLING: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::Mill {
        amount: Amount::Fixed(2),
        target: PlayerRel::EachPlayer,
    }],
    then: &[face_down(
        FaceDownCards::Remembered,
        &Filter::CREATURE,
        YOU,
        FaceDownAs::Plain(CYBERMEN),
        true,
    )],
}];
/// "Whenever a nontoken creature dies, return it to the battlefield face down
/// under its owner's control. It's a Forest land."
static GARDENING: &[AbilityDef] = &[triggers!(
    Trigger::Dies(&Filter::CREATURE),
    &[face_down(
        FaceDownCards::Of(DefinedObjects::Spec(TargetSpec::EventObject)),
        &Filter::Any,
        None,
        FaceDownAs::Plain(FOREST),
        false,
    )]
)];
/// "Whenever a creature dies, return it to the battlefield face down if it's
/// a creature card, then turn it face up."
static ROARING: &[AbilityDef] = &[triggers!(
    Trigger::Dies(&Filter::CREATURE),
    &[Effect::CaptureAffected {
        first: &[face_down(
            FaceDownCards::Of(DefinedObjects::Spec(TargetSpec::EventObject)),
            &Filter::CREATURE,
            None,
            FaceDownAs::Plain(FaceDownSpec::DEFAULT),
            false,
        )],
        then: &[Effect::SetState {
            subject: StateSubject::Remembered,
            transition: StateTransition::TurnFaceUp,
            if_cant: &[],
        }],
    }]
)];
/// "Put all creature cards exiled with this onto the battlefield face down
/// under your control."
static OPENING: &[Effect] = &[face_down(
    FaceDownCards::Of(DefinedObjects::AllInZone {
        zone: ZoneSel::LinkedExile,
        filter: &Filter::CREATURE,
    }),
    &Filter::Any,
    YOU,
    FaceDownAs::Plain(CYBERMEN),
    false,
)];

/// "Exile two cards from your hand" with it.
static LOCKING: &[Effect] = &[Effect::ChooseCardEx {
    chooser: PlayerRel::You,
    zone: ChooseZone::Hand(PlayerRel::You),
    filter: &Filter::Any,
    min: 2,
    max: Amount::Fixed(2),
    reveal_chosen: false,
    movement: ChooseMove::ExileLinked,
    not_chosen_movement: ChooseMove::None,
    then: &[],
    for_unchosen: &[],
}];

/// "Exile target player's graveyard" with it.
static BURYING: &[Effect] = &[Effect::ChooseCardEx {
    chooser: PlayerRel::You,
    zone: ChooseZone::Graveyard(PlayerRel::Chosen),
    filter: &Filter::Any,
    min: 0,
    max: Amount::Fixed(0),
    reveal_chosen: false,
    movement: ChooseMove::None,
    not_chosen_movement: ChooseMove::ExileLinked,
    then: &[],
    for_unchosen: &[],
}];

const fn looking(count: u32) -> Effect {
    Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(count),
        reveal_all: false,
        reveal_chosen: false,
        filter: &Filter::Any,
        min_pick: 0,
        max_pick: 0,
        picked: PeekPickDest::StayOnTop,
        rest: PeekRestDest::StayInOrder,
        if_picked: &[],
    }
}

const fn among(
    min: u8,
    max: u32,
    movement: ChooseMove,
    rest: ChooseMove,
    then: &'static [Effect],
) -> Effect {
    Effect::ChooseCardEx {
        chooser: PlayerRel::You,
        zone: ChooseZone::Remembered,
        filter: &Filter::InZone(ZoneRef::Library),
        min,
        max: Amount::Fixed(max),
        reveal_chosen: false,
        movement,
        not_chosen_movement: rest,
        then,
        for_unchosen: &[],
    }
}

/// "Look at the top four cards of your library, cloak two of them, and put
/// the rest on the bottom of your library in a random order."
static SEEING: &[Effect] = &[Effect::CaptureAffected {
    first: &[looking(4)],
    then: &[among(
        2,
        2,
        ChooseMove::None,
        ChooseMove::BottomOfLibraryRandom,
        &[face_down(
            FaceDownCards::Of(DefinedObjects::Found),
            &Filter::Any,
            YOU,
            FaceDownAs::Cloaked,
            false,
        )],
    )],
}];
/// "Look at the top two cards of your library. Manifest one of those cards,
/// then put the other on the top or bottom of your library."
static WRITING: &[Effect] = &[Effect::CaptureAffected {
    first: &[looking(2)],
    then: &[
        among(
            1,
            1,
            ChooseMove::None,
            ChooseMove::None,
            &[face_down(
                FaceDownCards::Of(DefinedObjects::Found),
                &Filter::Any,
                YOU,
                FaceDownAs::Manifested,
                false,
            )],
        ),
        among(
            0,
            1,
            ChooseMove::TopOfLibrary,
            ChooseMove::BottomOfLibrary,
            &[],
        ),
    ],
}];

static CLOAK_ABILITIES: &[AbilityDef] = &[free(CLOAKING, None)];
static SIGHT_ABILITIES: &[AbilityDef] = &[free(SEEING, None), free(WRITING, None)];
static THEIRS_ABILITIES: &[AbilityDef] = &[free(STEALING, None)];
static EACH_ABILITIES: &[AbilityDef] = &[free(SHARING, None)];
static HAND_ABILITIES: &[AbilityDef] = &[free(HOLDING, None)];
static CYBER_ABILITIES: &[AbilityDef] = &[free(MILLING, None)];
static VAULT_ABILITIES: &[AbilityDef] = &[
    free(OPENING, None),
    free(LOCKING, None),
    free(BURYING, Some(TargetReq::one(TargetSpec::AnyPlayer))),
];
/// What a face-down card must not do: gain life as it enters.
static WELCOME: &[AbilityDef] = &[triggers!(
    Trigger::EntersBattlefield(&Filter::This),
    &[Effect::GainLife {
        amount: Amount::Fixed(5),
    }]
)];

fn cards() -> Vec<&'static CardDef> {
    let sign = |index, name, abilities| {
        let front = face(name, "{0}", TypeSet::ENCHANTMENT);
        card(index, front, KeywordSet::EMPTY, abilities)
    };
    let phoenix = FaceDef {
        morph: Some(ManaCost::parse("{2}{R}")),
        ..creature_face("Phoenix", "{2}{R}{R}", 4, 1)
    };
    vec![
        sign(CLOAK, "Cloak", CLOAK_ABILITIES),
        sign(SIGHT, "Sight", SIGHT_ABILITIES),
        sign(THEIRS, "Theirs", THEIRS_ABILITIES),
        sign(EACH, "Each", EACH_ABILITIES),
        sign(HAND, "Hand", HAND_ABILITIES),
        sign(CYBER, "Cyber", CYBER_ABILITIES),
        sign(GARDEN, "Garden", GARDENING),
        sign(ROAR, "Roar", ROARING),
        sign(VAULT, "Vault", VAULT_ABILITIES),
        card(
            BEAR,
            creature_face("Bear", "{1}{G}", 3, 3),
            KeywordSet::EMPTY,
            WELCOME,
        ),
        card(PHOENIX, phoenix, KeywordSet::FLYING, &[]),
        card(
            CHARM,
            face("Charm", "{R}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            &[],
        ),
        sign(SEAL, "Seal", &[]),
        card(
            HERMIT,
            creature_face("Hermit", "{3}", 1, 1),
            KeywordSet::EMPTY,
            &[],
        ),
    ]
}

/// A game in my main phase with `field` in play on both sides and `held` in
/// both hands; the first of my permanents is the source.
fn table(mine: &[u32], theirs: &[u32], held: [&[u32]; 2]) -> (Bench, ObjectId) {
    let seats = [
        Seat::with(mine).holding(held[0]),
        Seat::with(theirs).holding(held[1]),
    ];
    let mut e = bench_now(u64::from(mine[0]), cards(), seats);
    to_main(&mut e, me());
    let source = the(&e, ZoneLocation::Battlefield, mine[0]);
    (e, source)
}

/// `who`'s held card of that kind goes to `place`.
fn put(e: &mut Bench, who: PlayerId, index: u32, place: ZoneLocation) -> ObjectId {
    let id = the(e, ZoneLocation::Hand(who), index);
    e.state
        .move_object(id, place, ZonePosition::Top, crate::event::Cause::Effect)
        .unwrap();
    id
}

/// One seat's cards on top of their library, the first of them at the top.
fn stack_deck(e: &mut Bench, who: PlayerId, indices: &[u32]) -> Vec<ObjectId> {
    let mut ids: Vec<ObjectId> = indices
        .iter()
        .rev()
        .map(|&index| put(e, who, index, ZoneLocation::Library(who)))
        .collect();
    ids.reverse();
    ids
}

/// The creatures die of damage, and everything that follows has resolved.
fn kill(e: &mut Bench, ids: &[ObjectId]) {
    for &id in ids {
        e.state.object_mut(id).unwrap().damage = 20;
    }
    e.state.invalidate_projections();
    let (seat, _) = offer(e);
    e.apply(seat, PlayerAction::PassPriority).unwrap();
    walk_until(e, |e| {
        matches!(e.pending(), Pending::Priority { .. }) && e.state().zones.stack_is_empty()
    });
}

fn zone(e: &Bench, id: ObjectId) -> Zone {
    e.state().object(id).unwrap().zone
}

fn is_face_down(e: &Bench, id: ObjectId) -> bool {
    let object = e.state().object(id).unwrap();
    object.zone == Zone::Battlefield && object.status.contains(Status::FACE_DOWN)
}

fn wards(e: &Bench, id: ObjectId) -> bool {
    !e.state()
        .object(id)
        .unwrap()
        .abilities(&e.lookup)
        .is_empty()
}

fn mana(e: &mut Bench, color: ManaColor, n: u32) {
    e.state.players[usize::from(me().get())]
        .mana_pool
        .add(color, n);
}

/// The offer again, for mana the test has just added.
fn refresh_offer(e: &mut Bench) {
    if let Pending::Priority { player, .. } = e.pending().clone() {
        e.pending = Pending::Priority {
            player,
            legal: Box::new(e.compute_legal(player)),
        };
    }
}

fn may_turn_up(e: &Bench, id: ObjectId) -> bool {
    offer(e).1.abilities.contains(&(id, TURN_FACE_UP))
}

/// A cloaked card is a 2/2 with ward and no name, whatever it is; its own
/// enters ability does not trigger, and a creature card is turned up for its
/// mana cost and has its own text back then (CR 701.58a, 701.58b).
#[test]
fn cloaked_cards_have_ward_until_they_are_turned_up() {
    let (mut e, cloak) = table(&[CLOAK], &[], [&[BEAR, SEAL, HERMIT], &[]]);
    let ids = stack_deck(&mut e, me(), &[BEAR, SEAL, HERMIT]);
    let life = e.state().players[0].life;
    mana(&mut e, ManaColor::Green, 2);
    activate(&mut e, me(), cloak, 0);
    walk_until(&mut e, |e| {
        is_face_down(e, ids[1]) && matches!(e.pending(), Pending::Priority { .. })
    });
    for &id in &ids[..2] {
        assert!(is_face_down(&e, id) && wards(&e, id));
        let shown = e.state().object(id).unwrap().characteristics();
        assert_eq!((shown.power, shown.toughness), (Some(2), Some(2)));
        assert_eq!(e.state().names.get(shown.name), "");
        assert_eq!(shown.types, TypeSet::CREATURE);
    }
    assert_eq!(zone(&e, ids[2]), Zone::Library);
    assert!(may_turn_up(&e, ids[0]));
    assert!(!may_turn_up(&e, ids[1]), "an enchantment card stays down");
    activate(&mut e, me(), ids[0], TURN_FACE_UP);
    settle(&mut e, me());
    let bear = e.state().object(ids[0]).unwrap();
    assert_eq!(bear.characteristics().power, Some(3));
    assert!(!is_face_down(&e, ids[0]));
    assert_eq!(e.state().players[0].life, life, "it did not enter again");
}

/// An opponent's top card comes under my control and goes to their graveyard.
#[test]
fn another_players_top_card_comes_under_my_control() {
    let (mut e, theirs) = table(&[THEIRS], &[], [&[], &[BEAR]]);
    let bear = stack_deck(&mut e, them(), &[BEAR])[0];
    activate(&mut e, me(), theirs, 0);
    settle(&mut e, me());
    assert!(is_face_down(&e, bear) && !wards(&e, bear));
    assert_eq!(e.state().object(bear).unwrap().controller, me());
    kill(&mut e, &[bear]);
    settle(&mut e, me());
    assert!(
        e.state()
            .zones
            .contains(bear, ZoneLocation::Graveyard(them()))
    );
    assert_eq!(
        e.state().object(bear).unwrap().characteristics().power,
        Some(3)
    );
}

#[test]
fn each_player_cloaks_their_own_card() {
    let (mut e, each) = table(&[EACH], &[], [&[BEAR], &[SEAL]]);
    let mine = stack_deck(&mut e, me(), &[BEAR])[0];
    let theirs = stack_deck(&mut e, them(), &[SEAL])[0];
    activate(&mut e, me(), each, 0);
    settle(&mut e, me());
    for (id, who) in [(mine, me()), (theirs, them())] {
        assert!(is_face_down(&e, id) && wards(&e, id));
        assert_eq!(e.state().object(id).unwrap().controller, who);
    }
}

/// The player chooses the card, and an empty hand is no question.
#[test]
fn a_card_from_the_hand_is_cloaked() {
    let (mut e, hand) = table(&[HAND], &[], [&[BEAR, SEAL], &[]]);
    let seal = the(&e, ZoneLocation::Hand(me()), SEAL);
    let filler: Vec<ObjectId> = e.state().zones.list(ZoneLocation::Hand(me())).clone();
    activate(&mut e, me(), hand, 0);
    walk_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (me(), 1, 1));
    assert_eq!(options.len(), filler.len());
    assert_eq!(prompt, ChoicePrompt::PutOntoBattlefield);
    e.apply(
        me(),
        PlayerAction::ChooseObjects {
            objects: vec![seal],
        },
    )
    .unwrap();
    settle(&mut e, me());
    assert!(is_face_down(&e, seal) && wards(&e, seal));
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(me())).len(),
        filler.len() - 1
    );
    for id in e.state().zones.list(ZoneLocation::Hand(me())).clone() {
        e.state
            .move_object(
                id,
                ZoneLocation::Exile(me()),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
    }
    activate(&mut e, me(), hand, 0);
    settle(&mut e, me());
    assert_eq!(objects(&e, ZoneLocation::Battlefield, BEAR).len(), 0);
}

/// Only the creature cards among those milled, from both graveyards, with the
/// characteristics the effect lists and no ward (CR 708.2a).
#[test]
fn milled_creatures_come_as_what_the_effect_says() {
    let (mut e, cyber) = table(&[CYBER], &[], [&[BEAR, SEAL], &[HERMIT, CHARM]]);
    let mine = stack_deck(&mut e, me(), &[BEAR, SEAL]);
    let theirs = stack_deck(&mut e, them(), &[CHARM, HERMIT]);
    mana(&mut e, ManaColor::Green, 2);
    activate(&mut e, me(), cyber, 0);
    walk_until(&mut e, |e| {
        is_face_down(e, mine[0]) && matches!(e.pending(), Pending::Priority { .. })
    });
    for id in [mine[0], theirs[1]] {
        assert!(is_face_down(&e, id) && !wards(&e, id));
        let object = e.state().object(id).unwrap();
        assert!(object.status.contains(Status::TAPPED));
        assert_eq!(object.controller, me());
        let shown = object.characteristics();
        assert_eq!(shown.types, TypeSet::ARTIFACT.union(TypeSet::CREATURE));
        assert_eq!((shown.power, shown.toughness), (Some(2), Some(3)));
        assert!(shown.subtypes.contains(creature::ZOMBIE));
    }
    assert_eq!(zone(&e, mine[1]), Zone::Graveyard);
    assert_eq!(zone(&e, theirs[0]), Zone::Graveyard);
    // It was not manifested: its mana cost does not turn it up.
    assert!(!may_turn_up(&e, mine[0]));
}

/// The dead creature is a Forest under its owner's control, makes {G} and
/// has nothing else; a morph card may still be turned up for its morph cost.
#[test]
fn what_died_comes_back_as_a_land() {
    let (mut e, _) = table(&[GARDEN, BEAR, PHOENIX], &[HERMIT], [&[], &[]]);
    let field = ZoneLocation::Battlefield;
    let ids = [BEAR, PHOENIX, HERMIT].map(|index| the(&e, field, index));
    e.state.object_mut(ids[2]).unwrap().set_controller(me());
    let life = e.state().players[0].life;
    kill(&mut e, &ids);
    settle(&mut e, me());
    for (id, who) in ids.into_iter().zip([me(), me(), them()]) {
        assert!(is_face_down(&e, id));
        let object = e.state().object(id).unwrap();
        assert_eq!(object.controller, who);
        let shown = object.characteristics();
        assert_eq!(shown.types, TypeSet::LAND);
        assert_eq!((shown.power, shown.toughness), (None, None));
        assert!(shown.subtypes.contains(land::FOREST));
        assert_eq!(shown.produced_colors, ColorSet::of(Color::Green));
    }
    assert_eq!(e.state().players[0].life, life);
}

#[test]
fn a_morph_card_put_there_face_down_is_turned_up_for_its_morph_cost() {
    let (mut e, _) = table(&[GARDEN, BEAR, PHOENIX], &[], [&[], &[]]);
    let field = ZoneLocation::Battlefield;
    let ids = [BEAR, PHOENIX].map(|index| the(&e, field, index));
    kill(&mut e, &ids);
    settle(&mut e, me());
    mana(&mut e, ManaColor::Red, 3);
    mana(&mut e, ManaColor::Green, 3);
    refresh_offer(&mut e);
    assert!(!may_turn_up(&e, ids[0]));
    activate(&mut e, me(), ids[1], TURN_FACE_UP);
    assert_eq!(
        e.state().object(ids[1]).unwrap().characteristics().power,
        Some(4)
    );
}

/// "Then turn it face up" finds the card that came back, and it did not enter
/// face up: its enters ability does not trigger.
#[test]
fn the_card_put_there_is_the_one_turned_up() {
    let (mut e, _) = table(&[ROAR, BEAR, HERMIT], &[], [&[], &[]]);
    let bear = the(&e, ZoneLocation::Battlefield, BEAR);
    let hermit = the(&e, ZoneLocation::Battlefield, HERMIT);
    let life = e.state().players[0].life;
    kill(&mut e, &[bear]);
    settle(&mut e, me());
    assert_eq!(zone(&e, bear), Zone::Battlefield);
    assert!(!is_face_down(&e, bear));
    assert_eq!(
        e.state().object(bear).unwrap().characteristics().power,
        Some(3)
    );
    assert_eq!(e.state().players[0].life, life);
    assert!(!is_face_down(&e, hermit));
}

/// Only what was exiled with this one, and only the creature cards of it.
#[test]
fn creature_cards_exiled_with_it_come_back_face_down() {
    let (mut e, vault) = table(&[VAULT], &[], [&[BEAR, SEAL, HERMIT], &[]]);
    let ids = [BEAR, SEAL].map(|index| the(&e, ZoneLocation::Hand(me()), index));
    let hermit = put(&mut e, me(), HERMIT, ZoneLocation::Exile(me()));
    activate(&mut e, me(), vault, 1);
    walk_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let objects = ids.to_vec();
    e.apply(me(), PlayerAction::ChooseObjects { objects })
        .unwrap();
    settle(&mut e, me());
    assert_eq!(zone(&e, ids[0]), Zone::Exile);
    activate(&mut e, me(), vault, 0);
    settle(&mut e, me());
    assert!(is_face_down(&e, ids[0]));
    assert_eq!(zone(&e, ids[1]), Zone::Exile);
    assert_eq!(zone(&e, hermit), Zone::Exile);
}

/// A whole graveyard exiled with it is found again, and the cards come back
/// under the control of whoever opens it, not of their owner.
#[test]
fn a_graveyard_exiled_with_it_comes_back_face_down() {
    let (mut e, vault) = table(&[VAULT], &[], [&[], &[BEAR, SEAL, HERMIT]]);
    let grave = ZoneLocation::Graveyard(them());
    let [bear, seal] = [BEAR, SEAL].map(|index| put(&mut e, them(), index, grave));
    let hermit = put(&mut e, them(), HERMIT, ZoneLocation::Exile(them()));
    activate(&mut e, me(), vault, 2);
    e.apply(
        me(),
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![them()],
        },
    )
    .unwrap();
    settle(&mut e, me());
    assert!(e.state().zones.list(grave).is_empty());
    activate(&mut e, me(), vault, 0);
    settle(&mut e, me());
    assert!(is_face_down(&e, bear));
    assert_eq!(e.state().object(bear).unwrap().controller, me());
    assert_eq!(zone(&e, seal), Zone::Exile);
    assert_eq!(zone(&e, hermit), Zone::Exile);
}

/// The options of the question about cards that is up next.
#[track_caller]
fn asked(e: &mut Bench) -> (Vec<ObjectId>, u8, u8) {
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
    assert_eq!(player, me());
    (options, min, max)
}

#[track_caller]
fn answer(e: &mut Bench, objects: &[ObjectId]) {
    let objects = objects.to_vec();
    e.apply(me(), PlayerAction::ChooseObjects { objects })
        .unwrap();
}

/// Two of the four cards looked at are cloaked, the others lie at the
/// bottom, and no card was shown.
#[test]
fn two_of_the_cards_looked_at_are_cloaked() {
    let (mut e, source) = table(&[SIGHT], &[], [&[BEAR, SEAL, PHOENIX, CHARM], &[]]);
    let deck = stack_deck(&mut e, me(), &[BEAR, SEAL, PHOENIX, CHARM]);
    let size = e.state().zones.list(ZoneLocation::Library(me())).len();
    activate(&mut e, me(), source, 0);
    assert_eq!(asked(&mut e), (deck.clone(), 2, 2));
    answer(&mut e, &[deck[0], deck[2]]);
    settle(&mut e, me());
    for (at, cloaked) in [(0, true), (1, false), (2, true), (3, false)] {
        assert_eq!(is_face_down(&e, deck[at]), cloaked, "card {at}");
    }
    assert!(wards(&e, deck[0]) && wards(&e, deck[2]));
    let library = e.state().zones.list(ZoneLocation::Library(me())).to_vec();
    assert_eq!(library.len(), size - 2);
    assert!(library[..2].contains(&deck[1]) && library[..2].contains(&deck[3]));
    let shown = e
        .journal()
        .entries()
        .iter()
        .filter(|entry| matches!(entry.event, crate::event::GameEvent::Revealed { .. }))
        .count();
    assert_eq!(shown, 0);
}

/// The card not manifested goes on top or, not taken, to the bottom.
#[test]
fn the_other_card_goes_to_either_end() {
    for on_top in [true, false] {
        let (mut e, source) = table(&[SIGHT], &[], [&[BEAR, SEAL], &[]]);
        let deck = stack_deck(&mut e, me(), &[BEAR, SEAL]);
        activate(&mut e, me(), source, 1);
        assert_eq!(asked(&mut e), (deck.clone(), 1, 1));
        answer(&mut e, &[deck[0]]);
        assert_eq!(asked(&mut e), (vec![deck[1]], 0, 1));
        answer(&mut e, if on_top { &deck[1..] } else { &[] });
        settle(&mut e, me());
        assert!(is_face_down(&e, deck[0]) && !wards(&e, deck[0]));
        assert_eq!(zone(&e, deck[1]), Zone::Library);
        let library = e.state().zones.list(ZoneLocation::Library(me()));
        let end = if on_top {
            library.last()
        } else {
            library.first()
        };
        assert_eq!(end, Some(&deck[1]));
    }
}
