//! `PeekPickDest::ExileFaceDown` — cards exiled face down off the top of a
//! library, known to one player and playable later (CR 406.3), and
//! `Amount::HighestThisWay`, the greatest part one player had in an effect.
use super::*;
use crate::object::{Rider, Status};
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::prelude::triggered;
use baylee_cards_dsl::{
    Amount, ExilePermission, Filter, LandOrigin, PeekPickDest, PeekRestDest, PlayCostMode,
    PlayCount, PlaySource, PlayWindow, PlayerRel, TargetSpec, ThisWay, Trigger,
};

const THIEF: u32 = 8610;
const SPELL_THIEF: u32 = 8611;
const PICKER: u32 = 8612;
const SEALER: u32 = 8613;
const WHEEL: u32 = 8614;
const RELIC: u32 = 8615;
const FIELD: u32 = 8616;
const BLANK: u32 = 8617;
const CHAOTIC: u32 = 8618;
const BEAST: u32 = 8619;
const KEEPER: u32 = 8620;
const VAGRANT: u32 = 8621;
const CLEANSE: u32 = 8622;

const fn off_the_top(
    count: Amount,
    pick: u8,
    seen_by: Option<PlayerRel>,
    rest: PeekRestDest,
) -> Effect {
    Effect::PeekAndReveal {
        library: PlayerRel::EventPlayer,
        count,
        reveal_all: false,
        reveal_chosen: false,
        filter: &Filter::Any,
        min_pick: pick,
        max_pick: pick,
        picked: PeekPickDest::ExileFaceDown { seen_by },
        rest,
        if_picked: &[],
    }
}

static PLAY_IT: &[Effect] = &[Effect::GrantRememberedExilePermission {
    filter: &Filter::Any,
    permission: ExilePermission::play(PlayWindow::WhileExiled),
}];

/// "Look at the top card of each opponent's library, then exile it face down.
/// You may play it for as long as it remains exiled."
static STEAL: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::ForEachPlayer {
        players: PlayerRel::EachOpponent,
        effects: &[off_the_top(
            Amount::Fixed(1),
            u8::MAX,
            Some(PlayerRel::You),
            PeekRestDest::StayInOrder,
        )],
    }],
    then: PLAY_IT,
}];

/// "Look at the top two cards of your library, then exile them face down.
/// Then you may cast a noncreature spell from among cards exiled with this
/// artifact without paying its mana cost."
pub(super) static CHAOS: &[Effect] = &[
    Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(2),
        reveal_all: false,
        reveal_chosen: false,
        filter: &Filter::Any,
        min_pick: u8::MAX,
        max_pick: u8::MAX,
        picked: PeekPickDest::ExileFaceDown {
            seen_by: Some(PlayerRel::You),
        },
        rest: PeekRestDest::StayInOrder,
        if_picked: &[],
    },
    Effect::Play {
        source: PlaySource::LinkedExile,
        filter: &Filter::NONCREATURE,
        controller: PlayerRel::You,
        count: PlayCount::One,
        cost: PlayCostMode::WithoutPayingManaCost,
        cast_only: true,
        copy: false,
        exile_instead_of_graveyard: false,
        optional: true,
    },
];

/// The same for one of the top three, the rest into the graveyard.
static PICK: &[Effect] = &[Effect::ForEachPlayer {
    players: PlayerRel::EachOpponent,
    effects: &[Effect::CaptureAffected {
        first: &[off_the_top(
            Amount::Fixed(3),
            1,
            Some(PlayerRel::You),
            PeekRestDest::Graveyard,
        )],
        then: PLAY_IT,
    }],
}];

/// "Each player exiles all but the bottom two cards of their library face
/// down."
static SEAL: &[Effect] = &[Effect::ForEachPlayer {
    players: PlayerRel::EachPlayer,
    effects: &[off_the_top(
        Amount::SaturatingSub {
            base: &Amount::LibrarySize(PlayerRel::EventPlayer),
            subtract: 2,
        },
        u8::MAX,
        None,
        PeekRestDest::StayInOrder,
    )],
}];

static REFILL: &[Effect] = &[
    Effect::DiscardHand {
        who: PlayerRel::EachPlayer,
    },
    Effect::DrawCardsFor {
        amount: Amount::HighestThisWay(ThisWay::Discarded),
        who: PlayerRel::EachPlayer,
    },
];

static THIEF_ABILITIES: &[AbilityDef] = &[free(STEAL, None)];
static PICKER_ABILITIES: &[AbilityDef] = &[free(PICK, None)];
static SEALER_ABILITIES: &[AbilityDef] = &[free(SEAL, None)];
/// "Whenever you play a land from exile, you gain 1 life."
static KEEPER_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::PlaysLandFrom {
        who: PlayerRel::You,
        from: LandOrigin::Exile
    },
    &[Effect::gain_life(1)]
)];
/// "Whenever a player plays a land from anywhere other than a hand, you gain
/// 10 life."
static VAGRANT_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::PlaysLandFrom {
        who: PlayerRel::EachPlayer,
        from: LandOrigin::NoHand
    },
    &[Effect::gain_life(10)]
)];
/// "The owner of target artifact puts it into their library second from the
/// top or on the bottom."
static CLEANSE_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::OwnerPutsSecondFromTopOrBottom {
        target: TargetSpec::Object(&Filter::ARTIFACT),
    }],
    Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT))),
)];
static CHAOTIC_ABILITIES: &[AbilityDef] = &[free(CHAOS, None)];
static WHEEL_ABILITIES: &[AbilityDef] = &[free(REFILL, None)];
static SPELL_ABILITIES: &[AbilityDef] = &[AbilityDef::Spell {
    effects: STEAL,
    targets: None,
    second_targets: None,
    third_targets: None,
    condition: None,
}];

fn cards() -> Vec<&'static CardDef> {
    let make = |index, name, cost, types, abilities| {
        card(index, face(name, cost, types), KeywordSet::EMPTY, abilities)
    };
    vec![
        make(
            THIEF,
            "Pickpocket",
            "{0}",
            TypeSet::ARTIFACT,
            THIEF_ABILITIES,
        ),
        make(
            SPELL_THIEF,
            "Snatch",
            "{0}",
            TypeSet::SORCERY,
            SPELL_ABILITIES,
        ),
        make(
            PICKER,
            "Cardsharp",
            "{0}",
            TypeSet::ARTIFACT,
            PICKER_ABILITIES,
        ),
        make(SEALER, "Vault", "{0}", TypeSet::ARTIFACT, SEALER_ABILITIES),
        make(
            WHEEL,
            "Waterwheel",
            "{0}",
            TypeSet::ARTIFACT,
            WHEEL_ABILITIES,
        ),
        make(KEEPER, "Toll", "{0}", TypeSet::ARTIFACT, KEEPER_ABILITIES),
        make(VAGRANT, "Road", "{0}", TypeSet::ARTIFACT, VAGRANT_ABILITIES),
        make(
            CLEANSE,
            "Tide",
            "{0}",
            TypeSet::ENCHANTMENT,
            CLEANSE_ABILITIES,
        ),
        make(CHAOTIC, "Hex", "{0}", TypeSet::ARTIFACT, CHAOTIC_ABILITIES),
        make(BEAST, "Hidden beast", "{4}", TypeSet::CREATURE, &[]),
        make(RELIC, "Free relic", "{0}", TypeSet::ARTIFACT, &[]),
        make(BLANK, "Dear relic", "{9}", TypeSet::ARTIFACT, &[]),
        super::super::synthetic::land(FIELD, "Buried field", &[]),
    ]
}

/// Puts the only copy of `card` in `owner`'s hand on top of their library.
pub(super) fn on_top(e: &mut Bench, owner: PlayerId, index: u32) -> ObjectId {
    let id = the(e, ZoneLocation::Hand(owner), index);
    e.state
        .move_object(
            id,
            ZoneLocation::Library(owner),
            ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .unwrap();
    id
}

fn library(e: &Bench, seat: PlayerId) -> usize {
    e.state().zones.list(ZoneLocation::Library(seat)).len()
}

fn may_play(e: &Bench, card: ObjectId, seat: PlayerId) -> bool {
    e.state()
        .play_permissions
        .iter()
        .any(|p| p.card == card && p.player == seat)
}

/// Face down in exile and known to `seen` alone.
#[track_caller]
fn assert_hidden(e: &Bench, card: ObjectId, seen: &[PlayerId]) {
    let hidden = e.state().object(card).unwrap();
    assert_eq!(hidden.zone, Zone::Exile);
    assert!(hidden.status.contains(Status::FACE_DOWN));
    let knows: Vec<_> = hidden
        .riders
        .iter()
        .filter_map(|rider| match rider {
            Rider::ExileVisibility { seen, .. } => Some(*seen),
            _ => None,
        })
        .collect();
    assert_eq!(knows, [seen.iter().copied().collect()]);
    assert!(
        hidden.characteristics().types.is_empty(),
        "it has no characteristics"
    );
}

/// Both opponents lose their top card and nothing is asked. The thief alone
/// knows and may play both, also after the source has left, and a card is
/// turned face up as it is played.
#[test]
fn the_top_card_of_each_opponents_library_is_exiled_face_down_and_playable() {
    let third = PlayerId::new(2);
    let mut e = bench_now(
        8610,
        cards(),
        [
            Seat::with(&[THIEF]),
            Seat::default().holding(&[RELIC]),
            Seat::default().holding(&[FIELD]),
        ],
    );
    to_main(&mut e, me());
    let relic = on_top(&mut e, them(), RELIC);
    let field = on_top(&mut e, third, FIELD);
    let before = [library(&e, me()), library(&e, them()), library(&e, third)];
    let thief = the(&e, ZoneLocation::Battlefield, THIEF);
    activate(&mut e, me(), thief, 0);
    settle(&mut e, me());
    assert_eq!(
        [library(&e, me()), library(&e, them()), library(&e, third)],
        [before[0], before[1] - 1, before[2] - 1]
    );
    e.state
        .move_object(
            thief,
            ZoneLocation::Graveyard(me()),
            ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .unwrap();
    for card in [relic, field] {
        assert_hidden(&e, card, &[me()]);
        assert!(may_play(&e, card, me()));
        assert!(!may_play(&e, card, them()) && !may_play(&e, card, third));
    }
    to_main(&mut e, them());
    to_main(&mut e, third);
    to_main(&mut e, me());
    let (_, legal) = offer(&e);
    assert!(legal.castable.contains(&relic) && legal.lands.contains(&field));
    e.apply(me(), PlayerAction::CastSpell { card: relic })
        .unwrap();
    settle(&mut e, me());
    e.apply(me(), PlayerAction::PlayLand { card: field })
        .unwrap();
    for card in [relic, field] {
        let played = e.state().object(card).unwrap();
        assert_eq!((played.zone, played.controller), (Zone::Battlefield, me()));
        assert!(!played.status.contains(Status::FACE_DOWN));
    }
}

/// A spell leaves the stack for the graveyard; the right to look and to play
/// stays with the player who cast it.
#[test]
fn a_spell_exiles_the_top_card_face_down_too() {
    let mut e = bench_now(
        8611,
        cards(),
        [
            Seat::default().holding(&[SPELL_THIEF]),
            Seat::default().holding(&[RELIC]),
        ],
    );
    to_main(&mut e, me());
    let relic = on_top(&mut e, them(), RELIC);
    let spell = the(&e, ZoneLocation::Hand(me()), SPELL_THIEF);
    e.apply(me(), PlayerAction::CastSpell { card: spell })
        .unwrap();
    settle(&mut e, me());
    assert_eq!(e.state().object(spell).unwrap().zone, Zone::Graveyard);
    assert_hidden(&e, relic, &[me()]);
    to_main(&mut e, them());
    to_main(&mut e, me());
    assert_hidden(&e, relic, &[me()]);
    assert!(offer(&e).1.castable.contains(&relic));
}

/// One of three is picked by the player who looks. The other two go to the
/// graveyard and nobody may play them.
#[test]
fn one_of_the_top_three_cards_is_exiled_and_the_rest_is_not_playable() {
    let mut e = bench_now(
        8612,
        cards(),
        [
            Seat::with(&[PICKER]),
            Seat::default().holding(&[RELIC, BLANK, FIELD]),
        ],
    );
    to_main(&mut e, me());
    let rest = [on_top(&mut e, them(), FIELD), on_top(&mut e, them(), BLANK)];
    let relic = on_top(&mut e, them(), RELIC);
    let picker = the(&e, ZoneLocation::Battlefield, PICKER);
    activate(&mut e, me(), picker, 0);
    walk_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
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
    assert_eq!((player, options.len(), min, max), (me(), 3, 1, 1));
    // What a seat that answers for the player is told: the pick, and what
    // the card may be used for afterwards.
    let context = e.decision_context();
    assert!(matches!(
        context.effects.first(),
        Some(Effect::PeekAndReveal { .. })
    ));
    assert!(context.effects.iter().any(|effect| matches!(
        effect,
        Effect::CaptureAffected { then, .. } if *then == PLAY_IT
    )));
    e.apply(
        me(),
        PlayerAction::ChooseObjects {
            objects: vec![relic],
        },
    )
    .unwrap();
    settle(&mut e, me());
    assert_hidden(&e, relic, &[me()]);
    assert!(may_play(&e, relic, me()));
    for card in rest {
        assert_eq!(e.state().object(card).unwrap().zone, Zone::Graveyard);
        assert!(!may_play(&e, card, me()));
    }
}

/// Nobody looks at a library sealed away, not even its owner, and a library
/// no larger than what stays keeps every card.
#[test]
fn all_but_the_bottom_cards_go_face_down_and_nobody_sees_them() {
    let mut e = bench_now(8613, cards(), [Seat::with(&[SEALER]), Seat::default()]);
    to_main(&mut e, me());
    while library(&e, them()) > 1 {
        e.state.draw_cards(them(), 1);
    }
    let mine = e.state().zones.list(ZoneLocation::Library(me())).clone();
    let theirs = e.state().zones.list(ZoneLocation::Library(them())).clone();
    assert!(mine.len() > 2);
    let sealer = the(&e, ZoneLocation::Battlefield, SEALER);
    activate(&mut e, me(), sealer, 0);
    settle(&mut e, me());
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(me())),
        &mine[..2],
        "the bottom two stay"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(them())),
        &theirs[..]
    );
    for &card in &mine[2..] {
        assert_hidden(&e, card, &[]);
        assert!(!may_play(&e, card, me()));
    }
}

/// Everyone draws as many as the player who discarded the most, not their own
/// number and not the sum.
#[test]
fn each_player_draws_as_many_cards_as_the_most_one_player_discarded() {
    let mut e = bench_now(
        8614,
        cards(),
        [Seat::with(&[WHEEL]).holding(&[RELIC]), Seat::default()],
    );
    to_main(&mut e, me());
    let hand = |e: &Bench, seat| e.state().zones.list(ZoneLocation::Hand(seat)).len();
    e.state.draw_cards(them(), 3);
    let (few, many) = (hand(&e, me()), hand(&e, them()));
    assert!(0 < few && few < many);
    let wheel = the(&e, ZoneLocation::Battlefield, WHEEL);
    activate(&mut e, me(), wheel, 0);
    settle(&mut e, me());
    assert_eq!((hand(&e, me()), hand(&e, them())), (many, many));
}

/// It is the hidden card that has to be a noncreature spell, not the blank
/// one in exile: the creature is not offered, now or when another card is.
/// Every card exiled with the source counts, not only the last two.
#[test]
fn a_filtered_free_cast_judges_the_card_and_not_its_face_down_side() {
    let mut e = bench_now(
        8615,
        cards(),
        [
            Seat::with(&[CHAOTIC]).holding(&[BEAST, FIELD, BLANK, RELIC]),
            Seat::default(),
        ],
    );
    to_main(&mut e, me());
    let field = on_top(&mut e, me(), FIELD);
    let relic = on_top(&mut e, me(), RELIC);
    let dear = on_top(&mut e, me(), BLANK);
    let beast = on_top(&mut e, me(), BEAST);
    let source = the(&e, ZoneLocation::Battlefield, CHAOTIC);
    let offered = |e: &mut Bench| {
        activate(e, me(), source, 0);
        walk_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
        let Pending::ChooseCards { options, .. } = e.pending().clone() else {
            unreachable!()
        };
        options
    };
    assert_eq!(offered(&mut e), [dear], "the beast is a creature");
    e.apply(me(), PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    settle(&mut e, me());
    let mut again = offered(&mut e);
    again.sort_unstable();
    let mut wanted = vec![dear, relic];
    wanted.sort_unstable();
    assert_eq!(again, wanted, "a land is no spell");
    e.apply(
        me(),
        PlayerAction::ChooseObjects {
            objects: vec![dear],
        },
    )
    .unwrap();
    settle(&mut e, me());
    assert_eq!(e.state().object(dear).unwrap().zone, Zone::Battlefield);
    for card in [beast, relic, field] {
        assert_hidden(&e, card, &[me()]);
    }
}

/// A land played from exile is seen, one played from the hand is not, and
/// neither is one an effect puts onto the battlefield from exile.
#[test]
fn a_land_played_from_exile_is_told_from_one_out_of_the_hand() {
    let mut e = bench_now(
        8616,
        cards(),
        [
            Seat::with(&[THIEF, KEEPER, VAGRANT]).holding(&[FIELD]),
            Seat::default().holding(&[FIELD]),
        ],
    );
    to_main(&mut e, me());
    let from_hand = the(&e, ZoneLocation::Hand(me()), FIELD);
    e.apply(me(), PlayerAction::PlayLand { card: from_hand })
        .unwrap();
    settle(&mut e, me());
    assert_eq!(life(&e, me()), 20, "from the hand");
    let stolen = on_top(&mut e, them(), FIELD);
    let thief = the(&e, ZoneLocation::Battlefield, THIEF);
    activate(&mut e, me(), thief, 0);
    settle(&mut e, me());
    to_main(&mut e, them());
    to_main(&mut e, me());
    e.apply(me(), PlayerAction::PlayLand { card: stolen })
        .unwrap();
    settle(&mut e, me());
    assert_eq!(life(&e, me()), 31, "from exile, seen by both");
    e.state
        .move_object(
            from_hand,
            ZoneLocation::Exile(me()),
            ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .unwrap();
    e.state
        .move_object(
            from_hand,
            ZoneLocation::Battlefield,
            ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .unwrap();
    e.apply(me(), PlayerAction::PassPriority).unwrap();
    settle(&mut e, me());
    assert_eq!(life(&e, me()), 31, "put onto the battlefield, not played");
}

/// The owner decides, not the controller of the ability: under the top card,
/// or below everything. In a library with no card the place is the same.
#[test]
fn the_owner_puts_it_second_from_the_top_or_on_the_bottom() {
    for (answer, cards_left, place) in [(true, 3, 2), (false, 3, 0), (true, 0, 0)] {
        let mut e = bench_now(
            8617,
            cards(),
            [Seat::with(&[CLEANSE]), Seat::with(&[RELIC])],
        );
        to_main(&mut e, me());
        while library(&e, them()) > cards_left {
            e.state.draw_cards(them(), 1);
        }
        let relic = the(&e, ZoneLocation::Battlefield, RELIC);
        let source = the(&e, ZoneLocation::Battlefield, CLEANSE);
        e.apply(
            me(),
            PlayerAction::ActivateAbility {
                source,
                ability_index: 0,
            },
        )
        .unwrap();
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        e.apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![relic],
                players: vec![],
            },
        )
        .unwrap();
        walk_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        let Pending::YesNo { player, prompt, .. } = e.pending() else {
            unreachable!()
        };
        assert_eq!(*player, them());
        assert_eq!(
            *prompt,
            crate::choice::YesNoPrompt::TopOfLibrary { card: relic }
        );
        e.apply(them(), PlayerAction::YesNo(answer)).unwrap();
        let after = e.state().zones.list(ZoneLocation::Library(them()));
        assert_eq!(after.len(), cards_left + 1);
        assert_eq!(after[place], relic, "{answer} with {cards_left} cards");
    }
}
