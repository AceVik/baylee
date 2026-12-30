//! Builders for constructing views in tests.
//!
//! Kept in the crate rather than in each test module so that every test
//! describes only the thing it is testing: a test about token grouping should
//! not also be a test about how to spell a `PlayerView`.

mod questions;
pub use questions::{Asked, KINDS, every_question, kind_of};

use baylee_core::color::ColorSet;
use baylee_core::ids::{CardIndex, ObjectId, PlayerId, PrintRef, SeatSet};
use baylee_core::types::{SubtypeSet, SupertypeSet, TypeSet};
use baylee_view::{
    AttackerView, BlockerView, CardIdentity, CombatView, Finish, GameStatic, HandObject,
    ObjectStatus, Phase, PlayerView, PrintEntry, PublicObject, SeatIdentity, SeatView, Step,
};

/// An exact target in the default fixture incarnation.
#[must_use]
pub fn target(object: ObjectId) -> baylee_view::TargetRef {
    baylee_view::TargetRef::Object(baylee_core::ids::DamageSourceRef { object, version: 1 })
}

/// An entitled current target snapshot for a public fixture object.
#[must_use]
pub fn target_snapshot(
    object: &PublicObject,
    zone: baylee_view::LogZone,
) -> baylee_view::DamageSourceView {
    baylee_view::DamageSourceView {
        source: baylee_core::ids::DamageSourceRef {
            object: object.id,
            version: 1,
        },
        name: object.name.to_string(),
        card: object.card,
        rules: object.rules,
        token: object.token,
        controller: object.controller,
        zone,
        is_current: true,
        referenced_by: Vec::new(),
        colors: object.colors,
        types: object.types,
        power: object.power,
        toughness: object.toughness,
        keywords: object.keywords,
    }
}

/// Projects currently visible fixture objects; tests can replace these with older snapshots.
pub fn project_current_targets(view: &mut PlayerView) {
    view.target_objects = view
        .battlefield
        .iter()
        .map(|o| target_snapshot(o, baylee_view::LogZone::Battlefield))
        .chain(
            view.stack
                .iter()
                .map(|o| target_snapshot(o, baylee_view::LogZone::Stack)),
        )
        .collect();
}

/// A bare creature token controlled by `controller`.
#[must_use]
pub fn token(slot: u32, controller: u8, name: &str, power: i16, toughness: i16) -> PublicObject {
    PublicObject {
        battle_protector: None,
        ability_sources: Vec::new(),
        word_changes: Vec::new(),
        mana_value: 0,
        id: ObjectId::new(slot, 0),
        card: None,
        rules: None,
        prepared_spell: None,
        name: name.into(),
        controller: PlayerId::new(controller),
        owner: PlayerId::new(controller),
        commander: false,
        status: ObjectStatus::NONE,
        types: TypeSet::CREATURE,
        supertypes: SupertypeSet::EMPTY,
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
        marks: baylee_view::PermanentMarks::NONE,
        class_level: None,
        token: None,
        colors: ColorSet::default(),
        keywords: 0,
        power: Some(power),
        toughness: Some(toughness),
        base_power: None,
        base_toughness: None,
        loyalty: None,
        damage: 0,
        counters: Vec::new(),
        attached_to: None,
        targets: Vec::new(),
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
    }
}

/// A card-backed permanent, so tests can exercise the image path.
#[must_use]
pub fn printed(slot: u32, controller: u8, name: &str, print: u16) -> PublicObject {
    let mut obj = token(slot, controller, name, 2, 2);
    obj.card = Some(CardIdentity {
        index: CardIndex::new(u32::from(print)),
        print: PrintRef::new(print),
        face: 0,
    });
    obj.rules = obj.card.map(baylee_view::RulesFace::from);
    obj
}

/// Assembles a [`PlayerView`] one clause at a time.
pub struct ViewBuilder {
    view: PlayerView,
}

impl ViewBuilder {
    /// A quiet main phase with `seats` players, viewed from seat 0.
    #[must_use]
    pub fn new(seats: u8) -> Self {
        let n = seats as usize;
        Self {
            view: PlayerView {
                divided: Vec::new(),
                decision_player: None,
                controlled_hands: Vec::new(),
                damage_sources: Vec::new(),
                target_objects: Vec::new(),
                seq: 1,
                seat: PlayerId::new(0),
                turn: 3,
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
                        mana_pool: baylee_view::ManaPoolView::default(),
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
                        library_count: 80,
                        graveyard_count: 2,
                        loss: None,
                        house_answered: None,
                        commanders: vec![],
                        commander_damage: vec![],
                    })
                    .collect(),
                hand: Vec::new(),
                shared_hands: vec![],
                hand_shared_with: SeatSet::new(),
                hand_requests: SeatSet::new(),
                hand_requested: SeatSet::new(),
                battlefield: Vec::new(),
                stack: Vec::new(),
                graveyards: vec![Vec::new(); n],
                exile: vec![Vec::new(); n],
                command: vec![Vec::new(); n],
                combat: CombatView::default(),
                looking_at: Vec::new(),
                trigger_order: Vec::new(),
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
            },
        }
    }

    /// Puts cards in a seat's graveyard.
    #[must_use]
    pub fn with_graveyard(mut self, seat: u8, objects: Vec<PublicObject>) -> Self {
        self.view.seats[seat as usize].graveyard_count =
            u32::try_from(objects.len()).unwrap_or(u32::MAX);
        self.view.graveyards[seat as usize] = objects;
        self
    }

    /// Puts cards in a seat's public exile.
    #[must_use]
    pub fn with_exile(mut self, seat: u8, objects: Vec<PublicObject>) -> Self {
        self.view.exile[seat as usize] = objects;
        self
    }

    /// Puts cards in a seat's command zone.
    #[must_use]
    pub fn with_command(mut self, seat: u8, objects: Vec<PublicObject>) -> Self {
        self.view.command[seat as usize] = objects;
        self
    }

    /// Designates a seat's commanders, in the order they were designated
    /// (CR 903.3) — which is the order the two command slots are drawn in.
    #[must_use]
    pub fn with_commanders(mut self, seat: u8, objects: &[&PublicObject]) -> Self {
        self.view.seats[seat as usize].commanders = objects
            .iter()
            .map(|o| baylee_view::CommanderView {
                object: o.id,
                card: o.card,
                name: o.name.to_string(),
                casts: 0,
            })
            .collect();
        self
    }

    /// Shows the viewing seat cards that live in no zone it can see — a
    /// library search, a scry, a revealed hand.
    #[must_use]
    pub fn with_looking_at(mut self, objects: Vec<PublicObject>) -> Self {
        self.view.looking_at = objects;
        self
    }

    /// Adds permanents controlled by `controller`.
    #[must_use]
    pub fn with_battlefield(
        mut self,
        controller: u8,
        objects: impl IntoIterator<Item = PublicObject>,
    ) -> Self {
        self.view
            .battlefield
            .extend(objects.into_iter().map(|mut o| {
                o.controller = PlayerId::new(controller);
                o.owner = PlayerId::new(controller);
                o
            }));
        self
    }

    /// Sets the stack, index 0 = bottom.
    #[must_use]
    pub fn with_stack(mut self, objects: Vec<PublicObject>) -> Self {
        self.view.stack = objects;
        self
    }

    /// Sets declared combat.
    #[must_use]
    pub fn with_combat(mut self, attackers: Vec<AttackerView>, blockers: Vec<BlockerView>) -> Self {
        self.view.combat = CombatView {
            attackers,
            blockers,
            bands: Vec::new(),
        };
        self
    }

    /// Fills the local hand from `(name, mana value, object slot)` triples.
    #[must_use]
    pub fn with_hand(mut self, cards: Vec<(&str, u32, u32)>) -> Self {
        self.view.hand = cards
            .into_iter()
            .map(|(name, mana_value, slot)| HandObject {
                id: ObjectId::new(slot, 0),
                card: CardIdentity {
                    index: CardIndex::new(slot),
                    print: PrintRef::new(slot as u16),
                    face: 0,
                },
                name: name.to_string(),
                mana_value,
                colors: ColorSet::default(),
                types: TypeSet::CREATURE,
                commander: false,
            })
            .collect();
        self
    }

    /// Overrides the seat the table is waiting for.
    #[must_use]
    pub fn with_awaiting(mut self, player: Option<u8>) -> Self {
        self.view.awaiting = player.map(PlayerId::new);
        self
    }

    /// This seat makes `player`'s decisions on `player`'s turn (CR 724.5,
    /// Mindslaver) and is asked one now: the table waits for this seat, the
    /// question is `player`'s, and `cards` (as [`Self::with_hand`] takes
    /// them) are the hand it plays from, beside this seat's own.
    #[must_use]
    pub fn controlling(mut self, player: u8, cards: Vec<(&str, u32, u32)>) -> Self {
        let player = PlayerId::new(player);
        let cards = Self::new(1).with_hand(cards).view.hand;
        self.view.active = player;
        self.view.awaiting = Some(self.view.seat);
        self.view.decision_player = Some(player);
        self.view.controlled_hands = vec![baylee_view::SharedHand {
            player,
            public: false,
            cards,
        }];
        self
    }

    /// A Traitor table before the reveal. Seat one is the Baron.
    #[must_use]
    pub fn with_hidden_role(mut self, card: baylee_core::preset::Role) -> Self {
        self.view.table = Some(baylee_view::TableFacts {
            game_type: baylee_core::preset::GameType::Traitor,
            roles: Some(baylee_core::preset::TraitorTable {
                baron: PlayerId::new(1),
                truce: 3,
                revealed: None,
                shared: false,
            }),
            winners: baylee_core::ids::SeatSet::new(),
            division: None,
            final_traitor: None,
            archenemy: None,
            emperor: None,
        });
        self.view.my_role = Some(card);
        self
    }

    /// Finishes the view.
    #[must_use]
    pub fn build(mut self) -> PlayerView {
        project_current_targets(&mut self.view);
        self.view
    }
}

/// A print table covering the first `count` print references.
#[must_use]
pub fn statics(count: u16) -> GameStatic {
    GameStatic {
        decision_secs: None,
        reconnect_secs: None,
        table_seed: 0,
        view_version: baylee_view::VIEW_VERSION,
        game_id: "test-game".to_string(),
        your_seat: PlayerId::new(0),
        seats: vec![SeatIdentity {
            player: PlayerId::new(0),
            display_name: "You".to_string(),
            is_ai: false,
            away: false,
            team: None,
            guest: false,
        }],
        prints: (0..count)
            .map(|i| {
                Some(PrintEntry {
                    // A deterministic but well-formed Scryfall-shaped id.
                    scryfall_id: format!("{i:08x}-124f-4125-87ab-609be40e774c"),
                    lang: "EN".to_string(),
                    finish: Finish::Normal,
                })
            })
            .collect(),
    }
}

/// A line saying `player` revealed one card the reader may see: object
/// `slot`, printing `print`.
#[must_use]
pub fn revealed_line(player: u8, slot: u32, print: u16) -> baylee_view::LogEntry {
    baylee_view::LogEntry {
        step: None,
        turn: 3,
        repeat: 1,
        at: 0,
        event: baylee_view::LogEvent::Revealed {
            reveal_context: baylee_view::LogReveal::default(),
            player: PlayerId::new(player),
            cards: vec![baylee_view::LogObject::Known {
                id: ObjectId::new(slot, 0),
                card: Some(CardIdentity {
                    index: CardIndex::new(u32::from(print)),
                    print: PrintRef::new(print),
                    face: 0,
                }),
                token: None,
                name: "Lightning Bolt".to_string(),
            }],
        },
        phase: None,
    }
}

/// Tells seat 0 of a two-seat table each of `lines` as news, a frame
/// apiece, after a first line of history, the way a live socket hears them:
/// what stands a reveal up for a test that is about what the reveal does.
pub fn hear_live(
    book: &mut crate::gamelog::LogBook,
    reveals: &mut crate::reveals::Reveals,
    lines: Vec<baylee_view::LogEntry>,
) {
    let mut view = ViewBuilder::new(2).build();
    if book.is_empty() {
        let first = baylee_view::LogEntry {
            step: None,
            turn: 1,
            repeat: 1,
            at: 0,
            event: baylee_view::LogEvent::TurnStarted {
                active: PlayerId::new(0),
            },
            phase: None,
        };
        reveals.take(
            book,
            &baylee_view::LogTail {
                from: 0,
                entries: vec![first],
            },
            &view,
        );
    }
    for line in lines {
        view.seq += 1;
        let from = u32::try_from(book.len()).unwrap_or(u32::MAX);
        reveals.take(
            book,
            &baylee_view::LogTail {
                from,
                entries: vec![line],
            },
            &view,
        );
    }
}
