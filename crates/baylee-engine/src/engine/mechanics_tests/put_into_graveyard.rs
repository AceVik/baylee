//! "Is put into a graveyard from anywhere" (`Trigger::PutIntoGraveyard`),
//! once for each card, against made-up cards. No leaves-the-battlefield
//! ability even when the card comes from there (CR 603.6c): the card is read
//! in the graveyard, and what exists right after the event is asked
//! (CR 603.10).

use super::*;
use crate::event::Cause;
use baylee_cards_dsl::{
    Amount, CopyMod, Filter, Modifier, PlayerRel, TargetSlot, TargetSpec, TokenDef, Trigger,
    TriggerZone, ZoneRef, spell, static_ability, triggered,
};

const RIVALS_WATCHER: u32 = 99_700;
const DYING_WATCHER: u32 = 99_701;
const DRIVER: u32 = 99_702;
const BEAR: u32 = 99_703;
const WATCHER: u32 = 99_704;
const AVATAR: u32 = 99_705;
const LANDS_FROM_THE_GRAVE: u32 = 99_706;
const HUMBLE: u32 = 99_707;
const SPARK: u32 = 99_708;
const LIBRARY_WATCHER: u32 = 99_709;
const CREATURE_WATCHER: u32 = 99_710;
const LIVING_LANDS: u32 = 99_711;
const MASTERMIND: u32 = 99_712;

static SOLDIER: TokenDef = TokenDef {
    name: "Soldier",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};

static RIVALS_CARD: Filter = Filter::OwnedBy(PlayerRel::EachOpponent);
static RIVALS_WATCH: &[AbilityDef] = &[triggered!(
    Trigger::PutIntoGraveyard {
        origin: None,
        filter: &RIVALS_CARD
    },
    &[Effect::gain_life(1)]
)];
static WATCH: &[AbilityDef] = &[triggered!(
    Trigger::PutIntoGraveyard {
        origin: None,
        filter: &Filter::Any
    },
    &[Effect::gain_life(1)]
)];
static LIBRARY_WATCH: &[AbilityDef] = &[triggered!(
    Trigger::PutIntoGraveyard {
        origin: Some(ZoneRef::Library),
        filter: &Filter::OwnedByYou
    },
    &[Effect::gain_life(1)]
)];
static CREATURE_WATCH: &[AbilityDef] = &[triggered!(
    Trigger::PutIntoGraveyard {
        origin: None,
        filter: &Filter::CREATURE
    },
    &[Effect::gain_life(1)]
)];
static RIVALS_CREATURE: Filter = Filter::And(&[Filter::CREATURE, RIVALS_CARD]);
static COPIES: &[AbilityDef] = &[triggered!(
    Trigger::PutIntoGraveyard {
        origin: None,
        filter: &RIVALS_CREATURE
    },
    &[Effect::BecomeCopy {
        subject: TargetSlot::This,
        subject_filter: None,
        original: TargetSpec::EventObject,
        original_is_second_target: false,
        until_eot: false,
        mods: &[CopyMod::KeepResolvingAbility],
    }]
)];
static LANDS_LIVE: &[AbilityDef] = &[
    static_ability!(Filter::LAND, Modifier::AddType(TypeSet::CREATURE)),
    static_ability!(Filter::LAND, Modifier::SetPT(1, 1)),
];
static SELF_SHUFFLE: &[AbilityDef] = &[
    triggered!(
        Trigger::PutIntoGraveyard {
            origin: None,
            filter: &Filter::This
        },
        &[Effect::ShuffleGraveyardMatchingIntoLibrary {
            who: PlayerRel::OwnerOfSource,
            filter: &Filter::Any
        }],
        zone = TriggerZone::Graveyard
    ),
    free(&[Effect::CreateTokenCopyOfSource { mods: &[] }], None),
];
static LANDS_WATCH: &[AbilityDef] = &[triggered!(
    Trigger::PutIntoGraveyard {
        origin: None,
        filter: &Filter::LAND
    },
    &[Effect::gain_life(1)],
    zone = TriggerZone::Graveyard
)];
static SPARKING: &[AbilityDef] = &[spell!(&[Effect::gain_life(2)])];
static HUMBLING: &[AbilityDef] = &[static_ability!(
    Filter::CREATURE,
    Modifier::LoseAllAbilities
)];

/// What the driver's abilities do, by index.
const RIVALS_MILL_THREE: u32 = 0;
const WRATH: u32 = 1;
const MILL_ONE: u32 = 2;
const MILL_TWO: u32 = 3;
const MAKE_SOLDIER: u32 = 4;
const DISCARD_HAND: u32 = 5;
const MILL_THEN_DISCARD: u32 = 6;
const MILL_THEN_RETURN_LANDS: u32 = 7;
const SHRINK: u32 = 8;
static MILL_YOURSELF: Effect = Effect::Mill {
    amount: Amount::Fixed(1),
    target: PlayerRel::You,
};
static DRIVE: &[AbilityDef] = &[
    free(
        &[Effect::Mill {
            amount: Amount::Fixed(3),
            target: PlayerRel::EachOpponent,
        }],
        None,
    ),
    free(
        &[Effect::DestroyAll {
            filter: &Filter::CREATURE,
            no_regen: false,
        }],
        None,
    ),
    free(&[MILL_YOURSELF], None),
    free(
        &[Effect::Mill {
            amount: Amount::Fixed(2),
            target: PlayerRel::You,
        }],
        None,
    ),
    free(&[Effect::CreateToken { token: &SOLDIER }], None),
    free(
        &[Effect::DiscardHand {
            who: PlayerRel::You,
        }],
        None,
    ),
    free(
        &[
            MILL_YOURSELF,
            Effect::DiscardHand {
                who: PlayerRel::You,
            },
        ],
        None,
    ),
    free(
        &[
            MILL_YOURSELF,
            Effect::YourGraveyardToBattlefield {
                filter: &Filter::LAND,
                tapped: false,
            },
        ],
        None,
    ),
    free(
        &[Effect::CreateContinuousEffect {
            layer: baylee_cards_dsl::Layer::PtModify,
            filter: &Filter::CREATURE,
            modifier: Modifier::ModifyPT(-7, -7),
            duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
        }],
        None,
    ),
];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(
            RIVALS_WATCHER,
            face("Rivals' Watcher", "{0}", TypeSet::ENCHANTMENT),
            RIVALS_WATCH,
        ),
        plain(
            DYING_WATCHER,
            creature_face("Dying Watcher", "{0}", 2, 2),
            WATCH,
        ),
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        plain(WATCHER, face("Watcher", "{0}", TypeSet::ENCHANTMENT), WATCH),
        plain(AVATAR, creature_face("Avatar", "{0}", 7, 7), SELF_SHUFFLE),
        plain(
            LANDS_FROM_THE_GRAVE,
            creature_face("Lands from the Grave", "{0}", 1, 1),
            LANDS_WATCH,
        ),
        plain(
            HUMBLE,
            face("Humble", "{0}", TypeSet::ENCHANTMENT),
            HUMBLING,
        ),
        plain(SPARK, face("Spark", "{0}", TypeSet::INSTANT), SPARKING),
        plain(
            LIBRARY_WATCHER,
            face("Library Watcher", "{0}", TypeSet::ENCHANTMENT),
            LIBRARY_WATCH,
        ),
        plain(
            CREATURE_WATCHER,
            face("Creature Watcher", "{0}", TypeSet::ENCHANTMENT),
            CREATURE_WATCH,
        ),
        plain(
            LIVING_LANDS,
            face("Living Lands", "{0}", TypeSet::ENCHANTMENT),
            LANDS_LIVE,
        ),
        plain(MASTERMIND, creature_face("Mastermind", "{0}", 3, 3), COPIES),
    ]
}

/// A board of seat one's, and what it holds; the other seat has a Bear.
fn board(seed: u64, battlefield: &[u32], hand: &[u32]) -> Bench {
    let mut engine = bench(
        seed,
        cards(),
        [Seat::with(battlefield).holding(hand), Seat::with(&[BEAR])],
    );
    to_main(&mut engine, me());
    engine
}

fn mine(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn drive(engine: &mut Bench, index: u32) {
    let driver = mine(engine, DRIVER);
    activate(engine, me(), driver, index);
    settle(engine, me());
}

/// Puts one of seat one's cards on top of their library.
fn on_top(engine: &mut Bench, card: ObjectId) -> ObjectId {
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(
            card,
            ZoneLocation::Library(me()),
            ZonePosition::Top,
            Cause::DevCommand,
        )
        .expect("to the top")
}

/// CR 603.2c: three cards milled at once are three triggers, and whose
/// graveyard they went to says the filter (CR 400.3).
#[test]
fn each_card_milled_triggers_once() {
    let mut engine = board(701, &[RIVALS_WATCHER, WATCHER, DRIVER], &[]);
    let (rivals, any) = (mine(&engine, RIVALS_WATCHER), mine(&engine, WATCHER));
    let before = life(&engine, me());
    drive(&mut engine, RIVALS_MILL_THREE);
    assert_eq!(
        (triggered(&engine, rivals), triggered(&engine, any)),
        (3, 3),
        "one trigger for each card"
    );
    assert_eq!(life(&engine, me()), before + 6);
    drive(&mut engine, MILL_ONE);
    assert_eq!(
        (triggered(&engine, rivals), triggered(&engine, any)),
        (3, 4),
        "seat one's own graveyard is no opponent's"
    );
}

/// CR 603.6c, last sentence: never a leaves-the-battlefield ability, so a
/// watcher destroyed together with the card does not see it, nor itself; one
/// that stays sees every card.
#[test]
fn a_watcher_destroyed_with_the_card_does_not_see_it() {
    let mut engine = board(702, &[WATCHER, DYING_WATCHER, DRIVER], &[]);
    let (stays, dies) = (mine(&engine, WATCHER), mine(&engine, DYING_WATCHER));
    drive(&mut engine, WRATH);
    assert_eq!(triggered(&engine, stays), 2, "the Bear and the creature");
    assert_eq!(triggered(&engine, dies), 0, "no looking back");
}

/// A token put into a graveyard is not a card.
#[test]
fn a_token_is_not_a_card() {
    let mut engine = board(703, &[WATCHER, DRIVER], &[]);
    let watcher = mine(&engine, WATCHER);
    drive(&mut engine, MAKE_SOLDIER);
    drive(&mut engine, WRATH);
    assert_eq!(triggered(&engine, watcher), 1, "the Bear, not the Soldier");
}

/// From the stack (an instant that resolved) and from the hand (a discard).
#[test]
fn from_the_stack_and_from_the_hand() {
    let mut engine = board(704, &[WATCHER, LIBRARY_WATCHER, DRIVER], &[SPARK, BEAR]);
    let (any, library) = (mine(&engine, WATCHER), mine(&engine, LIBRARY_WATCHER));
    let spark = the(&engine, ZoneLocation::Hand(me()), SPARK);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spark })
        .expect("the instant is cast");
    settle(&mut engine, me());
    assert_eq!(triggered(&engine, any), 1, "the instant that resolved");
    let held = engine.state().zones.list(ZoneLocation::Hand(me())).len();
    drive(&mut engine, DISCARD_HAND);
    assert_eq!(triggered(&engine, any), 1 + held, "each card discarded");
    assert_eq!(triggered(&engine, library), 0, "none came from the library");
}

/// `origin: Some(Library)`: a milled card and nothing else.
#[test]
fn from_the_library_alone() {
    let mut engine = board(705, &[LIBRARY_WATCHER, BEAR, DRIVER], &[]);
    let library = mine(&engine, LIBRARY_WATCHER);
    drive(&mut engine, WRATH);
    assert_eq!(triggered(&engine, library), 0, "the Bear died");
    drive(&mut engine, MILL_TWO);
    assert_eq!(triggered(&engine, library), 2);
    drive(&mut engine, RIVALS_MILL_THREE);
    assert_eq!(triggered(&engine, library), 2, "not the owner's");
}

/// The card's own trigger works in the graveyard it lands in (CR 113.6k):
/// once from the battlefield, and from the library.
#[test]
fn the_card_itself_triggers_in_its_graveyard() {
    let mut engine = board(706, &[AVATAR, DRIVER], &[]);
    let avatar = mine(&engine, AVATAR);
    let library = ZoneLocation::Library(me());
    drive(&mut engine, WRATH);
    assert_eq!(triggered(&engine, avatar), 1, "died");
    let shuffled = the(&engine, library, AVATAR);
    on_top(&mut engine, shuffled);
    drive(&mut engine, MILL_ONE);
    assert_eq!(triggered(&engine, avatar), 2, "milled");
    assert_eq!(objects(&engine, library, AVATAR).len(), 1);
}

/// No looking back (CR 603.6c): a creature that had lost its abilities on
/// the battlefield has them in the graveyard and triggers.
#[test]
fn abilities_lost_on_the_battlefield_are_back_in_the_graveyard() {
    let mut engine = board(707, &[AVATAR, HUMBLE, DRIVER], &[]);
    let avatar = mine(&engine, AVATAR);
    assert!(
        engine
            .state()
            .object(avatar)
            .is_some_and(|o| o.characteristics().abilities_lost.is_some()),
        "it has lost its abilities"
    );
    drive(&mut engine, WRATH);
    assert_eq!(triggered(&engine, avatar), 1);
    assert_eq!(
        objects(&engine, ZoneLocation::Library(me()), AVATAR).len(),
        1
    );
}

/// A token that is a copy of the card has the ability, is in the graveyard
/// and triggers before it ceases to exist (CR 111.7): destroyed, it is there
/// when that is asked, and killed by a state-based action it has ceased to
/// exist by then. A watcher of cards sees the other seat's Bear and not the
/// token.
#[test]
fn a_token_copy_triggers_its_own_ability() {
    for (seed, way) in [(708, WRATH), (713, SHRINK)] {
        let mut engine = board(seed, &[AVATAR, WATCHER, DRIVER], &[]);
        let (avatar, watcher) = (mine(&engine, AVATAR), mine(&engine, WATCHER));
        activate(&mut engine, me(), avatar, 1);
        settle(&mut engine, me());
        let token = engine
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .find(|id| engine.state().object(*id).is_some_and(|o| !o.is_card()))
            .expect("the copy");
        // The original goes, so the one Avatar that dies is the token.
        engine
            .dev_state_mut(me())
            .expect("dev commands")
            .move_object(
                avatar,
                ZoneLocation::Hand(me()),
                ZonePosition::Top,
                Cause::DevCommand,
            )
            .expect("back to hand");
        drive(&mut engine, way);
        assert_eq!(triggered(&engine, token), 1, "driven by {way}");
        assert_eq!(triggered(&engine, watcher), 1, "driven by {way}");
    }
}

/// CR 603.10: a card with a trigger that works in the graveyard, milled
/// together with a land, exists there right after the event and sees the
/// land, whichever of the two the journal has first.
#[test]
fn a_watcher_in_the_graveyard_sees_what_was_milled_with_it() {
    for watcher_first in [true, false] {
        let mut engine = board(709, &[DRIVER], &[LANDS_FROM_THE_GRAVE]);
        let library = ZoneLocation::Library(me());
        let land = *engine.state().zones.list(library).last().expect("a card");
        let held = the(&engine, ZoneLocation::Hand(me()), LANDS_FROM_THE_GRAVE);
        let watcher = on_top(&mut engine, held);
        if !watcher_first {
            on_top(&mut engine, land);
        }
        drive(&mut engine, MILL_TWO);
        the(&engine, ZoneLocation::Graveyard(me()), LANDS_FROM_THE_GRAVE);
        assert_eq!(
            triggered(&engine, watcher),
            1,
            "watcher milled first: {watcher_first}"
        );
        drive(&mut engine, MILL_ONE);
        assert_eq!(triggered(&engine, watcher), 2, "and what comes later");
    }
}

/// A land milled by an earlier instruction of the same effect is an earlier
/// event: the watcher discarded after it was not in the graveyard then.
#[test]
fn a_watcher_in_the_graveyard_does_not_see_the_instruction_before() {
    let mut engine = board(710, &[DRIVER], &[LANDS_FROM_THE_GRAVE]);
    // Nothing but the watcher in hand, so no land is discarded with it.
    let held: Vec<_> = engine.state().zones.list(ZoneLocation::Hand(me())).clone();
    let watcher = the(&engine, ZoneLocation::Hand(me()), LANDS_FROM_THE_GRAVE);
    for card in held.into_iter().filter(|card| *card != watcher) {
        on_top(&mut engine, card);
    }
    drive(&mut engine, MILL_THEN_DISCARD);
    the(&engine, ZoneLocation::Graveyard(me()), LANDS_FROM_THE_GRAVE);
    assert_eq!(triggered(&engine, watcher), 0);
}

/// The card is read as it is in the graveyard, whatever the same effect does
/// with it next: a land card milled and put onto the battlefield, where lands
/// are creatures, was no creature card.
#[test]
fn a_card_is_read_where_it_was_put() {
    let mut engine = board(711, &[WATCHER, CREATURE_WATCHER, LIVING_LANDS, DRIVER], &[]);
    let (any, creatures) = (mine(&engine, WATCHER), mine(&engine, CREATURE_WATCHER));
    drive(&mut engine, MILL_THEN_RETURN_LANDS);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(me()))
            .is_empty(),
        "it is on the battlefield"
    );
    assert_eq!(
        (triggered(&engine, any), triggered(&engine, creatures)),
        (1, 0)
    );
}

/// The card in the graveyard is what "that card" means: a copy of a milled
/// creature card has its printed values, and none of a land milled with it.
#[test]
fn a_card_put_there_is_copied_as_printed() {
    let mut engine = board(714, &[MASTERMIND, DRIVER], &[]);
    let mastermind = mine(&engine, MASTERMIND);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(
            bear,
            ZoneLocation::Library(them()),
            ZonePosition::Top,
            Cause::DevCommand,
        )
        .expect("on top of the library");
    drive(&mut engine, RIVALS_MILL_THREE);
    assert_eq!(triggered(&engine, mastermind), 1, "one creature card");
    let copy = engine.state().object(mastermind).expect("still there");
    let copied = copy.characteristics();
    assert_eq!(engine.state().names.get(copied.name), "Bear");
    assert_eq!((copied.power, copied.toughness), (Some(2), Some(2)));
}
