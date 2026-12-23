//! What the spell being cast can target at the X its player is dialling.
//!
//! X is announced (CR 601.2b) before targets are chosen (CR 601.2c), so a
//! spell like Repeal ("nonland permanent with mana value X") asks for a
//! number while the table shows nothing of what that number is about. A
//! player who announces an X nothing answers has the cast reversed (CR
//! 601.2). While the question stands, everything the spell could
//! target at the number on the dial is lit, and a turn of the dial lights the
//! next set.
//!
//! It is a **light and nothing else**. The question is about a number, so a
//! press on a lit card answers nothing, no unlit card is dimmed, and no X is
//! withheld: the engine offers the real targets once X is announced, and
//! knows what the view does not say (protection, a source's own history).
//! What cannot be read stays unlit.
//!
//! Only a target whose filter reads X is lit. Fireball's X changes how much
//! damage it deals and not what it may point at, and the board has nothing to
//! say about that number.

use std::collections::BTreeSet;

use baylee_cards_dsl::{AbilityDef, TargetReq, TargetSpec};
use baylee_client_core::decision::resource_player;
use baylee_core::ids::ObjectId;
use baylee_engine::choice::{NumberPrompt, Pending};
use bevy::prelude::{App, IntoScheduleConfigs, ResMut, Update};

use crate::{Duel, DuelSet};

/// What the spell being cast could target, and the question that was read for.
///
/// Read once per view and per turn of the dial, and not by each card that is
/// drawn: a requirement walks a whole zone, and the table asks about every
/// card on it every frame.
#[derive(Clone, Debug, Default)]
pub struct Lit {
    asked: Option<(ObjectId, u32)>,
    targets: BTreeSet<ObjectId>,
}

impl Lit {
    /// The targets at the X now on the dial, from the view as it stands.
    pub(crate) fn read(duel: &Duel) -> Self {
        let asked = on_the_dial(duel);
        let targets = asked
            .zip(duel.view.as_ref())
            .map_or_default(|((spell, x), view)| {
                requirements(view, spell)
                    .flat_map(|spec| {
                        crate::targeting::targets_at_x(view, &spec, spell, x, &|a, b| {
                            crate::hud::same_team(duel.statics.as_ref(), a, b)
                        })
                    })
                    .collect()
            });
        Self { asked, targets }
    }
}

/// The spell whose X this seat is being asked for, and the number on the dial.
///
/// `None` for the X of a mana ability activated to pay for the spell (CR
/// 601.2g): each has an X of its own (CR 107.3a). The view names no spell while
/// such an ability asks, and the host's note names the permanent that does.
fn on_the_dial(duel: &Duel) -> Option<(ObjectId, u32)> {
    let (interaction, view) = (duel.interaction.as_ref()?, duel.view.as_ref()?);
    let Pending::ChooseNumber {
        player,
        reason: NumberPrompt::X,
        ..
    } = interaction.pending()
    else {
        return None;
    };
    // The view names the spell this seat is casting, or the one it casts for
    // the player it controls (CR 723.5), and nobody else's.
    if *player != resource_player(view) {
        return None;
    }
    let spell = view.casting?;
    let asks = interaction.note().and_then(|note| note.source);
    asks.is_none_or(|source| source == spell)
        .then(|| (spell, interaction.number()))
}

/// The dial is turned among the inputs, and every card drawn after them in
/// the same frame asks.
pub(crate) fn install(app: &mut App) {
    app.add_systems(
        Update,
        follow_the_dial
            .after(DuelSet::Input)
            .before(DuelSet::Present),
    );
}

/// Reads the targets again when the dial was turned or its question went
/// away. A new view reads them itself (`rebuild_board`), so at rest this
/// writes nothing.
pub(crate) fn follow_the_dial(mut duel: ResMut<Duel>) {
    if duel.x_targets.asked != on_the_dial(&duel) {
        let lit = Lit::read(&duel);
        duel.x_targets = lit;
    }
}

/// Whether `object` is a target the spell being cast could take at the X now
/// on the dial. `false` while no such X is being asked for.
#[must_use]
pub fn would_be_target(duel: &Duel, object: ObjectId) -> bool {
    let lit = &duel.x_targets;
    lit.targets.contains(&object) && lit.asked == on_the_dial(duel)
}

/// What `spell` targets, one spec per instance of the word
/// "target" (CR 115.3).
///
/// None for a spell whose kicker replaces its targets (CR 702.33): the view
/// does not say which of the two costs this cast chose.
fn requirements(
    view: &baylee_view::PlayerView,
    spell: ObjectId,
) -> impl Iterator<Item = TargetSpec> {
    let abilities = crate::duel::casting_identity(view, spell)
        .and_then(|card| {
            let def = baylee_cards::by_index(card.index)?;
            let face = usize::from(card.face);
            def.faces
                .get(face)
                .is_some_and(|face| face.kicked_targets.is_none())
                .then(|| def.abilities_for_face(face))
        })
        .unwrap_or_default();
    abilities
        .iter()
        .filter_map(|ability| match ability {
            AbilityDef::Spell {
                targets,
                second_targets,
                third_targets,
                ..
            } => Some([*targets, *second_targets, *third_targets]),
            _ => None,
        })
        .flatten()
        .flatten()
        .map(|req: TargetReq| req.spec)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use baylee_client_core::layout::TableLayout;
    use baylee_client_core::test_support::{ViewBuilder, printed};
    use baylee_core::ids::PlayerId;
    use baylee_core::types::TypeSet;
    use baylee_view::{ObjectStatus, PublicObject, StackItem};

    const ME: PlayerId = PlayerId::new(0);
    const SPELL: ObjectId = ObjectId::new(20, 0);

    fn obj(slot: u32) -> ObjectId {
        ObjectId::new(slot, 0)
    }

    fn of(slot: u32, controller: u8, types: TypeSet, mana_value: u32) -> PublicObject {
        let mut o = printed(slot, controller, "X fixture", 3);
        o.types = types;
        o.mana_value = mana_value;
        o
    }

    /// A seat asked for the X of `name`, over what `with` puts in the view,
    /// filled the way a frame fills it and dialled to `x`.
    fn dialled(
        name: &str,
        x: u32,
        with: impl FnOnce(ViewBuilder) -> ViewBuilder,
        change: impl FnOnce(&mut baylee_view::PlayerView),
    ) -> Duel {
        let mut view = with(ViewBuilder::new(2).with_hand(vec![(name, 1, SPELL.slot())])).build();
        view.hand[0].card.index =
            baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("`{name}` is in the pool"));
        view.casting = Some(SPELL);
        change(&mut view);
        let mut duel = Duel::default();
        duel.receive_view(view);
        duel.receive_choice(Pending::ChooseNumber {
            player: ME,
            min: 0,
            max: u32::MAX,
            reason: NumberPrompt::X,
        });
        duel.layout = Some(TableLayout::new(&[ME, PlayerId::new(1)], 16.0 / 9.0, None));
        dial(&mut duel, x);
        duel
    }

    fn dial(duel: &mut Duel, x: u32) {
        let question = duel.interaction.as_mut().expect("the X question");
        assert_eq!(question.set_number(x), x);
        crate::rebuild_board(duel);
    }

    /// Postmortem Lunge at `x`, over a graveyard with a creature of mana
    /// value 1 under one of mana value 4: the duel and the two cards.
    pub(crate) fn lunge(x: u32) -> (Duel, ObjectId, ObjectId) {
        let (small, large) = (obj(41), obj(42));
        let duel = dialled(
            "Postmortem Lunge",
            x,
            |view| {
                view.with_graveyard(
                    0,
                    vec![
                        of(41, 0, TypeSet::CREATURE, 1),
                        of(42, 0, TypeSet::CREATURE, 4),
                    ],
                )
                .with_graveyard(1, vec![of(43, 1, TypeSet::CREATURE, 1)])
            },
            |_| {},
        );
        (duel, small, large)
    }

    fn lit(duel: &Duel, slots: std::ops::RangeInclusive<u32>) -> Vec<u32> {
        slots
            .filter(|slot| would_be_target(duel, obj(*slot)))
            .collect()
    }

    /// Repeal, "nonland permanent with mana value X": the dial decides what is
    /// lit on the felt, and turning it moves the light. The join, from the
    /// question the wire asked to the offer each card is drawn with.
    #[test]
    fn turning_the_dial_moves_the_light_across_the_table() {
        let mut duel = dialled(
            "Repeal",
            2,
            |view| {
                view.with_battlefield(
                    1,
                    vec![
                        of(31, 1, TypeSet::CREATURE, 2),
                        of(32, 1, TypeSet::ENCHANTMENT, 3),
                        of(33, 1, TypeSet::LAND, 0),
                    ],
                )
                .with_battlefield(0, vec![of(34, 0, TypeSet::ARTIFACT, 2)])
            },
            |_| {},
        );
        let drawn = |duel: &Duel| -> Vec<u32> {
            let mut lit: Vec<u32> = crate::table::choosable_objects(duel)
                .into_iter()
                .map(ObjectId::slot)
                .collect();
            lit.sort_unstable();
            lit
        };
        assert_eq!(drawn(&duel), [31, 34], "mana value 2, whoever controls it");
        dial(&mut duel, 3);
        assert_eq!(drawn(&duel), [32]);
        dial(&mut duel, 0);
        assert_eq!(
            drawn(&duel),
            [0u32; 0],
            "a land of mana value 0 is no target"
        );
        dial(&mut duel, 7);
        assert_eq!(drawn(&duel), [0u32; 0]);

        // A light and no answer: the number is the question.
        dial(&mut duel, 2);
        let question = duel.interaction.as_ref().expect("the X question");
        assert!(!question.is_selectable(obj(31)));
        assert!(!question.leaves_out(obj(32)), "and nothing is dimmed");
        // Answered, the question takes its light with it.
        duel.interaction = None;
        assert_eq!(drawn(&duel), [0u32; 0]);
    }

    /// Molder's X stands in both halves of an alternative, Disembowel's beside
    /// a type, Killing Glare's in an amount.
    #[test]
    fn every_place_a_filter_reads_x_is_lit() {
        let over = |name: &str, x| {
            let duel = dialled(
                name,
                x,
                |view| {
                    view.with_battlefield(
                        1,
                        vec![
                            of(31, 1, TypeSet::CREATURE, 2),
                            of(32, 1, TypeSet::ENCHANTMENT, 2),
                            of(33, 1, TypeSet::ARTIFACT, 2),
                        ],
                    )
                },
                |view| {
                    view.battlefield[0].power = Some(4);
                },
            );
            lit(&duel, 31..=33)
        };
        assert_eq!(over("Molder", 2), [32, 33]);
        assert_eq!(over("Molder", 3), [0u32; 0]);
        assert_eq!(over("Disembowel", 2), [31]);
        assert_eq!(over("Killing Glare", 3), [0u32; 0], "power 4");
        assert_eq!(over("Killing Glare", 4), [31]);
        // Fireball's X is its damage, and the board says nothing about it.
        assert_eq!(over("Fireball", 2), [0u32; 0]);
    }

    /// What cannot be targeted is not lit: shroud, an opponent's hexproof and
    /// a phased-out permanent. One's own hexproof is no bar (CR 702.11b).
    #[test]
    fn what_cannot_be_targeted_stays_dark() {
        use baylee_cards_dsl::KeywordSet;
        let duel = dialled(
            "Repeal",
            2,
            |view| {
                view.with_battlefield(
                    1,
                    vec![
                        of(31, 1, TypeSet::CREATURE, 2),
                        of(32, 1, TypeSet::CREATURE, 2),
                        of(33, 1, TypeSet::CREATURE, 2),
                    ],
                )
                .with_battlefield(0, vec![of(34, 0, TypeSet::CREATURE, 2)])
            },
            |view| {
                for object in &mut view.battlefield {
                    match object.id.slot() {
                        31 => object.keywords = KeywordSet::SHROUD.bits(),
                        32 | 34 => object.keywords = KeywordSet::HEXPROOF.bits(),
                        _ => object.status = ObjectStatus::PHASED_OUT,
                    }
                }
            },
        );
        assert_eq!(lit(&duel, 31..=34), [34]);
    }

    /// Spell Blast points at the stack, and its own row is never its target
    /// (CR 115.5).
    #[test]
    fn a_spell_of_that_mana_value_is_lit_on_the_stack() {
        let duel = dialled(
            "Spell Blast",
            4,
            |view| {
                let on_the_stack = |slot, mana_value| {
                    let mut o = of(slot, 1, TypeSet::SORCERY, mana_value);
                    o.stack_item = Some(StackItem::Spell);
                    o
                };
                view.with_stack(vec![
                    on_the_stack(SPELL.slot(), 4),
                    on_the_stack(51, 4),
                    on_the_stack(52, 5),
                ])
            },
            |_| {},
        );
        let board = duel.board.as_ref().expect("a board");
        assert_eq!(crate::hud::lit_by_the_question(&duel, board), vec![obj(51)]);
    }

    /// The pile lights for a card anywhere in it, since only its top card is
    /// drawn; the other seat's graveyard, which Postmortem Lunge does not
    /// reach into, stays dark.
    #[test]
    fn a_graveyard_says_when_the_card_is_somewhere_in_it() {
        for (x, expected) in [(1, true), (4, true), (3, false)] {
            let (duel, _, top) = lunge(x);
            let lit = crate::table::choosable_objects(&duel);
            assert_eq!(lit.contains(&top), expected, "X = {x}");
            assert!(!lit.contains(&obj(43)), "X = {x}: another graveyard");
        }
    }

    /// The number is typed or stepped on the question alone, with no view and
    /// no board behind it, and the cards drawn that same frame are lit for
    /// the new number. Between two turns nothing is read again: a table at
    /// rest is not written.
    #[test]
    fn the_light_is_read_once_per_turn_of_the_dial() {
        use bevy::prelude::DetectChanges;

        #[derive(bevy::prelude::Resource, Default)]
        struct Turn(Option<u32>);
        #[derive(bevy::prelude::Resource, Default)]
        struct Drawn(Vec<u32>);

        let duel = dialled(
            "Killing Glare",
            0,
            |view| {
                view.with_battlefield(
                    1,
                    vec![
                        of(31, 1, TypeSet::CREATURE, 2),
                        of(32, 1, TypeSet::CREATURE, 3),
                    ],
                )
            },
            |view| {
                view.battlefield[0].power = Some(1);
                view.battlefield[1].power = Some(4);
            },
        );
        let mut app = App::new();
        app.insert_resource(duel)
            .init_resource::<Turn>()
            .init_resource::<Drawn>()
            .configure_sets(
                Update,
                (DuelSet::Sync, DuelSet::Input, DuelSet::Present).chain(),
            );
        install(&mut app);
        app.add_systems(
            Update,
            (
                (|mut turn: ResMut<Turn>, mut duel: ResMut<Duel>| {
                    if let Some(digit) = turn.0.take() {
                        let question = duel.interaction.as_mut().expect("the X question");
                        question.set_number(digit);
                    }
                })
                .in_set(DuelSet::Input),
                (|duel: bevy::prelude::Res<Duel>, mut drawn: ResMut<Drawn>| {
                    drawn.0 = lit(&duel, 31..=32);
                })
                .in_set(DuelSet::Present),
            ),
        );
        let mut frame = |turn: Option<u32>| {
            app.world_mut().resource_mut::<Turn>().0 = turn;
            let before = app.world().read_change_tick();
            app.update();
            let written = app
                .world()
                .resource_ref::<Duel>()
                .last_changed()
                .is_newer_than(before, app.world().read_change_tick());
            (app.world().resource::<Drawn>().0.clone(), written)
        };
        frame(None);
        assert_eq!(frame(None), (vec![], false), "at rest nothing is read");
        assert_eq!(frame(Some(1)), (vec![31], true));
        assert_eq!(frame(None), (vec![31], false));
        assert_eq!(frame(Some(4)), (vec![31, 32], true));
        assert_eq!(frame(None), (vec![31, 32], false));
    }

    /// The view names the spell only to the seat casting it, and another
    /// number the engine asks for is no X.
    #[test]
    fn no_other_number_lights_the_table() {
        let with =
            |view: ViewBuilder| view.with_battlefield(1, vec![of(31, 1, TypeSet::CREATURE, 2)]);
        let duel = dialled("Repeal", 2, with, |_| {});
        assert!(would_be_target(&duel, obj(31)));
        let duel = dialled("Repeal", 2, with, |view| view.casting = None);
        assert!(!would_be_target(&duel, obj(31)));
        let mut duel = dialled("Repeal", 2, with, |_| {});
        duel.receive_choice(Pending::ChooseNumber {
            player: ME,
            min: 0,
            max: 9,
            reason: NumberPrompt::Choice,
        });
        dial(&mut duel, 2);
        assert!(!would_be_target(&duel, obj(31)));
    }

    /// The X of an ability that pays for the spell is not the spell's, even
    /// where the view names the spell beside it: the note says who asks.
    #[test]
    fn another_objects_x_is_not_the_spells() {
        let asked_by = |source: ObjectId| {
            let mut duel = dialled(
                "Repeal",
                2,
                |view| view.with_battlefield(1, vec![of(31, 1, TypeSet::CREATURE, 2)]),
                |_| {},
            );
            duel.receive_question(
                Pending::ChooseNumber {
                    player: ME,
                    min: 0,
                    max: 9,
                    reason: NumberPrompt::X,
                },
                Some(Box::new(baylee_engine::engine::DecisionNote {
                    source: Some(source),
                    ..Default::default()
                })),
            );
            dial(&mut duel, 2);
            would_be_target(&duel, obj(31))
        };
        assert!(asked_by(SPELL));
        assert!(!asked_by(obj(32)));
    }

    /// The same on a real table: Repeal is announced with X = 2 at Grizzly
    /// Bears, and Saprazzan Cove, tapped to pay for it, asks how many storage
    /// counters to remove. Repeal's X lights the Bears and the Cove's does
    /// not, though both dials stand at two.
    #[test]
    fn a_storage_lands_x_lights_nothing_while_it_pays_for_the_spell() {
        use baylee_core::preset::{DeckEntry, SeatController, StartingCounter, StartingCounters};
        use baylee_engine::choice::PlayerAction;

        let entry = |name: &str| DeckEntry {
            card: baylee_cards::decks::by_name(name).expect("a pool card"),
            print: baylee_core::ids::PrintRef::new(0),
            rule_print: None,
            choices: baylee_core::card_metadata::DeckChoices::default(),
        };
        let mut preset =
            baylee_cards::decks::probe_preset(41, entry("Island").card).expect("a preset");
        preset.house_rules.starting_player = Some(0);
        preset.house_rules.starting_counters = vec![StartingCounters {
            seat: 0,
            permanent: 0,
            counters: vec![StartingCounter {
                // `counters::STORAGE`.
                kind: "custom:4".into(),
                amount: 2,
            }],
        }];
        for seat in &mut preset.seats {
            seat.controller = SeatController::Human { user_id: 0 };
            seat.starting_hand = Some(Vec::new());
        }
        preset.seats[0].starting_hand = Some(vec![entry("Repeal")]);
        preset.seats[0].starting_battlefield = vec![entry("Saprazzan Cove"), entry("Island")];
        preset.seats[1].starting_battlefield = vec![entry("Grizzly Bears")];
        let mut session = baylee_gamehost::Session::new(&preset).expect("a table");

        let mut lit_at_two = Vec::new();
        for _ in 0..60 {
            let pending = session.pending().clone();
            let player = pending.asked().expect("someone is asked");
            let (pending, view) = session
                .view_for_with_context(player)
                .expect("their question");
            let named = |name: &str| {
                view.battlefield
                    .iter()
                    .find(|o| o.name == name)
                    .map(|o| o.id)
            };
            let (bears, cove) = (named("Grizzly Bears"), named("Saprazzan Cove"));
            let action = match &pending {
                Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
                Pending::ChooseTargets { .. } => PlayerAction::ChooseTargets {
                    objects: bears.into_iter().collect(),
                    players: Vec::new(),
                },
                Pending::ChooseNumber { .. } => {
                    let note = session.question_note(ME).expect("the host says who asks");
                    let source = note.source.expect("and names it");
                    let mut duel = Duel::default();
                    duel.receive_view(view.clone());
                    duel.receive_question(pending.clone(), Some(Box::new(note)));
                    dial(&mut duel, 2);
                    let bears = bears.expect("the Bears stay on the table");
                    lit_at_two.push((Some(source) == cove, would_be_target(&duel, bears)));
                    if lit_at_two.len() == 2 {
                        break;
                    }
                    PlayerAction::ChooseNumber(2)
                }
                Pending::Priority { legal, .. } if view.casting.is_some() => {
                    let cove = cove.expect("the Cove");
                    match legal.abilities.iter().find(|(source, _)| *source == cove) {
                        Some((source, index)) => PlayerAction::ActivateAbility {
                            source: *source,
                            ability_index: *index,
                        },
                        None => PlayerAction::ActivateManaAbility { source: cove },
                    }
                }
                Pending::Priority { .. }
                    if player == ME && view.phase == baylee_view::Phase::FirstMain =>
                {
                    PlayerAction::CastSpell {
                        card: view.hand[0].id,
                    }
                }
                Pending::Priority { .. } => PlayerAction::PassPriority,
                other => panic!("unexpected question: {other:?}"),
            };
            session
                .act_slice(player, action, 0)
                .expect("an offered answer");
        }
        assert_eq!(
            lit_at_two,
            [(false, true), (true, false)],
            "(the Cove asks, the Bears are lit), for Repeal's X and then the Cove's"
        );
    }
}
