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

/// Where the card under test waits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Zone {
    Hand,
    /// Seat 0's commander, in the command zone of a Commander game.
    Command,
}

/// What the scene pays for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Deed {
    /// Casting the card.
    Cast,
    /// Suspending the card from the hand (CR 702.62a).
    Suspend,
    /// Foretelling the card from the hand (CR 702.143a).
    Foretell,
    /// The non-mana ability of the permanent named `card`, in `mine`.
    Ability,
}

struct Scene {
    name: &'static str,
    class: &'static str,
    mine: &'static [&'static str],
    theirs: &'static [&'static str],
    card: &'static str,
    /// Other cards in seat 0's hand beside the card.
    held: &'static [&'static str],
    /// Seat 0 starts the game, so its hand holds the card and `held` and
    /// nothing drawn beside them.
    exact_hand: bool,
    zone: Zone,
    deed: Deed,
    /// Cards in seat 0's graveyard.
    graveyard: &'static [&'static str],
    /// Seat 0's commander, beside a card under test cast from the hand.
    commander_beside: Option<&'static str>,
    /// Seat 0 starts with an emblem.
    emblem: bool,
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
        held: &[],
        exact_hand: false,
        zone: Zone::Hand,
        deed: Deed::Cast,
        graveyard: &[],
        commander_beside: None,
        emblem: false,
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
    /// Seat 0's hand is the card and `held`, and nothing it drew.
    const fn holding(mut self, held: &'static [&'static str]) -> Self {
        self.held = held;
        self.exact_hand = true;
        self
    }
    const fn buried(mut self, graveyard: &'static [&'static str]) -> Self {
        self.graveyard = graveyard;
        self
    }
    const fn led_by(mut self, commander: &'static str) -> Self {
        self.commander_beside = Some(commander);
        self
    }
    const fn with_emblem(mut self) -> Self {
        self.emblem = true;
        self
    }
    const fn paying(mut self, deed: Deed) -> Self {
        self.deed = deed;
        self
    }
    const fn commander(mut self) -> Self {
        self.zone = Zone::Command;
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
    let mut hand: Vec<&str> = scene.held.to_vec();
    if scene.zone == Zone::Hand && scene.deed != Deed::Ability {
        hand.insert(0, scene.card);
    }
    let mut engine = if scene.zone == Zone::Command
        || scene.exact_hand
        || scene.emblem
        || scene.commander_beside.is_some()
        || !scene.graveyard.is_empty()
    {
        scene_table(scene, &hand)
    } else {
        table_holding(scene.mine, scene.theirs, &hand)
    };
    if scene.moment == Moment::TheirUpkeep {
        to_their_upkeep(&mut engine);
    }
    for action in played {
        // A question of the opponent's on the way (the target of its Blood
        // Artist's trigger) is answered by the opponent.
        let asked = engine.pending().asked().unwrap_or(ME);
        engine
            .apply(asked, action.clone())
            .unwrap_or_else(|e| panic!("{action:?} refused on replay: {e:?}"));
    }
    engine
}

/// [`table_holding`] for a scene of its own: in a Commander game with the
/// card in seat 0's command zone ([`Zone::Command`]), and with seat 0
/// starting, so it draws nothing beside `hand` ([`Scene::exact_hand`]).
fn scene_table(scene: &Scene, hand: &[&str]) -> Engine<RegistryLookup> {
    let entry = |name| baylee_core::preset::DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("{name} is registered")),
        print: baylee_core::ids::PrintRef::new(0),
    };
    let mut preset =
        baylee_cards::decks::probe_preset(41, entry("Forest").card).expect("a probe preset");
    for seat in &mut preset.seats {
        seat.starting_hand = Some(vec![]);
        seat.starting_battlefield.clear();
    }
    preset.seats[0].starting_battlefield = scene.mine.iter().map(|name| entry(name)).collect();
    preset.seats[1].starting_battlefield = scene.theirs.iter().map(|name| entry(name)).collect();
    preset.seats[0].starting_hand = Some(hand.iter().map(|name| entry(name)).collect());
    if scene.zone == Zone::Command {
        preset.format = baylee_core::preset::FormatId::Commander;
        preset.seats[0].commanders = vec![entry(scene.card)];
    }
    if let Some(commander) = scene.commander_beside {
        preset.format = baylee_core::preset::FormatId::Commander;
        preset.seats[0].commanders = vec![entry(commander)];
    }
    if scene.emblem {
        preset.seats[0].emblems = vec!["boss:test-emblem".to_string()];
    }
    if !scene.graveyard.is_empty() {
        let scenario = preset
            .house_rules
            .scenario
            .get_or_insert_with(Default::default);
        scenario
            .starting_graveyards
            .push(baylee_core::preset::SeatGraveyard {
                seat: 0,
                cards: scene.graveyard.iter().map(|name| entry(name)).collect(),
            });
    }
    if scene.exact_hand {
        preset.house_rules.starting_player = Some(0);
    }
    let mut engine = Engine::new(&preset, RegistryLookup).expect("a scene table");
    for _ in 0..200 {
        let pending = engine.pending().clone();
        let player = pending.asked().expect("someone is asked");
        if matches!(pending, Pending::Priority { .. })
            && player == ME
            && engine.state().turn.active == player
            && engine.state().turn.step == Step::Main
        {
            if scene.exact_hand {
                let view = baylee_gamehost::player_view(
                    engine.state(),
                    ME,
                    0,
                    Some(engine.pending()),
                    &baylee_gamehost::SeatContext::default(),
                    &[],
                );
                assert_eq!(view.hand.len(), hand.len(), "{}: nothing drawn", scene.name);
            }
            return engine;
        }
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers { attackers: vec![] },
            other => panic!("unexpected fixture question: {other:?}"),
        };
        engine.apply(player, action).expect("an offered answer");
    }
    panic!("no main phase");
}

/// The card under test: in seat 0's hand, or in its command zone.
fn scene_card(engine: &Engine<RegistryLookup>, scene: &Scene) -> ObjectId {
    waiting(engine, scene)
        .unwrap_or_else(|| panic!("{} waits in seat 0's {:?}", scene.card, scene.zone))
}

/// The card under test where it waits to be cast, while it is still there.
fn waiting(engine: &Engine<RegistryLookup>, scene: &Scene) -> Option<ObjectId> {
    let view = baylee_gamehost::player_view(
        engine.state(),
        ME,
        0,
        Some(engine.pending()),
        &baylee_gamehost::SeatContext::default(),
        &[],
    );
    let name = scene.card;
    if scene.deed == Deed::Ability {
        return view
            .battlefield
            .iter()
            .find(|o| o.controller == ME && o.name == name)
            .map(|o| o.id);
    }
    match scene.zone {
        Zone::Hand => view.hand.iter().find(|c| c.name == name).map(|c| c.id),
        Zone::Command => view
            .command
            .first()
            .and_then(|zone| zone.iter().find(|o| o.name == name))
            .map(|o| o.id),
    }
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
            let view = baylee_gamehost::player_view(
                engine.state(),
                ME,
                0,
                Some(engine.pending()),
                &baylee_gamehost::SeatContext::default(),
                &[],
            );
            if offered(scene, &view, legal, card) {
                return true;
            }
            if depth == 0 {
                return false;
            }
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
        // One object asked for (a creature to sacrifice, a card to discard):
        // whichever the player picks.
        Pending::ChooseCards { options, min, .. } if *min == 1 => options.iter().any(|&object| {
            next(
                PlayerAction::ChooseObjects {
                    objects: vec![object],
                },
                depth,
            )
        }),
        Pending::ChooseCards { options, min, .. } => next(
            PlayerAction::ChooseObjects {
                objects: options.iter().copied().take(usize::from(*min)).collect(),
            },
            depth,
        ),
        // Anything else on the way (a trigger's target, whoever's it is) as
        // the click answers it.
        other => {
            answer_on_the_way(other, card, 0, &mut 0).is_some_and(|answer| next(answer, depth))
        }
    }
}

/// Whether the engine offers the scene's deed with the pool as it stands.
fn offered(
    scene: &Scene,
    view: &baylee_view::PlayerView,
    legal: &baylee_engine::choice::LegalActions,
    card: ObjectId,
) -> bool {
    match scene.deed {
        Deed::Cast => legal.castable.contains(&card),
        Deed::Suspend => legal.suspendable.contains(&card),
        Deed::Foretell => legal.foretellable.contains(&card),
        Deed::Ability => legal.abilities.iter().any(|&(source, index)| {
            source == card && !baylee_ai::is_mana_ability(view, source, index)
        }),
    }
}

/// Whether the client lights the scene's deed: offers it, or offers to make
/// the mana for it.
fn lights(duel: &Duel, scene: &Scene, card: ObjectId) -> bool {
    let (Some(view), Some(legal)) = (
        duel.view.as_ref(),
        duel.interaction
            .as_ref()
            .and_then(Interaction::legal_actions),
    ) else {
        return false;
    };
    offered(scene, view, legal, card)
        || match scene.deed {
            Deed::Cast => duel.reachable.contains(&card),
            Deed::Suspend => crate::reach::suspend_reach(duel).contains(&card),
            Deed::Foretell => crate::foretell_mana_for(duel, card).is_some(),
            Deed::Ability => crate::reach::ability_reach(duel).contains(&card),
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
/// asks on the way: objects offered (a creature to sacrifice, a card to
/// discard), the `pick`th onward, never the spell itself while anything
/// else is offered; the first target; every creature or artifact a convoke
/// or improvise question offers; the first colour. `offered` learns how
/// many objects a question offered, so the caller can try every pick.
fn answer_on_the_way(
    pending: &Pending,
    spell: ObjectId,
    pick: usize,
    offered: &mut usize,
) -> Option<PlayerAction> {
    match pending {
        Pending::ChooseCards { options, min, .. } => {
            let min = usize::from(*min);
            let mut realistic: Vec<ObjectId> =
                options.iter().copied().filter(|&o| o != spell).collect();
            if realistic.len() < min {
                realistic = options.clone();
            }
            *offered = (*offered).max(realistic.len());
            let len = realistic.len().max(1);
            Some(PlayerAction::ChooseObjects {
                objects: (0..min.min(realistic.len()))
                    .map(|i| realistic[(pick + i) % len])
                    .collect(),
            })
        }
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
        // The way the click lit: the card's ordinary cast.
        Pending::ChooseCastMode { options, .. } => Some(PlayerAction::ChooseMode(
            options
                .iter()
                .position(|o| matches!(o.kind, baylee_engine::choice::CastModeKind::Normal))
                .unwrap_or(0),
        )),
        other => baylee_engine::choice::timeout_answer(other)
            .filter(|a| !matches!(a, PlayerAction::PassPriority)),
    }
}

/// Whether a click on the card, taken through the client's own path (the
/// arming, the run's taps, the cast, each question answered on the way),
/// puts the spell on the engine's stack, whichever object the player picks
/// where a question offers several (the spell itself aside).
fn click_casts(scene: &Scene) -> bool {
    let mut pick = 0;
    loop {
        let mut offered = 0;
        let stalled = click_stalls(scene, pick, &mut offered);
        if let Some(why) = &stalled {
            eprintln!("STALL {} (pick {pick}): {why}", scene.name);
            return false;
        }
        pick += 1;
        if pick >= offered {
            return true;
        }
    }
}

fn click_stalls(scene: &Scene, pick: usize, offered: &mut usize) -> Option<String> {
    let mut engine = replayed(scene, &[]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let card = scene_card(&engine, scene);
    let before = stack_len(&engine);
    input::activate_card(&mut duel, card);
    if duel.cast_menu.is_some() {
        input::pick_choice(&mut duel, 0);
    }
    if duel.armed.is_some() {
        input::fire_armed(&mut duel);
    }
    for _ in 0..60 {
        // On the stack, and not a trigger the taps set off while the card
        // still waits where it was.
        if stack_len(&engine) > before && waiting(&engine, scene).is_none() {
            return duel
                .last_error
                .as_ref()
                .map(|error| format!("cast, with an error showing: {error:?}"));
        }
        advance_mana_run(&mut duel);
        take_the_chosen_cast_mode(&mut duel);
        let sent = std::mem::take(&mut duel.outbox);
        if sent.is_empty() {
            let Some(answer) = answer_on_the_way(engine.pending(), card, pick, offered) else {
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
            // The opponent answers its own questions (its trigger's target).
            let asked = engine.pending().asked().unwrap_or(ME);
            if let Err(e) = engine.apply(asked, answer.clone()) {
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
    let card = scene_card(&engine, scene);
    let lit = lights(&duel, scene, card);
    // The click is driven for a cast; a suspend, a foretell or an ability is
    // held to the engine's word alone.
    let clicked = lit && (scene.deed != Deed::Cast || click_casts(scene));
    (lit, engine_can_cast(scene, &[], card, 7), clicked)
}

#[test]
fn the_highlight_agrees_with_the_engine() {
    agree(scenes());
}

/// The scenes of the review of #622, apart so they run on their own:
/// `cargo test -p baylee-client-table --lib review_scenes`.
#[test]
fn the_review_scenes_agree_with_the_engine() {
    agree(review_scenes());
}

#[allow(clippy::too_many_lines)] // the matrix is a table
fn review_scenes() -> Vec<Scene> {
    const BEARS: &str = "Grizzly Bears";
    // The click on a commander plans and casts its front; a commander the
    // engine names only for another way (its adventure, on an opponent's
    // turn) is not lit from the command zone.
    const COMMANDER_ADVENTURE: &str =
        "a commander castable only as its adventure is not reached for from the command zone";
    vec![
        // 1: a commander whose front is sorcery-speed and whose adventure is
        // an instant, on the opponent's turn: the engine names it payable
        // for the adventure, and the lands pay the front.
        s(
            "commander adventure: the front on their turn",
            "commander",
            &["Forest", "Island", "Mountain"],
            "Beluna Grandsquall",
            false,
        )
        .commander()
        .at(Moment::TheirUpkeep),
        s(
            "commander adventure: bofur's front on their turn",
            "commander",
            &["Plains", BEARS],
            "Bofur, Reliable Guardian",
            false,
        )
        .commander()
        .at(Moment::TheirUpkeep),
        s(
            "commander adventure: james's front on their turn",
            "commander",
            &["Island", "Island", "Island"],
            "James, Wandering Dad",
            false,
        )
        .commander()
        .at(Moment::TheirUpkeep)
        .gap(COMMANDER_ADVENTURE),
        s(
            "commander adventure: the instant half paid on their turn",
            "commander",
            &[
                "Forest", "Island", "Mountain", "Forest", "Island", "Mountain",
            ],
            "Beluna Grandsquall",
            false,
        )
        .commander()
        .at(Moment::TheirUpkeep)
        .gap(COMMANDER_ADVENTURE),
        s(
            "commander adventure: the front on our turn",
            "commander",
            &["Forest", "Island", "Mountain"],
            "Beluna Grandsquall",
            false,
        )
        .commander(),
        // 2: a convoking creature never pays a converter's cost.
        s(
            "convoke helper does not feed a signet",
            "convoke",
            &["Azorius Signet", BEARS],
            "Ephemeral Shields",
            false,
        ),
        // 3: a discard cost never discards the spell itself.
        s(
            "skirge familiar, the spell the only card",
            "discard",
            &["Swamp", "Skirge Familiar"],
            "Doom Blade",
            false,
        )
        .against(&[BEARS])
        .holding(&[]),
        s(
            "skirge familiar, another card to discard",
            "discard",
            &["Swamp", "Skirge Familiar"],
            "Doom Blade",
            false,
        )
        .against(&[BEARS])
        .holding(&["Forest"]),
        // 5a: a creature tapped for its own mana and then sacrificed.
        s(
            "altar sacrifices the elf after its tap",
            "sacrifice",
            &["Ashnod's Altar", "Llanowar Elves", "Forest"],
            "Eternal Witness",
            false,
        ),
        s(
            "altar and an elf for a colourless three",
            "sacrifice",
            &["Ashnod's Altar", "Llanowar Elves", "Forest"],
            "Chromatic Lantern",
            false,
        ),
        s(
            "altar and an elf for a green three",
            "sacrifice",
            &["Ashnod's Altar", "Llanowar Elves", "Forest"],
            "Kalonian Tusker",
            false,
        ),
        // The Altar's mana feeds a Signet, so the chain is Altar, Signet,
        // Elves; the Altar's sacrifice can only be the Elves, gone before
        // their tap (`PlanLandGone`, mana floating, the Elves dead). Withheld
        // rather than planned in that order; the engine casts it in no order
        // either (the Elves' green would pay the Signet's {1}).
        s(
            "altar feeds a signet, the elf taps after",
            "sacrifice",
            &["Ashnod's Altar", "Azorius Signet", "Llanowar Elves"],
            "Growth Spiral",
            false,
        ),
        s(
            "altar feeds a signet, the elf taps after, a creature",
            "sacrifice",
            &["Ashnod's Altar", "Azorius Signet", "Llanowar Elves"],
            "Coiling Oracle",
            false,
        ),
        // 5b: a sacrifice whose death sets off a trigger, before a
        // sorcery-speed cast; and an instant, which the trigger does not stop.
        s(
            "altar sacrifices solemn before a creature",
            "sacrifice",
            &["Ashnod's Altar", "Solemn Simulacrum", "Forest"],
            BEARS,
            false,
        ),
        s(
            "altar sacrifice under their blood artist",
            "sacrifice",
            &["Ashnod's Altar", BEARS, "Forest"],
            BEARS,
            false,
        )
        .against(&["Blood Artist"]),
        s(
            "altar sacrifices solemn before an instant",
            "sacrifice",
            &["Ashnod's Altar", "Solemn Simulacrum", "Swamp"],
            "Doom Blade",
            false,
        )
        .against(&[BEARS]),
        s(
            "altar sacrifice under their blood artist, an instant",
            "sacrifice",
            &["Ashnod's Altar", BEARS, "Swamp"],
            "Doom Blade",
            false,
        )
        .against(&["Blood Artist", BEARS]),
        s(
            "altar sacrifices our blood artist, an instant",
            "sacrifice",
            &["Ashnod's Altar", "Blood Artist", "Swamp"],
            "Doom Blade",
            false,
        )
        .against(&[BEARS]),
        // A permanent that sacrifices itself asks nothing: it is paid in the
        // window the cast opens, after the cast, so a trigger waits.
        s(
            "lotus petal beside solemn pays a creature",
            "sacrifice",
            &["Lotus Petal", "Forest", "Solemn Simulacrum"],
            BEARS,
            false,
        ),
        // 2 again: a land feeds the Signet and the creatures convoke the rest.
        s(
            "a land feeds a signet, creatures convoke the rest",
            "convoke",
            &[
                "Forest",
                "Golgari Signet",
                BEARS,
                BEARS,
                BEARS,
                BEARS,
                BEARS,
            ],
            "Siege Wurm",
            false,
        )
        .gap("a convoke plan through a converter is not planned (helpers never pay one)"),
        // A: a plan with a tap that asks runs before the cast, so any trigger
        // its taps set off stands on the stack and stops a sorcery.
        s(
            "city of brass beside an altar, a sorcery",
            "trigger",
            &["City of Brass", "Ashnod's Altar", BEARS],
            "Rampant Growth",
            false,
        ),
        s(
            "skirge discards under their megrim, a sorcery",
            "trigger",
            &["Swamp", "Skirge Familiar"],
            "Sign in Blood",
            false,
        )
        .against(&["Megrim"])
        .holding(&["Forest"]),
        s(
            "a land and an altar under manabarbs, a creature",
            "trigger",
            &["Forest", "Ashnod's Altar", BEARS],
            BEARS,
            false,
        )
        .against(&["Manabarbs"]),
        // B: "is put into a graveyard or into exile from the battlefield" on
        // the fodder itself.
        s(
            "altar sacrifices psychomancer, a creature",
            "trigger",
            &["Ashnod's Altar", "Psychomancer", "Forest"],
            BEARS,
            false,
        ),
        // C: what is not a cast is paid for too.
        s(
            "skirge would discard the suspended card",
            "special",
            &["Swamp", "Swamp", "Swamp", "Skirge Familiar"],
            "Living End",
            false,
        )
        .holding(&[])
        .paying(Deed::Suspend),
        s(
            "skirge would discard the foretold card",
            "special",
            &["Swamp", "Skirge Familiar"],
            "Doomskar",
            false,
        )
        .holding(&[])
        .paying(Deed::Foretell),
        s(
            "equip paid by an altar under their blood artist",
            "special",
            &["Bonesplitter", "Ashnod's Altar", BEARS, BEARS],
            "Bonesplitter",
            false,
        )
        .against(&["Blood Artist"])
        .paying(Deed::Ability),
        // D: a sacrifice takes what the deed needs.
        s(
            "phyrexian altar sacrifices the only target",
            "fodder",
            &["Phyrexian Altar", BEARS],
            "Giant Growth",
            false,
        ),
        s(
            "altar sacrifices the source of the ability",
            "fodder",
            &["Ashnod's Altar", "Dragon Engine"],
            "Dragon Engine",
            false,
        )
        .paying(Deed::Ability),
        // 1′: a tap that asks pays a sorcery-speed deed only where nothing
        // the view shows could hear it. Bridge from Below hears the Bears'
        // death from the graveyard; the emblem and Atraxa's end-step trigger
        // hear nothing, which the view cannot tell apart from what would.
        s(
            "altar sacrifices the bears, bridge from below below",
            "trigger",
            &["Ashnod's Altar", BEARS, "Forest"],
            BEARS,
            false,
        )
        .buried(&["Bridge from Below"]),
        s(
            "altar sacrifices the bears beside an emblem",
            "trigger",
            &["Ashnod's Altar", BEARS, "Forest"],
            BEARS,
            false,
        )
        .with_emblem()
        .gap("an emblem's text is not in the view: any emblem keeps the taps that ask out"),
        s(
            "altar sacrifices the bears, a commander with a trigger waits",
            "trigger",
            &["Ashnod's Altar", BEARS, "Forest"],
            BEARS,
            false,
        )
        .led_by("Atraxa, Praetors' Voice")
        .gap("which trigger hears a tap is not read: any printed trigger keeps the taps that ask out"),
        // A creature card in the graveyard whose only trigger works on the
        // battlefield (Eternal Witness's ETB) hears nothing from there.
        s(
            "altar sacrifices the bears, eternal witness below",
            "trigger",
            &["Ashnod's Altar", BEARS, "Forest"],
            BEARS,
            false,
        )
        .buried(&["Eternal Witness"]),
        // 3′: the Bears are the Altar's fodder, and the only other creature
        // is protected from red: no target is left for Fiery Impulse.
        s(
            "phyrexian altar, the other creature protected from red",
            "fodder",
            &["Phyrexian Altar", BEARS],
            "Fiery Impulse",
            false,
        )
        .against(&["Kor Firewalker"]),
    ]
}

fn agree(scenes: Vec<Scene>) {
    let mut bad = Vec::new();
    println!(
        "{:<48} {:<9} {:<5} {:<5} {:<5} {:<5}",
        "scene", "class", "old", "now", "click", "truth"
    );
    for scene in scenes {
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
            held: &[],
            exact_hand: false,
            zone: Zone::Hand,
            deed: Deed::Cast,
            graveyard: &[],
            commander_beside: None,
            emblem: false,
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

/// A click on `altar` (whose mana ability asks which creature to sacrifice)
/// while the window of a cast stands open: what the client sends, and
/// whether the engine takes it.
fn altar_clicked_in_a_window(altar_name: &'static str) -> (Vec<PlayerAction>, bool, String) {
    let scene = s(
        "an altar clicked in a payment window",
        "window",
        // Mind Stone is the artifact Urza taps; the Bears are what an Altar
        // sacrifices and Springleaf Drum taps.
        Box::leak(vec![altar_name, GRIZZLY, "Forest", "Forest", "Mind Stone"].into_boxed_slice()),
        GRIZZLY,
        false,
    );
    let mut engine = replayed(&scene, &[]);
    let card = scene_card(&engine, &scene);
    engine
        .apply(ME, PlayerAction::CastSpell { card })
        .expect("Grizzly Bears is cast before it is paid for");
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    assert!(duel.drafting(), "the cast's payment window is open");
    let view = duel.view.as_ref().expect("a view");
    let altar = view
        .battlefield
        .iter()
        .find(|o| o.name == altar_name)
        .expect("the altar")
        .id;
    input::activate_card(&mut duel, altar);
    // A sheet of the altar's own: its first row, as a player who wants its
    // mana presses it.
    if duel.ability_menu == Some(altar) {
        input::pick_choice(&mut duel, 0);
    }
    let staged = duel.pay_staged.holds(altar);
    let sent = duel.take_outbox();
    let mut taken = !sent.is_empty();
    for action in &sent {
        if engine.apply(ME, action.clone()).is_err() {
            taken = false;
        }
    }
    (
        sent,
        taken && !staged,
        format!(
            "staged {staged}, pending {:.120}",
            format!("{:?}", engine.pending())
        ),
    )
}

/// An Altar clicked in a payment window is activated on its own, as before
/// the asking taps were read into the client's sources: staged, it went out
/// in the window's one `PayWindow`, which the engine refuses whole ("a payment
/// step left its question unanswered").
#[test]
fn an_altar_clicked_in_a_payment_window_is_sent_on_its_own() {
    for altar in [
        "Ashnod's Altar",
        "Phyrexian Altar",
        "Urza, Lord High Artificer",
        "Springleaf Drum",
    ] {
        let (sent, taken, state) = altar_clicked_in_a_window(altar);
        assert!(
            taken
                && sent
                    .iter()
                    .any(|action| matches!(action, PlayerAction::ActivateAbility { .. })),
            "{altar}: sent {sent:?}, taken {taken}, {state}"
        );
    }
}
