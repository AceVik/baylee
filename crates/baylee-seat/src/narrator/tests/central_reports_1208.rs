//! Four reports language-model seats filed in Baylee Central, each played
//! again on a real engine (08.12.2026): Urza and the Mox it alone could tap
//! counted as two mana (01a23254), Dramatic Reversal beside a Phyrexian
//! Metamorph copying Talisman of Curiosity under Kinnan (01a223d8), Koma
//! beside a floating pool and Delighted Halfling (01a23c32), and Gush's two
//! Islands asked as two questions that each said "exactly 1" (01a23835).

use super::carbon_b4::{asked_with_note, told};
use super::*;
use crate::wake::tests::played::position;
use baylee_core::mana::{ManaColor, ManaCost};
use baylee_engine::choice::{CastModeKind, ChoicePrompt, Pending, PlayerAction};
use baylee_gamehost::Session;

/// Seat 0's first permanent named `name`.
fn mine(session: &Session, name: &str) -> ObjectId {
    session
        .observe_view(ME)
        .battlefield
        .iter()
        .find(|o| o.controller == ME && o.name == name)
        .unwrap_or_else(|| panic!("{name} is not on seat 0's battlefield"))
        .id
}

/// The card named `name` in seat 0's hand.
fn held(session: &Session, name: &str) -> ObjectId {
    session
        .observe_view(ME)
        .hand
        .iter()
        .find(|o| o.name == name)
        .unwrap_or_else(|| panic!("{name} is not in seat 0's hand"))
        .id
}

/// The offer seat 0 holds now.
fn legal(session: &Session) -> baylee_engine::choice::LegalActions {
    match session.pending() {
        Pending::Priority { player, legal } if *player == ME => (**legal).clone(),
        other => panic!("seat 0 holds no priority: {other:?}"),
    }
}

/// The first ability of `id` the offer lists.
fn ability_of(session: &Session, id: ObjectId) -> u32 {
    let offer = legal(session);
    let Some(&(_, index)) = offer.abilities.iter().find(|&&(source, _)| source == id) else {
        panic!("no ability of {id:?} is offered");
    };
    index
}

/// The words of every option seat 0 is offered now.
fn offered(session: &Session) -> Vec<String> {
    let request = asked_with_note(session);
    Narrator::new(&request.context)
        .menu(&request)
        .offered()
        .iter()
        .map(|o| o.text.clone())
        .collect()
}

/// Taps `source`'s ability `index`, answering a colour it asks with `color`.
fn tap(session: &mut Session, source: ObjectId, index: u32, color: Option<ManaColor>) {
    session
        .act_slice(
            ME,
            PlayerAction::ActivateAbility {
                source,
                ability_index: index,
            },
            0,
        )
        .expect("the tap is offered");
    if let Pending::ChooseColor { .. } = session.pending() {
        let color = color.expect("the tap asks a colour");
        session
            .act_slice(ME, PlayerAction::ChooseColor(color), 0)
            .expect("its colour");
    }
}

/// Sends an option's taps and its action as the bridge does, answering a
/// question a tap's own cost asks with its only answer (the seat does,
/// `seatstate::follow_plan`).
fn send_paying(session: &mut Session, act: Act) {
    let (steps, then) = match act {
        Act::Now(action) => (Vec::new(), action),
        Act::Taps { steps, then } => (steps, then),
    };
    for step in &steps {
        session
            .act_slice(ME, crate::narrator::tap(step), 0)
            .unwrap_or_else(|e| panic!("the tap of {step:?} is refused: {e:?}"));
        if let Pending::ChooseCards {
            options, min: 1, ..
        } = session.pending().clone()
        {
            assert_eq!(options.len(), 1, "the tap's cost asks with one answer");
            session
                .act_slice(ME, PlayerAction::ChooseObjects { objects: options }, 0)
                .expect("the cost's answer");
        }
        if let Some(color) = step.color {
            session
                .act_slice(ME, PlayerAction::ChooseColor(color), 0)
                .expect("its colour");
        }
    }
    session
        .act_slice(ME, then, 0)
        .expect("what the taps are for");
}

/// Report 01a23254 (turn 7): Underground River, Mox Opal and Urza, Lord
/// High Artificer untapped and every other artifact tapped, and the seat was
/// offered Hullbreacher (`{2}{U}`) tapping all three. Urza's "Tap an
/// untapped artifact you control: Add {U}" needs an artifact the plan does
/// not tap for its own mana (CR 118.3), and the Mox was the only one: two
/// mana stood there, not three. Mox Sapphire stands in for the Mox Opal,
/// whose metalcraft wants two more artifacts that would be Urza's to tap.
///
/// The engine refuses the plan where it breaks: once the Mox is tapped for
/// its own mana, Urza's ability is no longer offered, and sent anyway it is
/// refused.
#[test]
fn urza_and_the_only_artifact_it_could_tap_are_not_two_mana() {
    let (mut session, _, _) = position(
        &[
            "Urza, Lord High Artificer",
            "Mox Sapphire",
            "Underground River",
        ],
        &["Hullbreacher"],
        &[],
    );
    let urza = mine(&session, "Urza, Lord High Artificer");
    let mox = mine(&session, "Mox Sapphire");
    let urzas = ability_of(&session, urza);
    ability_of(&session, mox);
    let options = offered(&session);
    assert!(
        !options.iter().any(|o| o.starts_with("Cast Hullbreacher")),
        "River, the Mox and Urza tapping the Mox are two mana, and Hullbreacher costs three: \
         {options:#?}"
    );

    let moxs = ability_of(&session, mox);
    tap(&mut session, mox, moxs, Some(ManaColor::Blue));
    assert!(
        !legal(&session)
            .abilities
            .iter()
            .any(|&(source, _)| source == urza),
        "with the Mox tapped, Urza's ability has nothing to tap"
    );
    assert!(
        session
            .act_slice(
                ME,
                PlayerAction::ActivateAbility {
                    source: urza,
                    ability_index: urzas,
                },
                0,
            )
            .is_err(),
        "the table refuses Urza's tap with no untapped artifact"
    );
}

/// What a plan with Urza may still do: Island, Sol Ring and Urza pay Lord
/// of Atlantis's `{U}{U}`, Urza tapping the Ring the plan leaves alone. A
/// fix that dropped Urza wherever its only artifact makes mana of its own
/// would lose this. Taken, the option casts the Lord: Urza's tap is sent
/// after the Island's, and its cost question has the Ring as its one answer.
#[test]
fn urza_still_taps_the_sol_ring_the_plan_leaves_untapped() {
    let (mut session, _, _) = position(
        &["Urza, Lord High Artificer", "Sol Ring", "Island"],
        &["Lord of Atlantis"],
        &[],
    );
    let lord = held(&session, "Lord of Atlantis");
    let urza = mine(&session, "Urza, Lord High Artificer");
    let request = asked_with_note(&session);
    let menu = Narrator::new(&request.context).menu(&request);
    let option = menu
        .offered()
        .iter()
        .find(|o| o.text.starts_with("Cast Lord of Atlantis"))
        .unwrap_or_else(|| {
            panic!(
                "Island and Urza tapping the Ring pay {{U}}{{U}}: {:#?}",
                menu.offered()
            )
        })
        .clone();
    let act = menu
        .resolve(&Decision {
            ask: Some(format!("q{}", request.question)),
            pick: vec![option.id.clone()],
            ..Default::default()
        })
        .expect("the option resolves")
        .act;
    let Act::Taps { steps, .. } = &act else {
        panic!("the Lord is cast by taps: {act:?}");
    };
    assert_eq!(
        steps.last().map(|step| step.source),
        Some(urza),
        "Urza's tap comes last, after the Island's: {steps:?}"
    );
    send_paying(&mut session, act);
    assert!(
        session.observe_view(ME).stack.iter().any(|o| o.id == lord),
        "Lord of Atlantis is on the stack"
    );
}

/// The same double count in its commoner shape: Springleaf Drum's "{T}, Tap
/// an untapped creature you control" with Llanowar Elves its only creature.
/// Forest and the Elves are two green; the Drum can only tap the Elves the
/// plan already tapped, so Eternal Witness (`{1}{G}{G}`) is out of reach.
#[test]
fn springleaf_drum_and_its_only_creature_are_not_two_mana() {
    let (session, _, legal) = position(
        &["Springleaf Drum", "Llanowar Elves", "Forest"],
        &["Eternal Witness"],
        &[],
    );
    let drum = mine(&session, "Springleaf Drum");
    let elves = mine(&session, "Llanowar Elves");
    assert!(
        legal.abilities.iter().any(|&(id, _)| id == drum)
            && legal.abilities.iter().any(|&(id, _)| id == elves),
        "the Drum and the Elves both tap for mana: {legal:?}"
    );
    let options = offered(&session);
    assert!(
        !options
            .iter()
            .any(|o| o.starts_with("Cast Eternal Witness")),
        "the Forest and the Elves are two mana, the Drum no third: {options:#?}"
    );
}

/// Answers what follows seat 0's last action until it holds priority on an
/// empty stack: every priority passed, and the rest by `answer`.
fn settle(
    session: &mut Session,
    mut answer: impl FnMut(&Session, &Pending) -> Option<PlayerAction>,
) {
    for _ in 0..40 {
        let pending = session.pending().clone();
        if matches!(pending, Pending::Priority { player, .. } if player == ME)
            && session.observe_view(ME).stack.is_empty()
        {
            return;
        }
        let player = pending.asked().expect("the table stays playable");
        let action = answer(session, &pending).unwrap_or_else(|| match &pending {
            Pending::Priority { .. } => PlayerAction::PassPriority,
            other => panic!("unexpected question: {other:?}"),
        });
        session
            .act_slice(player, action, 0)
            .expect("the answer is taken");
    }
    panic!("the stack never emptied");
}

/// Report 01a223d8 (q367, turn 11): Kinnan, Bonder Prodigy and a Phyrexian
/// Metamorph that entered as a copy of Talisman of Curiosity, the Metamorph
/// untapped, and Dramatic Reversal (`{1}{U}`) was not offered. The copy has
/// the Talisman's "{T}: Add {G} or {U}" (CR 707.2), and Kinnan adds one
/// more of the type it made (a nonland permanent tapped for mana), so the
/// copy alone pays `{U}{U}`. The real Talisman paid for the Metamorph and
/// is tapped here, so only the copy can pay. The report's build predates
/// #470, which counted a Talisman's coloured tap beside Kinnan; this pins
/// the copy.
#[test]
fn a_metamorph_copying_a_talisman_pays_dramatic_reversal_beside_kinnan() {
    let (mut session, _, _) = position(
        &[
            "Kinnan, Bonder Prodigy",
            "Talisman of Curiosity",
            "Island",
            "Island",
        ],
        &["Phyrexian Metamorph", "Dramatic Reversal"],
        &[],
    );
    let talisman = mine(&session, "Talisman of Curiosity");
    let metamorph = held(&session, "Phyrexian Metamorph");
    // {C} from the Talisman and Kinnan's {C}, {U}{U} from the Islands.
    tap(&mut session, talisman, 0, None);
    for island in session
        .observe_view(ME)
        .battlefield
        .iter()
        .filter(|o| o.name == "Island")
        .map(|o| o.id)
        .collect::<Vec<_>>()
    {
        session
            .act_slice(ME, PlayerAction::ActivateManaAbility { source: island }, 0)
            .expect("an Island's blue");
    }
    session
        .act_slice(ME, PlayerAction::CastSpell { card: metamorph }, 0)
        .expect("the Metamorph is cast off the pool");
    settle(&mut session, |_, pending| match pending {
        // {U/P} is paid with the floating {U}, not 2 life.
        Pending::YesNo {
            prompt: baylee_engine::choice::YesNoPrompt::PayLife { .. },
            ..
        } => Some(PlayerAction::YesNo(false)),
        Pending::ChooseTargets {
            options,
            reason: baylee_engine::choice::TargetPrompt::CopyOf,
            ..
        } if options.contains(&talisman) => Some(PlayerAction::ChooseTargets {
            objects: vec![talisman],
            players: Vec::new(),
        }),
        _ => None,
    });
    let view = session.observe_view(ME);
    let copy = view
        .battlefield
        .iter()
        .find(|o| o.id == metamorph)
        .expect("the Metamorph is on the battlefield");
    assert_eq!(copy.name, "Talisman of Curiosity", "it entered as the copy");
    assert!(
        view.battlefield
            .iter()
            .find(|o| o.id == talisman)
            .is_some_and(|o| o.status.contains(baylee_view::ObjectStatus::TAPPED)),
        "the real Talisman is tapped"
    );
    assert_eq!(view.seats[0].mana_pool.total(), 0, "nothing floats");
    let options = offered(&session);
    assert!(
        options
            .iter()
            .any(|o| o.starts_with("Cast Dramatic Reversal")),
        "the copy's {{U}} and Kinnan's {{U}} pay {{1}}{{U}}: {options:#?}"
    );
}

/// Report 01a23c32 (q184, turn 8): `{U}{U}{C}{C}{C}{C}` floating, Delighted
/// Halfling ("Spend this mana only to cast a legendary spell") and Dryad
/// Arbor untapped, Kinnan on the battlefield, and Koma, Cosmos Serpent
/// (`{3}{G}{G}{U}{U}`, legendary) was not offered. The pool pays `{3}{U}{U}`,
/// the Halfling one `{G}` (CR 106.6: a legendary spell) and the Arbor the
/// other. The pool is made here as it was there: the Islands' blue and
/// Basalt Monolith's three with Kinnan's fourth.
#[test]
fn koma_is_offered_beside_the_pool_the_halfling_and_the_arbor() {
    let (mut session, _, opening) = position(
        &[
            "Kinnan, Bonder Prodigy",
            "Delighted Halfling",
            "Dryad Arbor",
            "Island",
            "Tropical Island",
            "Basalt Monolith",
        ],
        &["Koma, Cosmos Serpent"],
        &[],
    );
    let halfling = mine(&session, "Delighted Halfling");
    let arbor = mine(&session, "Dryad Arbor");
    assert!(
        opening.abilities.iter().any(|&(id, _)| id == halfling),
        "the Halfling taps for mana: {opening:?}"
    );
    assert!(
        opening.mana_abilities.contains(&arbor)
            || opening.abilities.iter().any(|&(id, _)| id == arbor),
        "the Arbor taps for mana: {opening:?}"
    );
    let island = mine(&session, "Island");
    let tropical = mine(&session, "Tropical Island");
    let monolith = mine(&session, "Basalt Monolith");
    session
        .act_slice(ME, PlayerAction::ActivateManaAbility { source: island }, 0)
        .expect("the Island's blue");
    // Two basic land types: its printed "{T}: Add {G} or {U}", no shortcut.
    let tropicals = ability_of(&session, tropical);
    tap(&mut session, tropical, tropicals, Some(ManaColor::Blue));
    let monoliths = ability_of(&session, monolith);
    tap(&mut session, monolith, monoliths, None);
    let pool = session.observe_view(ME).seats[0].mana_pool;
    assert_eq!(
        (pool.blue, pool.colorless, pool.total()),
        (2, 4, 6),
        "{{U}}{{U}}{{C}}{{C}}{{C}}{{C}} floats: {pool:?}"
    );
    // Each reader in the order the offer is built, so the first that drops
    // Koma is the one that says so.
    let koma = held(&session, "Koma, Cosmos Serpent");
    let legal = self::legal(&session);
    let spend = baylee_engine::choice::Spend::cast(koma, CastModeKind::Normal);
    assert!(
        legal
            .restricted_taps_for(spend)
            .iter()
            .any(|&(id, _)| id == halfling),
        "the engine says the Halfling's mana may pay for Koma: {legal:?}"
    );
    let view = session.observe_view(ME);
    let cost = ManaCost::parse("{3}{G}{G}{U}{U}");
    assert!(
        baylee_ai::plan_for_spell(&cost, &pool, &view, &legal, koma, CastModeKind::Normal)
            .is_some(),
        "the seat's planner pays Koma: plain {:#?}, restricted {:#?}",
        baylee_ai::seat_mana_sources(&view, &legal),
        baylee_ai::spend::restricted_sources(&view, &legal),
    );
    assert!(
        crate::wake::reachable(&view, &legal)
            .iter()
            .any(|reach| reach.object == koma),
        "Koma is in reach"
    );
    let options = offered(&session);
    assert!(
        options.iter().any(|o| o.starts_with("Cast Koma")),
        "the pool, the Halfling's {{G}} and the Arbor's pay {{3}}{{G}}{{G}}{{U}}{{U}}: {options:#?}"
    );
    // Taken, the option casts Koma: the Halfling's two mana are counted, and
    // a count the table did not make would leave the board tapped and Koma
    // in the hand.
    let request = asked_with_note(&session);
    let act = super::carbon::picked(&request, "Cast Koma");
    send_paying(&mut session, act);
    assert!(
        session.observe_view(ME).stack.iter().any(|o| o.id == koma),
        "Koma is on the stack"
    );
}

/// The `QUESTION:` line of what seat 0 is asked now.
fn question(session: &Session) -> String {
    let text = told(&asked_with_note(session));
    text.lines()
        .find(|line| line.starts_with("QUESTION:"))
        .unwrap_or_else(|| panic!("no question: {text}"))
        .to_owned()
}

/// Report 01a23835 (q227, turn 15): Gush's alternative cost returns two
/// Islands, and the engine asks for them one at a time (CR 601.2h: every
/// question before anything is paid), each question "exactly 1". The model
/// read the first as Gush returning one Island. Each question now says which
/// of the two it is; the second lists the Islands but the one chosen.
#[test]
fn gushs_two_islands_are_asked_as_the_first_and_the_second_of_two() {
    let (mut session, _, _) = position(&["Island", "Island", "Island"], &["Gush"], &[]);
    let gush = held(&session, "Gush");
    session
        .act_slice(ME, PlayerAction::CastSpell { card: gush }, 0)
        .expect("Gush is cast");
    // With no mana floating the Islands are the only way, and the table
    // takes it without asking; with a choice, it is chosen.
    if let Pending::ChooseCastMode { options, .. } = session.pending().clone() {
        let islands = options
            .iter()
            .find(|o| o.kind == CastModeKind::Alternative(0))
            .expect("the Islands are offered")
            .index;
        session
            .act_slice(
                ME,
                PlayerAction::ChooseMode(usize::try_from(islands).expect("a small index")),
                0,
            )
            .expect("the Islands are chosen");
    }
    let Pending::ChooseCards {
        options: first,
        prompt: ChoicePrompt::CostReturn,
        ..
    } = session.pending().clone()
    else {
        panic!("Gush asks for an Island: {:?}", session.pending());
    };
    assert_eq!(first.len(), 3);
    let line = question(&session);
    assert!(
        line.contains("the first of the 2 Islands"),
        "the first question says it is the first of two: {line}"
    );
    session
        .act_slice(
            ME,
            PlayerAction::ChooseObjects {
                objects: vec![first[0]],
            },
            0,
        )
        .expect("the first Island");
    let Pending::ChooseCards {
        options: second,
        prompt: ChoicePrompt::CostReturn,
        ..
    } = session.pending().clone()
    else {
        panic!("Gush asks for the second Island: {:?}", session.pending());
    };
    assert_eq!(second.len(), 2, "the first Island is not offered again");
    let line = question(&session);
    assert!(
        line.contains("the second of the 2 Islands"),
        "the second question says it is the second of two: {line}"
    );
}
