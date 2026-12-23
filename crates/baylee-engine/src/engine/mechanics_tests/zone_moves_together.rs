//! `Effect::MoveAndModify` moves its cards as one event, all of a zone and
//! several targets alike: of one player or of several, onto the battlefield,
//! and off it and back. `Effect::GraveyardToBattlefield` and
//! `Effect::GraveyardToBattlefieldModified` do it with several targets.

use super::*;
use crate::choice::{ChoicePrompt, TargetPrompt};
use crate::event::Cause;
use crate::object::Status;
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, CounterKind, Duration, EnterModifier, Filter, Modifier,
    MoveSubject, PlayerRel, ReplacementRule, TargetSpec, Trigger, ZoneRef, ZoneSel, spell,
    static_ability, triggered,
};
use baylee_core::generated::subtypes::enchantment::AURA;
use baylee_core::preset::RULES_REVISION;

const DRIVER: u32 = 99_870;
const BEAR: u32 = 99_871;
const OLD: u32 = 99_872;
const MINSTREL: u32 = 99_873;
const TAPLAND: u32 = 99_874;
const WARDEN: u32 = 99_875;
const MIMIC: u32 = 99_876;
const VEST: u32 = 99_877;
const CAPTAIN: u32 = 99_878;
const PARTING: u32 = 99_879;
const GRIEF: u32 = 99_880;
const OMEN: u32 = 99_881;
const DEVOURER: u32 = 99_882;
const SHRINK: u32 = 99_883;
const SWELL: u32 = 99_884;
const PROUD: u32 = 99_885;

const fn all_of(zone: ZoneSel, filter: &'static Filter, from: ZoneRef, blink: bool) -> Effect {
    moved(MoveSubject::AllInZone { zone, filter }, from, blink)
}

const fn moved(subject: MoveSubject, from: ZoneRef, blink: bool) -> Effect {
    Effect::MoveAndModify {
        subject,
        expected_origin: Some(from),
        blink,
        owner_control: true,
        tapped: false,
        face: None,
        counters: None,
        modifiers: &[],
        duration: Duration::Indefinitely,
        attach_source: false,
        when_source_leaves: None,
    }
}

const REVIVE: Effect = Effect::GraveyardToBattlefield {
    target: BURIED,
    owner_control: false,
    counters: None,
};

/// The same return, tapped and with something to keep.
const ALTER: Effect = Effect::GraveyardToBattlefieldModified {
    target: BURIED,
    owner_control: false,
    tapped: true,
    counters: Some((CounterKind::P1P1, 1)),
    modifiers: &[Modifier::AddKeyword(KeywordSet::FLYING)],
};

/// The driver's abilities, by index.
const FROM_HANDS: u32 = 0;
const BLINK: u32 = 1;
const COUNTED: u32 = 2;
const REPLENISH: u32 = 3;
const RETURN_TWO: u32 = 4;
const BLINK_TWO: u32 = 5;
const REVIVE_TWO: u32 = 6;
const COUNT_TWO: u32 = 7;
const ALTER_TWO: u32 = 8;
const COUNT_ALTERED: u32 = 9;
const BURIED: TargetSpec = TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::You);
const STANDING: TargetSpec = TargetSpec::Object(&Filter::Any);
static DRIVE: &[AbilityDef] = &[
    // "Each player may put any number of cards from their hand onto the
    // battlefield."
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::ForEachPlayer {
                players: PlayerRel::EachPlayer,
                effects: &[Effect::ChooseCard {
                    chooser: PlayerRel::EventPlayer,
                    zone: ChooseZone::Hand(PlayerRel::EventPlayer),
                    filter: &Filter::Any,
                    min: 0,
                    max: Amount::Fixed(255),
                    movement: ChooseMove::None,
                    then: &[],
                }],
            }],
            then: &[all_of(
                ZoneSel::HandOf(PlayerRel::EachPlayer),
                &Filter::IsRemembered,
                ZoneRef::Hand,
                false,
            )],
        }],
        None,
    ),
    // "Exile all creatures and enchantments, then return them."
    free(
        &[all_of(
            ZoneSel::Battlefield,
            &Filter::Or(&[Filter::CREATURE, Filter::ENCHANTMENT]),
            ZoneRef::Battlefield,
            true,
        )],
        None,
    ),
    // "Return all creature and enchantment cards from your graveyard to the
    // battlefield. You gain 1 life for each card put onto the battlefield this
    // way."
    free(
        &[Effect::CaptureAffected {
            first: &[all_of(
                ZoneSel::GraveyardYou,
                &Filter::Or(&[Filter::CREATURE, Filter::ENCHANTMENT]),
                ZoneRef::Graveyard,
                false,
            )],
            then: &[Effect::GainLife {
                amount: Amount::RememberedCount,
            }],
        }],
        None,
    ),
    // "Return all cards from your graveyard to the battlefield", which moves
    // them together below revision 6 as well.
    free(
        &[Effect::YourGraveyardToBattlefield {
            filter: &Filter::Any,
            tapped: false,
        }],
        None,
    ),
    // "Return up to two target cards from your graveyard to the battlefield."
    free(
        &[moved(
            MoveSubject::Target(BURIED),
            ZoneRef::Graveyard,
            false,
        )],
        Some(TargetReq::up_to(BURIED, 2)),
    ),
    // "Exile up to two target permanents, then return them."
    free(
        &[moved(
            MoveSubject::Target(STANDING),
            ZoneRef::Battlefield,
            true,
        )],
        Some(TargetReq::up_to(STANDING, 2)),
    ),
    // "Return up to two target cards from your graveyard to the battlefield",
    // as the plain return says it.
    free(&[REVIVE], Some(TargetReq::up_to(BURIED, 2))),
    // The same, and "you gain 1 life for each card put onto the battlefield
    // this way."
    free(
        &[Effect::CaptureAffected {
            first: &[REVIVE],
            then: &[Effect::GainLife {
                amount: Amount::RememberedCount,
            }],
        }],
        Some(TargetReq::up_to(BURIED, 2)),
    ),
    // "Return up to two target cards from your graveyard to the battlefield
    // tapped with a +1/+1 counter on them. They gain flying."
    free(&[ALTER], Some(TargetReq::up_to(BURIED, 2))),
    // The same, counted.
    free(
        &[Effect::CaptureAffected {
            first: &[ALTER],
            then: &[Effect::GainLife {
                amount: Amount::RememberedCount,
            }],
        }],
        Some(TargetReq::up_to(BURIED, 2)),
    ),
];
static UNTAPPED_LANDS: &[AbilityDef] = &[AbilityDef::Replacement(ReplacementRule::EnterUntapped(
    &Filter::YOUR_LAND,
))];
static WELCOMES: &[AbilityDef] = &[triggered!(
    Trigger::EntersBattlefield(&Filter::ANOTHER_CREATURE),
    &[Effect::gain_life(1)]
)];
static COPIES: &[AbilityDef] = &[AbilityDef::CopyOnEnter {
    target: TargetSpec::Object(&Filter::CREATURE),
    mods: &[],
}];
static ENCHANTS: &[AbilityDef] = &[spell!(
    &[Effect::AttachSelf {
        target: TargetSpec::Object(&Filter::CREATURE),
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];
static GRIEVES: &[AbilityDef] = &[
    ENCHANTS[0],
    triggered!(
        Trigger::ExiledFromBattlefield(&Filter::AttachedToBySource),
        &[Effect::gain_life(1)]
    ),
];
static LEADS: &[AbilityDef] = &[static_ability!(
    Filter::ANOTHER_CREATURE,
    Modifier::ModifyPT(1, 1)
)];
static SHRINKS: &[AbilityDef] = &[static_ability!(Filter::CREATURE, Modifier::SetPT(1, 1))];
static SWELLS: &[AbilityDef] = &[static_ability!(Filter::CREATURE, Modifier::SetPT(7, 7))];
static BOASTS: &[AbilityDef] = &[static_ability!(Filter::This, Modifier::SetPT(5, 5))];
static PARTS: &[AbilityDef] = &[triggered!(
    Trigger::LeavesBattlefield(&Filter::This),
    &[Effect::GainLife {
        amount: Amount::SourcePower,
    }]
)];

/// A table at this revision in `active`'s main phase, the driver on its side.
fn board<const N: usize>(
    revision: u16,
    active: PlayerId,
    fields: [&[u32]; N],
    hands: [&[u32]; N],
) -> Bench {
    let creature = |index, name, abilities| {
        card(
            index,
            creature_face(name, "{2}", 2, 2),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let aura = |index, name, abilities| {
        let face = FaceDef {
            subtypes: &[AURA],
            ..face(name, "{W}", TypeSet::ENCHANTMENT)
        };
        card(index, face, KeywordSet::EMPTY, abilities)
    };
    let mut tapland = land_face("Slow Meadow");
    tapland.enter_modifiers = &[EnterModifier::Tapped];
    let mut devourer = creature_face("Devourer", "{3}", 4, 4);
    devourer.enter_modifiers = &[EnterModifier::SacrificeOrGraveyard {
        filter: &Filter::CREATURE,
        count: 1,
    }];
    let lasting = |index, name, abilities| {
        card(
            index,
            face(name, "{1}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        card(DEVOURER, devourer, KeywordSet::EMPTY, &[]),
        lasting(SHRINK, "Shrink", SHRINKS),
        lasting(SWELL, "Swell", SWELLS),
        card(
            DRIVER,
            face("Driver", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            DRIVE,
        ),
        creature(BEAR, "Bear", &[]),
        creature(OLD, "Old Bear", &[]),
        creature(MINSTREL, "Minstrel", UNTAPPED_LANDS),
        card(TAPLAND, tapland, KeywordSet::EMPTY, &[]),
        creature(WARDEN, "Warden", WELCOMES),
        creature(MIMIC, "Mimic", COPIES),
        aura(VEST, "Vest", ENCHANTS),
        aura(GRIEF, "Grief", GRIEVES),
        creature(CAPTAIN, "Captain", LEADS),
        creature(PARTING, "Parting Guest", PARTS),
        creature(PROUD, "Proud Bear", BOASTS),
        card(
            OMEN,
            face("Omen", "{U}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let seat = |at: usize| {
        let mut field = fields[at].to_vec();
        if at == active.get() as usize {
            field.push(DRIVER);
        }
        Seat::with(&field).holding(hands[at])
    };
    let mut engine = bench_at(
        revision,
        99_870,
        cards,
        std::array::from_fn::<_, N, _>(seat),
    );
    to_main(&mut engine, active);
    engine
}

/// Uses the driver, up to the first question that is no priority or to an
/// empty stack.
fn drive(engine: &mut Bench, seat: PlayerId, ability: u32) {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    activate(engine, seat, driver, ability);
    walk_until(engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. }) || e.state().zones.stack_is_empty()
    });
}

/// Puts every card of both hands except the Forests in, up to the first
/// question about an entry.
fn put_hands_in(engine: &mut Bench, seat: PlayerId) {
    drive(engine, seat, FROM_HANDS);
    while let Pending::ChooseCards {
        player,
        options,
        prompt: ChoicePrompt::PutOntoBattlefield,
        ..
    } = engine.pending().clone()
    {
        let objects = options
            .into_iter()
            .filter(|&id| {
                engine
                    .state()
                    .object(id)
                    .and_then(|o| o.card)
                    .is_some_and(|c| c.index.get() != forest())
            })
            .collect();
        engine
            .apply(player, PlayerAction::ChooseObjects { objects })
            .expect("cards of the hand");
    }
}

/// Takes the first order wherever a player may choose one for their cards.
fn in_any_order(engine: &mut Bench) {
    while let Pending::ChooseCards {
        player,
        options,
        prompt: ChoicePrompt::EntryOrder,
        ..
    } = engine.pending().clone()
    {
        engine
            .apply(
                player,
                PlayerAction::ChooseObjects {
                    objects: vec![options[0]],
                },
            )
            .expect("an order");
    }
}

fn zone(engine: &Bench, id: ObjectId) -> Zone {
    engine.state().object(id).expect("a card").zone
}

fn hand(engine: &Bench, seat: PlayerId, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Hand(seat), index)
}

/// Which creatures the copier may copy, and who is asked.
#[track_caller]
fn copy_question(engine: &Bench) -> (PlayerId, Vec<ObjectId>) {
    match engine.pending() {
        Pending::ChooseTargets {
            player,
            options,
            reason: TargetPrompt::CopyOf,
            ..
        } => (*player, options.clone()),
        other => panic!("what to copy, not {other:?}"),
    }
}

fn copy_nothing(engine: &mut Bench, seat: PlayerId) {
    engine
        .apply(
            seat,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![],
            },
        )
        .expect("no copy");
}

/// Two cards of one player: what the Minstrel says about lands does not reach
/// a land that enters with it, in either order (CR 614.12). For a land that
/// enters after it, its controller chooses which of the two effects applies
/// first (CR 616.1).
#[test]
fn a_rule_of_one_arrival_does_not_reach_the_other() {
    for revision in [5, RULES_REVISION] {
        for cards in [[MINSTREL, TAPLAND], [TAPLAND, MINSTREL]] {
            let mut engine = board(revision, me(), [&[], &[]], [&cards, &[]]);
            let land = hand(&engine, me(), TAPLAND);
            put_hands_in(&mut engine, me());
            in_any_order(&mut engine);
            settle(&mut engine, me());
            let land = engine.state().object(land).expect("the land");
            assert_eq!(land.zone, Zone::Battlefield);
            assert!(
                land.status.contains(Status::TAPPED),
                "revision {revision}, {cards:?}"
            );
        }
    }
    let mut engine = board(RULES_REVISION, me(), [&[MINSTREL], &[]], [&[TAPLAND], &[]]);
    put_hands_in(&mut engine, me());
    assert!(
        matches!(
            engine.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::EntryReplacement,
                ..
            }
        ),
        "both effects apply: {:?}",
        engine.pending()
    );
}

/// Cards of two players: each permanent sees the other enter (CR 603.6a).
#[test]
fn permanents_of_two_players_see_each_other_enter() {
    for revision in [5, RULES_REVISION] {
        let mut engine = board(revision, me(), [&[], &[]], [&[WARDEN], &[WARDEN, BEAR]]);
        let before = [me(), them()].map(|seat| life(&engine, seat));
        put_hands_in(&mut engine, me());
        settle(&mut engine, me());
        let gained = [(me(), 0), (them(), 1)].map(|(seat, at)| life(&engine, seat) - before[at]);
        assert_eq!(gained, [2, 2], "revision {revision}");
    }
}

/// A copier chooses among what is on the battlefield, not what enters with it
/// (CR 614.12), whoever puts it in.
#[test]
fn a_copier_cannot_copy_what_enters_with_it() {
    for revision in [5, RULES_REVISION] {
        for hands in [[[MIMIC], [BEAR]], [[BEAR], [MIMIC]]] {
            let mut engine = board(revision, me(), [&[], &[OLD]], [&hands[0], &hands[1]]);
            let old = the(&engine, ZoneLocation::Battlefield, OLD);
            let seat = if hands[0] == [MIMIC] { me() } else { them() };
            put_hands_in(&mut engine, me());
            assert_eq!(
                copy_question(&engine),
                (seat, vec![old]),
                "revision {revision}"
            );
        }
    }
}

/// An Aura that enters with a creature can't enchant it (CR 303.4f).
#[test]
fn an_aura_cannot_enchant_what_enters_with_it() {
    for hands in [[[VEST], [BEAR]], [[BEAR], [VEST]]] {
        let mut engine = board(RULES_REVISION, me(), [&[], &[OLD]], [&hands[0], &hands[1]]);
        let old = the(&engine, ZoneLocation::Battlefield, OLD);
        let seat = if hands[0] == [VEST] { me() } else { them() };
        let other = if seat == me() { them() } else { me() };
        let (vest, bear) = (hand(&engine, seat, VEST), hand(&engine, other, BEAR));
        put_hands_in(&mut engine, me());
        let Pending::ChooseCards {
            player,
            options,
            prompt: ChoicePrompt::NewHost { aura },
            ..
        } = engine.pending().clone()
        else {
            panic!("the Aura's host, not {:?}", engine.pending());
        };
        assert_eq!((player, options, aura), (seat, vec![old], vest));
        assert_eq!(zone(&engine, bear), Zone::Hand, "it waits for the Aura");
        engine
            .apply(seat, PlayerAction::ChooseObjects { objects: vec![old] })
            .expect("the old creature");
        settle(&mut engine, me());
        assert_eq!(zone(&engine, bear), Zone::Battlefield);
        assert_eq!(
            engine
                .state()
                .object(vest)
                .and_then(|aura| aura.attached_to),
            Some(old)
        );
    }
}

/// `COMPAT(rules_revision 6)`: below it the creature was on the battlefield
/// by the time the Aura's host was asked for.
#[test]
fn below_revision_6_an_aura_may_enchant_what_enters_with_it() {
    let mut engine = board(5, me(), [&[], &[OLD]], [&[VEST], &[BEAR]]);
    let bear = hand(&engine, them(), BEAR);
    put_hands_in(&mut engine, me());
    let Pending::ChooseCards { options, .. } = engine.pending() else {
        panic!("the Aura's host, not {:?}", engine.pending());
    };
    assert!(options.contains(&bear));
    assert_eq!(zone(&engine, bear), Zone::Battlefield);
}

/// The choices made while they enter come in turn order from the active
/// player, whichever seat that is (CR 101.4), and all of them before anything
/// enters.
#[test]
fn entry_choices_are_made_in_turn_order_before_anything_enters() {
    for active in [me(), them()] {
        let other = if active == me() { them() } else { me() };
        let mut engine = board(RULES_REVISION, active, [&[OLD], &[]], [&[MIMIC], &[MIMIC]]);
        let old = the(&engine, ZoneLocation::Battlefield, OLD);
        let copiers = [active, other].map(|seat| hand(&engine, seat, MIMIC));
        put_hands_in(&mut engine, active);
        for seat in [active, other] {
            assert_eq!(copy_question(&engine), (seat, vec![old]));
            assert!(copiers.iter().all(|&id| zone(&engine, id) == Zone::Hand));
            copy_nothing(&mut engine, seat);
        }
        settle(&mut engine, active);
        assert!(
            copiers
                .iter()
                .all(|&id| zone(&engine, id) == Zone::Battlefield)
        );
    }
}

/// A game with these cards in the first seat's graveyard.
fn with_graveyard(revision: u16, field: &[u32], cards: &[u32]) -> Bench {
    let mut engine = board(revision, me(), [field, &[]], [cards, &[]]);
    bury(&mut engine, me(), cards);
    engine
}

/// Puts these cards of a hand into its player's graveyard.
fn bury(engine: &mut Bench, seat: PlayerId, cards: &[u32]) {
    let held = engine.state().zones.list(ZoneLocation::Hand(seat)).clone();
    for id in held {
        if engine
            .state()
            .object(id)
            .and_then(|o| o.card)
            .is_some_and(|c| cards.contains(&c.index.get()))
        {
            engine
                .state
                .move_object(
                    id,
                    ZoneLocation::Graveyard(seat),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .expect("a card of the hand");
        }
    }
}

/// The life gained for each card put onto the battlefield this way.
fn counted(revision: u16, field: &[u32], cards: [u32; 2]) -> i32 {
    let mut engine = with_graveyard(revision, field, &cards);
    let before = life(&engine, me());
    drive(&mut engine, me(), COUNTED);
    in_any_order(&mut engine);
    if cards.contains(&MIMIC) {
        copy_nothing(&mut engine, me());
    }
    settle(&mut engine, me());
    life(&engine, me()) - before
}

/// "Put onto the battlefield this way" counts every card that entered, also
/// one that had to choose first.
/// `COMPAT(rules_revision 6)`: below it that one was left out where another
/// had entered before it.
#[test]
fn every_card_that_entered_is_counted() {
    assert_eq!(counted(RULES_REVISION, &[OLD], [BEAR, MIMIC]), 2);
    assert_eq!(counted(5, &[OLD], [BEAR, MIMIC]), 1);
}

/// An Aura that finds nothing to enchant stays where it is (CR 303.4g) and
/// was not put onto the battlefield this way, though a creature enters with
/// it.
#[test]
fn an_aura_that_stays_behind_is_not_counted() {
    for cards in [[VEST, BEAR], [BEAR, VEST]] {
        assert_eq!(counted(RULES_REVISION, &[], cards), 1, "{cards:?}");
    }
    assert_eq!(counted(RULES_REVISION, &[], [VEST, GRIEF]), 0);
}

/// Exiled together and returned together: the guest's last power is what it
/// was with the Captain beside it, though the Captain stands before it, and
/// the Warden sees the other two return.
#[test]
fn creatures_leave_together_and_return_together() {
    for revision in [5, RULES_REVISION] {
        let mut engine = board(
            revision,
            me(),
            [&[CAPTAIN, PARTING, WARDEN], &[]],
            [&[], &[]],
        );
        let creatures =
            [CAPTAIN, PARTING, WARDEN].map(|index| the(&engine, ZoneLocation::Battlefield, index));
        let versions = creatures.map(|id| engine.state().object(id).expect("it").version);
        let before = life(&engine, me());
        drive(&mut engine, me(), BLINK);
        settle(&mut engine, me());
        for (id, version) in creatures.into_iter().zip(versions) {
            let object = engine.state().object(id).expect("it");
            assert_eq!(object.zone, Zone::Battlefield);
            assert!(object.version > version, "a new object (CR 400.7)");
        }
        assert_eq!(life(&engine, me()) - before, 3 + 2, "revision {revision}");
    }
}

/// [`drive`] with these targets, up to the next question.
fn drive_at(engine: &mut Bench, seat: PlayerId, ability: u32, objects: Vec<ObjectId>) {
    drive(engine, seat, ability);
    assert!(
        matches!(engine.pending(), Pending::ChooseTargets { .. }),
        "the targets: {:?}",
        engine.pending()
    );
    engine
        .apply(
            seat,
            PlayerAction::ChooseTargets {
                objects,
                players: vec![],
            },
        )
        .expect("the targets");
    walk_until(engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. }) || e.state().zones.stack_is_empty()
    });
}

/// An Aura that leaves with its creature sees it leave (CR 603.10a), though
/// it stands before it, whether all leave or the two are targets. The Aura
/// enchants a creature that did not leave with it, or stays in exile.
#[test]
fn an_aura_sees_its_creature_leave_with_it() {
    for ability in [BLINK, BLINK_TWO] {
        let mut engine = board(RULES_REVISION, me(), [&[OLD], &[]], [&[GRIEF, BEAR], &[]]);
        let old = the(&engine, ZoneLocation::Battlefield, OLD);
        let (grief, bear) = (hand(&engine, me(), GRIEF), hand(&engine, me(), BEAR));
        put_hands_in(&mut engine, me());
        engine
            .apply(me(), PlayerAction::ChooseObjects { objects: vec![old] })
            .expect("the old creature");
        settle(&mut engine, me());
        let field = engine.state().zones.list(ZoneLocation::Battlefield);
        let place = |id| field.iter().position(|&other| other == id);
        assert!(place(grief) < place(bear), "the Aura stands first");
        engine
            .state
            .object_mut(grief)
            .expect("the Aura")
            .attached_to = Some(bear);
        let before = life(&engine, me());
        let home = if ability == BLINK {
            drive(&mut engine, me(), BLINK);
            Zone::Exile
        } else {
            drive_at(&mut engine, me(), BLINK_TWO, vec![grief, bear]);
            let Pending::ChooseCards { options, .. } = engine.pending() else {
                panic!("the Aura's host, not {:?}", engine.pending());
            };
            assert_eq!(options, &vec![old], "not the creature that returns with it");
            engine
                .apply(me(), PlayerAction::ChooseObjects { objects: vec![old] })
                .expect("the old creature");
            Zone::Battlefield
        };
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()) - before, 1);
        assert_eq!(zone(&engine, bear), Zone::Battlefield);
        assert_eq!(zone(&engine, grief), home);
    }
}

/// Two creatures returned by one spell each see the other enter (CR 603.6a).
#[test]
fn two_returned_targets_see_each_other_enter() {
    for (revision, ability) in [
        (5, RETURN_TWO),
        (RULES_REVISION, RETURN_TWO),
        (5, REVIVE_TWO),
        (RULES_REVISION, REVIVE_TWO),
        (5, ALTER_TWO),
        (RULES_REVISION, ALTER_TWO),
    ] {
        let mut engine = with_graveyard(revision, &[], &[WARDEN, BEAR]);
        let warden = the(&engine, ZoneLocation::Graveyard(me()), WARDEN);
        let bear = the(&engine, ZoneLocation::Graveyard(me()), BEAR);
        for targets in [vec![warden, bear], vec![bear, warden]] {
            let before = life(&engine, me());
            drive_at(&mut engine, me(), ability, targets);
            settle(&mut engine, me());
            assert_eq!(life(&engine, me()) - before, 1, "revision {revision}");
            for id in [warden, bear] {
                engine
                    .state
                    .move_object(
                        id,
                        ZoneLocation::Graveyard(me()),
                        ZonePosition::Top,
                        Cause::Effect,
                    )
                    .expect("back for the other order");
            }
            engine.refresh_offer();
        }
    }
}

/// An Aura returned with a creature by one spell can't enchant it
/// (CR 303.4f).
/// `COMPAT(rules_revision 6)`: below it the creature was there already if it
/// was the first target.
#[test]
fn a_returned_aura_cannot_enchant_the_other_target() {
    for (revision, ability, reaches) in [
        (5, RETURN_TWO, true),
        (RULES_REVISION, RETURN_TWO, false),
        (5, REVIVE_TWO, true),
        (RULES_REVISION, REVIVE_TWO, false),
        (5, ALTER_TWO, true),
        (RULES_REVISION, ALTER_TWO, false),
    ] {
        let mut engine = with_graveyard(revision, &[OLD], &[VEST, BEAR]);
        let old = the(&engine, ZoneLocation::Battlefield, OLD);
        let vest = the(&engine, ZoneLocation::Graveyard(me()), VEST);
        let bear = the(&engine, ZoneLocation::Graveyard(me()), BEAR);
        drive_at(&mut engine, me(), ability, vec![bear, vest]);
        let Pending::ChooseCards { options, .. } = engine.pending() else {
            panic!("the Aura's host, not {:?}", engine.pending());
        };
        assert!(options.contains(&old));
        assert_eq!(options.contains(&bear), reaches, "revision {revision}");
    }
}

/// "Put onto the battlefield this way" counts both cards of the plain return,
/// one that had to choose first among them, and no Aura that stayed behind.
#[test]
fn both_returned_targets_are_counted() {
    for revision in [5, RULES_REVISION] {
        for (ability, cards, entered) in [
            (COUNT_TWO, [BEAR, MIMIC], 2),
            (COUNT_TWO, [VEST, GRIEF], 0),
            (COUNT_ALTERED, [BEAR, MIMIC], 2),
            (COUNT_ALTERED, [VEST, GRIEF], 0),
        ] {
            let mut engine = with_graveyard(revision, &[], &cards);
            let targets = cards.map(|card| the(&engine, ZoneLocation::Graveyard(me()), card));
            let before = life(&engine, me());
            drive_at(&mut engine, me(), ability, targets.to_vec());
            in_any_order(&mut engine);
            if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
                copy_nothing(&mut engine, me());
            }
            settle(&mut engine, me());
            assert_eq!(
                life(&engine, me()) - before,
                entered,
                "revision {revision}: {ability} with {cards:?}"
            );
            assert_eq!(engine.state.entries.staged(), 0);
        }
    }
}

/// Both cards keep what the return says of them (CR 611.2e), the one that had
/// to choose first too, and a card that could not enter keeps nothing.
#[test]
fn both_returned_targets_are_altered() {
    for revision in [5, RULES_REVISION] {
        for (cards, asks) in [([BEAR, CAPTAIN], false), ([BEAR, MIMIC], true)] {
            let mut engine = with_graveyard(revision, &[OLD], &cards);
            let targets = cards.map(|card| the(&engine, ZoneLocation::Graveyard(me()), card));
            drive_at(&mut engine, me(), ALTER_TWO, targets.to_vec());
            in_any_order(&mut engine);
            assert_eq!(
                matches!(engine.pending(), Pending::ChooseTargets { .. }),
                asks,
                "revision {revision}: {:?}",
                engine.pending()
            );
            if asks {
                copy_nothing(&mut engine, me());
            }
            settle(&mut engine, me());
            for id in targets {
                let object = engine.state().object(id).expect("a card");
                assert_eq!(object.zone, Zone::Battlefield, "revision {revision}");
                assert!(object.status.contains(Status::TAPPED), "{cards:?}");
                let keywords = object.characteristics().keywords;
                assert!(keywords.contains(KeywordSet::FLYING), "{cards:?}");
                assert_eq!(object.counters.get(CounterKind::P1P1), 1);
            }
        }
    }
    // Neither Aura finds a creature that was there before.
    let mut engine = with_graveyard(RULES_REVISION, &[], &[VEST, GRIEF]);
    let auras = [VEST, GRIEF].map(|card| the(&engine, ZoneLocation::Graveyard(me()), card));
    drive_at(&mut engine, me(), ALTER_TWO, auras.to_vec());
    settle(&mut engine, me());
    for id in auras {
        let left = engine.state().object(id).expect("a card");
        assert_eq!(left.zone, Zone::Graveyard);
        assert!(!left.status.contains(Status::TAPPED));
    }
    assert_eq!(engine.state.entries.staged(), 0);
}

/// An Aura that can't enter beside the creature it returned with stays in the
/// graveyard. What the return said of it is over: when it returns later, it
/// comes untapped, without the counter and without flying.
#[test]
fn an_aura_that_stayed_behind_returns_without_what_it_was_to_have() {
    let mut engine = with_graveyard(RULES_REVISION, &[], &[BEAR, VEST]);
    let [bear, vest] = [BEAR, VEST].map(|card| the(&engine, ZoneLocation::Graveyard(me()), card));
    drive_at(&mut engine, me(), ALTER_TWO, vec![bear, vest]);
    settle(&mut engine, me());
    assert_eq!(
        [bear, vest].map(|id| zone(&engine, id)),
        [Zone::Battlefield, Zone::Graveyard]
    );
    drive_at(&mut engine, me(), REVIVE_TWO, vec![vest]);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![bear],
            },
        )
        .expect("its host");
    settle(&mut engine, me());
    let state_of = |id| {
        let object = engine.state().object(id).expect("a card");
        assert_eq!(object.zone, Zone::Battlefield);
        let keywords = object.characteristics().keywords;
        (
            object.status.contains(Status::TAPPED),
            object.counters.get(CounterKind::P1P1),
            keywords.contains(KeywordSet::FLYING),
        )
    };
    assert_eq!(
        [bear, vest].map(state_of),
        [(true, 1, true), (false, 0, false)]
    );
}

/// An Aura waits for its host beside a creature when its player leaves. The
/// next Aura, of another player, is asked about on its own and enters: the
/// place the first one had in its event is forgotten.
#[test]
fn an_aura_enters_after_one_whose_player_left_while_asked() {
    for revision in [5, RULES_REVISION] {
        let mut engine = board(
            revision,
            me(),
            [&[OLD], &[DRIVER, CAPTAIN], &[]],
            [&[BEAR, VEST], &[GRIEF], &[]],
        );
        bury(&mut engine, me(), &[BEAR, VEST]);
        bury(&mut engine, them(), &[GRIEF]);
        let driver = objects(&engine, ZoneLocation::Battlefield, DRIVER)
            .into_iter()
            .find(|&id| engine.state().object(id).is_some_and(|o| o.owner == me()))
            .expect("the first player's driver");
        activate(&mut engine, me(), driver, REPLENISH);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        assert!(engine.state.entries.choosing_aura_host().is_some());
        engine
            .apply(me(), PlayerAction::Concede)
            .expect("a player may leave");
        to_main(&mut engine, them());
        let grief = the(&engine, ZoneLocation::Graveyard(them()), GRIEF);
        let captain = the(&engine, ZoneLocation::Battlefield, CAPTAIN);
        drive_at(&mut engine, them(), REVIVE_TWO, vec![grief]);
        assert!(engine.state.entries.choosing_aura_host().is_some());
        engine
            .apply(
                them(),
                PlayerAction::ChooseObjects {
                    objects: vec![captain],
                },
            )
            .expect("its host");
        settle(&mut engine, them());
        let grief = engine.state().object(grief).expect("the Aura");
        assert_eq!(grief.zone, Zone::Battlefield, "revision {revision}");
        assert_eq!(grief.attached_to, Some(captain));
    }
}

/// A card that can't enter waits for nobody: it stays, and nothing of the
/// event is left for a later move.
#[test]
fn a_card_that_cannot_enter_leaves_the_event() {
    for (cards, enter) in [([OMEN, BEAR], 1), ([OMEN, OMEN], 0)] {
        let mut engine = with_graveyard(RULES_REVISION, &[], &cards);
        let targets = engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(me()))
            .clone();
        let field = engine.state().zones.list(ZoneLocation::Battlefield).len();
        drive_at(&mut engine, me(), RETURN_TWO, targets);
        assert_eq!(engine.state.entries.staged(), 0, "{cards:?}");
        settle(&mut engine, me());
        assert_eq!(
            engine.state().zones.list(ZoneLocation::Battlefield).len() - field,
            enter,
            "{cards:?}"
        );
    }
}

fn asks_for_the_order(engine: &Bench) -> bool {
    matches!(
        engine.pending(),
        Pending::ChooseCards {
            prompt: ChoicePrompt::EntryOrder,
            ..
        }
    )
}

/// The order of entry is asked where it can matter and nowhere else: two
/// arrivals have something to settle, or timestamps decide between the static
/// abilities of two. An Aura that chooses its host counts beside a card that
/// wants a sacrifice, and a copier beside any static ability of layers 1 to 7.
/// "Enters tapped" settles nothing, and two effects that only add can be
/// exchanged.
/// `COMPAT(rules_revision 6)`: below it one arrival with a choice was enough,
/// and two static abilities alone never were.
#[test]
fn the_order_of_entry_is_asked_wherever_it_can_matter() {
    let cases: [(&[u32], bool, bool); 13] = [
        (&[MIMIC, BEAR], false, true),
        (&[TAPLAND, CAPTAIN], false, true),
        (&[TAPLAND, TAPLAND], false, true),
        (&[MIMIC, TAPLAND], false, true),
        (&[MIMIC, CAPTAIN], true, true),
        (&[MIMIC, MINSTREL], false, true),
        (&[VEST, DEVOURER], true, true),
        (&[SHRINK, SWELL, TAPLAND], true, true),
        (&[SHRINK, SWELL], true, false),
        (&[SHRINK, CAPTAIN], false, false),
        (&[CAPTAIN, CAPTAIN], false, false),
        (&[PROUD, SWELL], true, false),
        (&[PROUD, PROUD], false, false),
    ];
    let mut wrong = Vec::new();
    for (cards, asked, before) in cases {
        for (revision, asked) in [(RULES_REVISION, asked), (5, before)] {
            let mut engine = with_graveyard(revision, &[OLD], cards);
            drive(&mut engine, me(), REPLENISH);
            if asks_for_the_order(&engine) != asked {
                wrong.push((revision, cards, engine.pending().clone()));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The answer is the order of the timestamps (CR 613.7m): the static ability
/// that enters last decides. The two need nothing else beside them.
#[test]
fn the_chosen_order_decides_between_two_static_abilities() {
    let boards: [&[u32]; 2] = [&[SHRINK, SWELL], &[SHRINK, SWELL, TAPLAND]];
    for (cards, (first, power)) in boards
        .into_iter()
        .flat_map(|cards| [(SHRINK, 7), (SWELL, 1)].map(|case| (cards, case)))
    {
        let mut engine = with_graveyard(RULES_REVISION, &[OLD], cards);
        let old = the(&engine, ZoneLocation::Battlefield, OLD);
        let first = the(&engine, ZoneLocation::Graveyard(me()), first);
        drive(&mut engine, me(), REPLENISH);
        assert!(asks_for_the_order(&engine));
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![first],
                },
            )
            .expect("an order");
        in_any_order(&mut engine);
        settle(&mut engine, me());
        let old = engine.state().object(old).expect("it");
        assert_eq!(old.characteristics().power, Some(power));
    }
}
