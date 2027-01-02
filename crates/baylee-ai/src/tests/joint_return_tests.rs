//! Goblin Welder's pair of targets, Carpet of Flowers' opponent and Braided
//! Net's lock.

use super::*;
use baylee_cards_dsl::AbilityDef;
use baylee_engine::choice::TargetPrompt;
use baylee_engine::engine::DecisionContext;
use baylee_view::Phase;

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

fn card(id: u32, owner: PlayerId, name: &str) -> PublicObject {
    let index = baylee_cards::decks::by_name(name).expect("a card of the pool");
    let face = &baylee_cards::by_index(index).expect("its rules").faces[0];
    let mut object = carded(permanent(obj(id), owner, 0), name, face.types);
    object.power = face.power;
    object.toughness = face.toughness;
    object.mana_value = face.mana_cost.cmc();
    object.subtypes = baylee_core::types::SubtypeSet::from_slice(face.subtypes);
    object
}

/// The Welder untapped in this seat's second main phase, with the permanents
/// and the graveyard cards given.
fn workshop(permanents: Vec<PublicObject>, cards: Vec<PublicObject>) -> PlayerView {
    let mut board = vec![card(1, ME, "Goblin Welder")];
    board.extend(permanents);
    let mut v = view(0, &[20, 20], board);
    v.phase = Phase::SecondMain;
    for card in cards {
        v.graveyards[usize::from(card.owner.get())].push(card);
    }
    v
}

fn welds(v: &PlayerView) -> bool {
    match agent().act(v, &offering(vec![(obj(1), 0)])) {
        PlayerAction::ActivateAbility { .. } => true,
        PlayerAction::PassPriority => false,
        other => panic!("{other:?}"),
    }
}

/// The printed ability `index` of the card `name`.
fn ability(name: &str, index: usize) -> &'static AbilityDef {
    let card = baylee_cards::decks::by_name(name).expect("a card of the pool");
    &baylee_cards::by_index(card).expect("its rules").abilities[index]
}

/// What the house names for one of the Welder's targets.
fn names(v: &PlayerView, second: bool, options: &[u32]) -> ObjectId {
    let AbilityDef::Activated { effects, .. } = ability("Goblin Welder", 0) else {
        unreachable!()
    };
    let card = baylee_cards::decks::by_name("Goblin Welder").unwrap();
    let action = agent().act_with_context(
        v,
        &Pending::ChooseTargets {
            player: ME,
            options: options.iter().map(|id| obj(*id)).collect(),
            player_options: vec![],
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        &DecisionContext {
            effects,
            source: Some(obj(1)),
            printed: baylee_engine::object::PrintedFace::new(card, 0),
            ability_index: Some(0),
            second_instance: second,
            ..Default::default()
        },
    );
    let PlayerAction::ChooseTargets { objects, players } = action else {
        panic!("{action:?}");
    };
    assert_eq!((objects.len(), players.len()), (1, 0));
    objects[0]
}

/// A lesser artifact of its own for a better card, an opponent's best for the
/// worst they have, and nothing where every exchange helps the wrong side.
#[test]
fn the_welder_is_used_where_the_exchange_is_a_gain() {
    let giant = || card(5, ME, "Wurmcoil Engine");
    let petal = || card(6, ME, "Lotus Petal");
    assert!(welds(&workshop(
        vec![card(2, ME, "Lotus Petal")],
        vec![giant()]
    )));
    assert!(!welds(&workshop(
        vec![card(2, ME, "Wurmcoil Engine")],
        vec![petal()]
    )));
    let theirs = |permanent: &str, buried: &str| {
        workshop(vec![card(2, THEM, permanent)], vec![card(5, THEM, buried)])
    };
    assert!(welds(&theirs("Wurmcoil Engine", "Lotus Petal")));
    assert!(!welds(&theirs("Lotus Petal", "Wurmcoil Engine")));
    // Each player is paired with their own graveyard.
    assert!(!welds(&workshop(
        vec![card(2, ME, "Lotus Petal")],
        vec![card(5, THEM, "Wurmcoil Engine")]
    )));
}

/// Both questions are answered by the exchange the ability was used for.
#[test]
fn the_welders_targets_belong_together() {
    let own = workshop(
        vec![
            card(2, ME, "Thran Dynamo"),
            card(3, ME, "Lotus Petal"),
            card(4, THEM, "Lotus Petal"),
        ],
        vec![
            card(5, ME, "Memnite"),
            card(6, ME, "Wurmcoil Engine"),
            card(7, THEM, "Wurmcoil Engine"),
        ],
    );
    assert_eq!(names(&own, false, &[2, 3, 4]), obj(3));
    assert_eq!(names(&own, true, &[5, 6]), obj(6));
    let theirs = workshop(
        vec![
            card(2, THEM, "Lotus Petal"),
            card(3, THEM, "Wurmcoil Engine"),
        ],
        vec![card(5, THEM, "Thran Dynamo"), card(6, THEM, "Memnite")],
    );
    assert_eq!(names(&theirs, false, &[2, 3]), obj(3));
    assert_eq!(names(&theirs, true, &[5, 6]), obj(6));
}

/// The opponent with the most Islands, and a yes to their mana.
#[test]
fn the_carpet_names_who_has_the_most_islands() {
    let AbilityDef::Triggered { effects, .. } = ability("Carpet of Flowers", 0) else {
        unreachable!()
    };
    let island = |id, player| card(id, player, "Island");
    let third = PlayerId::new(2);
    let v = view(
        0,
        &[20, 20, 20],
        vec![
            card(1, ME, "Carpet of Flowers"),
            island(2, THEM),
            island(3, third),
            island(4, third),
            island(5, ME),
        ],
    );
    let context = DecisionContext {
        effects,
        source: Some(obj(1)),
        ..Default::default()
    };
    assert_eq!(
        agent().act_with_context(
            &v,
            &Pending::ChooseTargets {
                player: ME,
                options: vec![],
                player_options: vec![THEM, third],
                min: 1,
                max: 1,
                reason: TargetPrompt::Targets,
            },
            &context,
        ),
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![third],
        }
    );
    assert_eq!(
        agent().act_with_context(
            &v,
            &Pending::YesNo {
                player: ME,
                prompt: baylee_engine::choice::YesNoPrompt::MayDo,
                source: None,
            },
            &context,
        ),
        PlayerAction::YesNo(true)
    );
}

/// A lock that ends with the untap step is put on in the opponent's own turn:
/// in the upkeep, before the mana is used. Never on its own artifact.
#[test]
fn the_net_waits_for_the_opponents_turn() {
    let board = || {
        vec![
            card(1, ME, "Braided Net"),
            card(2, THEM, "Thran Dynamo"),
            card(3, ME, "Sol Ring"),
        ]
    };
    let mut v = view(0, &[20, 20], board());
    let offer = offering(vec![(obj(1), 0)]);
    assert_eq!(agent().act(&v, &offer), PlayerAction::PassPriority);
    v.active = THEM;
    v.step = baylee_view::Step::Upkeep;
    v.phase = Phase::Beginning;
    assert_eq!(
        agent().act(&v, &offer),
        PlayerAction::ActivateAbility {
            source: obj(1),
            ability_index: 0
        }
    );
    v.battlefield.remove(1);
    assert_eq!(agent().act(&v, &offer), PlayerAction::PassPriority);
}
