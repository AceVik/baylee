use super::*;
use baylee_core::color::ColorSet;
use baylee_core::ids::{AbilityRef, CardIndex, Defender, ObjectId, PlayerId, PrintRef, SeatSet};
use baylee_core::mana::ManaCost;
use baylee_core::types::{SubtypeSet, SupertypeSet, TypeSet};
use std::borrow::Cow;

mod accessors;
mod display;
mod lookups;
mod marks;
mod objects;
mod table;
mod wire_shape;

pub(crate) fn obj(id: u32, controller: u8) -> PublicObject {
    PublicObject {
        battle_protector: None,
        mana_value: 0,
        id: ObjectId::new(id, 0),
        card: None,
        rules: None,
        prepared_spell: None,
        name: "Soldier".into(),
        controller: PlayerId::new(controller),
        owner: PlayerId::new(controller),
        commander: false,
        status: ObjectStatus::NONE,
        types: TypeSet::CREATURE,
        supertypes: SupertypeSet::default(),
        subtypes: SubtypeSet::EMPTY,
        chosen_subtype: None,
        second_chosen_subtype: None,
        chosen_card_type: None,
        chosen_number: None,
        chosen_name: None,
        chosen_opponent: None,
        chosen_color: None,
        chosen_x: None,
        linked_exile: Vec::new(),
        unlocked_doors: None,
        suspended: false,
        plotted: false,
        warped: false,
        suspected: false,
        marks: crate::PermanentMarks::NONE,
        class_level: None,
        token: None,
        colors: ColorSet::default(),
        keywords: 0,
        power: Some(1),
        toughness: Some(1),
        base_power: None,
        base_toughness: None,
        loyalty: None,
        damage: 0,
        counters: vec![],
        attached_to: None,
        targets: vec![],
        stack_item: None,
        times_kicked: 0,
        bought_back: false,
        summoning_sick: false,
        does_not_untap: false,
        ability_mana_spending: baylee_core::mana::ManaSpending::EXACT,
        granted_mana: None,
        board_mana: None,
        flashback: None,
        grants: Vec::new(),
        ability_sources: Vec::new(),
        word_changes: Vec::new(),
    }
}

pub(crate) fn view(seats: u8) -> PlayerView {
    PlayerView {
        divided: Vec::new(),
        seq: 1,
        seat: PlayerId::new(0),
        turn: 1,
        phase: Phase::FirstMain,
        step: Step::Main,
        active: PlayerId::new(0),
        active_partner: None,
        table: None,
        my_role: None,
        awaiting: Some(PlayerId::new(0)),
        deciding: SeatSet::new(),
        decision_remaining_ms: None,
        clocks: Vec::new(),
        lost: Vec::new(),
        priority_held: false,
        policy_acts: Vec::new(),
        monarch: None,
        initiative: None,
        day_night: None,
        seats: (0..seats)
            .map(|i| SeatView {
                mana_pool: ManaPoolView::default(),
                player: PlayerId::new(i),
                life: 40,
                poison: 0,
                energy: 0,
                speed: 0,
                rad: 0,
                experience: 0,
                named_counters: Vec::new(),
                ring_temptations: 0,
                ring_bearer: None,
                dungeons_completed: 0,
                hand_count: 7,
                no_max_hand_size: false,
                library_count: 93,
                graveyard_count: 0,
                loss: None,
                house_answered: None,
                commanders: vec![],
                commander_damage: vec![],
            })
            .collect(),
        hand: vec![],
        shared_hands: vec![],
        controlled_hands: vec![],
        decision_player: None,
        hand_shared_with: SeatSet::new(),
        hand_requests: SeatSet::new(),
        hand_requested: SeatSet::new(),
        battlefield: vec![],
        stack: vec![],
        graveyards: vec![vec![]; seats as usize],
        exile: vec![vec![]; seats as usize],
        command: vec![vec![]; seats as usize],
        combat: CombatView::default(),
        looking_at: Vec::new(),
        trigger_order: Vec::new(),
        damage_sources: Vec::new(),
        target_objects: Vec::new(),
        library_tops: Vec::new(),
        owed: None,
        targeting: None,
        casting: None,
        announced_cast: None,
        announced_x: None,
        sorcery_lock: None,
        sorceries_have_flash: false,
        flash_types: baylee_core::types::TypeSet::EMPTY,
        controls: Vec::new(),
        foreign_targets: Vec::new(),
        ballots: Vec::new(),
        held_choices: Vec::new(),
    }
}

/// `PlayerView::clocks` is the compatible kind of addition: absent from
/// the JSON while empty, so a reader of 55 that never heard of it reads
/// the same bytes as before, and read as empty where an older host left
/// it out.
#[test]
fn the_seat_clocks_are_absent_while_empty_and_read_back_when_present() {
    let quiet = view(2);
    let json = serde_json::to_value(&quiet).expect("serializes");
    assert!(json.get("clocks").is_none(), "an empty list was written");
    let back: PlayerView = serde_json::from_value(json).expect("an older view still reads");
    assert!(back.clocks.is_empty());

    let mut ticking = view(2);
    ticking.clocks = vec![SeatClock {
        seat: PlayerId::new(1),
        remaining_ms: 179_400,
    }];
    let back: PlayerView =
        serde_json::from_str(&serde_json::to_string(&ticking).expect("serializes"))
            .expect("reads back");
    assert_eq!(back.clocks, ticking.clocks);
}
