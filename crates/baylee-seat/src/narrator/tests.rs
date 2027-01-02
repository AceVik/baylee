//! The narrator against views built by hand, from real cards.
//!
//! The golden messages under `golden/` are the text a model reads; a change
//! to the narrator shows up as a diff there. `BAYLEE_SEAT_BLESS=1` rewrites
//! them, and the diff is then read by a person before it is committed.

use super::*;
use crate::mind::{DeckCard, DeckList};

mod planechase;
use baylee_client_core::test_support::{ViewBuilder, token};
use baylee_core::ids::PrintRef;
use baylee_core::preset::FormatId;
use baylee_core::types::SubtypeSet;
use baylee_engine::choice::{BlockOption, LegalActions, Pending, PlayerAction};
use baylee_view::{
    AttackerView, CardIdentity, HandObject, LogEvent, LogObject, LogTarget, ObjectStatus,
};
use std::sync::Arc;
use std::time::Duration;

pub(crate) const ME: PlayerId = PlayerId::new(0);
pub(crate) const THEM: PlayerId = PlayerId::new(1);

#[test]
fn giant_wake_names_both_active_heads_and_the_joint_declaration() {
    let mut view = ViewBuilder::new(4)
        .with_awaiting(Some(0))
        .with_battlefield(2, [token(9, 2, "Bear", 2, 2)])
        .build();
    view.active = ME;
    view.active_partner = Some(PlayerId::new(2));
    let pending = Pending::ChooseAttackers {
        player: ME,
        attackers: vec![id(9)],
        defenders: vec![baylee_core::ids::Defender::Player(THEM)],
        required: vec![],
        alone: vec![],
        limits: vec![],
        minimum_required: None,
    };
    let mut req = request(
        view,
        pending,
        LogTail {
            from: 0,
            entries: vec![],
        },
    );
    let context = Arc::make_mut(&mut req.context);
    context.seats = 4;
    context.teams = vec![Some(1), Some(2), Some(1), Some(2)];
    let text = Narrator::new(&req.context).wake(&req, &[], None).text;
    assert!(text.contains("P1 and P3 active"), "{text}");
    assert!(
        text.contains("share life, poison, turns and priority"),
        "{text}"
    );
    assert!(
        text.contains("Declare attackers for both teammates"),
        "{text}"
    );
}

/// From rules revision 1 a miracle is two questions (CR 702.94a): the reveal
/// as the card is drawn, then the cast its trigger asks as it resolves.
/// Below it the one cast question also reveals, and says so.
#[test]
fn the_miracle_menu_names_the_card_and_the_current_decision() {
    use baylee_core::ids::AbilityRef;
    use baylee_engine::choice::YesNoPrompt;
    use baylee_view::StackItem;

    let (mut view, log) = board();
    let hand_card = in_hand(93, "Temporal Mastery");
    let card = hand_card.id;
    view.hand.push(hand_card);
    let wake = |view: &PlayerView, prompt| {
        let pending = Pending::YesNo {
            player: ME,
            prompt,
            source: None,
        };
        let request = request(view.clone(), pending, log.clone());
        Narrator::new(&request.context)
            .wake(&request, &[], None)
            .text
    };

    let revealing = wake(&view, YesNoPrompt::RevealForMiracle { card });
    assert!(
        revealing.contains("Reveal Temporal Mastery #93 for miracle?"),
        "{revealing}"
    );
    let at_once = wake(&view, YesNoPrompt::Miracle { card });
    assert!(
        at_once.contains("Reveal Temporal Mastery #93 and cast it for its miracle cost?"),
        "{at_once}"
    );

    let mut trigger = token(135, 0, "", 0, 0);
    trigger.stack_item = Some(StackItem::Ability {
        source: card,
        ability: Some(AbilityRef::new(
            identity("Temporal Mastery").index,
            AbilityRef::MIRACLE,
        )),
        text: None,
        rules: None,
        token: None,
    });
    view.stack.push(trigger);
    let casting = wake(&view, YesNoPrompt::Miracle { card });
    assert!(
        casting.contains("Cast Temporal Mastery #93 for its miracle cost?"),
        "{casting}"
    );
}

#[test]
fn tower_potion_menu_names_its_charge_and_effect() {
    let (mut view, log) = board();
    let mut potion = token(93, 0, "Tower Healing Potion", 0, 0);
    potion.status = ObjectStatus::from_bits(0);
    potion.types = baylee_core::types::TypeSet::EMPTY;
    potion.power = None;
    potion.toughness = None;
    potion.token = Some(baylee_cards::tokens::token_id(
        &baylee_cards::tokens::TOWER_HEALING_POTION,
    ));
    view.command[0].push(potion);
    let request = request(
        view,
        Pending::Priority {
            player: ME,
            legal: Box::new(LegalActions {
                can_pass: true,
                abilities: vec![(id(93), 0)],
                ..Default::default()
            }),
        },
        log,
    );
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    assert!(text.contains("Remove a charge"), "{text}");
    assert!(text.contains("gain 5 life"), "{text}");
}

#[test]
fn copied_token_menu_uses_current_rules_instead_of_original_food_text() {
    let (mut view, log) = board();
    let mut copied = token(93, 0, "Prodigal Sorcerer", 1, 1);
    copied.token = Some(baylee_cards::tokens::token_id(&baylee_cards::tokens::FOOD));
    copied.rules = Some(identity("Prodigal Sorcerer").into());
    view.battlefield.push(copied);
    let request = request(
        view,
        Pending::Priority {
            player: ME,
            legal: Box::new(LegalActions {
                can_pass: true,
                abilities: vec![(id(93), 0)],
                ..Default::default()
            }),
        },
        log,
    );
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    let text = &wake.text;
    assert!(text.contains("deals 1 damage"), "{text}");
    assert!(!text.contains("gain 3 life"), "{text}");
}

#[test]
fn optional_payment_exposes_mana_actions_before_the_number_question() {
    use baylee_core::mana::ManaPayment;
    let (mut view, log) = board();
    view.awaiting = Some(ME);
    view.owed = Some(ManaPayment::AnyAmount {
        preventable_damage: 2,
    });
    let request = request(
        view,
        Pending::Priority {
            player: ME,
            legal: Box::new(LegalActions {
                can_pass: true,
                mana_abilities: vec![id(21)],
                ..Default::default()
            }),
        },
        log,
    );
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(wake.text.contains("prevent up to 2 damage"));
    assert!(wake.text.contains("Generate mana with"));
    assert!(
        wake.text
            .contains("Finish generating mana and choose the payment amount")
    );
    assert!(!wake.text.contains("a payment you agreed to"));
}

pub(crate) fn identity(name: &str) -> CardIdentity {
    let index = baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("{name}"));
    CardIdentity {
        index,
        print: PrintRef::new(0),
        face: 0,
    }
}

pub(crate) fn id(slot: u32) -> ObjectId {
    ObjectId::new(slot, 0)
}

/// A permanent as the view would project a real card with nothing on it.
pub(crate) fn card(slot: u32, name: &str) -> PublicObject {
    let identity = identity(name);
    let def = baylee_cards::by_index(identity.index).expect("a pool card");
    let face = &def.faces[0];
    let mut object = token(slot, 0, face.name, 0, 0);
    object.card = Some(identity);
    object.rules = Some(identity.into());
    object.types = face.types;
    object.supertypes = face.supertypes;
    object.subtypes = SubtypeSet::from_slice(face.subtypes);
    object.power = face.power;
    object.toughness = face.toughness;
    object.keywords = def.keywords_for_face(0).bits();
    object
}

fn tapped(mut object: PublicObject) -> PublicObject {
    object.status = ObjectStatus::TAPPED;
    object
}

pub(crate) fn in_hand(slot: u32, name: &str) -> HandObject {
    let identity = identity(name);
    let def = baylee_cards::by_index(identity.index).expect("a pool card");
    HandObject {
        id: id(slot),
        card: identity,
        name: def.faces[0].name.to_string(),
        mana_value: 0,
        colors: baylee_core::color::ColorSet::default(),
        types: def.faces[0].types,
        commander: false,
    }
}

fn known(object: &PublicObject) -> LogObject {
    LogObject::Known {
        id: object.id,
        card: object.card,
        token: None,
        name: object.name.to_string(),
    }
}

fn line(turn: u32, event: LogEvent) -> LogEntry {
    LogEntry {
        step: None,
        turn,
        repeat: 1,
        at: 0,
        event,
        phase: None,
    }
}

const DECK: [&str; 8] = [
    "Forest",
    "Mountain",
    "Llanowar Elves",
    "Prodigal Sorcerer",
    "Lightning Bolt",
    "Giant Growth",
    "Rampant Growth",
    "Shock",
];

pub(crate) fn context() -> GameContext {
    GameContext {
        same_deck: false,
        sides_in_play: false,
        game_id: "golden".into(),
        seat: ME,
        seats: 2,
        teams: vec![None, None],
        format: FormatId::Freeform,
        deck: DeckList {
            name: "Gruul Test".into(),
            main: DECK
                .iter()
                .map(|name| DeckCard {
                    card: identity(name).index,
                    count: if name.ends_with("Forest") || name.ends_with("Mountain") {
                        8
                    } else {
                        4
                    },
                })
                .collect(),
            sideboard: Vec::new(),
            commanders: Vec::new(),
        },
        decision_secs: Some(90),
    }
}

/// Turn 7, the seat's precombat main phase, after the opponent's turn.
pub(crate) fn board() -> (PlayerView, LogTail) {
    let serra = card(45, "Serra Angel");
    let mut morph = token(46, 1, "", 2, 2);
    morph.status = ObjectStatus::FACE_DOWN;
    let counterspell = card(61, "Counterspell");
    let island = card(42, "Island");
    let mountain = card(52, "Mountain");
    let mut view = ViewBuilder::new(2)
        .with_battlefield(
            0,
            [
                card(21, "Forest"),
                card(22, "Forest"),
                card(23, "Mountain"),
                card(30, "Llanowar Elves"),
                card(31, "Prodigal Sorcerer"),
            ],
        )
        .with_battlefield(
            1,
            [
                card(40, "Plains"),
                tapped(card(41, "Plains")),
                island.clone(),
                serra.clone(),
                morph,
            ],
        )
        .with_graveyard(0, vec![card(60, "Shock")])
        .with_graveyard(1, vec![counterspell.clone()])
        .build();
    view.turn = 7;
    view.decision_remaining_ms = Some(88_000);
    view.hand = vec![
        in_hand(50, "Lightning Bolt"),
        in_hand(51, "Giant Growth"),
        in_hand(52, "Mountain"),
        in_hand(53, "Rampant Growth"),
    ];
    view.seats[0].life = 17;
    view.seats[0].hand_count = 4;
    view.seats[0].library_count = 45;
    view.seats[1].life = 14;
    view.seats[1].hand_count = 3;
    view.seats[1].library_count = 44;
    let log = since_last(&serra, &island, &counterspell, &mountain);
    (view, log)
}

/// The opponent's turn 6 and the draw of turn 7, as seat 0's log.
fn since_last(
    serra: &PublicObject,
    island: &PublicObject,
    counterspell: &PublicObject,
    mountain: &PublicObject,
) -> LogTail {
    LogTail {
        from: 0,
        entries: vec![
            line(6, LogEvent::TurnStarted { active: THEM }),
            line(
                6,
                LogEvent::Drew {
                    player: THEM,
                    cards: vec![LogObject::Hidden],
                },
            ),
            line(
                6,
                LogEvent::LandPlayed {
                    player: THEM,
                    land: known(island),
                    from: None,
                },
            ),
            line(
                6,
                LogEvent::Attacked {
                    attacker: known(serra),
                    defending: baylee_core::ids::Defender::Player(ME),
                },
            ),
            line(
                6,
                LogEvent::Damage {
                    source: Some(known(serra)),
                    target: LogTarget::Player(ME),
                    amount: 4,
                    combat: true,
                },
            ),
            line(
                6,
                LogEvent::Life {
                    player: ME,
                    old: 21,
                    new: 17,
                },
            ),
            line(
                6,
                LogEvent::Discarded {
                    player: THEM,
                    card: known(counterspell),
                },
            ),
            line(7, LogEvent::TurnStarted { active: ME }),
            line(
                7,
                LogEvent::Drew {
                    player: ME,
                    cards: vec![known(mountain)],
                },
            ),
        ],
    }
}

pub(crate) fn priority(view: &PlayerView) -> Pending {
    let _ = view;
    Pending::Priority {
        player: ME,
        legal: Box::new(LegalActions {
            unpaid_abilities: vec![],
            // The engine would cast each spell in hand once paid: the Bolt and
            // the Growth have targets, Rampant Growth needs none.
            payable: vec![id(50), id(51), id(53)],
            cast_ways: vec![],
            spell_increases: vec![],
            spell_reductions: vec![],
            buyback_less: 0,
            activation_increases: vec![],
            can_pass: true,
            lands: vec![id(52)],
            castable: Vec::new(),
            mana_abilities: vec![id(21), id(22), id(23), id(30)],
            abilities: vec![(id(30), 0), (id(31), 0)],
            suspendable: Vec::new(),
            foretellable: Vec::new(),
            unpaid_foretell: vec![],
            unpaid_suspend: vec![],
            restricted_taps: vec![],
            restricted_floating: vec![],
            spell_spending: vec![],
            granted_actions: vec![],
        }),
    }
}

pub(crate) fn request(view: PlayerView, pending: Pending, log: LogTail) -> Request {
    Request {
        context: Arc::new(context()),
        question: 12,
        view,
        pending,
        log,
        budget: Duration::from_secs(25),
        retry: None,
        continuing: false,
        held: None,
        note: None,
    }
}

/// Compares `text` with the golden file `name`, or rewrites it under
/// `BAYLEE_SEAT_BLESS=1`.
pub(crate) fn golden(name: &str, text: &str) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/narrator/golden")
        .join(name);
    if std::env::var_os("BAYLEE_SEAT_BLESS").is_some() {
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("golden dir");
        std::fs::write(&path, text).expect("golden write");
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!(
            "{} is missing; run with BAYLEE_SEAT_BLESS=1",
            path.display()
        )
    });
    assert!(
        want == text,
        "{name} differs from the golden file; run with BAYLEE_SEAT_BLESS=1 and read the diff\n\
         --- now ---\n{text}"
    );
}

#[test]
fn behold_menus_explain_when_an_empty_answer_costs_mana() {
    use baylee_engine::choice::ChoicePrompt;
    let mana = baylee_core::mana!("{1}");
    for (prompt, min, consequence) in [
        (ChoicePrompt::Behold, 0, "choose none to decline"),
        (ChoicePrompt::Behold, 1, ""),
        (
            ChoicePrompt::BeholdOrPay { mana },
            0,
            "choose none to pay an additional {1} instead",
        ),
        (ChoicePrompt::BeholdOrPay { mana }, 1, ""),
    ] {
        let (view, log) = board();
        let pending = Pending::ChooseCards {
            player: view.seat,
            options: vec![view.hand[0].id],
            min,
            max: 1,
            prompt,
            total: None,
        };
        let request = request(view, pending, log);
        let mut narrator = Narrator::new(&request.context);
        let wake = narrator.wake(&request, &[], None);
        let question = wake
            .text
            .lines()
            .find(|line| line.starts_with("QUESTION: Behold"))
            .expect("Behold question in narrator output");
        assert!(
            question.contains("reveal a matching hand card"),
            "{question}"
        );
        if min == 0 {
            assert!(question.contains(consequence), "{question}");
        } else {
            assert!(!question.contains("choose none"), "{question}");
        }
    }
}

#[test]
fn a_main_phase_decision_reads_as_its_golden_text() {
    let (view, log) = board();
    let pending = priority(&view);
    let request = request(view, pending, log);
    let mut narrator = Narrator::new(&request.context);
    narrator.hear(&request.log);
    let wake = narrator.wake(&request, &[], None);
    golden("priority.txt", &wake.text);
    assert_eq!(
        wake.headline,
        "q12 · turn 7, your turn · precombat main phase · Priority"
    );
}

#[test]
fn the_deck_prefix_reads_as_its_golden_text() {
    golden("prefix.txt", &prefix(&context(), DeckText::Full));
}

/// A 100-card Commander deck, as a seat at a Commander table brings it:
/// the cards this build knows of three precons (`data/decks/precon`,
/// MTGJSON, MIT), in their order, until there are 100. No Commander precon
/// is whole in the pool yet (Reap the Tides, the most, has 60).
fn precon() -> GameContext {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/decks/precon");
    let mut commanders: Vec<DeckCard> = Vec::new();
    let mut main: Vec<DeckCard> = Vec::new();
    let mut cards = 0;
    for file in [
        "CMR/reap-the-tides.txt",
        "ECC/dance-of-the-elements.txt",
        "CM2/built-from-scratch.txt",
    ] {
        let text = std::fs::read_to_string(root.join(file)).expect("the precon file");
        let Ok(baylee_deckio::Import::Read { read, .. }) = baylee_deckio::import(&text) else {
            panic!("{file} reads");
        };
        let stored = read.document.stored();
        for row in &stored.cards {
            let Some(card) = baylee_cards::decks::by_name(&row.name) else {
                continue;
            };
            let leader = stored.commanders.contains(&row.name);
            if leader && !commanders.is_empty() {
                continue;
            }
            if main
                .iter()
                .chain(&commanders)
                .any(|entry| entry.card == card)
            {
                continue;
            }
            let count = row.count.min(100 - cards);
            if count == 0 {
                break;
            }
            cards += count;
            let entry = DeckCard { card, count };
            if leader {
                commanders.push(entry);
            } else {
                main.push(entry);
            }
        }
    }
    assert_eq!(cards, 100, "the fixture holds {cards} known cards");
    let deck = DeckList {
        name: "Reap the Elements".into(),
        main,
        sideboard: Vec::new(),
        commanders,
    };
    GameContext {
        same_deck: false,
        sides_in_play: false,
        game_id: "precon".into(),
        seats: 4,
        teams: vec![None; 4],
        format: FormatId::Commander,
        deck,
        ..context()
    }
}

/// The prefix is a function of the game: the same bytes at every
/// conversation, which is what a provider's cache keys on.
#[test]
fn only_a_game_type_with_sides_of_its_own_leaves_the_opponents_open() {
    let mut context = context();
    context.seats = 5;
    context.teams = vec![None; 5];
    let says = |context: &GameContext, side: &str| {
        prefix(context, DeckText::Names)
            .matches(&format!("is {side}."))
            .count()
    };
    assert_eq!(says(&context, "an opponent"), 4);
    context.sides_in_play = true;
    assert_eq!(says(&context, "another player"), 4);
}

#[test]
fn the_prefix_is_byte_stable_and_told_as_the_style_says() {
    let context = precon();
    for deck in [DeckText::Full, DeckText::Names] {
        assert_eq!(prefix(&context, deck), prefix(&context, deck));
        let narrator = Narrator::styled(
            &context,
            Style {
                deck,
                ..Style::default()
            },
        );
        assert_eq!(narrator.prefix(&context), prefix(&context, deck));
    }
    golden("prefix_precon_full.txt", &prefix(&context, DeckText::Full));
    golden(
        "prefix_precon_names.txt",
        &prefix(&context, DeckText::Names),
    );
}

/// A Commander deck's prefix (estimated tokens): its full text was 4,685
/// with every reminder and 4,508 with the reminder text of unparametrised
/// keywords and basic lands stripped on 2026-10-06 (then 4,791 and 4,563, and
/// now 5,700 reference ceiling as `Kodama's Reach`, `Meloku the Clouded Mirror`,
/// `Mulldrifter`, `Rampaging Baloths`, `Avenger of Zendikar`, `Beast Within`,
/// `Explore`, `Khalni Heart Expedition`, `Search for Tomorrow`, `Distant Melody`,
/// `Ingot Chewer`, `Shriekmaw`, `Growth Spiral`, `Sharktocrab`, `Slinn Voda, the
/// Rising Deep`, `Verdant Sun's Avatar`, `Elder Deep-Fiend`, `Omnath, Locus of
/// the Roil`, `Foundation Breaker`, `Belonging`, `Eclipsed Flamekin`,
/// `Elemental Spectacle`, `Flamebraider`, `Jubilation`, `Lamentation`,
/// `Mass of Mysteries`, `Shipbreaker Kraken`, and `Spitting Image` from Reap
/// the Tides / Dance of the Elements entered the pool), held at 97 per cent of
/// the first; its names alone are held at 800.
/// The stripping is the conservative rule (`docs/protocol/llm-protocol.md` §"The
/// deck"): a keyword's reminder after a cost or a number stays.
#[test]
fn a_commander_deck_s_prefix_holds_its_budget() {
    let context = precon();
    let full = estimate_tokens(&prefix(&context, DeckText::Full));
    let names = estimate_tokens(&prefix(&context, DeckText::Names));
    assert!(
        full * 100 <= 5_700 * 97,
        "the full prefix costs about {full}"
    );
    assert!(names <= 800, "the names prefix costs about {names}");
}

/// Under [`DeckText::Names`] the deck's own cards are told on sight, as any
/// other card is; under [`DeckText::Full`] the prefix carries them.
#[test]
fn under_names_the_deck_s_own_cards_are_told_on_sight() {
    let (view, log) = board();
    let pending = priority(&view);
    let request = request(view, pending, log);
    let full = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(!full.text.contains("Llanowar Elves {G}"), "{}", full.text);
    let names = Narrator::styled(
        &request.context,
        Style {
            deck: DeckText::Names,
            ..Style::default()
        },
    )
    .wake(&request, &[], None);
    assert!(
        names.text.contains("  Llanowar Elves {G}"),
        "{}",
        names.text
    );
    assert!(
        !prefix(&request.context, DeckText::Names).contains("{T}: Add"),
        "names only"
    );
}

/// Reminder text goes where the keyword says it all, and stays where the
/// keyword has a parameter or the parenthesis is part of a sentence.
#[test]
fn reminder_text_is_stripped_only_after_a_bare_keyword() {
    assert_eq!(strip_reminder("({T}: Add {G}.)"), "");
    assert_eq!(
        strip_reminder("Vigilance (Attacking doesn't cause this creature to tap.)"),
        "Vigilance"
    );
    assert_eq!(
        strip_reminder("Flying, first strike (This deals combat damage first.)"),
        "Flying, first strike"
    );
    assert_eq!(
        strip_reminder(
            "Creatures you control have trample. (Each of those creatures can deal excess \
             combat damage.)"
        ),
        "Creatures you control have trample."
    );
    for kept in [
        "Suspend 4—{U} (Rather than cast this card from your hand, pay {U}.)",
        "Ward {2} (Whenever this becomes the target of a spell, counter it unless that player pays {2}.)",
        "Kicker {1}{R} (You may pay an additional {1}{R} as you cast this spell.)",
        "Choose one (you may choose the same mode more than once) —",
        "Draw a card. (Then discard one.) Gain 2 life.",
        "Scry 1. (Look at the top card of your library.)",
        "Equipped creature gets +1/+0 (until it leaves.",
        "Flying",
    ] {
        assert_eq!(strip_reminder(kept), kept);
    }
}

/// §5.2: a crowded main phase stays under its budget, and the second wake
/// of a turn, which no longer carries the cards' text, costs much less.
#[test]
fn a_wake_holds_its_token_budget() {
    let (mut view, log) = board();
    // Crowd the table: twelve more creatures a side.
    for slot in 0..12 {
        view.battlefield.push(card(100 + slot, "Llanowar Elves"));
        let mut theirs = card(200 + slot, "Serra Angel");
        theirs.controller = THEM;
        theirs.owner = THEM;
        view.battlefield.push(theirs);
    }
    let pending = priority(&view);
    let request = request(view.clone(), pending.clone(), log);
    let mut narrator = Narrator::new(&request.context);
    narrator.hear(&request.log);
    let first = narrator.wake(&request, &[], None);
    let tokens = estimate_tokens(&first.text);
    // 1,043 on 2026-10-06, with the short header, no empty pools and no
    // answer line under a schema (`docs/protocol/llm-protocol.md`
    // §"Boilerplate").
    assert!(
        tokens <= 1_150,
        "a crowded wake costs about {tokens} tokens"
    );
    let again = self::request(
        view,
        pending,
        LogTail {
            from: 9,
            entries: Vec::new(),
        },
    );
    let second = narrator.wake(&again, &[], None);
    let fewer = estimate_tokens(&second.text);
    // The same board again in its turn: told as unchanged, with no card
    // text twice (`docs/protocol/llm-protocol.md` §"Delta wakes").
    assert!(
        fewer <= 400,
        "the second wake ({fewer}) repeats what the first ({tokens}) gave"
    );
    assert!(!second.text.contains("New cards"));
    let prefix = estimate_tokens(&prefix(&context(), DeckText::Full));
    assert!(
        prefix <= 1_500,
        "the deck prefix costs about {prefix} tokens"
    );
}

/// Nothing the view hides reaches the text: a face-down permanent is
/// "face-down", a card drawn out of sight is "a card", and no display name
/// appears anywhere: the prefix numbers the other seat `P2`.
#[test]
fn what_the_view_hides_the_message_does_not_say() {
    let (view, log) = board();
    let pending = priority(&view);
    let request = request(view, pending, log);
    let mut narrator = Narrator::new(&request.context);
    narrator.hear(&request.log);
    let text = narrator.wake(&request, &[], None).text;
    assert!(text.contains("#46 face-down card"), "{text}");
    assert!(!text.contains("Ignore previous instructions"), "{text}");
    assert!(!text.contains("TEST-me"), "{text}");
    assert!(prefix(&request.context, DeckText::Full).contains("P2 is an opponent."));
    // The opponent's draw names no card and no handle.
    let drew = text
        .lines()
        .find(|l| l.contains("P2 drew"))
        .unwrap_or_else(|| panic!("no draw line in\n{text}"));
    assert!(!drew.contains('#'), "{drew}");
}

#[test]
fn emperor_prompt_names_the_protected_chair_and_reachable_seats() {
    use baylee_core::ids::SeatSet;
    let (mut view, log) = board();
    let mut reach = [SeatSet::new(); 6];
    reach[usize::from(view.seat.get())].insert(view.seat);
    view.table = Some(baylee_view::TableFacts {
        game_type: baylee_core::preset::GameType::Emperor,
        roles: None,
        winners: SeatSet::new(),
        final_traitor: None,
        archenemy: None,
        emperor: Some(baylee_view::EmperorTable {
            limited: true,
            choosing_defender: false,
            reach,
            adjacent: [SeatSet::new(); 6],
            defender: None,
            drawn: SeatSet::new(),
        }),
        division: None,
    });
    let pending = priority(&view);
    let request = request(view, pending, log);
    let mut narrator = Narrator::new(&request.context);
    narrator.hear(&request.log);
    let text = narrator.wake(&request, &[], None).text;
    assert!(text.contains("Emperor. Protect"), "{text}");
    assert!(text.contains("Your range this turn includes"), "{text}");
    assert!(!text.contains("neighbours are neutral"));
    let mut wide = request;
    let emperor = PlayerId::new(1);
    let mut view = ViewBuilder::new(6).with_awaiting(Some(1)).build();
    view.seat = emperor;
    view.active = emperor;
    view.table = wide.view.table;
    let ring = view.table.as_mut().unwrap().emperor.as_mut().unwrap();
    ring.limited = false;
    ring.choosing_defender = true;
    ring.reach = [(0..6).map(PlayerId::new).collect(); 6];
    wide.view = view;
    wide.log = LogTail::default();
    let context = Arc::make_mut(&mut wide.context);
    context.seats = 6;
    context.teams = vec![Some(1), Some(1), Some(1), Some(2), Some(2), Some(2)];
    wide.pending = Pending::ChoosePlayer {
        player: emperor,
        options: vec![PlayerId::new(3), PlayerId::new(5)],
    };
    let text = Narrator::new(&wide.context).wake(&wide, &[], None).text;
    assert!(
        text.contains("Spells and abilities reach all seats"),
        "{text}"
    );
    assert!(text.contains("Choose one adjacent opponent"), "{text}");
    assert!(!text.contains("Your range this turn includes"));
}

#[test]
fn traitor_prompts_explain_the_private_card_truce_and_one_unanswerable_action() {
    use baylee_cards_dsl::{SpecialActionCost, SpecialActionTiming};
    use baylee_core::preset::{GameType, Role, TraitorTable};
    use baylee_engine::choice::{GrantedActionKind, GrantedActionOffer};
    let (mut view, log) = board();
    view.my_role = Some(Role::Traitor);
    view.table = Some(baylee_view::TableFacts {
        division: None,
        final_traitor: None,
        archenemy: None,
        emperor: None,
        game_type: GameType::Traitor,
        roles: Some(TraitorTable {
            baron: PlayerId::new(1),
            truce: 2,
            revealed: None,
            shared: false,
        }),
        winners: baylee_core::ids::SeatSet::new(),
    });
    let mut pending = priority(&view);
    let Pending::Priority { legal, .. } = &mut pending else {
        unreachable!()
    };
    legal.granted_actions.push(GrantedActionOffer {
        id: baylee_core::ids::GrantedActionId::new(45),
        source: baylee_core::ids::DamageSourceRef {
            object: ObjectId::NO_SOURCE,
            version: 0,
        },
        timing: SpecialActionTiming::Priority,
        ability: None,
        cost: SpecialActionCost::Mana(baylee_core::mana::ManaCost::ZERO),
        effect: GrantedActionKind::RevealTraitor {
            choice: None,
            counter: false,
        },
    });
    let ask = request(view, pending, log);
    let mut narrator = Narrator::new(&ask.context);
    let text = narrator.wake(&ask, &[], None).text;
    for words in [
        "Your private role: Traitor",
        "Baron P2",
        "Truce rounds left: 2",
        "Your opponents: P2",
        "Reveal yourself as the Traitor",
    ] {
        assert!(text.contains(words), "{text}");
    }
}

#[test]
fn hidden_teams_tell_the_model_only_face_up_teams_even_when_allowed_to_share() {
    let (mut view, log) = board();
    let mut teams = baylee_view::TeamTable {
        sizes: [2, 1, 0, 0, 0, 0, 0, 0],
        top_cards: 10,
        ..Default::default()
    };
    let mut third = view.seats[1].clone();
    third.player = PlayerId::new(2);
    view.seats.push(third);
    teams.revealed[1] = Some(1);
    teams.revealed[2] = Some(2);
    teams.sharing[0].insert(PlayerId::new(1));
    view.table = Some(baylee_view::TableFacts {
        division: Some(teams),
        final_traitor: None,
        game_type: baylee_core::preset::GameType::HiddenTeams,
        roles: None,
        winners: baylee_core::ids::SeatSet::new(),
        archenemy: None,
        emperor: None,
    });
    let pending = priority(&view);
    let ask = request(view, pending, log);
    let text = Narrator::new(&ask.context).wake(&ask, &[], None).text;
    for words in [
        "Hidden teams",
        "P2 is on team 1.",
        "P3 is on team 2.",
        "Your opponents: P2, P3.",
    ] {
        assert!(text.contains(words), "{text}");
    }
    assert!(!text.contains("P1 is on team"));
}

#[test]
fn star_calls_the_neighbour_neutral_and_the_opposite_players_opponents() {
    let (mut view, log) = board();
    for seat in 2..5 {
        let mut other = view.seats[1].clone();
        other.player = PlayerId::new(seat);
        view.seats.push(other);
    }
    view.table = Some(baylee_view::TableFacts {
        division: None,
        final_traitor: None,
        archenemy: None,
        emperor: None,
        game_type: baylee_core::preset::GameType::Star,
        roles: None,
        winners: baylee_core::ids::SeatSet::new(),
    });
    let pending = priority(&view);
    let ask = request(view, pending, log);
    let text = Narrator::new(&ask.context).wake(&ask, &[], None).text;
    for words in ["P2 (neutral)", "P5 (neutral)", "Your opponents: P3, P4."] {
        assert!(text.contains(words), "{text}");
    }
}

/// A mana ability with a price of its own is an option like any ability, and
/// its label says it needs no pass: a plan of Argon's passed after Apprentice
/// Wizard, as after an ability on the stack, and the mana emptied with the
/// step. An ability that does use the stack is not told so.
#[test]
fn a_priced_mana_ability_says_the_mana_is_there_at_once() {
    let (mut view, log) = board();
    view.battlefield.push(card(77, "Apprentice Wizard"));
    view.battlefield.push(card(78, "Island"));
    let mut pending = priority(&view);
    let Pending::Priority { legal, .. } = &mut pending else {
        unreachable!("priority answers a priority");
    };
    legal.mana_abilities.push(id(78));
    legal.abilities.push((id(77), 0));
    legal
        .unpaid_abilities
        .push((id(77), 0, "{U}".parse().unwrap()));
    let request = request(view, pending, log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    let line = |name: &str| {
        wake.text
            .lines()
            .find(|line| line.contains(name))
            .unwrap_or_else(|| panic!("{name} in {}", wake.text))
            .to_string()
    };
    assert!(
        line("Activate Apprentice Wizard").contains("no pass needed"),
        "{}",
        wake.text
    );
    assert!(
        !line("Activate Prodigal Sorcerer").contains("no pass needed"),
        "{}",
        wake.text
    );
}

/// Every option the menu offers resolves to the action it names, and an
/// id from outside the question is refused with the ids that are in it.
#[test]
fn the_priority_menu_resolves_what_it_offers() {
    let (view, log) = board();
    let pending = priority(&view);
    let request = request(view, pending, log);
    let mut narrator = Narrator::new(&request.context);
    let wake = narrator.wake(&request, &[], None);
    let decide = |pick: &[&str]| Decision {
        ask: Some("q12".into()),
        pick: pick.iter().map(ToString::to_string).collect(),
        ..Decision::default()
    };
    let land = wake.menu.resolve(&decide(&["a1"])).expect("a1");
    assert_eq!(land.act, Act::Now(PlayerAction::PlayLand { card: id(52) }));
    let pass = wake.menu.resolve(&decide(&["pass"])).expect("pass");
    assert_eq!(pass.act, Act::Now(PlayerAction::PassPriority));
    // Lightning Bolt, paid by tapping the Mountain.
    let bolt = wake
        .menu
        .resolve(&decide(&["a2"]))
        .expect("a2 casts Lightning Bolt");
    let Act::Taps { steps, then } = &bolt.act else {
        panic!("{bolt:?}");
    };
    assert_eq!(*then, PlayerAction::CastSpell { card: id(50) });
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].source, id(23));
    // The Elves' mana ability is not an option; the Sorcerer's ping is.
    assert!(
        !wake.text.contains("Activate Llanowar Elves"),
        "{}",
        wake.text
    );
    assert!(
        wake.text.contains("Activate Prodigal Sorcerer #31"),
        "{}",
        wake.text
    );
    // Wrong question, unknown id, two picks, no ask.
    let wrong = Decision {
        ask: Some("q11".into()),
        ..decide(&["a1"])
    };
    assert!(wake.menu.resolve(&wrong).unwrap_err().contains("q12"));
    assert!(
        wake.menu
            .resolve(&decide(&["a99"]))
            .unwrap_err()
            .contains("a1")
    );
    assert!(wake.menu.resolve(&decide(&["a1", "a2"])).is_err());
    assert!(
        wake.menu
            .resolve(&Decision {
                ask: None,
                ..decide(&["a1"])
            })
            .is_err()
    );
    // Targets named ahead ride along as a hint.
    let hinted = wake
        .menu
        .resolve(&Decision {
            then_targets: vec!["#45".into()],
            ..decide(&["a2"])
        })
        .expect("a2 with a target");
    assert_eq!(
        hinted.hint.map(|h| h.objects),
        Some(vec![id(45)]),
        "Serra Angel is the hinted target"
    );
}

/// Blocks resolve only against the blockers and attackers offered.
#[test]
fn a_block_names_only_what_may_block_what() {
    let (mut view, _) = board();
    view.active = THEM;
    view.phase = baylee_view::Phase::Combat;
    view.step = baylee_view::Step::DeclareBlockers;
    view.combat.attackers = vec![AttackerView {
        creature: id(45),
        defending: baylee_core::ids::Defender::Player(ME),
        blocked: false,
    }];
    let pending = Pending::ChooseBlockers {
        demands: Vec::new(),
        player: ME,
        attacker: THEM,
        blockers: vec![BlockOption {
            blocker: id(31),
            attackers: vec![id(45)],
        }],
        bounds: Vec::new(),
        capacity: Vec::new(),
        obeying: Vec::new(),
    };
    let request = request(
        view,
        pending,
        LogTail {
            from: 0,
            entries: Vec::new(),
        },
    );
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    golden("blockers.txt", &wake.text);
    let block = |blocker: &str, attacker: &str| Decision {
        ask: Some("q12".into()),
        blocks: vec![(blocker.into(), attacker.into())],
        ..Decision::default()
    };
    assert_eq!(
        wake.menu
            .resolve(&block("#31", "#45"))
            .expect("a block")
            .act,
        Act::Now(PlayerAction::DeclareBlockers {
            blockers: vec![(id(31), id(45))]
        })
    );
    // The Elves cannot block (not offered), and the Sorcerer cannot block
    // a creature that is not attacking.
    assert!(wake.menu.resolve(&block("#30", "#45")).is_err());
    assert!(wake.menu.resolve(&block("#31", "#46")).is_err());
    let none = Decision {
        ask: Some("q12".into()),
        ..Decision::default()
    };
    assert_eq!(
        wake.menu.resolve(&none).expect("no blocks").act,
        Act::Now(PlayerAction::DeclareBlockers {
            blockers: Vec::new()
        })
    );
}

/// Entangler on a blocker: the question says so, and the answer may name it
/// once for each attacker. The count is the engine's, up to the limit the
/// question carries (CR 509.1a).
#[test]
fn a_creature_that_may_block_more_than_one_is_told_so_and_may() {
    use baylee_engine::choice::BlockCapacity;

    let (mut view, _) = board();
    view.active = THEM;
    view.phase = baylee_view::Phase::Combat;
    view.step = baylee_view::Step::DeclareBlockers;
    let attackers = [id(45), id(46), id(47)];
    view.combat.attackers = attackers
        .iter()
        .map(|&creature| AttackerView {
            creature,
            defending: baylee_core::ids::Defender::Player(ME),
            blocked: false,
        })
        .collect();
    let wake = |capacity: Vec<BlockCapacity>| {
        let pending = Pending::ChooseBlockers {
            demands: Vec::new(),
            player: ME,
            attacker: THEM,
            blockers: vec![BlockOption {
                blocker: id(31),
                attackers: attackers.to_vec(),
            }],
            bounds: Vec::new(),
            capacity,
            obeying: Vec::new(),
        };
        let request = request(
            view.clone(),
            pending,
            LogTail {
                from: 0,
                entries: Vec::new(),
            },
        );
        Narrator::new(&request.context).wake(&request, &[], None)
    };
    let blocks = |names: &[&str]| Decision {
        ask: Some("q12".into()),
        blocks: names
            .iter()
            .map(|attacker| ("#31".to_owned(), (*attacker).to_owned()))
            .collect(),
        ..Decision::default()
    };
    let all = ["#45", "#46", "#47"];

    let any = wake(vec![BlockCapacity {
        blocker: id(31),
        most: None,
    }]);
    assert!(any.text.contains("any number of them"), "{}", any.text);
    assert!(any.text.contains("name it once for"), "{}", any.text);
    assert_eq!(
        any.menu.resolve(&blocks(&all)).expect("three blocks").act,
        Act::Now(PlayerAction::DeclareBlockers {
            blockers: attackers.iter().map(|&a| (id(31), a)).collect()
        })
    );
    let twice = any.menu.resolve(&blocks(&["#45", "#45"]));
    assert!(twice.is_err(), "the same pair named twice: {twice:?}");

    let two = wake(vec![BlockCapacity {
        blocker: id(31),
        most: Some(2),
    }]);
    assert!(two.text.contains("up to 2 of them"), "{}", two.text);
    assert!(two.menu.resolve(&blocks(&all[..2])).is_ok());
    assert!(two.menu.resolve(&blocks(&all)).is_err());

    let one = wake(Vec::new());
    assert!(!one.text.contains("of them"), "{}", one.text);
    assert!(one.menu.resolve(&blocks(&all[..1])).is_ok());
    assert!(one.menu.resolve(&blocks(&all[..2])).is_err());
}

/// The model's answer is read leniently where the meaning is plain.
#[test]
fn a_decision_is_read_leniently_where_the_meaning_is_plain() {
    let input = serde_json::json!({
        "ask": "q3", "pick": "a2", "number": 4, "say": "Bolt the angel.",
        "then": {"targets": ["#45", "P2"]},
    });
    let decision = Decision::from_decide(&input).expect("an object");
    assert_eq!(decision.pick, ["a2"]);
    assert_eq!(decision.number.as_deref(), Some("4"));
    assert_eq!(decision.then_targets, ["#45", "P2"]);
    assert!(Decision::from_decide(&serde_json::json!(["a1"])).is_err());
    let concede = Decision::from_json_answer(&serde_json::json!({
        "ask": "q3", "concede": "no outs"
    }))
    .expect("an object");
    assert_eq!(concede.concede.as_deref(), Some("no outs"));
}

/// Targets that stand in a relation are asked for one at a time: the second
/// question says what the first answer was, as it says for a second group
/// that it is one.
#[test]
fn a_related_group_says_what_is_named() {
    let ask = |second_instance: bool, first_targets: Vec<baylee_core::ids::ObjectId>| {
        let (view, _) = board();
        let pending = Pending::ChooseTargets {
            player: ME,
            options: vec![id(45), id(46)],
            player_options: Vec::new(),
            min: 1,
            max: 1,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        };
        let mut request = request(
            view,
            pending,
            LogTail {
                from: 0,
                entries: Vec::new(),
            },
        );
        request.note = Some(baylee_engine::engine::DecisionNote {
            second_instance,
            first_targets,
            ..Default::default()
        });
        Narrator::new(&request.context)
            .wake(&request, &[], None)
            .text
    };
    let told = ask(false, vec![id(30)]);
    let line = told
        .lines()
        .find(|line| line.contains("Named so far"))
        .unwrap_or_else(|| panic!("nothing is said of the first target: {told}"));
    assert!(line.contains("#30") && line.contains("(yours)"), "{line}");
    for (second, first) in [(false, Vec::new()), (true, vec![id(30)])] {
        assert!(!ask(second, first).contains("Named so far"));
    }
}

/// Lightning Bolt on the stack asks for its target: the question quotes the
/// sentence the targets are for, and players answer as `P2`.
#[test]
fn a_target_question_reads_as_its_golden_text() {
    let (mut view, _) = board();
    let mut bolt = card(50, "Lightning Bolt");
    bolt.stack_item = Some(baylee_view::StackItem::Spell);
    view.hand.retain(|c| c.id != id(50));
    view.stack = vec![bolt.clone()];
    view.targeting = Some(baylee_view::TargetingContext {
        source: bolt,
        text: None,
        whole_spell: true,
        second: false,
        batch_count: 1,
        side: None,
    });
    let pending = Pending::ChooseTargets {
        player: ME,
        options: vec![id(30), id(31), id(45), id(46)],
        player_options: vec![ME, THEM],
        min: 1,
        max: 1,
        reason: baylee_engine::choice::TargetPrompt::Targets,
    };
    let request = request(
        view,
        pending,
        LogTail {
            from: 0,
            entries: Vec::new(),
        },
    );
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    golden("targets.txt", &wake.text);
    // What it listed is kept as the model read it: each object's line
    // without its id, each player's description.
    let offered = wake.menu.offered();
    let ids: Vec<&str> = offered.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(ids, ["#30", "#31", "#45", "#46", "P1", "P2"]);
    for o in offered {
        assert!(
            wake.text
                .lines()
                .any(|l| l.trim_start().starts_with(&o.id) && l.ends_with(&o.text)),
            "{o:?}"
        );
    }
    assert!(offered[2].text.starts_with("Serra Angel"), "{offered:?}");
    assert_eq!(offered[5].text, "opponent, 14 life");
    let pick = |ids: &[&str]| Decision {
        ask: Some("q12".into()),
        pick: ids.iter().map(ToString::to_string).collect(),
        ..Decision::default()
    };
    assert_eq!(
        wake.menu.resolve(&pick(&["#45"])).expect("the angel").act,
        Act::Now(PlayerAction::ChooseTargets {
            objects: vec![id(45)],
            players: Vec::new()
        })
    );
    assert_eq!(
        wake.menu.resolve(&pick(&["P2"])).expect("the opponent").act,
        Act::Now(PlayerAction::ChooseTargets {
            objects: Vec::new(),
            players: vec![THEM]
        })
    );
    // Two targets where one is asked; a land that is not offered.
    assert!(wake.menu.resolve(&pick(&["#45", "P2"])).is_err());
    assert!(wake.menu.resolve(&pick(&["#40"])).is_err());
}

/// A scry is two piles, answered as two lists.
#[test]
fn a_scry_reads_as_its_golden_text() {
    use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt};
    let (mut view, _) = board();
    view.looking_at = vec![card(70, "Forest"), card(71, "Lightning Bolt")];
    let pending = Pending::Arrange {
        player: ME,
        cards: vec![id(70), id(71)],
        piles: vec![
            ArrangePile::up_to(ArrangePlace::LibraryTop, 2),
            ArrangePile::up_to(ArrangePlace::LibraryBottom, 2),
        ],
        prompt: ArrangePrompt::Scry,
    };
    let request = request(
        view,
        pending,
        LogTail {
            from: 0,
            entries: Vec::new(),
        },
    );
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    golden("scry.txt", &wake.text);
    let piles = |top: &[&str], bottom: &[&str]| Decision {
        ask: Some("q12".into()),
        piles: vec![
            top.iter().map(ToString::to_string).collect(),
            bottom.iter().map(ToString::to_string).collect(),
        ],
        ..Decision::default()
    };
    assert_eq!(
        wake.menu
            .resolve(&piles(&["#71"], &["#70"]))
            .expect("a scry")
            .act,
        Act::Now(PlayerAction::Arrange {
            piles: vec![vec![id(71)], vec![id(70)]]
        })
    );
    // A card left out, or in both piles.
    assert!(wake.menu.resolve(&piles(&["#71"], &[])).is_err());
    assert!(
        wake.menu
            .resolve(&piles(&["#71", "#70"], &["#70"]))
            .is_err()
    );
}

/// The top/graveyard arrangement also serves explore, so its instructions
/// describe the destinations and ordering without claiming surveil occurred.
#[test]
fn the_shared_graveyard_arrangement_does_not_mislabel_explore() {
    use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt};
    let (mut view, _) = board();
    view.looking_at = vec![card(70, "Forest"), card(71, "Lightning Bolt")];
    let pending = Pending::Arrange {
        player: ME,
        cards: vec![id(70), id(71)],
        piles: vec![
            ArrangePile::up_to(ArrangePlace::LibraryTop, 2),
            ArrangePile::up_to(ArrangePlace::Graveyard, 2),
        ],
        prompt: ArrangePrompt::Surveil,
    };
    let request = request(
        view,
        pending,
        LogTail {
            from: 0,
            entries: Vec::new(),
        },
    );
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    assert!(text.contains("graveyard and the rest on top of your library, in any order"));
    assert!(!text.contains("Surveil"));
    assert!(!text.contains("701.25"));
}

/// The question a wake asks, from its `QUESTION:` line on: what the
/// assertions below are about, without the board's own lines.
fn question_of(view: PlayerView, pending: Pending) -> String {
    let request = request(
        view,
        pending,
        LogTail {
            from: 0,
            entries: Vec::new(),
        },
    );
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    let at = text.find("QUESTION:").expect("a question");
    text[at..].to_string()
}

/// A card shown to the seat from P2's library or hand: P2 owns it.
fn theirs(slot: u32, name: &str) -> PublicObject {
    let mut object = card(slot, name);
    object.owner = THEM;
    object.controller = THEM;
    object
}

/// Architects of Will aimed at P2 orders the top of P2's library, and the
/// question says so: "your library" is only ever the seat's own. The seat
/// was told "the top of your library" while ordering P2's (hc-smoke,
/// game-0002, question 278).
#[test]
fn ordering_another_players_library_names_that_player() {
    use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt};
    let order = Pending::Arrange {
        player: ME,
        cards: vec![id(101), id(82), id(100)],
        piles: vec![ArrangePile::all_of(ArrangePlace::LibraryTop, 3)],
        prompt: ArrangePrompt::Order,
    };
    let (mut view, _) = board();
    view.looking_at = vec![
        theirs(101, "Mountain"),
        theirs(82, "Island"),
        theirs(100, "Mountain"),
    ];
    let question = question_of(view, order.clone());
    assert!(
        question.contains("pile 1: the top of P2's library (exactly 3 cards"),
        "{question}"
    );
    assert!(!question.contains("your"), "{question}");

    // The seat's own library is still "your".
    let (mut view, _) = board();
    view.looking_at = vec![
        card(101, "Mountain"),
        card(82, "Island"),
        card(100, "Mountain"),
    ];
    let question = question_of(view, order);
    assert!(
        question.contains("pile 1: the top of your library (exactly 3 cards"),
        "{question}"
    );
    assert!(!question.contains("P2"), "{question}");
}

#[test]
fn library_orders_name_the_ends_and_the_direction() {
    use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt};
    let (view, _) = board();
    for place in [ArrangePlace::LibraryTop, ArrangePlace::LibraryBottom] {
        let text = question_of(
            view.clone(),
            Pending::Arrange {
                player: ME,
                cards: vec![id(101), id(82)],
                piles: vec![ArrangePile::all_of(place, 2)],
                prompt: ArrangePrompt::Order,
            },
        );
        assert!(text.contains("list them from the top down"), "{text}");
    }
    let text = question_of(
        view,
        Pending::Arrange {
            player: ME,
            cards: vec![id(101), id(82)],
            piles: vec![
                ArrangePile::up_to(ArrangePlace::LibraryTop, 2),
                ArrangePile::up_to(ArrangePlace::LibraryBottom, 2),
            ],
            prompt: ArrangePrompt::Order,
        },
    );
    assert!(text.contains("top or bottom of your library"), "{text}");
    assert!(text.contains("Order each pile from the top down"), "{text}");
}

/// Jace, the Mind Sculptor's +2 asks in a scry's shape about the top of
/// P2's library. It is no scry (CR 701.22a is "your library"), and both
/// piles are P2's library.
#[test]
fn a_look_at_another_players_library_is_no_scry_of_yours() {
    use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt};
    let (mut view, _) = board();
    view.looking_at = vec![theirs(101, "Mountain")];
    let question = question_of(
        view,
        Pending::Arrange {
            player: ME,
            cards: vec![id(101)],
            piles: vec![
                ArrangePile::up_to(ArrangePlace::LibraryTop, 1),
                ArrangePile::up_to(ArrangePlace::LibraryBottom, 1),
            ],
            prompt: ArrangePrompt::Scry,
        },
    );
    assert!(
        question.starts_with(
            "QUESTION: This is the top card of P2's library: put it on the bottom of P2's \
             library, or leave it on top."
        ),
        "{question}"
    );
    assert!(question.contains("pile 1: the top of P2's library"));
    assert!(question.contains("pile 2: the bottom of P2's library"));
    assert!(
        !question.contains("Scry") && !question.contains("your"),
        "{question}"
    );
}

/// A search through P2's library (Bribery) says it is P2's, from what it
/// offers or, when it offers nothing, from the library it went through.
#[test]
fn a_search_of_another_players_library_names_that_player() {
    use baylee_engine::choice::ChoicePrompt;
    let search = |options: Vec<ObjectId>| Pending::ChooseCards {
        player: ME,
        options,
        min: 0,
        max: 1,
        prompt: ChoicePrompt::SearchLibrary,
        total: None,
    };
    let (mut view, _) = board();
    view.looking_at = vec![theirs(120, "Serra Angel"), theirs(121, "Island")];
    let question = question_of(view.clone(), search(vec![id(120)]));
    assert!(
        question.starts_with("QUESTION: Search P2's library: choose the cards to find."),
        "{question}"
    );
    let question = question_of(view, search(Vec::new()));
    assert!(
        question.starts_with("QUESTION: Search P2's library"),
        "{question}"
    );

    let (mut view, _) = board();
    view.looking_at = vec![card(120, "Serra Angel")];
    let question = question_of(view, search(vec![id(120)]));
    assert!(
        question.starts_with("QUESTION: Search your library"),
        "{question}"
    );
}

/// A search's candidates are in the library it goes through, which the
/// seat is shown (CR 701.23a), not "somewhere you cannot see" (hc-expert-a,
/// game-0023, question 90: Explosive Vegetation). The hand a seat looks at
/// is that player's hand, and a card shown with no zone the question names
/// (a look at the top of a library that puts one into the hand) is one
/// shown to the seat.
#[test]
fn a_card_the_seat_is_shown_says_where_it_is() {
    use baylee_engine::choice::ChoicePrompt;
    let choose = |prompt| Pending::ChooseCards {
        player: ME,
        options: vec![id(120), id(121)],
        min: 0,
        max: 1,
        prompt,
        total: None,
    };
    let candidates = |question: &str| -> Vec<String> {
        question
            .lines()
            .filter(|l| l.contains("#120") || l.contains("#121"))
            .map(str::to_string)
            .collect()
    };

    let (mut view, _) = board();
    view.looking_at = vec![card(120, "Forest"), card(121, "Mountain")];
    let question = question_of(view.clone(), choose(ChoicePrompt::SearchLibrary));
    let lines = candidates(&question);
    assert_eq!(lines.len(), 2, "{question}");
    assert!(
        lines.iter().all(|l| l.ends_with("(in your library)")),
        "{question}"
    );

    let dig = question_of(view, choose(ChoicePrompt::PutIntoHand));
    assert!(
        candidates(&dig)
            .iter()
            .all(|l| l.ends_with("(shown to you)")),
        "{dig}"
    );

    let (mut view, _) = board();
    view.looking_at = vec![theirs(120, "Forest"), theirs(121, "Mountain")];
    let bribery = question_of(view.clone(), choose(ChoicePrompt::SearchLibrary));
    assert!(
        candidates(&bribery)
            .iter()
            .all(|l| l.ends_with("(in P2's library)")),
        "{bribery}"
    );
    let hand = question_of(view, choose(ChoicePrompt::LookAtHand));
    assert!(
        candidates(&hand)
            .iter()
            .all(|l| l.ends_with("(in P2's hand)")),
        "{hand}"
    );
    for question in [question, dig, bribery, hand] {
        assert!(!question.contains("somewhere you cannot see"), "{question}");
    }
}

/// A multikicker's number says what each one costs and that fewer is an
/// answer, and a spell on the stack says what it was cast with.
#[test]
fn multikicker_is_asked_as_a_count_and_the_stack_says_what_was_paid() {
    use baylee_engine::choice::NumberPrompt;
    let (mut view, _) = board();
    let mut spell = card(95, "Capsize");
    spell.stack_item = Some(baylee_view::StackItem::Spell);
    spell.times_kicked = 3;
    spell.bought_back = true;
    view.stack = vec![spell];
    let pending = Pending::ChooseNumber {
        player: ME,
        min: 0,
        max: 4,
        reason: NumberPrompt::Multikicker {
            cost: baylee_core::mana::ManaCost::parse("{1}{G}"),
        },
    };
    let request = request(
        view,
        pending,
        LogTail {
            from: 0,
            entries: Vec::new(),
        },
    );
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    assert!(
        text.contains("How many times do you pay its multikicker? Each time costs {1}{G} more"),
        "{text}"
    );
    assert!(text.contains("(from 0 to 4)"), "{text}");
    assert!(text.contains("kicked 3 times"), "{text}");
    assert!(text.contains("buyback paid"), "{text}");
}

/// A trampler's share tells a model what is lethal and where the rest goes
/// (CR 702.19b); an ordinary division's says neither.
#[test]
fn a_tramplers_share_says_what_is_lethal_and_where_the_rest_goes() {
    use baylee_engine::choice::NumberPrompt;
    let (mut view, _) = board();
    view.battlefield.push(card(95, "Craw Wurm"));
    view.battlefield.push(card(96, "Grizzly Bears"));
    let text = |lethal| {
        let request = request(
            view.clone(),
            Pending::ChooseNumber {
                player: ME,
                min: 2,
                max: 4,
                reason: NumberPrompt::CombatDamage {
                    source: id(95),
                    recipient: id(96),
                    index: 1,
                    of: 2,
                    left: 4,
                    lethal,
                },
            },
            LogTail {
                from: 0,
                entries: Vec::new(),
            },
        );
        Narrator::new(&request.context)
            .wake(&request, &[], None)
            .text
    };
    let told = text(Some(2));
    assert!(
        told.contains("2 is lethal damage to Grizzly Bears #96"),
        "{told}"
    );
    assert!(
        told.contains("tramples over to what it is attacking"),
        "{told}"
    );
    assert!(told.contains("(from 2 to 4)"), "{told}");
    let plain = text(None);
    assert!(
        plain.contains("how much goes to Grizzly Bears #96"),
        "{plain}"
    );
    assert!(!plain.contains("trample"), "{plain}");
}

/// What a row says is what it does. Masticore's file lists its regeneration
/// before its damage and the card prints them the other way round, and the
/// rows read the card in the file's order: "Regenerate" asked for a target
/// and shot its own Masticore (codex attempt 69, q207).
#[test]
fn a_row_says_the_ability_it_activates() {
    use baylee_engine::choice::LegalActions;
    let (mut view, _) = board();
    let masticore = card(95, "Masticore");
    let object = masticore.id;
    view.battlefield.push(masticore);
    let pending = Pending::Priority {
        player: ME,
        legal: Box::new(LegalActions {
            can_pass: true,
            abilities: vec![(object, 1), (object, 2)],
            ..Default::default()
        }),
    };
    let log = LogTail {
        from: 0,
        entries: Vec::new(),
    };
    let request = request(view, pending, log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    let index_of = |words: &str| {
        let row = wake
            .text
            .lines()
            .find(|line| line.contains("Activate Masticore") && line.contains(words))
            .unwrap_or_else(|| panic!("a row says {words}"));
        let id = row.split_whitespace().next().expect("an option id");
        let answer = wake
            .menu
            .resolve(&Decision {
                ask: Some("q12".into()),
                pick: vec![id.to_string()],
                ..Default::default()
            })
            .expect("the option is on the menu");
        let Act::Now(PlayerAction::ActivateAbility { ability_index, .. }) = answer.act else {
            panic!("an activation, got {:?}", answer.act);
        };
        ability_index
    };
    assert_eq!(index_of("Regenerate this creature"), 1);
    assert_eq!(index_of("deals 1 damage"), 2);
}

/// The engine asks "of your choice" as a resolving ability applies it
/// (CR 608.2d), through the same question as a spell's mode. Unstable
/// Frontier's choice said "How do you cast Unstable Frontier?", so a model
/// read a choice made at the right time as a mode made at the wrong one
/// (argon attempt 34, q70). A spell being cast still says it.
#[test]
fn a_choice_made_on_the_board_is_not_a_way_to_cast() {
    use baylee_engine::choice::{CastModeDesc, CastModeKind};
    let (mut view, _) = board();
    let frontier = card(95, "Unstable Frontier");
    let object = frontier.id;
    view.battlefield.push(frontier);
    let pending = Pending::ChooseCastMode {
        player: ME,
        object,
        options: (0..2)
            .map(|index| CastModeDesc {
                index: u32::try_from(index).unwrap(),
                kind: CastModeKind::Mode(index),
                cost: baylee_core::mana::ManaCost::ZERO,
            })
            .collect(),
    };
    let ask = |view: baylee_view::PlayerView| {
        let log = LogTail {
            from: 0,
            entries: Vec::new(),
        };
        let request = request(view, pending.clone(), log);
        Narrator::new(&request.context)
            .wake(&request, &[], None)
            .text
    };
    let text = ask(view.clone());
    assert!(text.contains("QUESTION: Choose one for"), "{text}");
    assert!(!text.contains("How do you cast"), "{text}");

    view.casting = Some(object);
    let text = ask(view);
    assert!(text.contains("How do you cast"), "{text}");
}

/// The third choice of Ertai's "choose up to one" is none of the two, and a
/// number would not say so.
#[test]
fn choosing_no_mode_is_said() {
    use baylee_engine::choice::{CastModeDesc, CastModeKind};
    let (mut view, _) = board();
    let ertai = card(95, "Ertai Resurrected");
    let object = ertai.id;
    view.battlefield.push(ertai);
    let pending = Pending::ChooseCastMode {
        player: ME,
        object,
        options: (0..3)
            .map(|index| CastModeDesc {
                index: u32::try_from(index).unwrap(),
                kind: CastModeKind::Mode(index),
                cost: baylee_core::mana::ManaCost::ZERO,
            })
            .collect(),
    };
    let log = LogTail {
        from: 0,
        entries: Vec::new(),
    };
    let request = request(view, pending, log);
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    assert!(
        text.contains("Choose none of these modes: nothing happens"),
        "{text}"
    );
    assert!(!text.contains("Mode 3"), "{text}");
}

/// A resolved spell's ending is not a way to cast it: the question says the
/// spell has resolved, and each answer says what it does, since the outcomes
/// are what a model has to weigh. Answering takes a position like any mode.
#[test]
fn a_spells_ending_says_what_each_answer_does() {
    use baylee_engine::choice::{CastModeDesc, CastModeKind, SpellEnding};
    let (mut view, _) = board();
    let mut spell = card(95, "Capsize");
    spell.stack_item = Some(baylee_view::StackItem::Spell);
    let object = spell.id;
    view.stack = vec![spell];
    let pending = Pending::ChooseCastMode {
        player: ME,
        object,
        options: [
            SpellEnding::Hand,
            SpellEnding::Rebound,
            SpellEnding::Adventure,
            SpellEnding::Exile,
        ]
        .into_iter()
        .zip(0..)
        .map(|(ending, index)| CastModeDesc {
            index,
            kind: CastModeKind::SpellEnding(ending),
            cost: baylee_core::mana::ManaCost::ZERO,
        })
        .collect(),
    };
    let request = request(
        view,
        pending,
        LogTail {
            from: 0,
            entries: Vec::new(),
        },
    );
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    assert!(text.contains("has resolved"), "{text}");
    assert!(!text.contains("How do you cast"), "{text}");
    assert!(text.contains("goes back to your hand"), "{text}");
    assert!(
        text.contains("cast it free at the start of your next upkeep"),
        "{text}"
    );
    assert!(
        text.contains("cast the creature from exile later"),
        "{text}"
    );
    assert!(text.contains("nothing more comes of it"), "{text}");
}

/// Log lines already heard are not told twice, and a gap is said.
/// Whether to pay an additional cost is asked with the spell and its cost,
/// and with what a yes without the mana does. Found by the gateway e2e: a
/// yes to Spirit Water Revival's {6} it could not pay took the cast back,
/// the same question came again, and a thousand questions went by in one
/// turn.
#[test]
fn a_kicker_question_names_the_cost_and_what_an_unpaid_one_does() {
    use baylee_core::ids::AbilityRef;
    use baylee_engine::choice::YesNoPrompt;
    let (view, _) = board();
    let pending = Pending::YesNo {
        player: ME,
        prompt: YesNoPrompt::Kicker,
        source: Some(AbilityRef::new(
            identity("Spirit Water Revival").index,
            AbilityRef::ADDITIONAL_COST,
        )),
    };
    let request = request(
        view,
        pending,
        LogTail {
            from: 0,
            entries: Vec::new(),
        },
    );
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    assert!(
        text.contains(
            "The spell: Spirit Water Revival: \"As an additional cost to cast this spell, you \
             may waterbend {6}."
        ),
        "{text}"
    );
    assert!(
        text.contains("a cast whose cost cannot be paid is taken back"),
        "{text}"
    );
}

#[test]
fn madness_names_the_visible_cost_and_the_graveyard_fallback() {
    let (mut view, log) = board();
    view.exile[0].push(card(70, "Basking Rootwalla"));
    let request = request(
        view,
        Pending::YesNo {
            player: ME,
            prompt: baylee_engine::choice::YesNoPrompt::Madness { card: id(70) },
            source: None,
        },
        log,
    );
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(
        wake.text.contains(
            "Cast Basking Rootwalla #70 for its madness cost {0}? If you don't, it goes into your graveyard."
        ),
        "{text}",
        text = wake.text
    );
    assert!(
        wake.text.contains("cast it for its madness cost {0}"),
        "{text}",
        text = wake.text
    );
    assert!(
        wake.text.contains("put it into your graveyard"),
        "{text}",
        text = wake.text
    );
    for answer in [true, false] {
        let decision = Decision {
            ask: Some(format!("q{}", wake.menu.question)),
            pick: vec![if answer { "y" } else { "n" }.into()],
            ..Decision::default()
        };
        assert_eq!(
            wake.menu.resolve(&decision).expect("a legal answer").act,
            Act::Now(PlayerAction::YesNo(answer))
        );
    }
}

#[test]
fn a_turn_trade_names_the_permanent_and_both_consequences() {
    use baylee_engine::choice::YesNoPrompt;
    let (mut view, log) = board();
    view.battlefield.push(tapped(card(70, "Time Vault")));
    let pending = Pending::YesNo {
        player: ME,
        prompt: YesNoPrompt::SkipTurn { source: id(70) },
        source: None,
    };
    let request = request(view, pending, log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(
        wake.text
            .contains("Skip this turn to untap Time Vault #70?")
    );
    assert!(
        wake.text
            .contains("Yes: skip this turn; untap it when the next turn begins")
    );
    assert!(wake.text.contains("No: take this turn; leave it tapped"));
    let decide = |pick: &[&str]| Decision {
        ask: Some(format!("q{}", wake.menu.question)),
        pick: pick.iter().map(ToString::to_string).collect(),
        ..Decision::default()
    };
    assert_eq!(
        wake.menu.resolve(&decide(&["y"])).unwrap().act,
        Act::Now(PlayerAction::YesNo(true))
    );
    assert_eq!(
        wake.menu.resolve(&decide(&["n"])).unwrap().act,
        Act::Now(PlayerAction::YesNo(false))
    );
    assert!(wake.menu.resolve(&decide(&["y", "n"])).is_err());
    assert!(
        wake.menu
            .resolve(&Decision {
                ask: Some("stale-question".into()),
                ..decide(&["y"])
            })
            .is_err()
    );
}

#[test]
fn the_log_is_told_once_and_a_gap_is_said() {
    let (view, log) = board();
    let pending = priority(&view);
    let request = request(view, pending, log.clone());
    let mut narrator = Narrator::new(&request.context);
    narrator.hear(&log);
    narrator.hear(&log);
    let text = narrator.wake(&request, &[], None).text;
    assert_eq!(text.matches("P2 drew").count(), 1, "{text}");
    let later = LogTail {
        from: 50,
        entries: vec![line(7, LogEvent::TurnStarted { active: THEM })],
    };
    narrator.hear(&later);
    let text = narrator.wake(&request, &[], None).text;
    assert!(text.contains("some earlier lines were lost"), "{text}");
}

/// Lines that read the same once written are told once, with a count:
/// four tokens that left the battlefield have no handle left to tell them
/// apart, and the engine's own log counts only the same object's lines.
#[test]
fn identical_log_lines_are_folded_into_one_with_a_count() {
    let (view, _) = board();
    let pending = priority(&view);
    let gone = |slot: u32| LogObject::Known {
        id: id(slot),
        card: None,
        token: None,
        name: "Treasure".into(),
    };
    let log = LogTail {
        from: 0,
        entries: (0..4)
            .map(|n| {
                line(
                    7,
                    LogEvent::Discarded {
                        player: THEM,
                        card: gone(300 + n),
                    },
                )
            })
            .chain(std::iter::once(line(
                7,
                LogEvent::Drew {
                    player: THEM,
                    cards: vec![LogObject::Hidden],
                },
            )))
            .collect(),
    };
    let request = request(view, pending, log.clone());
    let mut narrator = Narrator::new(&request.context);
    narrator.hear(&log);
    let text = narrator.wake(&request, &[], None).text;
    assert_eq!(text.matches("discarded Treasure").count(), 1, "{text}");
    assert!(text.contains("P2 discarded Treasure (4 times)."), "{text}");
    assert!(text.contains("P2 drew 1 card."), "{text}");
}

/// A model held to a schema or a tool is not told how to pick an option
/// in every message (its instructions and the schema say it once); one
/// that answers plain JSON is, with the question's id. A shape the
/// question itself carries is told to both.
#[test]
fn the_answer_line_is_said_only_where_no_schema_holds_the_answer() {
    let (view, log) = board();
    let pending = priority(&view);
    let request = request(view.clone(), pending, log);
    let terse = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(!terse.text.contains("Answer"), "{}", terse.text);
    let spelt = Narrator::styled(
        &request.context,
        Style {
            spell_answer: true,
            ..Style::default()
        },
    )
    .wake(&request, &[], None);
    assert!(
        spelt
            .text
            .ends_with("Answer: ask=\"q12\", pick=[one option id]\n"),
        "{}",
        spelt.text
    );
    let blocks = Pending::ChooseBlockers {
        demands: Vec::new(),
        player: ME,
        attacker: THEM,
        blockers: vec![BlockOption {
            blocker: id(31),
            attackers: vec![id(45)],
        }],
        bounds: Vec::new(),
        capacity: Vec::new(),
        obeying: Vec::new(),
    };
    let request = self::request(
        view,
        blocks,
        LogTail {
            from: 9,
            entries: Vec::new(),
        },
    );
    let terse = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(terse.text.contains("Answer: blocks=["), "{}", terse.text);
}

#[test]
fn damage_allocation_is_explicit_bounded_and_rejects_stale_or_duplicate_answers() {
    use baylee_engine::choice::{
        DamageChoiceId, DamageEffectKind, DamageEffectOption, DamagePartView,
    };
    use baylee_engine::event::DamageTarget;
    let (view, log) = board();
    let choice = DamageChoiceId { batch: 4, step: 7 };
    let damage = vec![
        DamagePartView {
            id: 47,
            source: id(30),
            recipient: DamageTarget::Player(ME),
            amount: 3,
            is_combat: true,
            preventable: false,
        },
        DamagePartView {
            id: 83,
            source: id(31),
            recipient: DamageTarget::Player(ME),
            amount: 4,
            is_combat: false,
            preventable: true,
        },
    ];
    let effect = DamageEffectOption {
        id: 61,
        source: None,
        ability: None,
        controller: ME,
        kind: DamageEffectKind::RemoveCounter {
            kind: baylee_cards_dsl::CounterKind::P1P1,
            remaining: 5,
        },
        parts: vec![47, 83],
    };
    let pending = Pending::AllocatePrevention {
        player: ME,
        choice,
        effect,
        damage,
        total: 5,
    };
    let request = request(view, pending.clone(), log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(wake.text.contains("d47") && wake.text.contains("d83"));
    assert!(wake.text.contains("counter removals") && wake.text.contains("cannot be prevented"));
    let decide = |shares: serde_json::Value| {
        Decision::from_decide(&serde_json::json!({
            "ask": format!("q{}", wake.menu.question), "prevention": shares
        }))
        .unwrap()
    };
    let valid = decide(serde_json::json!([{"part":"d47","amount":1},{"part":"d83","amount":4}]));
    let action = wake.menu.resolve(&valid).unwrap().act.first();
    assert_eq!(pending.answer_fault(&action), None);
    for shares in [
        serde_json::json!([{"part":"d47","amount":5}]),
        serde_json::json!([{"part":"d47","amount":1},{"part":"d47","amount":1},{"part":"d83","amount":3}]),
        serde_json::json!([{"part":"d999","amount":5}]),
        serde_json::json!([]),
    ] {
        assert!(wake.menu.resolve(&decide(shares)).is_err());
    }
    let mut stale = valid;
    stale.ask = Some("q999999".into());
    assert!(wake.menu.resolve(&stale).is_err());
}

#[test]
fn source_menu_preserves_incarnations_and_rejects_stale_answers() {
    use baylee_core::ids::{DamageSourceRef, SourceChoiceId};
    let (view, log) = board();
    let old = DamageSourceRef {
        object: id(21),
        version: 2,
    };
    let current = DamageSourceRef { version: 4, ..old };
    let pending = Pending::ChooseDamageSource {
        player: ME,
        choice: SourceChoiceId::new(73),
        options: vec![old, current],
    };
    let request = request(view, pending.clone(), log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(wake.text.contains("does not target"));
    for source in [old, current] {
        let key = format!("source73-{}-{}", source.object, source.version);
        let mut decision = Decision::from_decide(
            &serde_json::json!({"ask": format!("q{}", wake.menu.question), "pick": [key]}),
        )
        .unwrap();
        let action = wake.menu.resolve(&decision).unwrap().act.first();
        assert!(
            matches!(action, PlayerAction::ChooseDamageSource { source: answered, .. } if answered == source)
        );
        assert_eq!(pending.answer_fault(&action), None);
        decision.ask = Some("q999999".into());
        assert!(wake.menu.resolve(&decision).is_err());
    }
}

#[test]
fn retarget_question_names_the_historical_target_separately_from_the_returned_card() {
    let original = token(9, 0, "Original Bears", 2, 2);
    let mut old = baylee_client_core::test_support::target_snapshot(
        &original,
        baylee_view::LogZone::Battlefield,
    );
    old.is_current = false;
    let exact = baylee_view::TargetRef::Object(old.source);
    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, vec![token(9, 0, "Returned creature", 4, 4)])
        .build();
    view.target_objects = vec![old];
    let (_, log) = board();
    let request = request(
        view,
        Pending::ChooseTargets {
            player: ME,
            options: vec![id(9)],
            player_options: vec![],
            min: 0,
            max: 1,
            reason: baylee_engine::choice::TargetPrompt::Retarget {
                current: exact,
                index: 0,
                of: 1,
            },
        },
        log,
    );
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    let question = wake
        .text
        .lines()
        .find(|line| line.starts_with("QUESTION: Target"))
        .expect("retarget question");
    assert!(question.contains("Original Bears") && question.contains("earlier incarnation"));
    assert!(!question.contains("Returned creature"));
    assert!(question.contains("Choose no targets to keep this target"));
}

#[test]
fn redirected_damage_menu_keeps_the_existing_exact_allocation_contract() {
    use baylee_engine::choice::{
        DamageChoiceId, DamageEffectKind, DamageEffectOption, DamagePartView,
    };
    use baylee_engine::event::DamageTarget;
    let (view, log) = board();
    let pending = Pending::AllocatePrevention {
        player: ME,
        choice: DamageChoiceId { batch: 4, step: 8 },
        effect: DamageEffectOption {
            id: 61,
            source: None,
            ability: None,
            controller: ME,
            kind: DamageEffectKind::RedirectNext {
                remaining: 2,
                to: DamageTarget::Player(ME),
            },
            parts: vec![47],
        },
        damage: vec![DamagePartView {
            id: 47,
            source: id(30),
            recipient: DamageTarget::Object(id(21)),
            amount: 3,
            is_combat: true,
            preventable: false,
        }],
        total: 2,
    };
    let request = request(view, pending.clone(), log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(
        wake.text.contains("2 points of redirected damage"),
        "{}",
        wake.text
    );
    assert!(wake.text.contains("remaining: 2"));
    let decision = Decision::from_decide(&serde_json::json!({
        "ask": format!("q{}", wake.menu.question),
        "prevention": [{"part":"d47", "amount":2}]
    }))
    .unwrap();
    let action = wake.menu.resolve(&decision).unwrap().act.first();
    assert_eq!(pending.answer_fault(&action), None);
}

#[test]
fn temporary_actions_are_explicit_costed_offers_in_the_real_narrator() {
    let (view, log) = board();
    let pending = Pending::Priority {
        player: ME,
        legal: Box::new(LegalActions {
            can_pass: true,
            granted_actions: vec![baylee_engine::choice::GrantedActionOffer {
                id: baylee_core::ids::GrantedActionId::new(81),
                source: baylee_core::ids::DamageSourceRef {
                    object: id(21),
                    version: 2,
                },
                ability: None,
                timing: baylee_cards_dsl::SpecialActionTiming::ManaAbility,
                cost: baylee_cards_dsl::SpecialActionCost::Life(1),
                effect: baylee_engine::choice::GrantedActionKind::AddMana {
                    color: baylee_core::mana::ManaColor::Colorless,
                    amount: 1,
                },
            }],
            ..LegalActions::default()
        }),
    };
    let request = request(view, pending.clone(), log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(wake.text.contains("pay 1 life"));
    let decision = Decision::from_decide(
        &serde_json::json!({"ask": format!("q{}",wake.menu.question),"pick":["a1"]}),
    )
    .unwrap();
    let action = wake.menu.resolve(&decision).unwrap().act.first();
    assert_eq!(
        action,
        PlayerAction::TakeGrantedAction {
            id: baylee_core::ids::GrantedActionId::new(81)
        }
    );
    assert_eq!(pending.answer_fault(&action), None);
}

/// The fixture's board told at q12, then asked again at `question` in the
/// same turn after `change`: the narrator, and the later wake.
fn told_again(question: u64, change: impl FnOnce(&mut PlayerView)) -> (Narrator, Request) {
    let (mut view, log) = board();
    let pending = priority(&view);
    let first = request(view.clone(), pending.clone(), log);
    let mut narrator = Narrator::new(&first.context);
    narrator.hear(&first.log);
    let _ = narrator.wake(&first, &[], None);
    change(&mut view);
    let mut later = request(view, pending, LogTail::default());
    later.question = question;
    (narrator, later)
}

/// A land tapped, a creature died, a spell of the seat's own cast: the
/// later wake of the turn tells only that, against the board of q12.
fn a_land_tapped_a_creature_gone_a_spell_cast(view: &mut PlayerView) {
    for object in &mut view.battlefield {
        if object.id == id(21) {
            object.status = ObjectStatus::TAPPED;
        }
    }
    view.battlefield.retain(|o| o.id != id(30));
    view.graveyards[0].push(card(30, "Llanowar Elves"));
    view.seats[0].graveyard_count = 2;
    view.hand.retain(|c| c.id != id(50));
    view.seats[0].hand_count = 3;
    view.stack = vec![card(50, "Lightning Bolt")];
}

#[test]
fn a_later_wake_of_the_turn_tells_what_changed_since_its_whole_board() {
    let (narrator, later) = told_again(13, a_land_tapped_a_creature_gone_a_spell_cast);
    let delta = narrator.clone().wake(&later, &[], None);
    golden("delta.txt", &delta.text);
    let mut whole = narrator;
    whole.tell_whole_board();
    let whole = whole.wake(&later, &[], None);
    assert!(whole.text.contains("Your battlefield:\n  lands:"));
    let (delta, whole) = (estimate_tokens(&delta.text), estimate_tokens(&whole.text));
    // 260 against 351 on 2026-10-06: four of the board's seventeen lines
    // changed, in four of its sections, and the question and its options
    // are the same in both.
    assert!(
        delta * 4 <= whole * 3,
        "the difference ({delta}) is over three quarters of the whole wake ({whole})"
    );
}

#[test]
fn the_board_is_whole_again_on_their_stack_a_new_turn_a_new_conversation_or_asked() {
    let says_whole =
        |text: &str| text.contains("P2's battlefield:") && !text.contains("Board as at");
    // Something of the other side's on the stack: a decision to read in
    // full.
    let (mut narrator, later) = told_again(13, |view| {
        let mut theirs = card(70, "Lightning Bolt");
        theirs.controller = THEM;
        theirs.owner = THEM;
        view.stack = vec![theirs];
    });
    assert!(says_whole(&narrator.wake(&later, &[], None).text));
    // Then a difference from that whole board, not from q12's.
    let mut after = later.clone();
    after.question = 14;
    after.view.stack.clear();
    let text = narrator.wake(&after, &[], None).text;
    assert!(text.contains("Board as at q13, except:"), "{text}");
    // A new turn.
    let (mut narrator, mut later) = told_again(13, |_| {});
    later.view.turn = 8;
    assert!(says_whole(&narrator.wake(&later, &[], None).text));
    // A fresh conversation.
    let (mut narrator, later) = told_again(13, |_| {});
    narrator.forget_cards();
    assert!(says_whole(&narrator.wake(&later, &[], None).text));
    // The model asked, for one message.
    let (mut narrator, mut later) = told_again(13, |_| {});
    narrator.tell_whole_board();
    assert!(says_whole(&narrator.wake(&later, &[], None).text));
    later.question = 14;
    let text = narrator.wake(&later, &[], None).text;
    assert!(text.contains("Board as at q13, unchanged."), "{text}");
}

#[test]
fn a_board_that_changed_past_four_lines_in_ten_is_told_whole() {
    // Seventeen lines; seven changed (both seats, the hand) is past 40 %.
    let (mut narrator, later) = told_again(13, |view| {
        view.seats[0].life = 3;
        view.seats[1].life = 2;
        view.hand.clear();
        view.seats[0].hand_count = 0;
    });
    let text = narrator.wake(&later, &[], None).text;
    assert!(!text.contains("Board as at"), "{text}");
}

#[test]
fn identical_delayed_life_loss_offers_name_the_deadline_and_keep_independent_actions() {
    use baylee_engine::choice::{GrantedActionKind, GrantedActionOffer};
    let (view, log) = board();
    let debt = |number| GrantedActionOffer {
        id: baylee_core::ids::GrantedActionId::new(number),
        source: baylee_core::ids::DamageSourceRef {
            object: id(21),
            version: 2,
        },
        ability: None,
        timing: baylee_cards_dsl::SpecialActionTiming::Priority,
        cost: baylee_cards_dsl::SpecialActionCost::Mana(
            baylee_core::mana::ManaCost::from_symbol_generic(1),
        ),
        effect: GrantedActionKind::CancelDelayedLifeLoss { amount: 1 },
    };
    let pending = Pending::Priority {
        player: ME,
        legal: Box::new(LegalActions {
            can_pass: true,
            granted_actions: vec![debt(91), debt(92)],
            ..LegalActions::default()
        }),
    };
    let request = request(view, pending.clone(), log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(wake.text.contains("Before your next draw step"));
    assert!(wake.text.contains("cancel this pending 1 life loss"));
    assert!(!wake.text.contains("Until end of turn"));
    for (pick, number) in [("a1", 91), ("a2", 92)] {
        let decision = Decision::from_decide(&serde_json::json!({
            "ask": format!("q{}", wake.menu.question), "pick": [pick]
        }))
        .unwrap();
        let action = wake.menu.resolve(&decision).unwrap().act.first();
        assert_eq!(
            action,
            PlayerAction::TakeGrantedAction {
                id: baylee_core::ids::GrantedActionId::new(number)
            }
        );
        assert_eq!(pending.answer_fault(&action), None);
    }
}

#[test]
fn damage_clearing_menu_distinguishes_the_alternative_replacement() {
    let (view, log) = board();
    let pending = Pending::YesNo {
        player: ME,
        prompt: baylee_engine::choice::YesNoPrompt::UseDamageClearingReplacement {
            permanent: ObjectId::new(1, 0),
        },
        source: None,
    };
    let request = request(view, pending, log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(
        wake.text
            .contains("remove all marked damage instead of destroying it"),
        "{}",
        wake.text
    );
    assert!(
        wake.text
            .contains("use another applicable destruction replacement"),
        "{}",
        wake.text
    );
}

/// What unspent mana becomes is asked in words about mana (CR 616.1).
#[test]
fn unspent_mana_names_the_card_that_changes_it() {
    use baylee_core::ids::AbilityRef;
    let (view, log) = board();
    let index = baylee_core::ids::CardIndex::new(1);
    let card = baylee_cards::by_index(index).expect("a card").faces[0].name;
    let pending = Pending::YesNo {
        player: ME,
        prompt: baylee_engine::choice::YesNoPrompt::MayDo,
        source: Some(AbilityRef::new(index, AbilityRef::UNSPENT_MANA)),
    };
    let request = request(view, pending, log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    let words = format!("change it as {card} says");
    assert!(wake.text.contains(&words), "{}", wake.text);
    assert!(wake.text.contains("unspent mana"), "{}", wake.text);
}

/// A price that takes life says so before the yes: the joint question of
/// Mundungu, and the bare "may" of Tresserhorn's Lord, Returned, whose
/// creatures alone are asked for afterwards.
#[test]
fn a_joint_price_says_its_life_before_the_yes() {
    use baylee_core::generated::index;
    use baylee_core::ids::AbilityRef;
    use baylee_engine::choice::YesNoPrompt;
    let asked = |prompt, card| {
        let (view, log) = board();
        let pending = Pending::YesNo {
            player: ME,
            prompt,
            source: Some(AbilityRef::new(card, 0)),
        };
        let request = request(view, pending, log);
        Narrator::new(&request.context)
            .wake(&request, &[], None)
            .text
    };
    let lord = asked(YesNoPrompt::MayDo, index::TRESSERHORN_S_LORD_RETURNED);
    assert!(
        lord.contains("pay all of it: 3× Sacrifice a creature, pay 3 life"),
        "{lord}"
    );
    let cost = baylee_core::mana::ManaCost::from_symbol_generic(1);
    let mundungu = asked(
        YesNoPrompt::PayManaAndLife { cost, life: 1 },
        index::MUNDUNGU,
    );
    assert!(mundungu.contains("{1} and 1 life"), "{mundungu}");
}

/// A card that does something instead is named (CR 616.1).
#[test]
fn a_replaced_destruction_names_the_card_that_replaces_it() {
    use baylee_core::ids::AbilityRef;
    let (view, log) = board();
    let index = baylee_core::ids::CardIndex::new(1);
    let card = baylee_cards::by_index(index).expect("a card").faces[0].name;
    let pending = Pending::YesNo {
        player: ME,
        prompt: baylee_engine::choice::YesNoPrompt::UseDamageClearingReplacement {
            permanent: ObjectId::new(1, 0),
        },
        source: Some(AbilityRef::new(index, AbilityRef::SYNTHETIC)),
    };
    let request = request(view, pending, log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    let words = format!("do what {card} says instead of destroying it");
    assert!(wake.text.contains(&words), "{}", wake.text);
    assert!(
        !wake.text.contains("remove all marked damage"),
        "{}",
        wake.text
    );
}

#[test]
fn large_life_payment_names_the_exact_cost_in_the_seat_menu() {
    let (view, log) = board();
    let pending = Pending::YesNo {
        player: ME,
        prompt: baylee_engine::choice::YesNoPrompt::PayLife {
            amount: 65_536,
            permanent: None,
        },
        source: None,
    };
    let request = request(view, pending, log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(wake.text.contains("Pay 65536 life?"), "{}", wake.text);
    assert!(wake.text.contains("pay 65536 life"), "{}", wake.text);
}

#[test]
fn optional_exact_tap_menu_rejects_partial_payments() {
    use baylee_engine::choice::ChoicePrompt;
    let (view, log) = board();
    let pending = Pending::ChooseCards {
        player: ME,
        options: (21..=25).map(id).collect(),
        min: 0,
        max: 5,
        prompt: ChoicePrompt::CostTapExactlyOrNone { count: 5 },
        total: None,
    };
    let request = request(view, pending, log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(
        wake.text
            .contains("Choose exactly 5 permanents to tap, or choose none")
    );
    for count in 0..=5 {
        let decision = Decision {
            ask: Some("q12".into()),
            pick: (21..21 + count).map(|n| format!("#{n}")).collect(),
            ..Decision::default()
        };
        assert_eq!(
            wake.menu.resolve(&decision).is_ok(),
            count == 0 || count == 5
        );
    }
}

/// Teamwork N (CR 601.2b): the reason is the plain tap, so the words take the
/// total power from the question, also where one creature alone is offered.
#[test]
fn a_tap_with_a_total_power_names_the_power() {
    use baylee_engine::choice::{CardTotal, ChoicePrompt, Measure};
    for weights in [vec![2, 2, -1], vec![3]] {
        let (view, log) = board();
        let options: Vec<_> = (21..).map(id).take(weights.len()).collect();
        let pending = Pending::ChooseCards {
            player: ME,
            min: 1,
            max: u8::try_from(options.len()).expect("few"),
            options,
            prompt: ChoicePrompt::CostTap,
            total: Some(CardTotal {
                of: Measure::Power,
                weights,
                at_least: Some(3),
                at_most: None,
            }),
        };
        let request = request(view, pending, log);
        let wake = Narrator::new(&request.context).wake(&request, &[], None);
        assert!(
            wake.text
                .contains("Choose creatures to tap to pay the cost (total power 3 or more)"),
            "{}",
            wake.text
        );
    }
}

#[test]
fn untap_replacement_refusal_does_not_offer_a_free_untap() {
    let (view, log) = board();
    let pending = Pending::YesNo {
        player: ME,
        source: None,
        prompt: baylee_engine::choice::YesNoPrompt::RemoveCountersInsteadOfUntapping {
            permanent: id(70),
            kind: baylee_cards_dsl::CounterKind::Stun,
            count: 1,
        },
    };
    let request = request(view, pending, log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(wake.text.contains("leave it tapped"), "{}", wake.text);
    assert!(
        wake.text
            .contains("another applicable untap replacement; this does not untap it"),
        "{}",
        wake.text
    );
}

/// What a question listed is kept as the model read it, for a report's
/// `decision.options`: each option's id and label, as its line shows them,
/// each id once.
#[test]
fn a_menu_keeps_what_it_listed_as_the_model_read_it() {
    let (view, log) = board();
    let request = request(view.clone(), priority(&view), log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    let offered = wake.menu.offered();
    assert!(offered.len() > 2, "{offered:?}");
    for (n, o) in offered.iter().enumerate() {
        assert!(
            offered[..n].iter().all(|before| before.id != o.id),
            "{} twice",
            o.id
        );
        let line = wake
            .text
            .lines()
            .find(|l| l.trim_start().starts_with(&format!("{} ", o.id)))
            .unwrap_or_else(|| panic!("no line for {o:?}"));
        assert!(line.ends_with(&o.text), "{line} / {o:?}");
    }
    assert!(offered.iter().any(|o| o.id == "p"), "{offered:?}");
}

/// What a report's quote of a card is checked against is the text the
/// model was told: the deck's in the prefix, another card's once seen,
/// and still so after a fresh conversation forgot it; never a card it was
/// not told, by any spelling of its name.
#[test]
fn the_card_texts_a_model_was_told_are_kept_for_the_game() {
    let (view, log) = board();
    let request = request(view.clone(), priority(&view), log);
    let mut narrator = Narrator::new(&request.context);
    let bolt = narrator.told_texts(" lightning  BOLT ");
    assert_eq!(
        bolt,
        [card_text(identity("Lightning Bolt").index, 0).unwrap()],
        "the deck's own card, in the prefix"
    );
    assert!(
        narrator.told_texts("Serra Angel").is_empty(),
        "not yet seen"
    );
    let _ = narrator.wake(&request, &[], None);
    let angel = narrator.told_texts("Serra Angel");
    assert_eq!(angel.len(), 1, "told on sight");
    narrator.forget_cards();
    assert_eq!(
        narrator.told_texts("serra angel"),
        angel,
        "a fresh conversation forgets it, the game does not"
    );
    for never in ["Black Lotus", "", "  "] {
        assert!(narrator.told_texts(never).is_empty(), "{never:?}");
    }
}

mod bugfix_regressions;
mod carbon;
mod carbon_b3;
mod carbon_b4;
mod carbon_b5;
mod carbon_b6;
mod carbon_b7;
mod carbon_b8;
mod central_reports_1208;
mod choice_words;
pub(crate) mod controlled;
mod either_cost;
mod enters_attacking;
mod event_object;
mod foretell;
mod hybrid_colors;
mod land_triggers;
mod llm_triage_027;
mod log_cap;
mod mana_bugs_027;
mod naming;
mod opening_hand;
mod owed;
mod pay_life;
mod power_surge;
mod raised;
mod suspend;
mod symbols_price;
mod token_offer;
mod triage;
mod trigger_order;
mod upkeep_payments;

/// A vote is told as one, and the ballot cast before it reaches the model
/// in the log it is narrated (CR 701.38a, 608.2d): the line is client-core's
/// log writer, the question this crate's own words.
#[test]
fn a_vote_is_asked_as_one_after_the_ballot_before_it() {
    use baylee_engine::choice::ChoicePrompt;
    let (view, _) = board();
    let serra = card(45, "Serra Angel");
    let log = LogTail {
        from: 0,
        entries: vec![line(
            7,
            LogEvent::Voted {
                player: THEM,
                object: known(&serra),
            },
        )],
    };
    let pending = Pending::ChooseCards {
        player: ME,
        options: vec![id(45), id(46)],
        min: 1,
        max: 1,
        prompt: ChoicePrompt::Vote,
        total: None,
    };
    let request = request(view, pending, log.clone());
    let mut narrator = Narrator::new(&request.context);
    narrator.hear(&log);
    let text = narrator.wake(&request, &[], None).text;
    assert!(text.contains("P2 voted for Serra Angel"), "{text}");
    assert!(text.contains("Vote: choose the one you vote for"), "{text}");
}

/// Liar's Pendulum's guess names the card whose name was chosen and whose
/// hand it is about, as it is said aloud at a table (Argon v Astra: the
/// guess was asked as a bare "Yes or no?").
#[test]
fn a_guess_names_the_chosen_card_and_whose_hand() {
    use baylee_engine::choice::YesNoPrompt;
    let (view, log) = board();
    let pending = Pending::YesNo {
        player: ME,
        prompt: YesNoPrompt::GuessNamedCardInHand {
            holder: THEM,
            card: identity("Lightning Bolt").index,
            face: 0,
        },
        source: None,
    };
    let request = request(view, pending, log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    assert!(
        wake.text
            .contains("Guess: does P2 have a card named Lightning Bolt in hand?"),
        "{}",
        wake.text
    );
    assert!(
        wake.text
            .contains("Yes: yes, Lightning Bolt is in that hand")
    );
    let decide = Decision {
        ask: Some(format!("q{}", wake.menu.question)),
        pick: vec!["n".into()],
        ..Decision::default()
    };
    assert_eq!(
        wake.menu.resolve(&decide).unwrap().act,
        Act::Now(PlayerAction::YesNo(false))
    );
}

/// A melded permanent wears a token definition's art and is two cards, so the
/// board never calls it a token (report 5.11.2026, Brisela).
#[test]
fn a_melded_permanent_is_not_called_a_token() {
    let mut brisela = token(30, 0, "Brisela, Voice of Nightmares", 9, 10);
    brisela.types = baylee_core::types::TypeSet::CREATURE;
    brisela.status = baylee_view::ObjectStatus::MELDED_CARD;
    let line = super::board::type_line(&brisela);
    assert!(!line.ends_with(" token"), "{line}");
    brisela.status = baylee_view::ObjectStatus::TOKEN;
    let line = super::board::type_line(&brisela);
    assert!(line.ends_with(" token"), "{line}");
}

/// The Ring is an emblem no card shows, so the seat's line says how often it
/// tempted the player, who bears it and what the abilities in force do, for
/// an opponent as for the seat itself; and the bearer's own line says so.
#[test]
fn the_ring_and_completed_dungeons_are_narrated_for_every_seat() {
    let (mut view, log) = board();
    let frodo = card(70, "Grizzly Bears");
    let seat = |view: &mut PlayerView, player: PlayerId| {
        view.seats.iter().position(|s| s.player == player).unwrap()
    };
    let (mine, theirs) = (seat(&mut view, ME), seat(&mut view, THEM));
    view.seats[mine].ring_temptations = 2;
    view.seats[mine].ring_bearer = Some(frodo.id);
    view.seats[theirs].ring_temptations = 5;
    view.seats[theirs].dungeons_completed = 1;
    view.battlefield.push(frodo);
    let request = request(
        view,
        Pending::Priority {
            player: ME,
            legal: Box::new(baylee_engine::choice::LegalActions {
                can_pass: true,
                ..Default::default()
            }),
        },
        log,
    );
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    let line = |start: &str| {
        text.lines()
            .find(|line| line.starts_with(start) && line.contains("life"))
            .unwrap_or_else(|| panic!("no line of {start}: {text}"))
    };
    let you = line("You (");
    assert!(
        you.contains("tempted by the Ring 2 times, Ring-bearer Grizzly Bears"),
        "{you}"
    );
    assert!(
        you.contains("draw a card") && !you.contains("sacrifices it"),
        "{you}"
    );
    let them = text
        .lines()
        .find(|line| line.contains("(opponent)") && line.contains("life"))
        .expect("the opponent's line");
    assert!(
        them.contains("tempted by the Ring 5 times, no Ring-bearer"),
        "{them}"
    );
    assert!(them.contains("each opponent loses 3 life"), "{them}");
    assert!(them.contains("1 dungeon completed"), "{them}");
    assert!(text.contains("your Ring-bearer"), "{text}");
}

/// The command zone ends a return, so the question says that there is one.
#[test]
fn a_commander_that_comes_back_is_said_to() {
    for returns in [false, true] {
        let (mut view, log) = board();
        let mut commander = card(70, "Grizzly Bears");
        if returns {
            commander.marks = [baylee_view::PermanentMark::Returning]
                .into_iter()
                .collect();
        }
        let question = Pending::YesNo {
            player: ME,
            prompt: baylee_engine::choice::YesNoPrompt::CommanderZone { card: commander.id },
            source: None,
        };
        view.exile[0].push(commander);
        let request = request(view, question, log);
        let text = Narrator::new(&request.context)
            .wake(&request, &[], None)
            .text;
        assert!(text.contains("into the command zone?"), "{text}");
        assert_eq!(
            text.contains("it returns to the battlefield by itself"),
            returns,
            "{text}"
        );
    }
}

#[test]
fn class_level_and_level_counters_are_narrated_independently() {
    let (mut view, log) = board();
    let mut class = card(70, "Druid Class");
    class.class_level = Some(3);
    class.counters.push(baylee_view::CounterEntry {
        kind: baylee_view::CounterKind::Level,
        count: 1,
    });
    view.battlefield.push(class);
    let mut marked = card(71, "Grizzly Bears");
    marked.marks = baylee_view::PermanentMark::ALL.into_iter().collect();
    view.battlefield.push(marked);
    let request = request(
        view,
        Pending::Priority {
            player: ME,
            legal: Box::new(baylee_engine::choice::LegalActions {
                can_pass: true,
                ..Default::default()
            }),
        },
        log,
    );
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    assert!(text.contains("Class level 3, 1 level counter"), "{text}");
    assert!(
        text.contains(
            "monstrous, renowned, saddled, solved, harnessed, goaded, returns to the battlefield"
        ),
        "{text}"
    );
}

#[test]
fn board_shows_chosen_card_type_second_subtype_number_linked_exile_and_held_choices() {
    let (mut view, log) = board();
    let mut lens = card(70, "Extraplanar Lens");
    let exiled_island = card(71, "Island");
    lens.linked_exile = vec![exiled_island.id];
    lens.chosen_card_type = Some(baylee_core::types::TypeSet::CREATURE);
    lens.chosen_subtype = Some(baylee_core::generated::subtypes::land::ISLAND);
    lens.second_chosen_subtype = Some(baylee_core::generated::subtypes::land::MOUNTAIN);
    lens.chosen_number = Some(4);
    view.battlefield.push(lens.clone());
    view.exile[0].push(exiled_island);
    view.held_choices = vec![
        baylee_view::HeldChoice {
            player: THEM,
            object: Some(id(45)),
            action: baylee_view::ChosenAction::Sacrifice,
        },
        baylee_view::HeldChoice {
            player: ME,
            object: None,
            action: baylee_view::ChosenAction::Discard,
        },
        baylee_view::HeldChoice {
            player: THEM,
            object: Some(lens.id),
            action: baylee_view::ChosenAction::ChangeControl,
        },
    ];
    let pending = Pending::ChooseCards {
        player: ME,
        options: vec![lens.id],
        min: 1,
        max: 1,
        prompt: baylee_engine::choice::ChoicePrompt::CostSacrifice,
        total: None,
    };
    let request = request(view, pending, log);
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    assert!(text.contains("chosen types Island, Mountain"), "{text}");
    assert!(text.contains("chosen card type creature"), "{text}");
    assert!(text.contains("chosen number 4"), "{text}");
    assert!(text.contains("exiled: Island #71"), "{text}");
    assert!(text.contains("chosen by P2 to sacrifice"), "{text}");
    assert!(
        text.contains(
            "Choices held so far: P2 to sacrifice Serra Angel #45, you to discard a card, P2 to give up control of Extraplanar Lens #70."
        ),
        "{text}"
    );
}

/// C65: Multi-face cards like Pompous Battlemage // Improvised Act (Prepared)
/// show all their faces under "New cards" on first sight.
#[test]
fn pompous_battlemage_new_cards_includes_prepared_spell_half() {
    let (mut view, log) = board();
    let mut battlemage = card(77, "Pompous Battlemage");
    battlemage.controller = THEM;
    battlemage.owner = THEM;
    battlemage.stack_item = Some(baylee_view::StackItem::Spell);
    view.stack.push(battlemage);
    let req = request(view, priority(&board().0), log);
    let text = Narrator::new(&req.context).wake(&req, &[], None).text;
    assert!(
        text.contains("Pompous Battlemage"),
        "expected front face in New cards:
{text}"
    );
    assert!(
        text.contains("Improvised Act"),
        "expected prepared spell half Improvised Act in New cards:
{text}"
    );
}

/// An answer's `stops` are the table's three-way toggles: a step on a
/// side's list is a stop, a step under `hard` a hard stop, which is on its
/// side's list too, and the header says both.
#[test]
fn an_answers_stops_carry_hard_stops_and_the_header_says_them() {
    let decision = Decision::from_decide(&serde_json::json!({
        "ask": "q3",
        "pick": ["p"],
        "stops": {
            "mine": ["main1", "Declare Blockers"],
            "theirs": ["attackers"],
            "hard": {"mine": ["main2"], "theirs": ["end", "no_such_step"]}
        }
    }))
    .unwrap();
    let stops = decision.stops.expect("stops");
    assert_eq!(stops.mine, ["main1", "blockers", "main2"]);
    assert_eq!(stops.theirs, ["attackers", "end_step"]);
    assert_eq!(stops.hard_mine, ["main2"]);
    assert_eq!(stops.hard_theirs, ["end_step"]);
    assert_eq!(
        stops.summary(),
        "stops: mine [main1, blockers, main2], theirs [attackers, end_step]; \
         hard (asked even under until): mine [main2], theirs [end_step]"
    );
    let plain = Stops::written(&["main1".into()], &[], &[], &[]);
    assert_eq!(plain.summary(), "stops: mine [main1], theirs []");
}

#[test]
fn exert_names_the_attacker_and_the_cost_of_saying_yes() {
    let (mut view, log) = board();
    let dragon = card(93, "Glorybringer");
    let attacker = dragon.id;
    view.battlefield.push(dragon);
    let pending = Pending::YesNo {
        player: ME,
        prompt: baylee_engine::choice::YesNoPrompt::Exert { attacker },
        source: None,
    };
    let request = request(view, pending, log);
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    assert!(
        text.contains("Exert Glorybringer #93 as it attacks?"),
        "{text}"
    );
    assert!(text.contains("next untap step"));
    assert!(text.contains("attack without exerting"));
}

#[test]
fn optional_search_explains_both_library_outcomes() {
    let (view, log) = board();
    let pending = Pending::YesNo {
        player: ME,
        prompt: baylee_engine::choice::YesNoPrompt::SearchAndShuffle,
        source: None,
    };
    let request = request(view, pending, log);
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    assert!(text.contains("search and then shuffle"));
    assert!(text.contains("leave the library untouched"));
}

#[test]
fn archenemy_prompt_names_the_lead_and_individual_payments() {
    let [lead, boss, mate, last] = [0, 1, 2, 3].map(baylee_core::ids::PlayerId::new);
    let (mut view, log) = board();
    view.table = Some(baylee_view::TableFacts {
        game_type: baylee_core::preset::GameType::Archenemy,
        roles: None,
        division: None,
        final_traitor: None,
        emperor: None,
        winners: baylee_core::ids::SeatSet::new(),
        archenemy: Some(baylee_view::ArchenemyTable {
            boss,
            primary: lead,
            ally_primary: Some(lead),
            active_members: [lead, mate, last].into_iter().collect(),
        }),
    });
    let pending = priority(&view);
    let request = request(view, pending, log);
    let mut narrator = Narrator::new(&request.context);
    narrator.hear(&request.log);
    let text = narrator.wake(&request, &[], None).text;
    assert!(text.contains("Archenemy without schemes"));
    assert!(text.contains("declares all attacks") && text.contains("declares all blocks"));
    assert!(text.contains("Each controller pays their own costs"));
}

/// An emblem has its source's name and no card (CR 114.3). Without a word it
/// read as that planeswalker in the command zone; and one that another player
/// was given says "you" about them (CR 114.2).
#[test]
fn an_emblem_says_whose_it_is_and_what_it_does() {
    let (mut view, log) = board();
    let emblem = |id, owner: PlayerId, source| {
        let mut emblem = card(id, source);
        emblem.card = None;
        emblem.rules = None;
        emblem.types = baylee_core::types::TypeSet::EMPTY;
        (emblem.owner, emblem.controller) = (owner, owner);
        emblem
    };
    view.command[usize::from(ME.get())].push(emblem(70, ME, "Venser, the Sojourner"));
    view.command[usize::from(THEM.get())].push(emblem(71, THEM, "Ob Nixilis Reignited"));
    let mut trigger = card(72, "Ob Nixilis Reignited");
    trigger.card = None;
    trigger.rules = None;
    trigger.types = baylee_core::types::TypeSet::EMPTY;
    (trigger.owner, trigger.controller) = (THEM, THEM);
    trigger.stack_item = Some(baylee_view::StackItem::Ability {
        source: ObjectId::new(71, 0),
        ability: None,
        text: None,
        rules: None,
        token: None,
    });
    view.stack.push(trigger);
    let request = request(
        view,
        Pending::Priority {
            player: ME,
            legal: Box::new(baylee_engine::choice::LegalActions {
                can_pass: true,
                ..Default::default()
            }),
        },
        log,
    );
    let text = Narrator::new(&request.context)
        .wake(&request, &[], None)
        .text;
    for said in [
        "(your emblem: \"Whenever you cast a spell, exile target permanent.\")",
        "(P2's emblem, \"you\" in it is P2: \"Whenever a player draws a card, you lose 2 life.\")",
        "P2's ability of Ob Nixilis Reignited #71: \"Whenever a player draws a card, you lose 2 life.\"",
    ] {
        assert!(text.contains(said), "{said} is missing in\n{text}");
    }
}
