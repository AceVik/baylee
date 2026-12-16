//! The castability highlight against the engine, scene by scene.
//!
//! Every scene is a real engine table: a hand card, a board, and a moment
//! (the seat's own main phase, or the opponent's upkeep). Three answers are
//! set side by side:
//!
//! - what the client lights (`Duel::reachable`, and what the engine already
//!   offers as `castable`);
//! - **the engine's truth**: [`engine_can_cast`] searches the engine itself.
//!   It forks the game, activates the seat's mana abilities in every order
//!   (answering the sacrifice and colour questions on the way, every colour
//!   tried) and asks whether the card is then in `LegalActions::castable`.
//!   Nothing of the client's reading is in it;
//! - the expectation the scene was written with (`old` records what the
//!   highlight said before the affordability check was rebuilt).
//!
//! A card lit that the engine would refuse is a false positive and fails
//! every scene. A card the engine casts and the client does not light is a
//! false negative, and fails except where the scene is listed as a known gap
//! (`gap`), which names why.
use super::*;
use crate::activation_payment_tests::table_holding;
use crate::modesheet_tests::sync;
use baylee_core::mana::ManaColor;
use baylee_core::types::TypeSet;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::engine::Engine;
use baylee_engine::turn::Step;
use baylee_gamehost::RegistryLookup;

const ME: PlayerId = PlayerId::new(0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Moment {
    /// Seat 0's first main phase, empty stack.
    Main,
    /// The opponent's upkeep, seat 0 holding priority.
    TheirUpkeep,
}

struct Scene {
    name: &'static str,
    class: &'static str,
    mine: &'static [&'static str],
    theirs: &'static [&'static str],
    card: &'static str,
    moment: Moment,
    /// What the highlight said before the rebuild.
    old: bool,
    /// Lit today although the engine says no: never allowed.
    /// Engine says yes and the client still does not light it, and why.
    gap: Option<&'static str>,
}

const fn s(
    name: &'static str,
    class: &'static str,
    mine: &'static [&'static str],
    card: &'static str,
    old: bool,
) -> Scene {
    Scene {
        name,
        class,
        mine,
        theirs: &[],
        card,
        moment: Moment::Main,
        old,
        gap: None,
    }
}

impl Scene {
    const fn at(mut self, moment: Moment) -> Self {
        self.moment = moment;
        self
    }
    const fn against(mut self, theirs: &'static [&'static str]) -> Self {
        self.theirs = theirs;
        self
    }
    const fn gap(mut self, why: &'static str) -> Self {
        self.gap = Some(why);
        self
    }
}

#[allow(clippy::too_many_lines)] // the matrix is a table
fn scenes() -> Vec<Scene> {
    const BEARS: &str = "Grizzly Bears";
    let bears = BEARS;
    vec![
        // Controls: what must stay as it is.
        s(
            "bolt, one Mountain",
            "control",
            &["Mountain"],
            "Lightning Bolt",
            true,
        ),
        s(
            "bolt, two Forests (wrong colour)",
            "control",
            &["Forest", "Forest"],
            "Lightning Bolt",
            false,
        ),
        s(
            "wrath, three Plains (short)",
            "control",
            &["Plains", "Plains", "Plains"],
            "Wrath of God",
            false,
        ),
        s(
            "wrath, four Plains",
            "control",
            &["Plains", "Plains", "Plains", "Plains"],
            "Wrath of God",
            true,
        ),
        s(
            "wrath, four Plains, their upkeep",
            "control",
            &["Plains", "Plains", "Plains", "Plains"],
            "Wrath of God",
            false,
        )
        .at(Moment::TheirUpkeep),
        s(
            "bolt, one Mountain, their upkeep",
            "control",
            &["Mountain"],
            "Lightning Bolt",
            true,
        )
        .at(Moment::TheirUpkeep),
        s(
            "wrath, one Plains (short), their upkeep",
            "control",
            &["Plains"],
            "Wrath of God",
            false,
        )
        .at(Moment::TheirUpkeep),
        s(
            "creature, a Forest (short), their upkeep",
            "control",
            &["Forest"],
            BEARS,
            false,
        )
        .at(Moment::TheirUpkeep),
        s("bears, Forest alone", "control", &["Forest"], bears, false),
        s(
            "bears, Forest and Swamp",
            "control",
            &["Forest", "Swamp"],
            bears,
            true,
        ),
        s(
            "doom blade, no target",
            "control",
            &["Swamp", "Swamp"],
            "Doom Blade",
            false,
        ),
        s(
            "doom blade, a target",
            "control",
            &["Swamp", "Swamp"],
            "Doom Blade",
            true,
        )
        .against(&[BEARS]),
        // 1: sacrifice, fodder and board-dependent output.
        s(
            "altar + fodder pays the generic",
            "sacrifice",
            &["Ashnod's Altar", BEARS, "Forest"],
            bears,
            false,
        ),
        s(
            "altar + fodder, colour it cannot make",
            "sacrifice",
            &["Ashnod's Altar", BEARS, "Swamp"],
            "Doom Blade",
            false,
        )
        .against(&[BEARS]),
        s(
            "altar, no fodder",
            "sacrifice",
            &["Ashnod's Altar", "Forest"],
            bears,
            false,
        ),
        s(
            "phyrexian altar + fodder, any colour",
            "sacrifice",
            &["Phyrexian Altar", BEARS],
            "Lightning Bolt",
            false,
        ),
        s(
            "phyrexian tower + fodder",
            "sacrifice",
            &["Phyrexian Tower", BEARS],
            "Doom Blade",
            false,
        )
        .against(&[BEARS])
        .gap("the seat never sells a permanent for a dearer second mode (Havenwood, #165)"),
        s(
            "urza taps artifacts for blue",
            "board",
            &["Urza, Lord High Artificer", "Mind Stone", "Sol Ring"],
            "Pestermite",
            false,
        ),
        s(
            "no urza: no blue",
            "board",
            &["Mind Stone", "Sol Ring", "Bonesplitter"],
            "Pestermite",
            false,
        ),
        s(
            "gaea's cradle, two creatures",
            "board",
            &["Gaea's Cradle", BEARS, BEARS],
            bears,
            true,
        ),
        s(
            "gaea's cradle, one creature",
            "board",
            &["Gaea's Cradle", BEARS],
            bears,
            false,
        ),
        s(
            "priest of titania with archdruid",
            "board",
            &["Priest of Titania", "Elvish Archdruid"],
            "Eternal Witness",
            true,
        ),
        s(
            "priest of titania alone",
            "board",
            &["Priest of Titania"],
            "Eternal Witness",
            false,
        ),
        s(
            "springleaf drum taps a creature",
            "sacrifice",
            &["Springleaf Drum", BEARS, "Mountain"],
            "Doom Blade",
            false,
        )
        .against(&[BEARS]),
        s(
            "springleaf drum, no creature",
            "sacrifice",
            &["Springleaf Drum", "Mountain"],
            "Doom Blade",
            false,
        )
        .against(&[BEARS]),
        s(
            "cryptolith rite grants any colour",
            "board",
            &["Cryptolith Rite", BEARS],
            "Lightning Bolt",
            true,
        ),
        // 2: convoke and improvise.
        s(
            "chord of calling, three green creatures",
            "convoke",
            &[BEARS, BEARS, BEARS],
            "Chord of Calling",
            true,
        ),
        s(
            "siege wurm, two Forests and five creatures",
            "convoke",
            &["Forest", "Forest", BEARS, BEARS, BEARS, BEARS, BEARS],
            "Siege Wurm",
            false,
        ),
        s(
            "siege wurm, two Forests and four creatures",
            "convoke",
            &["Forest", "Forest", BEARS, BEARS, BEARS, BEARS],
            "Siege Wurm",
            false,
        ),
        s(
            "stoke, red creatures pay the red",
            "convoke",
            &["Goblin Piker", "Goblin Piker", BEARS, BEARS],
            "Stoke the Flames",
            true,
        ),
        s(
            "stoke, green creatures cannot pay red",
            "convoke",
            &[BEARS, BEARS, BEARS, BEARS],
            "Stoke the Flames",
            false,
        ),
        s(
            "reverse engineer, improvise with artifacts",
            "convoke",
            &[
                "Island",
                "Island",
                "Sensei's Divining Top",
                "Sensei's Divining Top",
                "Sensei's Divining Top",
            ],
            "Reverse Engineer",
            false,
        ),
        s(
            "reverse engineer, too few artifacts",
            "convoke",
            &[
                "Island",
                "Island",
                "Sensei's Divining Top",
                "Sensei's Divining Top",
            ],
            "Reverse Engineer",
            false,
        ),
        // 3: taxed mana abilities.
        s(
            "mystic gate fixes blue",
            "taxed",
            &["Mystic Gate", "Plains", "Plains"],
            "Pestermite",
            true,
        ),
        s(
            "fetid heath fixes black",
            "taxed",
            &["Fetid Heath", "Plains", "Plains"],
            "Doom Blade",
            true,
        )
        .against(&[BEARS]),
        s(
            "signet pays its own generic",
            "taxed",
            &["Azorius Signet", "Forest", "Forest"],
            "Pestermite",
            true,
        ),
        s(
            "signet cannot make UU",
            "taxed",
            &["Azorius Signet", "Forest", "Forest", "Forest", "Forest"],
            "Air Elemental",
            false,
        ),
        s(
            "cabal coffers counts swamps",
            "taxed",
            &["Cabal Coffers", "Swamp", "Swamp", "Swamp", "Swamp"],
            "Gray Merchant of Asphodel",
            false,
        ),
        s(
            "four swamps alone",
            "taxed",
            &["Swamp", "Swamp", "Swamp", "Swamp"],
            "Gray Merchant of Asphodel",
            false,
        ),
        // 4: converter chains.
        s(
            "signet into filter land",
            "chain",
            &["Plains", "Azorius Signet", "Mystic Gate"],
            "Lord of Atlantis",
            true,
        ),
        s(
            "signet into filter land, no plains",
            "chain",
            &["Azorius Signet", "Mystic Gate"],
            "Lord of Atlantis",
            false,
        ),
        s(
            "chord of calling, a Forest and two creatures",
            "convoke",
            &["Forest", BEARS, BEARS],
            "Chord of Calling",
            false,
        ),
        s(
            "siege wurm, seven creatures",
            "convoke",
            &[BEARS, BEARS, BEARS, BEARS, BEARS, BEARS, BEARS],
            "Siege Wurm",
            true,
        ),
        // 5: timing granted by another effect.
        s(
            "vedalken orrery, sorcery on their turn",
            "timing",
            &["Vedalken Orrery", "Plains", "Plains", "Plains", "Plains"],
            "Wrath of God",
            true,
        )
        .at(Moment::TheirUpkeep),
        s(
            "leyline of anticipation, sorcery on their turn",
            "timing",
            &[
                "Leyline of Anticipation",
                "Plains",
                "Plains",
                "Plains",
                "Plains",
            ],
            "Wrath of God",
            true,
        )
        .at(Moment::TheirUpkeep),
        s(
            "sigarda's aid, equipment on their turn",
            "timing",
            &["Sigarda's Aid", "Mountain", "Mountain"],
            "Bonesplitter",
            true,
        )
        .at(Moment::TheirUpkeep),
        s(
            "teferi grants flash to creature cards",
            "timing",
            &["Teferi, Mage of Zhalfir", "Forest", "Swamp"],
            BEARS,
            false,
        )
        .at(Moment::TheirUpkeep),
        s(
            "quick sliver grants flash to slivers",
            "timing",
            &["Quick Sliver", "Forest", "Forest"],
            "Muscle Sliver",
            true,
        )
        .at(Moment::TheirUpkeep),
        s(
            "creature at their upkeep, no grant",
            "timing",
            &["Forest", "Swamp"],
            BEARS,
            false,
        )
        .at(Moment::TheirUpkeep),
        // More fodder, and the controls that pin it.
        s(
            "urza and one rock: the rock cannot pay twice",
            "board",
            &["Urza, Lord High Artificer", "Mind Stone"],
            "Pestermite",
            false,
        ),
        s(
            "drum and one creature: one mana",
            "sacrifice",
            &["Springleaf Drum", BEARS],
            "Mind Stone",
            false,
        ),
        s(
            "altar, one creature: two mana, three wanted",
            "sacrifice",
            &["Ashnod's Altar", BEARS],
            "Chromatic Lantern",
            false,
        ),
        s(
            "altar, two creatures: sacrificed twice",
            "sacrifice",
            &["Ashnod's Altar", BEARS, BEARS],
            "Chromatic Lantern",
            false,
        )
        .gap("one source a permanent: a repeatable sacrifice counts once"),
        s(
            "altar, three creatures, two Forests",
            "sacrifice",
            &["Ashnod's Altar", BEARS, BEARS, BEARS, "Forest", "Forest"],
            "Eternal Witness",
            false,
        ),
        // 4 again: two converters in a row.
        s(
            "two signets into a lord",
            "chain",
            &["Plains", "Azorius Signet", "Dimir Signet"],
            "Lord of Atlantis",
            true,
        ),
        s(
            "two signets, no feed",
            "chain",
            &["Azorius Signet", "Dimir Signet"],
            "Lord of Atlantis",
            false,
        ),
        // Never lit: what only looks payable.
        s(
            "altar and fodder, no black anywhere",
            "sacrifice",
            &["Ashnod's Altar", BEARS],
            "Doom Blade",
            false,
        )
        .against(&[BEARS]),
        s(
            "two altars, one creature, four wanted",
            "sacrifice",
            &["Ashnod's Altar", "Ashnod's Altar", BEARS, "Forest"],
            "Solemn Simulacrum",
            false,
        ),
        s(
            "two altars, one creature, three wanted",
            "sacrifice",
            &["Ashnod's Altar", "Ashnod's Altar", BEARS, "Forest"],
            "Chromatic Lantern",
            false,
        ),
        s(
            "two drums, one creature, three wanted",
            "sacrifice",
            &["Springleaf Drum", "Springleaf Drum", BEARS, "Mountain"],
            "Chromatic Lantern",
            false,
        ),
        s(
            "two drums, two creatures, three wanted",
            "sacrifice",
            &[
                "Springleaf Drum",
                "Springleaf Drum",
                BEARS,
                BEARS,
                "Mountain",
            ],
            "Chromatic Lantern",
            false,
        ),
        s(
            "convoke needs creatures that are not mana sources",
            "convoke",
            &["Llanowar Elves", "Llanowar Elves"],
            "Siege Wurm",
            false,
        ),
        // One permanent, one use: never counted for two payments.
        s(
            "altar's creature is also a convoker",
            "double",
            &[
                "Ashnod's Altar",
                BEARS,
                "Forest",
                "Forest",
                "Forest",
                "Forest",
            ],
            "Siege Wurm",
            false,
        ),
        s(
            "urza's artifact is also an improviser",
            "double",
            &[
                "Urza, Lord High Artificer",
                "Sensei's Divining Top",
                "Sensei's Divining Top",
                "Island",
                "Island",
            ],
            "Reverse Engineer",
            false,
        ),
        s(
            "urza's artifact improvises when urza is not needed",
            "double",
            &[
                "Urza, Lord High Artificer",
                "Sensei's Divining Top",
                "Sensei's Divining Top",
                "Sensei's Divining Top",
                "Island",
                "Island",
            ],
            "Reverse Engineer",
            false,
        ),
    ]
}

fn to_their_upkeep(engine: &mut Engine<RegistryLookup>) {
    for _ in 0..200 {
        let pending = engine.pending().clone();
        let player = pending.asked().expect("someone is asked");
        if matches!(pending, Pending::Priority { .. })
            && player == ME
            && engine.state().turn.active != ME
            && engine.state().turn.step == Step::Upkeep
        {
            return;
        }
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers { attackers: vec![] },
            other => panic!("unexpected fixture question: {other:?}"),
        };
        engine.apply(player, action).expect("an offered answer");
    }
    panic!("the opponent's upkeep was not reached");
}

/// The table of `scene`, with `played` applied: the engine cannot be forked
/// in the middle of a question, so every branch of the search is a replay of
/// its answers from the (deterministic) start.
fn replayed(scene: &Scene, played: &[PlayerAction]) -> Engine<RegistryLookup> {
    let mut engine = table_holding(scene.mine, scene.theirs, &[scene.card]);
    if scene.moment == Moment::TheirUpkeep {
        to_their_upkeep(&mut engine);
    }
    for action in played {
        engine
            .apply(ME, action.clone())
            .unwrap_or_else(|e| panic!("{action:?} refused on replay: {e:?}"));
    }
    engine
}

fn hand_card(engine: &Engine<RegistryLookup>, name: &str) -> ObjectId {
    let view = baylee_gamehost::player_view(
        engine.state(),
        ME,
        0,
        Some(engine.pending()),
        &baylee_gamehost::SeatContext::default(),
        &[],
    );
    view.hand
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("{name} is in seat 0's hand"))
        .id
}

/// Whether the engine itself can bring `card` to castable by making mana
/// alone: every mana ability, every order, every colour, the first objects
/// the engine offers for a sacrifice. Depth-limited.
fn engine_can_cast(scene: &Scene, played: &[PlayerAction], card: ObjectId, depth: u32) -> bool {
    let engine = replayed(scene, played);
    let next = |action: PlayerAction, depth: u32| {
        let mut played = played.to_vec();
        played.push(action);
        engine_can_cast(scene, &played, card, depth)
    };
    match engine.pending() {
        Pending::Priority { player, legal } if *player == ME => {
            if legal.castable.contains(&card) {
                return true;
            }
            if depth == 0 {
                return false;
            }
            let view = baylee_gamehost::player_view(
                engine.state(),
                ME,
                0,
                Some(engine.pending()),
                &baylee_gamehost::SeatContext::default(),
                &[],
            );
            let moves: Vec<PlayerAction> = legal
                .mana_abilities
                .iter()
                .map(|&source| PlayerAction::ActivateManaAbility { source })
                .chain(
                    legal
                        .abilities
                        .iter()
                        .filter(|&&(source, index)| {
                            baylee_ai::is_mana_ability(&view, source, index)
                        })
                        .map(|&(source, index)| PlayerAction::ActivateAbility {
                            source,
                            ability_index: index,
                        }),
                )
                .collect();
            moves.into_iter().any(|action| next(action, depth - 1))
        }
        Pending::ChooseColor { options, .. } => options
            .iter()
            .any(|&color: &ManaColor| next(PlayerAction::ChooseColor(color), depth)),
        Pending::ChooseCards { options, min, .. } => next(
            PlayerAction::ChooseObjects {
                objects: options.iter().copied().take(usize::from(*min)).collect(),
            },
            depth,
        ),
        other => {
            baylee_engine::choice::timeout_answer(other).is_some_and(|answer| next(answer, depth))
        }
    }
}

fn stack_len(engine: &Engine<RegistryLookup>) -> usize {
    engine
        .state()
        .zones
        .list(baylee_engine::zone::ZoneLocation::Stack)
        .len()
}

/// What a player who only wants the spell answers to the questions a cast
/// asks on the way: the first objects offered (a creature to sacrifice, a
/// target), every creature or artifact a convoke or improvise question
/// offers, the first colour.
fn answer_on_the_way(pending: &Pending) -> Option<PlayerAction> {
    match pending {
        Pending::ChooseCards { options, min, .. } => Some(PlayerAction::ChooseObjects {
            objects: options.iter().copied().take(usize::from(*min)).collect(),
        }),
        Pending::ChooseTargets {
            options,
            player_options,
            min,
            max,
            reason,
            ..
        } => {
            let take = if matches!(reason, baylee_engine::choice::TargetPrompt::Convoke) {
                *max as usize
            } else {
                *min as usize
            };
            Some(PlayerAction::ChooseTargets {
                objects: options.iter().copied().take(take).collect(),
                players: player_options
                    .iter()
                    .copied()
                    .take(take.saturating_sub(options.len()))
                    .collect(),
            })
        }
        Pending::ChooseNumber { min, .. } => Some(PlayerAction::ChooseNumber(*min)),
        other => baylee_engine::choice::timeout_answer(other)
            .filter(|a| !matches!(a, PlayerAction::PassPriority)),
    }
}

/// Whether a click on the card, taken through the client's own path (the
/// arming, the run's taps, the cast, each question answered on the way),
/// puts the spell on the engine's stack.
fn click_casts(scene: &Scene) -> bool {
    let stalled = click_stalls(scene);
    if let Some(why) = &stalled {
        eprintln!("STALL {}: {why}", scene.name);
    }
    stalled.is_none()
}

fn click_stalls(scene: &Scene) -> Option<String> {
    let mut engine = replayed(scene, &[]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let card = hand_card(&engine, scene.card);
    let before = stack_len(&engine);
    input::activate_card(&mut duel, card);
    if duel.cast_menu.is_some() {
        input::pick_choice(&mut duel, 0);
    }
    if duel.armed.is_some() {
        input::fire_armed(&mut duel);
    }
    for _ in 0..60 {
        if stack_len(&engine) > before {
            return duel
                .last_error
                .as_ref()
                .map(|error| format!("cast, with an error showing: {error:?}"));
        }
        advance_mana_run(&mut duel);
        take_the_chosen_cast_mode(&mut duel);
        let sent = std::mem::take(&mut duel.outbox);
        if sent.is_empty() {
            let Some(answer) = answer_on_the_way(engine.pending()) else {
                return Some(format!(
                    "nothing to answer ({:?}, run {}, pool {:?}): {:.60}",
                    duel.last_error,
                    duel.mana_run.is_some(),
                    duel.view
                        .as_ref()
                        .and_then(|v| v.seat(ME))
                        .map(|s| s.mana_pool),
                    format!("{:?}", engine.pending())
                ));
            };
            if let Err(e) = engine.apply(ME, answer.clone()) {
                return Some(format!("{answer:?} refused: {e:?}"));
            }
        }
        for action in sent {
            if let Err(e) = engine.apply(ME, action.clone()) {
                return Some(format!("{action:?} refused: {e:?}"));
            }
        }
        sync(&mut duel, &engine);
    }
    Some("never reached the stack".into())
}

/// The verdicts for one scene: `(lit, truth, clicked)`.
fn verdict(scene: &Scene) -> (bool, bool, bool) {
    let engine = replayed(scene, &[]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let card = hand_card(&engine, scene.card);
    let lit = duel.reachable.contains(&card)
        || duel
            .interaction
            .as_ref()
            .and_then(Interaction::legal_actions)
            .is_some_and(|legal| legal.castable.contains(&card));
    let clicked = lit && click_casts(scene);
    (lit, engine_can_cast(scene, &[], card, 7), clicked)
}

#[test]
fn the_highlight_agrees_with_the_engine() {
    let mut bad = Vec::new();
    println!(
        "{:<48} {:<9} {:<5} {:<5} {:<5} {:<5}",
        "scene", "class", "old", "now", "click", "truth"
    );
    for scene in scenes() {
        let (lit, truth, clicked) = verdict(&scene);
        println!(
            "{:<48} {:<9} {:<5} {:<5} {:<5} {:<5}{}",
            scene.name,
            scene.class,
            scene.old,
            lit,
            clicked,
            truth,
            scene
                .gap
                .map_or(String::new(), |why| format!("  gap: {why}"))
        );
        if lit && !truth {
            bad.push(format!("{}: FALSE POSITIVE", scene.name));
        }
        if lit && !clicked {
            bad.push(format!(
                "{}: lit, and the click does not cast it",
                scene.name
            ));
        }
        if !lit && truth && scene.gap.is_none() {
            bad.push(format!("{}: false negative", scene.name));
        }
        if scene.gap.is_some() && lit == truth {
            bad.push(format!("{}: listed as a gap but agrees now", scene.name));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The cost of lighting a hand, per evaluation of [`reach::reachable`], which
/// runs on every view change. `cargo test -p baylee-client-table --release
/// --lib hand_evaluation_cost -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn hand_evaluation_cost() {
    const HAND: &[&str] = &[
        "Lightning Bolt",
        "Grizzly Bears",
        "Doom Blade",
        "Wrath of God",
        "Eternal Witness",
        "Pestermite",
        "Gray Merchant of Asphodel",
    ];
    let boards: &[(&str, &[&str])] = &[
        (
            "eight basic lands",
            &[
                "Mountain", "Forest", "Swamp", "Plains", "Island", "Mountain", "Forest", "Swamp",
            ],
        ),
        (
            "lands, a signet, a filter land, a Cradle",
            &[
                "Mountain",
                "Forest",
                "Swamp",
                "Plains",
                "Island",
                "Azorius Signet",
                "Mystic Gate",
                "Gaea's Cradle",
                BEARS_NAME,
            ],
        ),
        (
            "lands, an Altar, Urza and Springleaf Drum, five creatures and rocks",
            &[
                "Mountain",
                "Forest",
                "Swamp",
                "Ashnod's Altar",
                "Urza, Lord High Artificer",
                "Springleaf Drum",
                "Mind Stone",
                "Sol Ring",
                BEARS_NAME,
                BEARS_NAME,
                BEARS_NAME,
                BEARS_NAME,
                BEARS_NAME,
            ],
        ),
    ];
    for (name, board) in boards {
        let mut engine = table_holding(board, &[BEARS_NAME], HAND);
        let _ = &mut engine;
        let mut duel = Duel::default();
        sync(&mut duel, &engine);
        let rounds = 300;
        let start = std::time::Instant::now();
        let mut lit = 0;
        for _ in 0..rounds {
            lit = std::hint::black_box(crate::reach::reachable(&duel)).len();
        }
        let each = start.elapsed() / rounds;
        println!("{name}: {each:?} per hand of {} ({lit} lit)", HAND.len());
    }
}

const BEARS_NAME: &str = "Grizzly Bears";

/// A card whose front is a sorcery-speed creature and whose other half is an
/// instant that costs more (an adventure): on an opponent's turn the engine
/// may name the card as payable for the half it can cast, and lands that pay
/// only the front must not light it.
#[test]
fn a_front_the_lands_pay_is_not_lit_when_only_a_dearer_instant_half_is_castable() {
    use baylee_core::color::Color;
    let basic = |color: Color| match color {
        Color::White => "Plains",
        Color::Blue => "Island",
        Color::Black => "Swamp",
        Color::Red => "Mountain",
        Color::Green => "Forest",
    };
    let mut found = 0;
    for def in baylee_cards::all().filter(|def| def.faces.len() == 2) {
        let (front, half) = (&def.faces[0], &def.faces[1]);
        let one = |face: &baylee_cards_dsl::FaceDef| {
            let colors = face.mana_cost.colors();
            Color::ALL
                .into_iter()
                .find(|c| colors.contains(*c))
                .filter(|_| colors.len() == 1 && !face.mana_cost.has_variable())
        };
        if !front.types.contains(TypeSet::CREATURE)
            || def
                .keywords_for_face(0)
                .contains(baylee_cards_dsl::KeywordSet::FLASH)
            || half.types != TypeSet::INSTANT
            || half.mana_cost.cmc() <= front.mana_cost.cmc()
            || one(front).is_none()
            || one(front) != one(half)
            || baylee_cards::decks::by_name(front.name).is_none()
        {
            continue;
        }
        let land = basic(one(front).expect("one colour"));
        let board: Vec<&'static str> = vec![land; front.mana_cost.cmc() as usize];
        let scene = Scene {
            name: "an adventure",
            class: "timing",
            mine: Box::leak(board.into_boxed_slice()),
            theirs: &[GRIZZLY],
            card: Box::leak(front.name.to_string().into_boxed_str()),
            moment: Moment::TheirUpkeep,
            old: false,
            gap: None,
        };
        let (lit, truth, _) = verdict(&scene);
        println!("{}: lit {lit}, engine {truth}", scene.card);
        assert!(
            !lit || truth,
            "{} is lit and the engine refuses it",
            scene.card
        );
        found += 1;
        if found == 6 {
            break;
        }
    }
    assert!(found > 0, "the pool has such a card");
}

const GRIZZLY: &str = "Grizzly Bears";
