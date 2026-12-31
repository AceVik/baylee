use super::*;
use baylee_client_core::board::{BoardModel, CardGroup, Lane, Provenance, SeatPod, Section};
use baylee_client_core::interaction::Interaction;
use baylee_client_core::layout::LaneKind;
use baylee_core::ids::Defender;
use baylee_engine::choice::Pending;

fn obj(slot: u32) -> ObjectId {
    ObjectId::new(slot, 0)
}

/// One creature, standing for itself.
fn creature(slot: u32) -> CardGroup {
    CardGroup {
        representative: obj(slot),
        members: vec![obj(slot)],
        name: format!("Creature {slot}"),
        power: Some(2),
        toughness: Some(2),
        base_power: Some(2),
        base_toughness: Some(2),
        damage: 0,
        loyalty: None,
        status: baylee_view::ObjectStatus::NONE,
        counters: Vec::new(),
        badges: Vec::new(),
        art: None,
        provenance: Provenance::Token,
        original: None,
        summoning_sick: false,
        activatable: false,
        commander: false,
        ring_bearer: false,
        individual: None,
        proposed: None,
        section: Section::Centre,
        attached: Vec::new(),
    }
}

/// A one-seat board holding `groups` in the creature lane.
fn board(groups: Vec<CardGroup>) -> BoardModel {
    BoardModel {
        seq: 1,
        local: PlayerId::new(0),
        turn: 1,
        step: baylee_view::Step::DeclareAttackers,
        pods: vec![SeatPod {
            player: PlayerId::new(0),
            life: 20,
            poison: 0,
            energy: 0,
            hand_count: 0,
            library_count: 40,
            graveyard_count: 0,
            has_lost: false,
            is_local: true,
            is_active: true,
            is_awaited: true,
            role: baylee_client_core::board::SeatRole::Present,
            lanes: vec![Lane {
                kind: LaneKind::Creatures,
                groups,
            }],
            piles: baylee_client_core::PileKind::ALL
                .into_iter()
                .map(baylee_client_core::ZonePile::empty)
                .collect(),
            tokens: Vec::new(),
            threat: baylee_client_core::ThreatSummary::default(),
        }],
        stack: Vec::new(),
        hand: Vec::new(),
    }
}

fn duel(board: BoardModel, interaction: Option<Interaction>) -> Duel {
    Duel {
        board: Some(board),
        layout: Some(TableLayout::new(&[PlayerId::new(0)], 1.78, None)),
        interaction,
        ..Duel::default()
    }
}

/// Attackers 1, 2, … and defenders 101, 102, … all have distinct names.
fn blocking_table(attackers: u32, defenders: u32, pairs: &[(u32, u32)]) -> Duel {
    use baylee_client_core::test_support::{ViewBuilder, token};
    use baylee_view::{AttackerView, BlockerView};
    let view = ViewBuilder::new(2)
        .with_battlefield(
            1,
            (1..=attackers).map(|id| token(id, 1, &format!("A{id:03}"), 2, 2)),
        )
        .with_battlefield(
            0,
            (101..=100 + defenders).map(|id| token(id, 0, &format!("B{id:03}"), 2, 2)),
        )
        .with_combat(
            (1..=attackers)
                .map(|id| AttackerView {
                    creature: obj(id),
                    defending: Defender::Player(PlayerId::new(0)),
                    blocked: pairs.iter().any(|&(_, attacker)| id == attacker),
                })
                .collect(),
            pairs
                .iter()
                .map(|&(blocker, attacker)| BlockerView {
                    blocker: obj(blocker),
                    attacker: obj(attacker),
                })
                .collect(),
        )
        .build();
    let mut duel = Duel::default();
    duel.receive_view(view);
    crate::rebuild_board(&mut duel);
    duel.layout = Some(TableLayout::new(
        &[PlayerId::new(0), PlayerId::new(1)],
        1.78,
        None,
    ));
    duel
}

fn position(cards: &[Placement], id: u32) -> Vec2 {
    cards
        .iter()
        .find(|p| p.object == obj(id))
        .expect("card on board")
        .position
}

#[test]
fn confirmed_blocks_face_their_attackers_from_either_end_of_the_table() {
    let mut duel = blocking_table(4, 2, &[(101, 1), (102, 4)]);
    for seats in [[0, 1], [1, 0]] {
        duel.layout = Some(TableLayout::new(&seats.map(PlayerId::new), 1.78, None));
        let cards = placements(&duel);
        for (defender, attacker) in [(101, 1), (102, 4)] {
            assert!((position(&cards, defender).x - position(&cards, attacker).x).abs() < 1e-4);
        }
        assert!(cards == placements(&duel));
    }
}

#[test]
fn a_rotated_side_mat_aligns_in_its_own_scale_and_direction() {
    let mut duel = blocking_table(3, 1, &[(101, 1)]);
    let slots = &mut duel.layout.as_mut().expect("table").slots;
    for slot in &mut *slots {
        slot.center = Vec2::new(-slot.center.y, slot.center.x);
        slot.facing -= std::f32::consts::FRAC_PI_2;
    }
    slots[0].scale *= 0.8;
    slots[0].half_extent *= 0.8;
    let cards = placements(&duel);
    assert!((position(&cards, 101).y - position(&cards, 1).y).abs() < 1e-4);
}

#[test]
fn drafting_a_block_steps_forward_without_reordering_the_next_pick() {
    use baylee_engine::choice::BlockOption;
    let mut duel = blocking_table(3, 2, &[]);
    let home = placements(&duel);
    let mut draft = Interaction::new(
        Pending::ChooseBlockers {
            demands: Vec::new(),
            player: PlayerId::new(0),
            attacker: PlayerId::new(1),
            blockers: vec![BlockOption {
                blocker: obj(101),
                attackers: vec![obj(1)],
            }],
            capacity: Vec::new(),
            obeying: Vec::new(),
            bounds: Vec::new(),
        },
        PlayerId::new(0),
    );
    assert!(draft.declare_blocker(obj(101), obj(1)));
    duel.interaction = Some(draft);
    let cards = placements(&duel);
    assert_eq!(position(&cards, 102), position(&home, 102));
    let step = position(&cards, 101) - position(&home, 101);
    assert!(step.x.abs() < 1e-4 && (step.y - STAGE_STEP).abs() < 1e-4);
}

#[test]
fn several_blockers_straddle_the_same_attacker_in_stable_order() {
    let cards = placements(&blocking_table(3, 3, &[(101, 1), (103, 1)]));
    let reversed = placements(&blocking_table(3, 3, &[(103, 1), (101, 1)]));
    let first = position(&cards, 101).x;
    let last = position(&cards, 103).x;
    assert!(last - first > CARD_WIDTH);
    assert!((first.midpoint(last) - position(&cards, 1).x).abs() < 1e-4);
    for id in 101..=103 {
        assert_eq!(position(&cards, id), position(&reversed, id));
    }
}

#[test]
fn one_blocker_covering_two_attackers_meets_them_halfway() {
    let cards = placements(&blocking_table(3, 1, &[(101, 1), (101, 2)]));
    let middle = position(&cards, 1).x.midpoint(position(&cards, 2).x);
    assert!((position(&cards, 101).x - middle).abs() < 1e-4);
}

#[test]
fn parked_attackers_and_scrolling_defenders_keep_the_original_cells() {
    for count in [1, 80] {
        let mut duel = blocking_table(3, count, &[(101, 1)]);
        let home = placements(&blocking_table(3, count, &[]));
        if count == 1 {
            duel.layout.as_mut().expect("table").slots[1].parked = true;
        } else {
            assert!(home.iter().any(|p| !p.shown), "row must actually scroll");
        }
        let cards = placements(&duel);
        for id in 101..=100 + count {
            assert!((position(&cards, id).x - position(&home, id).x).abs() < 1e-4);
        }
    }
}

/// The defect `docs/history/2026-12-30-proposals/design.md` §2.2 calls
/// "unreadable": both combat prompts were fully operable and drew nothing,
/// because the sync loop asked `selected()` — a list that stays empty in the
/// two combat modes, where the answer being built is a list of *pairs*.
#[test]
fn a_declared_attacker_is_marked_chosen_and_an_undeclared_one_is_not() {
    let mut i = Interaction::new(
        Pending::ChooseAttackers {
            alone: Vec::new(),
            minimum_required: None,
            player: PlayerId::new(0),
            attackers: vec![obj(1), obj(2)],
            defenders: vec![Defender::Player(PlayerId::new(1))],
            required: Vec::new(),
            limits: Vec::new(),
        },
        PlayerId::new(0),
    );
    assert!(
        i.declare_attacker(obj(1), Defender::Player(PlayerId::new(1))),
        "the choice offered this attacker"
    );

    let duel = duel(board(vec![creature(1), creature(2)]), Some(i));
    let placed = placements(&duel);
    let chosen = |id: ObjectId| {
        placed
            .iter()
            .find(|p| p.object == id)
            .unwrap_or_else(|| panic!("{id:?} is on the table"))
            .selected
    };
    assert!(chosen(obj(1)), "the declared attacker lies flat");
    assert!(
        !chosen(obj(2)),
        "a creature held back is drawn as attacking"
    );
}

/// A card standing for four is chosen when *any* of the four is: the
/// representative is a drawing decision, and a plan or a declaration
/// names one particular permanent.
#[test]
fn a_stack_of_identical_creatures_is_chosen_by_any_of_its_members() {
    let mut group = creature(1);
    group.members = vec![obj(1), obj(2), obj(3)];
    let mut i = Interaction::new(
        Pending::ChooseAttackers {
            alone: Vec::new(),
            minimum_required: None,
            player: PlayerId::new(0),
            attackers: vec![obj(1), obj(2), obj(3)],
            defenders: vec![Defender::Player(PlayerId::new(1))],
            required: Vec::new(),
            limits: Vec::new(),
        },
        PlayerId::new(0),
    );
    // Not the representative — that is the whole point.
    assert!(i.declare_attacker(obj(3), Defender::Player(PlayerId::new(1))));

    let duel = duel(board(vec![group]), Some(i));
    let placed = placements(&duel);
    assert_eq!(placed.len(), 1, "one card stands for the three");
    assert!(
        placed[0].selected,
        "the card drawn for the stack ignores a declaration by a member \
         that is not its representative"
    );
}

/// A merged card says how many it stands for, and a pile — whose size is
/// the deck drawn under its top card — says nothing: #210 measured 54
/// Goblins drawing as one Goblin, and a graveyard wearing `×10` would be a
/// second, wrong answer to a question its seat bar already answers.
#[test]
fn a_card_standing_for_several_wears_their_count_and_a_pile_does_not() {
    let mut goblins = creature(1);
    goblins.members = (1..=54).map(obj).collect();
    let mut model = board(vec![goblins, creature(60)]);
    let pile = model.pods[0]
        .piles
        .iter_mut()
        .find(|p| p.kind == baylee_client_core::PileKind::Graveyard)
        .expect("every seat has a graveyard");
    pile.count = 10;
    pile.top = Some(obj(100));

    let placed = placements(&duel(model, None));
    let at = |id: ObjectId| {
        placed
            .iter()
            .find(|p| p.object == id)
            .unwrap_or_else(|| panic!("{id:?} is on the table"))
    };
    // The badge's word is what `sync_badge` puts on the card: a count on the
    // merged card, none on the lone one or the pile.
    assert_eq!(at(obj(1)).badge, 54, "the Goblins do not say 54");
    assert_eq!(at(obj(60)).badge, 0, "a lone card wears a count");
    assert_eq!(at(obj(100)).count, 10, "the pile lost its deck");
    assert_eq!(at(obj(100)).badge, 0, "the pile wears a count");
}

/// The same rule outside combat, where `selected()` *is* the answer being
/// built. Reading the raw list was wrong here too, just less visibly: a
/// target chosen from a stack of four is one particular permanent, and
/// the card drawn for the stack is the only thing on the table that can
/// show it has been chosen.
#[test]
fn a_target_chosen_from_a_stack_lifts_the_card_that_stands_for_it() {
    let mut group = creature(1);
    group.members = vec![obj(1), obj(2), obj(3)];
    let mut i = Interaction::new(
        Pending::ChooseTargets {
            player: PlayerId::new(0),
            options: vec![obj(1), obj(2), obj(3)],
            player_options: vec![],
            min: 1,
            max: 1,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        },
        PlayerId::new(0),
    );
    // Again not the representative.
    assert_eq!(
        i.toggle(obj(3)),
        baylee_client_core::interaction::SelectionOutcome::Added
    );

    let duel = duel(board(vec![group]), Some(i));
    assert!(
        placements(&duel)[0].selected,
        "the stack was targeted and the card drawn for it sits flat"
    );
}

/// Reported from a four-player game: the cards on the table flickered
/// against each other in bands.
///
/// A lane fans once it holds more than fits, and a fan is overlap by
/// definition — so the two quads sharing a patch of felt were at exactly
/// the same height, and which of them a pixel belongs to was decided by
/// the last bit of an interpolated depth. Every card on a lane got
/// `0.0`.
#[test]
fn cards_that_overlap_in_a_row_do_not_lie_at_the_same_height() {
    let seats: Vec<_> = (0..4).map(PlayerId::new).collect();
    let duel = Duel {
        // Enough of them that the row fans however wide a four-seat pod
        // is: twelve stopped fanning the day `MIN_POD_WIDTH` went up, and
        // twenty-four the day a four-seat board became a duel's (#264). A
        // test that quietly stops testing is worse than one that fails —
        // which is what the assertion at the bottom is for.
        board: Some(board((1..=48).map(creature).collect())),
        layout: Some(TableLayout::new(&seats, 2.01, None)),
        ..Duel::default()
    };
    let placed = placements(&duel);

    let mut overlaps = 0;
    for pair in placed.windows(2) {
        if pair[0].position.distance(pair[1].position) >= CARD_WIDTH {
            continue;
        }
        overlaps += 1;
        assert!(
            pair[1].lift > pair[0].lift,
            "two cards {} apart — closer than a card is wide — both sit at {}",
            pair[0].position.distance(pair[1].position),
            pair[0].lift
        );
    }
    assert!(
        overlaps > 0,
        "the row did not fan, so nothing about overlapping cards was tested"
    );

    // And it stays a row: the whole rise is smaller than the gap a card
    // already floats above the felt, so this is order for the depth
    // buffer and not a staircase for the eye.
    let top = placed.iter().map(|p| p.lift).fold(0.0_f32, f32::max);
    assert!(
        top < CARD_LIFT,
        "a row of twelve climbs {top} off the table"
    );
}

/// What the pointer does to a pile.
mod fan {
    use super::*;

    /// How many cards a hover takes off a pile.
    const FAN: u32 = baylee_client_core::ZonePile::FAN_MAX as u32;

    /// A seat whose graveyard holds `count` cards, with the fan a hover
    /// takes off it, the card that uncovers, and nothing else on the board.
    fn with_graveyard(count: u32) -> BoardModel {
        let mut model = board(Vec::new());
        let pile = model.pods[0]
            .piles
            .iter_mut()
            .find(|p| p.kind == baylee_client_core::PileKind::Graveyard)
            .expect("every seat has a graveyard");
        pile.count = count;
        pile.top = Some(obj(100));
        // Top of the pile first, so the first is the top card.
        let card = |i: u32| baylee_client_core::FannedCard {
            object: obj(100 - i),
            art: None,
            name: format!("card {i}"),
            time: None,
        };
        pile.fan = (0..count.min(FAN)).map(card).collect();
        pile.rest = (count > FAN).then(|| card(FAN));
        model
    }

    fn hovering(board: BoardModel, hovered: Option<ObjectId>) -> Duel {
        Duel {
            board: Some(board),
            layout: Some(TableLayout::new(&[PlayerId::new(0)], 1.78, None)),
            hovered,
            ..Duel::default()
        }
    }

    /// A pointer on a graveyard card lifts the whole fan out of the pile,
    /// and a pointer anywhere else leaves one card lying on it.
    ///
    /// The counter-arm is the half that matters: a fan that was always
    /// out would pass the first assertion on its own.
    #[test]
    fn the_pile_opens_under_the_pointer_and_shuts_when_it_leaves() {
        let shut = placements(&hovering(with_graveyard(10), None));
        assert_eq!(shut.len(), 1, "a pile nobody is pointing at is one card");
        assert!(shut[0].fan.is_none());
        assert_eq!(shut[0].object, obj(100));

        let open = placements(&hovering(with_graveyard(10), Some(obj(100))));
        let held: Vec<_> = open.iter().filter(|p| p.fan.is_some()).collect();
        assert_eq!(held.len(), FAN as usize, "the fan is not a hand of four");
        assert_eq!(
            held.iter().map(|p| p.object).collect::<Vec<_>>(),
            (0..FAN).map(|i| obj(100 - i)).collect::<Vec<_>>(),
            "the fan is not the pile's newest cards, top first"
        );
        // What is left of the pile is one card on the table, the one the
        // hand uncovered.
        let lying: Vec<_> = open.iter().filter(|p| p.fan.is_none()).collect();
        assert_eq!(lying.len(), 1, "the rest of the pile is not one card");
        assert_eq!(lying[0].object, obj(100 - FAN));
        assert_eq!(
            open.iter().filter(|p| p.object == obj(100)).count(),
            1,
            "the top card is drawn twice — once as the pile and once as \
             the fan, which is two entities for one id"
        );
    }

    /// The fan stays open while the pointer travels along it.
    ///
    /// This is the case that makes a fan usable at all: once it is out,
    /// the pointer is no longer over the pile — it is over a card that
    /// was not on the table a moment ago — and a reading that knew only
    /// the pile's top card would shut on the first pixel of travel.
    #[test]
    fn the_pointer_may_travel_along_the_fan() {
        // The last of these is the card left on the table under the fan:
        // the pointer may come down onto the pile without shutting it.
        for card in [obj(100), obj(98), obj(97), obj(96)] {
            let open = placements(&hovering(with_graveyard(10), Some(card)));
            assert_eq!(
                open.iter().filter(|p| p.fan.is_some()).count(),
                FAN as usize,
                "the fan shut under the pointer at {card:?}"
            );
        }
        // A card deeper in the pile is not on the table at all.
        let shut = placements(&hovering(with_graveyard(10), Some(obj(94))));
        assert_eq!(shut.len(), 1);
    }

    /// The pile's thickness stays on the table.
    ///
    /// The deck hangs under the card that carries the count, so a count on
    /// a card of the fan would lift the graveyard into the air with the
    /// hand taken off it. Every held card is one card, and the card the
    /// hand uncovered is the rest of them: ten less the four held.
    #[test]
    fn the_deck_stays_on_the_table_under_the_fan() {
        let open = placements(&hovering(with_graveyard(10), Some(obj(100))));
        for card in &open {
            let want = if card.fan.is_some() {
                1
            } else {
                10 - FAN as usize
            };
            assert_eq!(card.count, want, "the deck is on the wrong card");
        }

        // A pile the hand takes whole leaves nothing lying, and one card
        // more leaves that card.
        let whole = placements(&hovering(with_graveyard(FAN), Some(obj(100))));
        assert!(whole.iter().all(|p| p.fan.is_some() && p.count == 1));
        assert_eq!(whole.len(), FAN as usize);
        let one_more = placements(&hovering(with_graveyard(FAN + 1), Some(obj(100))));
        let lying: Vec<_> = one_more.iter().filter(|p| p.fan.is_none()).collect();
        assert_eq!(lying.len(), 1);
        assert_eq!(lying[0].count, 1);
    }

    /// Every card of the fan is tipped towards the camera, and only a
    /// little: a hand held over the table, not a card stood up on it.
    ///
    /// Measured as the quad's own normal after the rotation: world `+z`
    /// is where the camera is, so the face leans into it when the third
    /// component is positive. A card lying flat answers zero, which is
    /// what the counter-arm at the bottom holds.
    #[test]
    fn the_fan_leans_into_the_screen() {
        let duel = hovering(with_graveyard(FAN), Some(obj(100)));
        let placed = placements(&duel);
        let slot = placed[0].slot;
        for card in &placed {
            let (pose, _) = card.fan.expect("every card here is fanned");
            let normal = fan_rotation(&card.slot, pose) * Vec3::Z;
            assert!(
                normal.z > 0.05 && normal.z < 0.2,
                "a fanned card faces {normal:?}: not tipped a little towards the camera"
            );
        }

        let flat = card_transform(&slot, Vec2::ZERO, false, 0.0).rotation * Vec3::Z;
        assert!(
            flat.z.abs() < 1e-6,
            "a card on the table already leans, so leaning proves nothing"
        );
    }
}

/// Twelve Soldiers, two clicks on the card standing for them, and the table
/// draws two stepping forward beside ten staying home (#210). Measured
/// through the click a pointer sends and the system that notices the answer
/// changed, with nothing between them built by hand: until this, the second
/// click took the first one back, and the whole card stepped forward for a
/// declaration of one.
#[test]
fn two_clicks_on_a_stack_send_two_and_the_table_splits_them_off() {
    let soldiers: Vec<_> = (1..=12)
        .map(|slot| baylee_client_core::test_support::token(slot, 0, "Soldier", 1, 1))
        .collect();
    let ids: Vec<ObjectId> = soldiers.iter().map(|o| o.id).collect();
    let mut view = baylee_client_core::test_support::ViewBuilder::new(2)
        .with_battlefield(0, soldiers)
        .build();
    view.awaiting = Some(view.seat);
    let mut duel = Duel {
        layout: Some(TableLayout::new(&[PlayerId::new(0)], 1.78, None)),
        ..Duel::default()
    };
    duel.receive_view(view);
    duel.receive_choice(Pending::ChooseAttackers {
        alone: Vec::new(),
        minimum_required: None,
        player: PlayerId::new(0),
        attackers: ids,
        defenders: vec![Defender::Player(PlayerId::new(1))],
        required: Vec::new(),
        limits: Vec::new(),
    });
    crate::rebuild_board(&mut duel);
    let before = placements(&duel);
    assert_eq!(before.len(), 1, "twelve Soldiers are one card");
    let clicked = before[0].object;

    // One click at a time, each followed by the frame that notices it, the
    // way a player makes them.
    let mut app = App::new();
    app.insert_resource(duel)
        .add_systems(Update, super::track_proposals);
    let click = |app: &mut App| {
        crate::input::activate_card(&mut app.world_mut().resource_mut::<Duel>(), clicked);
        app.update();
        placements(app.world().resource::<Duel>())
    };
    let first = click(&mut app);
    let stepped = first
        .iter()
        .find(|p| p.selected)
        .expect("the first declared")
        .object;
    let placed = click(&mut app);

    let mut drawn: Vec<(usize, bool)> = placed.iter().map(|p| (p.count, p.selected)).collect();
    drawn.sort_unstable();
    assert_eq!(
        drawn,
        vec![(2, true), (10, false)],
        "two declared, drawn apart and chosen; ten at home"
    );
    let home = placed.iter().find(|p| p.count == 10).expect("the ten");
    assert_eq!(
        home.object, clicked,
        "the card under the pointer stayed put"
    );
    // And the declared card is still the entity that stepped forward: the
    // pool is drawn from past each card's first member (`pool_order`), so a
    // second declaration joins it rather than replacing it.
    let declared = placed.iter().find(|p| p.selected).expect("the two");
    assert_eq!(
        declared.object, stepped,
        "the card that stepped forward was replaced by another"
    );
}
