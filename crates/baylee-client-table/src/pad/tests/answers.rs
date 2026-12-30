//! Every question the game asks is answered with a controller alone, at the
//! table as it is drawn ([`super::whole`]). The list below is also the match
//! over [`Prompt`]: a question that is new has to be answered here before this
//! compiles.

use baylee_client_core::arrange::Row;
use baylee_client_core::choicewords::pool::{PoolQuestion, pile_questions, reselect_questions};
use baylee_client_core::interaction::{Interaction, Prompt};
use baylee_client_core::test_support::{ViewBuilder, statics, token};
use baylee_core::ids::SourceChoiceId;
use baylee_core::ids::{AbilityRef, CardIndex, DamageSourceRef, Defender, ObjectId, PlayerId};
use baylee_core::types::TypeSet;
use baylee_engine::choice::{
    ArrangePile, ArrangePlace, ArrangePrompt, BlockOption, CastModeDesc, CastModeKind,
    ChoicePrompt, DamageChoiceId, DamageEffectKind, DamageEffectOption, DamagePartView,
    ManaAbilityChoice, ManaChoiceId, NumberPrompt, Pending, PlayerAction, TargetPrompt,
    YesNoPrompt,
};
use baylee_view::PlayerView;

use super::PadButton::{
    BumperRight as NEXT, Down as D, Left, Menu, North as Y, Right as R, South as A,
    TriggerLeft as TAKEN_UP, Up as U,
};
use super::whole::whole;
use super::*;

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);
const DAMAGE: DamageChoiceId = DamageChoiceId { batch: 8, step: 3 };

/// A question and the table it is asked at.
struct Asked(PlayerView, Pending);

const fn obj(slot: u32) -> ObjectId {
    ObjectId::new(slot, 0)
}

/// Two creatures on either side, and three cards in hand.
pub(super) fn board() -> ViewBuilder {
    ViewBuilder::new(2)
        .with_hand(vec![("One", 1, 1), ("Two", 2, 2), ("Three", 3, 3)])
        .with_battlefield(0, [10, 11].map(|slot| token(slot, 0, "Bear", 2, 2)))
        .with_battlefield(1, [20, 21].map(|slot| token(slot, 1, "Wolf", 2, 2)))
}

/// Asked at a table on which nothing is special.
fn plain(pending: Pending) -> Asked {
    Asked(board().build(), pending)
}

/// Asked while the player looks at two cards of a library.
fn looked_at(pending: Pending) -> Asked {
    let mut view = board().build();
    view.looking_at = [10, 11].map(|slot| token(slot, 0, "Bear", 2, 2)).to_vec();
    view.battlefield.retain(|card| card.controller != ME);
    Asked(view, pending)
}

fn cards(options: Vec<ObjectId>, min: u8) -> Pending {
    Pending::ChooseCards {
        player: ME,
        options,
        min,
        max: 1,
        prompt: ChoicePrompt::Generic,
        total: None,
    }
}

fn yes_no(prompt: YesNoPrompt, source: Option<AbilityRef>) -> Pending {
    Pending::YesNo {
        player: ME,
        prompt,
        source,
    }
}

/// The ability of a card that asks this kind of question.
fn of_card(name: &str, prompt: YesNoPrompt, asks: fn(&Prompt) -> bool) -> Pending {
    let card = baylee_cards::decks::by_name(name).expect("in the pool");
    (0..16)
        .map(|index| yes_no(prompt, Some(AbilityRef::new(card, index))))
        .find(|pending| asks(&Interaction::new(pending.clone(), ME).prompt()))
        .expect("an ability that asks this")
}

fn part(id: u32, amount: u32) -> DamagePartView {
    DamagePartView {
        id,
        source: obj(id),
        recipient: baylee_engine::event::DamageTarget::Player(ME),
        amount,
        is_combat: true,
        preventable: true,
    }
}

fn effect() -> DamageEffectOption {
    DamageEffectOption {
        id: 91,
        source: None,
        ability: None,
        controller: ME,
        kind: DamageEffectKind::PreventNext { remaining: 4 },
        parts: vec![20, 21],
    }
}

fn source(slot: u32) -> DamageSourceRef {
    DamageSourceRef {
        object: obj(slot),
        version: 2,
    }
}

/// Of two piles, the question which one, or the question which cards make the
/// first.
fn pile(name: &str, making: bool) -> Asked {
    let [made, chosen] = pile_questions()
        .into_iter()
        .find(|[_, chosen]| chosen.name == name)
        .expect("a pool card with two piles");
    let PoolQuestion { view, pending, .. } = if making { made } else { chosen };
    Asked(view, pending)
}

fn with_counters() -> Asked {
    let mut ability = token(9, 0, "Ability", 0, 0);
    ability.stack_item = Some(baylee_view::StackItem::Ability {
        source: obj(10),
        ability: None,
        text: None,
        rules: None,
        token: None,
    });
    ability.counters = vec![baylee_view::CounterEntry {
        kind: baylee_view::CounterKind::MINUS_ONE,
        count: 3,
    }];
    Asked(
        board().with_stack(vec![ability]).build(),
        yes_no(YesNoPrompt::MayDo, None),
    )
}

fn what_it_attacks() -> Asked {
    let mut walker = token(30, 1, "Walker", 0, 0);
    walker.types = TypeSet::PLANESWALKER;
    let mut view = ViewBuilder::new(2)
        .with_hand(vec![("One", 1, 1)])
        .with_battlefield(0, [token(10, 0, "Bear", 2, 2)])
        .with_battlefield(1, [walker])
        .build();
    view.phase = baylee_view::Phase::Combat;
    Asked(view, cards(vec![obj(30)], 0))
}

fn returning_commander() -> Asked {
    let mut commander = token(40, 0, "Bear", 2, 2);
    commander.marks = commander.marks.with(baylee_view::PermanentMark::Returning);
    let mut view = board().build();
    view.exile[0].push(commander);
    let prompt = YesNoPrompt::CommanderZone { card: obj(40) };
    Asked(view, yes_no(prompt, None))
}

fn attackers() -> Pending {
    Pending::ChooseAttackers {
        alone: Vec::new(),
        minimum_required: None,
        player: ME,
        attackers: vec![obj(10), obj(11)],
        defenders: vec![Defender::Player(THEM)],
        required: Vec::new(),
        limits: Vec::new(),
    }
}

fn blockers() -> Pending {
    let blocks = |slot| BlockOption {
        blocker: obj(slot),
        attackers: vec![obj(20)],
    };
    Pending::ChooseBlockers {
        demands: Vec::new(),
        player: ME,
        attacker: THEM,
        blockers: vec![blocks(10), blocks(11)],
        capacity: Vec::new(),
        obeying: Vec::new(),
        bounds: Vec::new(),
    }
}

/// Asks, plays the buttons and answers with what was sent, which is one answer
/// that the rules take.
fn answers(name: &str, buttons: &[PadButton], Asked(view, pending): Asked) -> PlayerAction {
    let prompt = Interaction::new(pending.clone(), ME).prompt_in(&view);
    assert_eq!(kind(&prompt), name, "{prompt:?}");
    let mut duel = Duel {
        statics: Some(statics(60)),
        ..Duel::default()
    };
    duel.receive_view(view);
    let mut bench = whole(duel);
    bench.asks(pending.clone());
    let mut trace = vec![format!("{:?}", bench.reads())];
    for button in buttons {
        bench.plays(&[*button]);
        trace.push(format!("{button:?} -> {:?}", bench.reads()));
    }
    let sent = bench.sent();
    let [action] = sent.as_slice() else {
        let duel = bench.app.world().resource::<Duel>();
        let stands = duel.interaction.as_ref().map(|i| {
            let chosen = i.confirm();
            format!("{chosen:?}, {:?}, {:?}", i.chosen_index(), duel.hovered)
        });
        panic!("{sent:?}\n{trace:#?}\n{stands:?}\n{:#?}", bench.offers());
    };
    let fault = pending.answer_fault(action);
    assert!(fault.is_none(), "{action:?}: {fault:?}\n{trace:#?}");
    action.clone()
}

macro_rules! answered {
    ($($name:ident: $prompt:pat, $buttons:expr, $asked:expr;)*) => {
        /// The name of the test that answers this question.
        fn kind(prompt: &Prompt) -> &'static str {
            match prompt {
                Prompt::Waiting { .. } | Prompt::Deciding { .. } | Prompt::GameOver => {
                    "nothing is asked"
                }
                // No card of the pool divides a prevented amount yet. It is asked
                // for in the shape of a number, which `a_share` answers.
                Prompt::PreventionShare { .. } => "a share",
                $($prompt => stringify!($name),)*
            }
        }
        $(#[test]
        fn $name() {
            answers(stringify!($name), &$buttons, $asked);
        })*
        /// Every question of the list, with its name.
        fn every_question() -> Vec<(&'static str, Asked)> {
            vec![$((stringify!($name), $asked)),*]
        }
    };
}

// `TAKEN_UP` takes the controller in hand and does nothing else, so what is pressed
// next takes what the focus began on.
answered! {
    priority: Prompt::Priority, [Y], plain(Pending::Priority {
        player: ME,
        legal: Box::new(baylee_engine::choice::LegalActions { can_pass: true, ..default() }),
    });
    mulligan: Prompt::Mulligan { .. }, [R, A], plain(Pending::Mulligan {
        player: ME,
        taken: 0,
        next_is_free: false,
        can_take: true,
    });
    bottom: Prompt::BottomCards { .. }, [R, A, Y], plain(Pending::MulliganBottom {
        player: ME,
        count: 1,
    });
    attack: Prompt::DeclareAttackers, [TAKEN_UP, A, Y], plain(attackers());
    block: Prompt::DeclareBlockers { .. }, [TAKEN_UP, A, Y], plain(blockers());
    discard: Prompt::Discard { .. }, [R, A, Y], plain(Pending::DiscardChoice {
        player: ME,
        count: 1,
    });
    legend: Prompt::LegendRule, [TAKEN_UP, A, Y], plain(Pending::LegendChoice {
        player: ME,
        options: vec![obj(10), obj(11)],
    });
    choose_cards: Prompt::ChooseCards { .. }, [TAKEN_UP, A, Y], plain(cards(vec![obj(10), obj(20)], 1));
    targets: Prompt::ChooseTargets { .. }, [TAKEN_UP, A, Y], plain(Pending::ChooseTargets {
        player: ME,
        options: vec![obj(20), obj(21)],
        player_options: vec![THEM],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    });
    reselect: Prompt::Reselect(_), [TAKEN_UP, A, Y], {
        let (PoolQuestion { view, pending, .. }, _) = reselect_questions().remove(0);
        Asked(view, pending)
    };
    words: Prompt::TextReplacement { .. }, [R, A, D, R, R, A, Y], plain(Pending::ChooseNumber {
        player: ME,
        min: 0,
        max: 19,
        reason: NumberPrompt::TextReplacement {
            kind: baylee_cards_dsl::TextWordKind::Color,
            target: source(10),
        },
    });
    mana_ability: Prompt::ChooseManaAbility { .. }, [D, Y], plain(Pending::ChooseManaAbility {
        player: ME,
        choice: ManaChoiceId { source: source(10), step: 3 },
        options: [10, 11]
            .map(|slot| ManaAbilityChoice { source: source(slot), ability_index: Some(1) })
            .to_vec(),
    });
    damage_source: Prompt::ChooseDamageSource { .. }, [D, Y], plain(Pending::ChooseDamageSource {
        player: ME,
        choice: SourceChoiceId::new(10),
        options: vec![source(20), source(21)],
    });
    damage_effect: Prompt::ChooseDamageEffect { .. }, [D, Y], plain(Pending::ChooseDamageEffect {
        player: ME,
        choice: DAMAGE,
        damage: vec![part(20, 3), part(21, 5)],
        options: vec![effect()],
    });
    prevention: Prompt::AllocatePrevention { .. }, [R, R, R, D, R, Y], plain(Pending::AllocatePrevention {
        player: ME,
        choice: DAMAGE,
        effect: effect(),
        damage: vec![part(20, 3), part(21, 5)],
        total: 4,
    });
    subtype: Prompt::ChooseSubtype { .. }, [D, Y], plain(Pending::ChooseSubtype {
        player: ME,
        options: (0..40).map(baylee_core::ids::SubtypeId::new).collect(),
    });
    card_name: Prompt::ChooseCardName { .. }, [D, Y], plain(Pending::ChooseCardName {
        player: ME,
        types: TypeSet::default(),
        excluded_types: TypeSet::LAND,
        excluded_supertypes: default(),
    });
    number: Prompt::ChooseNumber { .. }, [U, U, Y], plain(Pending::ChooseNumber {
        player: ME,
        min: 0,
        max: 5,
        reason: NumberPrompt::X,
    });
    piles: Prompt::ChoosePile { .. }, [D, Y], plain(Pending::ChoosePile {
        player: ME,
        piles: vec![vec![obj(10)], vec![obj(11)]],
        label: None,
    });
    arrange: Prompt::Arrange { .. }, [Y], looked_at(Pending::Arrange {
        player: ME,
        cards: vec![obj(10), obj(11)],
        piles: vec![ArrangePile::all_of(ArrangePlace::LibraryTop, 2)],
        prompt: ArrangePrompt::Order,
    });
    card_type: Prompt::ChooseCardType { .. }, [R, A], plain(Pending::ChooseCardType {
        player: ME,
        options: vec![TypeSet::CREATURE, TypeSet::ARTIFACT],
    });
    counter: Prompt::ChooseCounterKind { .. }, [R, A], plain(Pending::ChooseCounterKind {
        player: ME,
        choices: vec![baylee_cards_dsl::CounterKind::P1P1, baylee_cards_dsl::CounterKind::Charge],
    });
    colour: Prompt::ChooseColor { .. }, [R, A], plain(Pending::ChooseColor {
        player: ME,
        options: vec![baylee_core::mana::ManaColor::White, baylee_core::mana::ManaColor::Red],
    });
    player: Prompt::ChoosePlayer { .. }, [R, A], plain(Pending::ChoosePlayer {
        player: ME,
        options: vec![ME, THEM],
    });
    cast_mode: Prompt::CastMode { .. }, [R, A], plain(Pending::ChooseCastMode {
        player: ME,
        object: obj(1),
        options: [(0, CastModeKind::Normal), (1, CastModeKind::Kicked)]
            .map(|(index, kind)| CastModeDesc { index, kind, cost: default() })
            .to_vec(),
    });
    cost: Prompt::CostChoice, [R, A], plain(of_card(
        "Eaten Alive",
        YesNoPrompt::ChooseFirstCostBranch { index: 0 },
        |prompt| matches!(prompt, Prompt::CostChoice),
    ));
    luck: Prompt::LuckOffer { .. }, [R, A], plain(of_card(
        "Gemstone Caverns",
        YesNoPrompt::Generic,
        |prompt| matches!(prompt, Prompt::LuckOffer { .. }),
    ));
    face_down: Prompt::FaceDownPile { .. }, [R, A, Y], pile("Fortune's Favor", true);
    take_pile: Prompt::TakePile(_), [R, A], pile("Fact or Fiction", false);
    replace_destruction: Prompt::ReplaceDestruction { .. }, [R, A], plain(yes_no(
        YesNoPrompt::UseDamageClearingReplacement { permanent: obj(10) },
        Some(AbilityRef::new(CardIndex::new(1), AbilityRef::SYNTHETIC)),
    ));
    unspent_mana: Prompt::UnspentMana { .. }, [R, A], plain(yes_no(
        YesNoPrompt::MayDo,
        Some(AbilityRef::new(CardIndex::new(1), AbilityRef::UNSPENT_MANA)),
    ));
    counters: Prompt::MayDoWithCounters { .. }, [R, A], with_counters();
    may_pay: Prompt::MayPay { .. }, [R, A], plain(of_card(
        "Tresserhorn's Lord, Returned",
        YesNoPrompt::MayDo,
        |prompt| matches!(prompt, Prompt::MayPay { .. }),
    ));
    attack_instead: Prompt::AttackInstead, [U, U, U, A, Y], what_it_attacks();
    commander: Prompt::ReturningCommander, [R, A], returning_commander();
    may_do: Prompt::YesNo { .. }, [R, A], plain(yes_no(YesNoPrompt::Generic, None));
}

/// What a player sees of a question that has just come: where the focus is, and
/// which button takes what it stands on.
fn at_first_sight(Asked(view, pending): Asked) -> (String, Vec<&'static str>) {
    let mut duel = Duel {
        statics: Some(statics(60)),
        ..Duel::default()
    };
    duel.receive_view(view);
    let mut bench = whole(duel);
    // It is in hand before the question comes.
    bench.plays(&[PadButton::East]);
    bench.asks(pending);
    let signs = bench.buttons();
    let focus = bench.reads().map(|words| format!("ring on {words}"));
    let duel = bench.app.world().resource::<Duel>();
    let question = duel.interaction.as_ref().expect("asked");
    let card = duel.hovered.map(|card| format!("cursor on {card:?}"));
    let row = question.chosen_index().map(|row| format!("row {row}"));
    let focus = focus.or(card).or(row);
    (focus.unwrap_or_else(|| "nothing".to_string()), signs)
}

/// As a question comes, the player sees what the focus stands on and the button
/// that takes it, with nothing pressed first.
#[test]
fn every_question_shows_its_focus_and_the_button_that_takes_it() {
    let bare: Vec<String> = every_question()
        .into_iter()
        .filter_map(|(name, asked)| {
            let (focus, signs) = at_first_sight(asked);
            println!("AUDIT {name}: {focus} | {signs:?}");
            let shows = match name {
                // Passing and a number need no focus: the button is on them. A
                // card's name can only be sent once one is chosen.
                "priority" | "number" | "card_name" => signs.contains(&"send"),
                // What is put in order is sent with the other button.
                "arrange" => signs.contains(&"accept") && signs.contains(&"send"),
                // Nothing is divided yet, so nothing can be sent.
                "prevention" => focus != "nothing",
                _ => focus != "nothing" && !signs.is_empty(),
            };
            (!shows).then(|| format!("{name}: {focus} {signs:?}"))
        })
        .collect();
    assert!(bare.is_empty(), "{bare:#?}");
}

/// A dialog opened by a question, under a controller: Back puts it aside with
/// the choice as it was, at the table no button answers it, and Back again
/// brings it back to be answered.
#[test]
fn back_puts_a_question_aside_and_brings_it_back() {
    use baylee_client_core::guard::{InDialog, in_dialog};
    let lying = |slot| baylee_client_core::test_support::printed(slot, 0, "Forest", 3);
    let options = vec![obj(50), obj(51)];
    let question = Pending::ChooseCards {
        player: ME,
        options: options.clone(),
        min: 1,
        max: 2,
        prompt: ChoicePrompt::FromGraveyard,
        total: None,
    };
    assert_ne!(in_dialog(&question), InDialog::Never);
    let mut duel = Duel {
        statics: Some(statics(60)),
        ..Duel::default()
    };
    duel.receive_view(
        board()
            .with_graveyard(0, vec![lying(50), lying(51)])
            .build(),
    );
    let mut bench = whole(duel);
    bench.asks(question.clone());
    let picked = |bench: &Bench| {
        let duel = bench.app.world().resource::<Duel>();
        let asked = duel.interaction.as_ref().expect("asked");
        (
            asked.selected().collect::<Vec<_>>(),
            duel.question_is_aside(),
        )
    };
    bench.plays(&[D, A]);
    let (chosen, _) = picked(&bench);
    assert_eq!(chosen.len(), 1, "{:?}", bench.reads());

    bench.plays(&[super::PadButton::East]);
    assert_eq!(picked(&bench), (chosen.clone(), true));
    // The directions have the cards again, and nothing that is pressed there
    // answers, plays or passes.
    for buttons in [[U, A], [U, A], [Y, A], [D, Y], [R, A]] {
        bench.plays(&buttons);
        assert_eq!(bench.sent(), [], "{buttons:?}");
        assert_eq!(picked(&bench), (chosen.clone(), true), "{buttons:?}");
    }

    bench.plays(&[super::PadButton::East]);
    assert_eq!(picked(&bench), (chosen.clone(), false));
    let reads = bench.reads().expect("the ring is on a row again");
    assert!(reads.starts_with("tray"), "{reads}");
    bench.wait(30);
    bench.plays(&[Y]);
    let sent = bench.sent();
    assert_eq!(sent, [PlayerAction::ChooseObjects { objects: chosen }]);
    assert!(question.answer_fault(&sent[0]).is_none());
}

/// A card of a scry is taken up, goes past the end of the top into the bottom,
/// is put down there and sent, in the dialog as it is drawn.
#[test]
fn a_card_of_a_scry_goes_below() {
    let Asked(view, question) = looked_at(Pending::Arrange {
        player: ME,
        cards: vec![obj(10), obj(11)],
        piles: vec![
            ArrangePile::up_to(ArrangePlace::LibraryTop, 2),
            ArrangePile::up_to(ArrangePlace::LibraryBottom, 2),
        ],
        prompt: ArrangePrompt::Scry,
    });
    let mut duel = Duel {
        statics: Some(statics(60)),
        ..Duel::default()
    };
    duel.receive_view(view);
    let mut bench = whole(duel);
    bench.asks(question.clone());
    // To the first of them, which is taken up and goes on past the second.
    let mut trace = vec![format!("{:?}", bench.reads())];
    for button in [A, A, R, R] {
        bench.plays(&[button]);
        let duel = bench.app.world().resource::<Duel>();
        let order = duel.interaction.as_ref().and_then(Interaction::arrangement);
        let held = order.and_then(baylee_client_core::arrange::Arrangement::held);
        trace.push(format!("{button:?} -> {held:?}, {:?}", bench.reads()));
    }
    let lies = |bench: &Bench, row| {
        let duel = bench.app.world().resource::<Duel>();
        let order = duel.interaction.as_ref().and_then(Interaction::arrangement);
        order.expect("an order").cards(Row::Pile(row)).to_vec()
    };
    assert_eq!(
        (lies(&bench, 0), lies(&bench, 1)),
        (vec![obj(11)], vec![obj(10)]),
        "{trace:#?}"
    );
    bench.plays(&[A]);
    assert_eq!(bench.sent(), [], "putting it down sends nothing");
    bench.plays(&[Y]);
    let sent = bench.sent();
    assert_eq!(sent.len(), 1);
    assert!(question.answer_fault(&sent[0]).is_none(), "{sent:?}");
}

/// Amounts that are divided one after another: a direction counts, and Send
/// answers with what stands there.
#[test]
fn a_share() {
    use baylee_core::ids::TargetRef;
    let share = plain(Pending::ChooseNumber {
        player: ME,
        min: 1,
        max: 4,
        reason: NumberPrompt::DivideDamage {
            target: TargetRef::Object(source(10)),
            index: 1,
            of: 2,
            left: 5,
        },
    });
    assert_eq!(
        answers("number", &[U, U, Y], share),
        PlayerAction::ChooseNumber(3)
    );
}

/// A prevented amount is divided between two sources: down goes to the next
/// one, and right gives it one more.
#[test]
fn a_prevented_amount_is_divided_by_its_rows() {
    let split = plain(Pending::AllocatePrevention {
        player: ME,
        choice: DAMAGE,
        effect: effect(),
        damage: vec![part(20, 3), part(21, 5)],
        total: 4,
    });
    assert_eq!(
        answers("prevention", &[R, D, R, R, R, R, Left, R, Y], split),
        PlayerAction::AllocatePrevention {
            choice: DAMAGE,
            allocation: vec![(20, 1), (21, 3)],
        }
    );
}

/// A press that comes too soon explains itself: the ring, and where nothing has
/// a ring the sign of the button that sends, is dim until it is heard.
#[test]
fn what_is_not_heard_yet_is_dim() {
    let ring = |bench: &mut Bench| bench.drawn().0;
    let Asked(view, first) = plain(yes_or_no());
    let mut duel = Duel {
        statics: Some(statics(60)),
        ..Duel::default()
    };
    duel.receive_view(view);
    let mut bench = whole(duel);
    bench.asks(first);
    bench.plays(&[R]);
    assert_eq!(ring(&mut bench), [1.0]);
    // The answer goes, and its question with it, and the next one comes.
    let comes = |bench: &mut Bench, question| {
        bench.press(A);
        let mut duel = bench.app.world_mut().resource_mut::<Duel>();
        assert_eq!(duel.take_outbox().len(), 1);
        duel.interaction = None;
        duel.receive_choice(question);
        bench.wait(3);
    };
    comes(&mut bench, yes_no(YesNoPrompt::MayDo, None));
    // The answers are drawn first, and then the ring comes to them.
    let mut dim = ring(&mut bench);
    for _ in 0..6 {
        if dim.is_empty() {
            bench.wait(1);
            dim = ring(&mut bench);
        }
    }
    assert!(dim[0] < 0.5, "{dim:?}");
    bench.wait(8);
    assert_eq!(ring(&mut bench), [1.0]);
    comes(
        &mut bench,
        Pending::Priority {
            player: ME,
            legal: Box::default(),
        },
    );
    let (ring, signs) = bench.drawn();
    assert!(ring.is_empty() && !signs.is_empty(), "{ring:?} {signs:?}");
    assert!(signs.iter().all(|sign| *sign < 0.5), "{signs:?}");
    bench.wait(8);
    assert!(bench.drawn().1.iter().all(|sign| *sign > 0.99));
}

/// The game's menu with a controller in hand, the row that says `row` pressed
/// and the button tapped on: whatever is tapped, that is not done. Then the
/// player goes to the row, answers, goes to it again and answers again.
fn asks_back(row: &str, armed: fn(&Duel) -> bool) -> Bench {
    let Asked(view, _) = plain(yes_or_no());
    let mut duel = Duel {
        statics: Some(statics(60)),
        ..Duel::default()
    };
    duel.receive_view(view);
    let mut bench = whole(duel);
    bench.asks(Pending::Priority {
        player: ME,
        legal: Box::default(),
    });
    let ends = |row: Option<String>| {
        row.is_some_and(|row| {
            ["oncede", "eave", "raw"]
                .iter()
                .any(|end| row.contains(end))
        })
    };
    let goes = |bench: &mut Bench| {
        for _ in 0..12 {
            if bench.reads().is_some_and(|words| words.contains(row)) {
                return;
            }
            bench.plays(&[U]);
        }
        panic!("{:?} {:#?}", bench.reads(), bench.offers());
    };
    bench.plays(&[Menu]);
    assert!(!ends(bench.reads()), "{:?}", bench.reads());
    goes(&mut bench);
    bench.press(A);
    for _ in 0..8 {
        assert!(!ends(bench.reads()), "{:?}", bench.reads());
        bench.press(A);
        bench.wait(2);
    }
    let duel = |bench: &Bench| {
        let duel = bench.app.world().resource::<Duel>();
        assert!(!duel.leave_asked && !duel.departing);
        (duel.game_menu, armed(duel))
    };
    assert_eq!(bench.sent(), []);
    bench.wait(9);
    if !duel(&bench).0 {
        bench.plays(&[Menu]);
    }
    if !duel(&bench).1 {
        goes(&mut bench);
        bench.plays(&[A]);
    }
    assert!(duel(&bench).1, "it asks");
    goes(&mut bench);
    bench.plays(&[A]);
    bench
}

/// The game is not given up by pressing twice.
#[test]
fn conceding_has_to_be_gone_to_twice() {
    let bench = asks_back("oncede", |duel| duel.concede_armed);
    assert_eq!(bench.sent(), [PlayerAction::Concede]);
}

/// Nor is the chair.
#[test]
fn leaving_has_to_be_gone_to_twice() {
    let bench = asks_back("eave", |duel| duel.leave_armed);
    let duel = bench.app.world().resource::<Duel>();
    assert!(duel.leave_asked && duel.departing);
    assert_eq!(bench.sent(), []);
}

fn yes_or_no() -> Pending {
    yes_no(YesNoPrompt::Generic, None)
}

/// What it costs to look for the controls, which is done in every frame while
/// the ring stands: a table of four with everything open that a player opens.
/// Run by hand with `--ignored --nocapture`.
#[test]
#[ignore = "a measurement"]
fn looking_for_the_controls_at_a_full_table() {
    let mut view = ViewBuilder::new(4)
        .with_hand((1..=10).map(|slot| ("Card", slot, slot)).collect())
        .with_stack(
            (200..220)
                .map(|slot| token(slot, 1, "Spell", 0, 0))
                .collect(),
        );
    for seat in 0..4_u8 {
        let first = 1000 * (u32::from(seat) + 1);
        let of = |slots: std::ops::Range<u32>| -> Vec<_> {
            slots
                .map(|slot| token(first + slot, seat, "Bear", 2, 2))
                .collect()
        };
        view = view
            .with_battlefield(seat, of(0..60))
            .with_graveyard(seat, of(100..160));
    }
    let mut duel = Duel {
        statics: Some(statics(60)),
        log_open: true,
        ..Duel::default()
    };
    duel.receive_view(view.build());
    let mut bench = whole(duel);
    bench.asks(cards((1000..1060).map(obj).collect(), 1));
    bench.plays(&[NEXT]);
    let look = |bench: &mut Bench, what: &str| {
        let world = bench.app.world_mut();
        let nodes = world.query::<&ComputedNode>().iter(world).count();
        let begun = std::time::Instant::now();
        let mut controls = 0;
        for _ in 0..200 {
            let all = world.run_system_cached(super::super::reach::found);
            controls = all.expect("the table is drawn").len();
        }
        let each = begun.elapsed() / 200;
        println!("{what}: {nodes} nodes, {controls} controls, {each:?}");
    };
    look(&mut bench, "the log and the stack open");
    bench.plays(&[Menu]);
    look(&mut bench, "the game menu too");
}
