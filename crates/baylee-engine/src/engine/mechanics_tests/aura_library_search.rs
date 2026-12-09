//! A card taken from another library tries to enter before that library shuffles.

use super::*;
use crate::choice::ChoicePrompt;
use crate::event::{Cause, GameEvent};
use crate::object::ObjectKind;
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::{Filter, Find, Modifier, PlayerRel, TargetSpec, spell, static_ability};
use baylee_core::generated::subtypes::enchantment::AURA;

const SEARCHER: u32 = 98_360;
const AURA_CARD: u32 = 98_361;
const CREATURE: u32 = 98_362;
const OTHER_CREATURE: u32 = 98_363;
const ENTRY_REPLACER: u32 = 98_364;

const TARGET: TargetSpec = TargetSpec::Object(&Filter::ENCHANTMENT);
static SEARCH: &[AbilityDef] = &[free(
    &[Effect::RememberTargetsThen {
        then: &[Effect::SearchLibraryOf {
            library: PlayerRel::ControllerOfTarget,
            owner_searches: false,
            filter: &Filter::SharesNameWithRemembered,
            mana_value: None,
            finds: &[Find::BATTLEFIELD],
            optional: false,
        }],
    }],
    Some(TargetReq::one(TARGET)),
)];
static ENCHANT_CREATURE: &[AbilityDef] = &[spell!(
    &[Effect::AttachSelf {
        target: TargetSpec::Object(&Filter::CREATURE),
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];
static ENCHANT_YOUR_CREATURE: &[AbilityDef] = &[spell!(
    &[Effect::AttachSelf {
        target: TargetSpec::Object(&Filter::YOUR_CREATURE),
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
)];
static CLAIM_INCOMING_AURA: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::EnterUnderYourControl(&Filter::HasSubtype(AURA))
)];

/// The searcher, the Aura (enchanting as `enchant` says), its hexproof host,
/// another creature and the engine that claims an entering Aura.
fn pool(enchant: &'static [AbilityDef]) -> Vec<&'static CardDef> {
    vec![
        card(
            SEARCHER,
            face("Echo Engine", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            SEARCH,
        ),
        card(
            AURA_CARD,
            FaceDef {
                subtypes: &[AURA],
                ..face("Glass Mesh", "{U}", TypeSet::ENCHANTMENT)
            },
            KeywordSet::EMPTY,
            enchant,
        ),
        card(
            CREATURE,
            creature_face("Elusive Stalker", "{2}", 2, 2),
            KeywordSet::HEXPROOF,
            &[],
        ),
        card(
            OTHER_CREATURE,
            creature_face("Accomplished Weaver", "{2}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            ENTRY_REPLACER,
            face("Claiming Engine", "{3}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            CLAIM_INCOMING_AURA,
        ),
    ]
}

fn setup(enchant: &'static [AbilityDef], redirect: bool) -> (Bench, ObjectId, ObjectId) {
    let mut engine = bench_now(
        18_360,
        pool(enchant),
        [
            Seat::with(&[SEARCHER]),
            Seat::with(&[CREATURE]).holding(&[AURA_CARD, AURA_CARD]),
            if redirect {
                Seat::with(&[OTHER_CREATURE, ENTRY_REPLACER])
            } else {
                Seat::with(&[])
            },
        ],
    );
    to_main(&mut engine, me());
    let host = the(&engine, ZoneLocation::Battlefield, CREATURE);
    let copies = objects(&engine, ZoneLocation::Hand(them()), AURA_CARD);
    let on_board = copies[0];
    let in_library = copies[1];
    engine.state.object_mut(on_board).unwrap().kind = ObjectKind::Permanent;
    engine.state.attach(on_board, host);
    engine
        .state
        .move_object(
            on_board,
            ZoneLocation::Battlefield,
            ZonePosition::Top,
            Cause::Setup,
        )
        .unwrap();
    engine
        .state
        .move_object(
            in_library,
            ZoneLocation::Library(them()),
            ZonePosition::Top,
            Cause::Setup,
        )
        .unwrap();
    engine.pending = Pending::Priority {
        player: me(),
        legal: Box::new(engine.compute_legal(me())),
    };
    let source = the(&engine, ZoneLocation::Battlefield, SEARCHER);
    activate(&mut engine, me(), source, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![on_board],
                players: vec![],
            },
        )
        .unwrap();
    for seat in [me(), them(), PlayerId::new(2)] {
        engine.apply(seat, PlayerAction::PassPriority).unwrap();
    }
    let Pending::ChooseCards {
        player,
        options,
        min: 0,
        max: 1,
        ..
    } = engine.pending()
    else {
        panic!("expected a private search, got {:?}", engine.pending());
    };
    assert_eq!((*player, options.as_slice()), (me(), &[in_library][..]));
    (engine, in_library, host)
}

fn find(engine: &mut Bench, object: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![object],
            },
        )
        .unwrap();
}

#[derive(Debug, PartialEq, Eq)]
enum FindEvent {
    Entered,
    Shuffled(PlayerId),
}

fn move_and_shuffle_events(engine: &Bench, object: ObjectId, since: u64) -> Vec<FindEvent> {
    engine
        .journal()
        .entries()
        .iter()
        .filter(|entry| entry.seq > since)
        .filter_map(|entry| match entry.event {
            GameEvent::Shuffled { player, .. } => Some(FindEvent::Shuffled(player)),
            GameEvent::ZoneChanged {
                object: moved,
                from: Zone::Library,
                to: Zone::Battlefield,
                ..
            } if moved == object => Some(FindEvent::Entered),
            _ => None,
        })
        .collect()
}

#[test]
fn foreign_aura_search_waits_for_host_before_entering_and_shuffling() {
    let (mut engine, aura, host) = setup(ENCHANT_CREATURE, false);
    let since = engine.journal().last_seq();
    let contents = engine
        .state()
        .zones
        .list(ZoneLocation::Library(them()))
        .clone();
    find(&mut engine, aura);

    let Pending::ChooseCards {
        player,
        options,
        min: 1,
        max: 1,
        prompt: ChoicePrompt::NewHost { aura: entering },
        ..
    } = engine.pending()
    else {
        panic!("expected the Aura host choice, got {:?}", engine.pending());
    };
    assert_eq!(
        (*player, *entering, options.as_slice()),
        (me(), aura, &[host][..])
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(them())),
        &contents
    );
    assert_eq!(engine.inspected_cards(), &[aura]);
    assert!(engine.information_pending_for(them()).is_none());
    assert!(engine.information_pending_for(PlayerId::new(2)).is_none());
    assert!(move_and_shuffle_events(&engine, aura, since).is_empty());

    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![host],
            },
        )
        .unwrap();
    settle(&mut engine, me());
    let object = engine.state().object(aura).unwrap();
    assert_eq!(
        (object.owner, object.controller, object.attached_to),
        (them(), me(), Some(host))
    );
    assert_eq!(
        move_and_shuffle_events(&engine, aura, since),
        [FindEvent::Entered, FindEvent::Shuffled(them())]
    );
    assert!(engine.inspected_cards().is_empty());
}

#[test]
fn foreign_aura_search_refusal_preserves_the_card_then_shuffles_once() {
    let (mut engine, aura, _) = setup(ENCHANT_YOUR_CREATURE, false);
    let since = engine.journal().last_seq();
    let version = engine.state().object(aura).unwrap().version;
    find(&mut engine, aura);
    settle(&mut engine, me());

    let card = engine.state().object(aura).unwrap();
    assert_eq!(
        (card.zone, card.version, card.kind),
        (Zone::Library, version, ObjectKind::Card)
    );
    assert_eq!(
        (card.owner, card.controller, card.base_controller),
        (them(), them(), them())
    );
    assert_eq!(
        move_and_shuffle_events(&engine, aura, since),
        [FindEvent::Shuffled(them())]
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(them()))
            .contains(&aura)
    );
    assert!(engine.inspected_cards().is_empty());
}

#[test]
fn foreign_aura_search_uses_the_replaced_controller_without_sharing_inspection() {
    let (mut engine, aura, _) = setup(ENCHANT_YOUR_CREATURE, true);
    let since = engine.journal().last_seq();
    let controller = PlayerId::new(2);
    let host = the(&engine, ZoneLocation::Battlefield, OTHER_CREATURE);
    find(&mut engine, aura);

    let Pending::ChooseCards {
        player,
        options,
        prompt: ChoicePrompt::NewHost { aura: entering },
        ..
    } = engine.pending()
    else {
        panic!(
            "expected the new controller's host choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(
        (*player, *entering, options.as_slice()),
        (controller, aura, &[host][..])
    );
    assert!(engine.inspected_cards().is_empty());
    assert!(engine.information_pending_for(me()).is_none());
    assert!(move_and_shuffle_events(&engine, aura, since).is_empty());

    engine
        .apply(
            controller,
            PlayerAction::ChooseObjects {
                objects: vec![host],
            },
        )
        .unwrap();
    settle(&mut engine, me());
    let object = engine.state().object(aura).unwrap();
    assert_eq!(
        (object.owner, object.controller, object.attached_to),
        (them(), controller, Some(host))
    );
    assert_eq!(
        move_and_shuffle_events(&engine, aura, since),
        [FindEvent::Entered, FindEvent::Shuffled(them())]
    );
}
