//! Why the Mana-AI pays badly with count-scaling mana sources (Harabaz Druid,
//! Gaea's Cradle, an Elf lord): synthetic scenarios, read the way the census
//! and the client read a payment situation. Nothing here asserts a verdict on
//! the net; each test prints its table (`--nocapture`) and holds only what is
//! true of the *labels* and of the *catalogue*.
//!
//! For every scenario: the heuristic's plan (`baylee_ai::plan_for_spell`, the
//! planner the census calls "the planner"), every candidate payment of the
//! census row with its static vector, its walk vector, the dominated flag and
//! the M and F scores of the shipped model, the net's pick, and what the
//! client's own path (`Engine::assess` then `decide`) plays.

use std::collections::{BTreeMap, BTreeSet};

use baylee_ai::mana::{Engine, Payment, Question};
use baylee_core::ids::ObjectId;
use baylee_engine::choice::{CastModeKind, Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_mana_net::net2::Net;
use baylee_mana_net::shape2::{self, FLAG_DOMINATED, FLAG_PLANNER, at};
use baylee_train::mana4::scenario::{ME, THEM, find, table};
use baylee_train::mana4::{self, classes};
use baylee_view::{Phase, PlayerView};

use super::situation::analyse;
use super::stats::Stats;

/// Where in the turn a scenario is read.
#[derive(Clone, Copy, Debug)]
enum When {
    /// `ME`'s precombat main phase.
    Main1,
    /// `ME`'s postcombat main phase.
    Main2,
    /// `THEM`'s turn, the first time `ME` is given priority in it.
    OpponentsTurn,
}

/// Passes (keeping every hand, attacking with nothing) until `ME` has
/// priority at `when` with an empty stack.
fn reach(session: &mut Session, when: When) -> (PlayerView, baylee_engine::choice::LegalActions) {
    reach_after(session, when, 0)
}

/// [`reach`], on a turn after `turn` (the turn number of the view).
fn reach_after(
    session: &mut Session,
    when: When,
    turn: u32,
) -> (PlayerView, baylee_engine::choice::LegalActions) {
    for _ in 0..400 {
        if let Pending::Priority { player, legal, .. } = session.pending()
            && *player == ME
        {
            let (_, view) = session.view_for_with_context(ME).expect("view");
            let here = view.stack.is_empty()
                && view.turn > turn
                && match when {
                    When::Main1 => view.active == ME && matches!(view.phase, Phase::FirstMain),
                    When::Main2 => view.active == ME && matches!(view.phase, Phase::SecondMain),
                    When::OpponentsTurn => view.active == THEM,
                };
            if here {
                return (view, (**legal).clone());
            }
        }
        let player = session.pending().asked().expect("someone is asked");
        let action = match session.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers {
                attackers: Vec::new(),
            },
            // Mana Vault's upkeep tax and the like: declined.
            Pending::YesNo { .. } => PlayerAction::YesNo(false),
            // A Cavern of Souls on the starting battlefield: the Bears' own type.
            Pending::ChooseSubtype { .. } => {
                PlayerAction::ChooseSubtype(baylee_core::generated::subtypes::creature::BEAR)
            }
            other => panic!("unexpected setup decision {other:?}"),
        };
        session.act(player, action).expect("answer");
    }
    panic!("{when:?} was not reached");
}

/// Uses the mana ability of each `(name, times)` permanent of `ME`, once on
/// each of its next `times` turns, so that its counters run down. The table is
/// left wherever it was: the scene's own `reach` follows, on a later turn.
fn spend(session: &mut Session, spent: &[(&str, u8)]) -> u32 {
    let rounds = spent.iter().map(|&(_, times)| times).max().unwrap_or(0);
    let mut turn = 0;
    for round in 0..rounds {
        let (view, legal) = reach_after(session, When::Main1, turn);
        turn = view.turn;
        for &(name, times) in spent {
            if round >= times {
                continue;
            }
            let id = view
                .battlefield
                .iter()
                .find(|o| {
                    &*o.name == name
                        && o.controller == ME
                        && !o.status.contains(baylee_view::ObjectStatus::TAPPED)
                })
                .unwrap_or_else(|| panic!("no untapped {name} to spend"))
                .id;
            // The permanent's own ability, as the table lists it.
            let action = if legal.mana_abilities.contains(&id) {
                PlayerAction::ActivateManaAbility { source: id }
            } else {
                let (_, ability_index) = *legal
                    .abilities
                    .iter()
                    .find(|(source, _)| *source == id)
                    .unwrap_or_else(|| panic!("{name} offers no ability"));
                PlayerAction::ActivateAbility {
                    source: id,
                    ability_index,
                }
            };
            session.act(ME, action).expect("the ability");
            // Any colour, the first.
            while let Pending::ChooseColor { options, .. } = session.pending() {
                let color = options[0];
                session
                    .act(ME, PlayerAction::ChooseColor(color))
                    .expect("colour");
            }
        }
    }
    turn
}

/// One scenario: what is in `ME`'s hand and on its board, and when.
struct Scene {
    name: &'static str,
    hand: Vec<&'static str>,
    board: Vec<&'static str>,
    opponent_board: Vec<&'static str>,
    when: When,
    /// Mana abilities of these permanents (name, times) are used in earlier
    /// turns first, to spend counters (Gemstone Mine down to one).
    spent: &'static [(&'static str, u8)],
    /// The hand card whose payment is read.
    spell: &'static str,
}

/// What one scenario read, as text for the table and as numbers to assert.
struct Read {
    lines: Vec<String>,
    /// The census row, when one was written.
    row: Option<Vec<u8>>,
    /// Whether the census called the situation trivial (every payment the
    /// same afterstate by the walk) and wrote no row.
    trivial: bool,
}

/// The names of the classes of the situation, in the row's order.
fn class_names(view: &PlayerView, legal: &baylee_engine::choice::LegalActions) -> Vec<String> {
    classes(view, legal)
        .into_iter()
        .map(|class| format!("{}x{}", class.members.len(), class.name))
        .collect()
}

fn taps_text(names: &[String], used: &[u8]) -> String {
    let parts: Vec<String> = names
        .iter()
        .zip(used)
        .filter(|&(_, &used)| used > 0)
        .map(|(name, used)| format!("{used}:{name}"))
        .collect();
    parts.join("+")
}

/// Reads the scenario at `format` (`FormatId as u8`).
fn read(scene: &Scene, format: u8) -> Read {
    let mut session = table(
        (&scene.hand, &scene.board),
        (&[], &scene.opponent_board),
        None,
    );
    let after = spend(&mut session, scene.spent);
    let (view, legal) = reach_after(&mut session, scene.when, after);
    let card = find(&view, scene.spell);
    let names = class_names(&view, &legal);
    let mut lines = vec![format!(
        "== {} [{:?}, format {format}] spell {} | classes {:?}",
        scene.name, scene.when, scene.spell, names
    )];
    let hand = view.hand.iter().find(|h| h.id == card).expect("in hand");
    let (price, _) = baylee_ai::mana::price_of(&view, &legal, hand).expect("a price");
    let actor = view.decision_player.unwrap_or(view.seat);
    let pool = view.seat(actor).map(|s| s.mana_pool).expect("seat");

    // (a) the heuristic's plan.
    let plan = baylee_ai::plan_for_spell(&price, &pool, &view, &legal, card, CastModeKind::Normal);
    let heuristic: Vec<String> = plan.as_ref().map_or_else(Vec::new, |plan| {
        plan.steps
            .iter()
            .map(|step| {
                view.object(step.source)
                    .map_or_else(|| "?".to_owned(), |o| o.name.to_string())
            })
            .collect()
    });
    lines.push(format!("(a) heuristic taps {heuristic:?}"));

    // The census row.
    let mut stats = Stats::default();
    stats.emit = true;
    stats.format = format;
    // `analyse` writes a trivial situation's row in one seed of ten; the row
    // is wanted here either way, so the counter says which it was.
    analyse(&session, &view, &legal, card, None, &mut stats);
    let trivial = stats.counts.contains_key("trivial");
    let row: Option<Vec<u8>> =
        (stats.rows.len() >= mana4::ROW_BYTES).then(|| stats.rows[..mana4::ROW_BYTES].to_vec());
    for (key, value) in &stats.counts {
        if key.starts_with("skip") || key.contains("planner") || key == "trivial" {
            lines.push(format!("   census: {key} = {value}"));
        }
    }
    let net = Net::from_bytes(baylee_mana_net::model::EMBEDDED).expect("the built-in model");
    if let Some(row) = &row {
        let scored = net.row_scores(row).expect("scores");
        let pick = net.row_pick(row).map(|(slot, _)| slot);
        let other_cards: Vec<String> = {
            let wanted: BTreeSet<ObjectId> = legal
                .castable
                .iter()
                .chain(&legal.payable)
                .copied()
                .filter(|id| view.hand.iter().any(|h| h.id == *id))
                .chain([card])
                .collect();
            wanted
                .into_iter()
                .filter(|id| *id != card)
                .take(8)
                .filter_map(|id| view.hand.iter().find(|h| h.id == id))
                .map(|h| h.name.clone())
                .collect()
        };
        lines.push(format!(
            "(b) demand slots 1.. = other hand cards {other_cards:?}, then abilities"
        ));
        let candidates: Vec<&[u8]> = shape2::candidates_of(row).collect();
        for (slot, bytes) in candidates.iter().enumerate() {
            let sv = shape2::static_vector(bytes);
            let wv = shape2::walk_vector(bytes);
            let board = |v: &[i32; shape2::VECTOR]| {
                let base = shape2::DEMANDS - 1 + shape2::PAIRS;
                format!(
                    "creat {} power {} life {} perm {} taps {} priced {}",
                    v[base],
                    v[base + 1],
                    v[base + 2],
                    v[base + 3],
                    -v[base + 4],
                    -v[base + 5]
                )
            };
            let pay = |v: &[i32; shape2::VECTOR]| {
                v[..shape2::DEMANDS - 1 + shape2::PAIRS]
                    .iter()
                    .filter(|&&bit| bit != 0)
                    .count()
            };
            let score = scored
                .iter()
                .flatten()
                .nth(slot)
                .map_or_else(String::new, |s| format!("M {} F {}", s.m, s.f));
            lines.push(format!(
                "   cand {slot}: taps [{}]{}{} | static: pay+pair bits {} {} | walk: pay+pair bits {} {} | {} | {}",
                taps_text(&names, &bytes[..mana4::CLASSES]),
                if bytes[at::FLAGS] & FLAG_PLANNER != 0 { " PLANNER" } else { "" },
                if bytes[at::LABEL_FLAGS] == FLAG_DOMINATED { " DOMINATED" } else { "" },
                pay(&sv),
                board(&sv),
                pay(&wv),
                board(&wv),
                score,
                if pick == Some(slot) { "<- NET PICK" } else { "" },
            ));
        }
    } else {
        lines.push("(b) no census row (trivial or skipped)".to_owned());
    }

    // The client's own path, as `mana_ai::plan_for` runs it.
    let mut engine = Engine::embedded();
    let question = Question {
        view: &view,
        legal: &legal,
        spell: card,
        way: CastModeKind::Normal,
        cost: &price,
        format: Some(format),
    };
    if let Some(plan) = &plan {
        match engine.assess(&question, plan) {
            Err(why) => lines.push(format!("(c) client path: outside the net ({})", why.name())),
            Ok(()) => {
                let read = engine.assessment();
                let runtime: Vec<String> = read
                    .candidates
                    .iter()
                    .zip(&read.scores)
                    .enumerate()
                    .map(|(slot, (candidate, score))| {
                        format!(
                            "[{slot}] {} M {} F {} static pay {:#b} creat {} power {}{}{}",
                            taps_text(&names, &candidate.used),
                            score.m,
                            score.f,
                            candidate.pay,
                            candidate.creatures,
                            candidate.power,
                            if slot == read.planner { " PLANNER" } else { "" },
                            if slot == read.pick {
                                " <- NET PICK"
                            } else {
                                ""
                            },
                        )
                    })
                    .collect();
                lines.push(format!(
                    "(c) client path: {} candidates, disagrees {}",
                    runtime.len(),
                    read.disagrees()
                ));
                for text in runtime {
                    lines.push(format!("      {text}"));
                }
                let mut replan = |admit: &dyn Fn(ObjectId) -> bool| {
                    baylee_ai::plan_for_spell_among(
                        &price,
                        &pool,
                        &view,
                        &legal,
                        card,
                        CastModeKind::Normal,
                        admit,
                    )
                };
                for mode in [Payment::Net, Payment::Heuristic] {
                    let played = engine.decide(mode, &question, Some(plan.clone()), &mut replan);
                    let taps: Vec<String> = played.as_ref().map_or_else(Vec::new, |p| {
                        p.steps
                            .iter()
                            .map(|s| {
                                view.object(s.source)
                                    .map_or_else(|| "?".to_owned(), |o| o.name.to_string())
                            })
                            .collect()
                    });
                    lines.push(format!("(d) decide({}) plays {taps:?}", mode.name()));
                }
                // The displayed proposal (hover): `plan_for(.., commit = false)`
                // is `Engine::preview`, which shows the net's payment only
                // where it assessed, disagrees and the planner can realise it.
                let shown = engine.preview(Payment::Net, &question, plan.clone(), &mut replan);
                let shown_taps: Vec<String> = shown
                    .steps
                    .iter()
                    .map(|s| {
                        view.object(s.source)
                            .map_or_else(|| "?".to_owned(), |o| o.name.to_string())
                    })
                    .collect();
                let why = if !engine.assessment().disagrees() {
                    "net agrees with heuristic"
                } else if shown
                    .steps
                    .iter()
                    .map(|s| s.source)
                    .collect::<BTreeSet<_>>()
                    == plan.steps.iter().map(|s| s.source).collect::<BTreeSet<_>>()
                {
                    "net disagrees but its pick is unrealisable: heuristic shown"
                } else {
                    "net's pick shown"
                };
                lines.push(format!("(d') preview(net) shows {shown_taps:?} ({why})"));
                let counts = engine.ledger().counts();
                lines.push(format!("    ledger {counts:?}"));
            }
        }
    }
    Read {
        lines,
        row,
        trivial,
    }
}

const ALLIES: [&str; 3] = ["Hada Freeblade", "Kazandu Blademaster", "Makindi Aeronaut"];

fn scenes() -> Vec<Scene> {
    let mut out = Vec::new();
    for (when, tag) in [(When::Main1, "main1"), (When::Main2, "main2")] {
        for (allies_besides, names) in [(0, "druid alone"), (1, "druid + 1 ally")] {
            for lands in [2_usize, 4] {
                for (spell, cost) in [("Hada Freeblade", 1), ("Ondu Cleric", 2)] {
                    let mut board = vec!["Harabaz Druid"];
                    board.extend(&ALLIES[1..=allies_besides]);
                    board.extend(std::iter::repeat_n("Plains", lands));
                    out.push(Scene {
                        name: Box::leak(
                            format!("{tag}: {names}, {lands} Plains, ally cost {cost}").into(),
                        ),
                        hand: vec![spell],
                        board,
                        opponent_board: Vec::new(),
                        when,
                        spent: &[],
                        spell,
                    });
                }
            }
        }
    }
    // A second card that only the raised count can pay for.
    for lands in [2_usize, 3] {
        for (spell, cost) in [("Hada Freeblade", 1), ("Ondu Cleric", 2)] {
            let mut board = vec!["Harabaz Druid", ALLIES[1]];
            board.extend(std::iter::repeat_n("Plains", lands));
            out.push(Scene {
                name: Box::leak(
                    format!("main1: druid+1 ally, {lands} Plains, ally cost {cost}, plus Kor Cartographer in hand").into(),
                ),
                hand: vec![spell, "Kor Cartographer"],
                board,
                opponent_board: Vec::new(),
                when: When::Main1,
        spent: &[],
                spell,
            });
        }
    }
    // The instant-speed case: a flash Ally on the opponent's turn.
    for allies_besides in [0_usize, 1] {
        let mut board = vec!["Harabaz Druid"];
        board.extend(&ALLIES[1..=allies_besides]);
        board.extend(["Plains", "Plains"]);
        out.push(Scene {
            name: Box::leak(
                format!("opp turn: Invasion Reinforcements (flash, cost 2), druid + {allies_besides} ally, 2 Plains").into(),
            ),
            hand: vec!["Invasion Reinforcements"],
            board,
            opponent_board: Vec::new(),
            when: When::OpponentsTurn,
        spent: &[],
            spell: "Invasion Reinforcements",
        });
    }
    // Other count-scaling sources, each with a spell that raises the count.
    let other =
        |name: &'static str, hand: Vec<&'static str>, board: Vec<&'static str>, spell| Scene {
            name,
            hand,
            board,
            opponent_board: Vec::new(),
            when: When::Main1,
            spent: &[],
            spell,
        };
    out.push(other(
        "cradle: Gaea's Cradle + Grizzly Bears on board + 2 Forest, cast Grizzly Bears",
        vec!["Grizzly Bears"],
        vec!["Gaea's Cradle", "Grizzly Bears", "Forest", "Forest"],
        "Grizzly Bears",
    ));
    out.push(other(
        "cradle+: same, plus Kor Cartographer-sized second card (Centaur Courser 2G)",
        vec!["Grizzly Bears", "Centaur Courser"],
        vec!["Gaea's Cradle", "Grizzly Bears", "Forest", "Forest"],
        "Grizzly Bears",
    ));
    out.push(other(
        "elves: Elvish Archdruid + 2 Forest, cast Llanowar Elves",
        vec!["Llanowar Elves"],
        vec!["Elvish Archdruid", "Forest", "Forest"],
        "Llanowar Elves",
    ));
    out.push(other(
        "elves+: Archdruid + 2 Forest, Llanowar Elves, plus Centaur Courser in hand",
        vec!["Llanowar Elves", "Centaur Courser"],
        vec!["Elvish Archdruid", "Forest", "Forest"],
        "Llanowar Elves",
    ));
    out.push(other(
        "priest: Priest of Titania + Llanowar Elves + 2 Forest, cast Elvish Visionary",
        vec!["Elvish Visionary"],
        vec!["Priest of Titania", "Llanowar Elves", "Forest", "Forest"],
        "Elvish Visionary",
    ));
    // Sources that do not make mana again next turn.
    out.push(other(
        "later: Mana Vault + 2 Forest, cast Grizzly Bears",
        vec!["Grizzly Bears"],
        vec!["Mana Vault", "Forest", "Forest"],
        "Grizzly Bears",
    ));
    out.push(other(
        "later: Lotus Petal + Forest, cast Llanowar Elves",
        vec!["Llanowar Elves"],
        vec!["Lotus Petal", "Forest"],
        "Llanowar Elves",
    ));
    out.push(other(
        "later: Gemstone Mine (3 counters) + Forest, cast Llanowar Elves",
        vec!["Llanowar Elves"],
        vec!["Gemstone Mine", "Forest"],
        "Llanowar Elves",
    ));
    // Counters that run out: the mine pays its last counter and is sacrificed
    // (gone next turn), where a mine with counters left is still there.
    for (name, board, spent) in [
        (
            "later: Gemstone Mine (1 counter) + Forest, cast Llanowar Elves",
            vec!["Gemstone Mine", "Forest"],
            &[("Gemstone Mine", 2)][..],
        ),
        (
            "later: Gemstone Mine (2 counters) + Forest, cast Llanowar Elves",
            vec!["Gemstone Mine", "Forest"],
            &[("Gemstone Mine", 1)][..],
        ),
        (
            "later: Hickory Woodlot (1 counter) + Forest, cast Llanowar Elves",
            vec!["Hickory Woodlot", "Forest"],
            &[("Hickory Woodlot", 1)][..],
        ),
        (
            "later: Calciform Pools (no counter) + Forest, cast Llanowar Elves",
            vec!["Calciform Pools", "Forest"],
            &[][..],
        ),
    ] {
        out.push(Scene {
            name,
            hand: vec!["Llanowar Elves"],
            board,
            opponent_board: Vec::new(),
            when: When::Main1,
            spent,
            spell: "Llanowar Elves",
        });
    }
    // A spell that bounces a land (the Karoo effect): five lands, four pay.
    out.push(Scene {
        name: "karoo: Noggle Bridgebreaker, Forest + 2 Mountain + 2 Island",
        hand: vec!["Noggle Bridgebreaker"],
        board: vec!["Forest", "Mountain", "Mountain", "Island", "Island"],
        opponent_board: Vec::new(),
        when: When::Main1,
        spent: &[],
        spell: "Noggle Bridgebreaker",
    });
    out.push(other(
        "coffers: Cabal Coffers + 3 Swamp, cast Dread Wanderer",
        vec!["Dread Wanderer"],
        vec!["Cabal Coffers", "Swamp", "Swamp", "Swamp"],
        "Dread Wanderer",
    ));
    out
}

/// Prints the Harabaz matrix. Run with `--nocapture`.
#[test]
#[ignore = "a report: cargo test ... harabaz_matrix -- --ignored --nocapture"]
fn harabaz_matrix() {
    let format: u8 = std::env::var("HARABAZ_FORMAT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let filter = std::env::var("HARABAZ_ONLY").ok();
    for scene in scenes() {
        if filter.as_deref().is_some_and(|f| !scene.name.contains(f)) {
            continue;
        }
        let read = read(&scene, format);
        for line in read.lines {
            println!("{line}");
        }
        println!("   trivial {} row {}", read.trivial, read.row.is_some());
    }
}

/// The catalogue's count-scaling mana sources: every face of every playable
/// card with an activated ability that adds mana by a count and not a number.
#[test]
#[ignore = "a report: cargo test ... catalogue_count -- --ignored --nocapture"]
fn catalogue_count() {
    use baylee_cards_dsl::{AbilityDef, Amount, Effect};
    let mut by_kind: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let (mut playable, mut mana_cards) = (0_usize, 0_usize);
    let mut scaling: BTreeSet<String> = BTreeSet::new();
    for index in 0..40_000_u32 {
        let Some(def) = baylee_cards::by_index(baylee_core::ids::CardIndex::new(index)) else {
            continue;
        };
        if !def.is_fully_read() {
            continue;
        }
        playable += 1;
        let mut any_mana = false;
        for face in 0..def.faces.len() {
            for ability in def.abilities_for_face(face) {
                let AbilityDef::Activated { effects, .. } = ability else {
                    continue;
                };
                for effect in *effects {
                    let Effect::AddMana { amount, .. } = effect else {
                        continue;
                    };
                    any_mana = true;
                    if matches!(amount, Amount::Fixed(_)) {
                        continue;
                    }
                    let text = format!("{amount:?}");
                    let head: String = text
                        .split(|c: char| c == '(' || c == '{' || c == ' ')
                        .next()
                        .unwrap_or_default()
                        .to_owned();
                    let label = if head == "CountOf" {
                        format!("CountOf {}", text.chars().take(160).collect::<String>())
                    } else {
                        head
                    };
                    by_kind
                        .entry(label)
                        .or_default()
                        .insert(def.faces[face.min(def.faces.len() - 1)].name.to_owned());
                    scaling.insert(def.name().to_owned());
                }
            }
        }
        mana_cards += usize::from(any_mana);
    }
    println!(
        "playable cards {playable}, with an activated AddMana {mana_cards}, with a non-fixed AddMana amount {}",
        scaling.len()
    );
    for (kind, cards) in &by_kind {
        let mut sample: Vec<&String> = cards.iter().collect();
        sample.truncate(12);
        println!("{} cards | {kind} | {sample:?}", cards.len());
    }
}

/// Allies and flash Allies, to pick the scenarios' spells from.
#[test]
#[ignore = "a report"]
fn catalogue_allies() {
    use baylee_cards_dsl::KeywordSet;
    for index in 0..40_000_u32 {
        let Some(def) = baylee_cards::by_index(baylee_core::ids::CardIndex::new(index)) else {
            continue;
        };
        if !def.is_fully_read() {
            continue;
        }
        let face = &def.faces[0];
        if face.mana_cost.cmc() <= 3
            && face
                .subtypes
                .contains(&baylee_core::generated::subtypes::creature::ALLY)
        {
            println!(
                "ALLY {} cost {} flash {}",
                def.name(),
                face.mana_cost.cmc(),
                def.keywords.contains(KeywordSet::FLASH)
            );
        }
    }
}

/// G1 of the shipped model (P6) on held-out rows, by slice of the classes a
/// row holds. `HARABAZ_SHARDS` is a colon-separated list of directories of
/// `mana4-shard-v2` shards (each searched for `shard-*.bin`). The error is
/// `check2`'s: an open row (some payment dominated by the walk) where the
/// net's top score ties include a dominated payment, per open row.
#[test]
#[ignore = "a report: HARABAZ_SHARDS=dir:dir cargo test ... slice_g1 -- --ignored --nocapture"]
fn slice_g1() {
    use baylee_mana_net::shape2::{CLASS_FEATURES, FLAG_PRESENT, OFFSETS, ROW_BYTES};
    use rayon::prelude::*;
    let dirs = std::env::var("HARABAZ_SHARDS").expect("HARABAZ_SHARDS");
    let net = Net::from_bytes(baylee_mana_net::model::EMBEDDED).expect("model");
    // [rows, open, errors, errors that are ties] per slice.
    const SLICES: [&str; 6] = [
        "all",
        "amount>1 (any class)",
        "amount>1 creature class",
        "amount>1 non-creature class",
        "creature class with amount>=1 and a land class (any)",
        "no class with amount>1",
    ];
    let mut totals = vec![[0_u64; 5]; SLICES.len()];
    for dir in dirs.split(':') {
        let mut shards = Vec::new();
        let mut open = vec![std::path::PathBuf::from(dir)];
        while let Some(next) = open.pop() {
            for entry in std::fs::read_dir(&next).expect("dir").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    open.push(path);
                } else if path.extension().is_some_and(|e| e == "bin")
                    && path
                        .file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with("shard-"))
                {
                    shards.push(path);
                }
            }
        }
        shards.sort();
        let mut sets = vec![[0_u64; 5]; SLICES.len()];
        for shard in shards {
            let bytes = std::fs::read(&shard).expect("shard");
            let parts: Vec<Vec<[u64; 5]>> = bytes
                .par_chunks(ROW_BYTES * 512)
                .map(|rows| {
                    let mut part = vec![[0_u64; 5]; SLICES.len()];
                    for row in rows.as_chunks::<ROW_BYTES>().0 {
                        let tokens = row[OFFSETS[0]..OFFSETS[1]].as_chunks::<CLASS_FEATURES>().0;
                        let present = tokens.iter().filter(|t| t[0] > 0);
                        let amount = |t: &&[u8; CLASS_FEATURES]| t[12] > 1;
                        let creature = |t: &&[u8; CLASS_FEATURES]| t[1] != 0;
                        let any_amount = present.clone().any(|t| amount(&t));
                        let hit = [
                            true,
                            any_amount,
                            present.clone().any(|t| amount(&t) && creature(&t)),
                            present.clone().any(|t| amount(&t) && !creature(&t)),
                            present.clone().any(|t| t[12] >= 1 && creature(&t))
                                && present.clone().any(|t| t[4] != 0),
                            !any_amount,
                        ];
                        let cands: Vec<&[u8]> = shape2::candidates_of(row).collect();
                        let dominated = |bytes: &[u8]| bytes[at::LABEL_FLAGS] & FLAG_DOMINATED != 0;
                        let is_open = cands.iter().any(|b| dominated(b));
                        let (mut wrong, mut tie) = (false, false);
                        if is_open && let Some((_, scores)) = net.row_pick(row) {
                            let present_slots: Vec<usize> = (0..mana4::CANDIDATES)
                                .filter(|&s| {
                                    row[OFFSETS[3] + s * shape2::CANDIDATE_BYTES + at::FLAGS]
                                        & FLAG_PRESENT
                                        != 0
                                })
                                .collect();
                            let best = scores.iter().flatten().max_by_key(|s| (s.m, s.f)).copied();
                            let tied: Vec<usize> = present_slots
                                .iter()
                                .copied()
                                .filter(|&s| scores[s] == best)
                                .collect();
                            let dom = |s: usize| {
                                dominated(
                                    &row[OFFSETS[3] + s * shape2::CANDIDATE_BYTES..]
                                        [..shape2::CANDIDATE_BYTES],
                                )
                            };
                            wrong = tied.iter().any(|&s| dom(s));
                            tie = wrong && tied.len() > 1;
                        }
                        let groups: BTreeSet<u8> = cands
                            .iter()
                            .filter(|b| !dominated(b))
                            .map(|b| b[at::GROUP])
                            .collect();
                        let incomparable = groups.len() > 1;
                        for (slice, &yes) in hit.iter().enumerate() {
                            if yes {
                                part[slice][0] += 1;
                                part[slice][4] += u64::from(incomparable);
                                part[slice][1] += u64::from(is_open);
                                part[slice][2] += u64::from(wrong);
                                part[slice][3] += u64::from(tie);
                            }
                        }
                    }
                    part
                })
                .collect();
            for part in parts {
                for (slice, counts) in part.iter().enumerate() {
                    for k in 0..5 {
                        sets[slice][k] += counts[k];
                    }
                }
            }
        }
        println!(
            "set {dir}: rows {} open {} errors {} ties {}",
            sets[0][0], sets[0][1], sets[0][2], sets[0][3]
        );
        for (slice, counts) in sets.iter().enumerate() {
            for k in 0..5 {
                totals[slice][k] += counts[k];
            }
        }
    }
    for (name, c) in SLICES.iter().zip(&totals) {
        let rate = c[2] as f64 / c[1].max(1) as f64 * 100.0;
        println!(
            "SLICE {name}: rows {} open {} errors {} (ties {}) error rate {rate:.3} % | rows with >=2 distinct undominated vectors {}",
            c[0], c[1], c[2], c[3], c[4]
        );
    }
}

/// How often the net leaves the planner's payment where the walk cannot tell
/// them apart, and which head decides it: the measurement before a planner
/// prior (HARABAZ.md option C1). A row counts when the planner's candidate is
/// undominated and the undominated candidates hold at least two distinct walk
/// vectors ("incomparable"). A departure is a pick in another vector group
/// than the planner's; it is "M separated" when the planner's M is below the
/// pick's, else "M tied" (F decided). `HARABAZ_NET` names another `.bmn`
/// (default: the embedded model).
#[test]
#[ignore = "a report: HARABAZ_SHARDS=dir:dir [HARABAZ_NET=x.bmn] cargo test ... planner_front -- --ignored --nocapture"]
fn planner_front() {
    use baylee_mana_net::shape2::{CLASS_FEATURES, OFFSETS, ROW_BYTES};
    use rayon::prelude::*;
    let dirs = std::env::var("HARABAZ_SHARDS").expect("HARABAZ_SHARDS");
    let bytes = std::env::var("HARABAZ_NET").map_or_else(
        |_| baylee_mana_net::model::EMBEDDED.to_vec(),
        |path| std::fs::read(path).expect("net"),
    );
    let net = Net::from_bytes(&bytes).expect("model");
    println!("net reads_planner {}", net.reads_planner());
    const SLICES: [&str; 2] = ["all", "amount>1 creature class"];
    const COUNTS: [&str; 9] = [
        "rows",
        "planner flags 1",
        "planner flags 0",
        "planner flags >1",
        "planner undominated, incomparable front",
        "  departures (pick in another group)",
        "    M separated",
        "    M tied (F decided)",
        "planner dominated",
    ];
    let mut totals = vec![[0_u64; COUNTS.len()]; SLICES.len()];
    for dir in dirs.split(':') {
        let mut shards = Vec::new();
        let mut open = vec![std::path::PathBuf::from(dir)];
        while let Some(next) = open.pop() {
            for entry in std::fs::read_dir(&next).expect("dir").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    open.push(path);
                } else if path.extension().is_some_and(|e| e == "bin")
                    && path
                        .file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with("shard-"))
                {
                    shards.push(path);
                }
            }
        }
        shards.sort();
        let mut sets = vec![[0_u64; COUNTS.len()]; SLICES.len()];
        for shard in shards {
            let bytes = std::fs::read(&shard).expect("shard");
            let parts: Vec<Vec<[u64; COUNTS.len()]>> = bytes
                .par_chunks(ROW_BYTES * 512)
                .map(|rows| {
                    let mut part = vec![[0_u64; COUNTS.len()]; SLICES.len()];
                    for row in rows.as_chunks::<ROW_BYTES>().0 {
                        let tokens = row[OFFSETS[0]..OFFSETS[1]].as_chunks::<CLASS_FEATURES>().0;
                        let creature_amount =
                            tokens.iter().any(|t| t[0] > 0 && t[12] > 1 && t[1] != 0);
                        let cand = |s: usize| {
                            &row[OFFSETS[3] + s * shape2::CANDIDATE_BYTES..]
                                [..shape2::CANDIDATE_BYTES]
                        };
                        let present: Vec<usize> = (0..mana4::CANDIDATES)
                            .filter(|&s| cand(s)[at::FLAGS] & shape2::FLAG_PRESENT != 0)
                            .collect();
                        let dominated = |s: usize| cand(s)[at::LABEL_FLAGS] & FLAG_DOMINATED != 0;
                        let planners: Vec<usize> = present
                            .iter()
                            .copied()
                            .filter(|&s| cand(s)[at::FLAGS] & FLAG_PLANNER != 0)
                            .collect();
                        let mut c = [0_u64; COUNTS.len()];
                        c[0] = 1;
                        c[1 + usize::from(planners.is_empty())
                            + 2 * usize::from(planners.len() > 1)] = 1;
                        if let [planner] = planners[..] {
                            if dominated(planner) {
                                c[8] = 1;
                            } else {
                                let groups: BTreeSet<u8> = present
                                    .iter()
                                    .filter(|&&s| !dominated(s))
                                    .map(|&s| cand(s)[at::GROUP])
                                    .collect();
                                if groups.len() > 1 {
                                    c[4] = 1;
                                    if let Some((pick, scores)) = net.row_pick(row)
                                        && cand(pick)[at::GROUP] != cand(planner)[at::GROUP]
                                    {
                                        c[5] = 1;
                                        let (p, q) = (
                                            scores[planner].expect("planner scored"),
                                            scores[pick].expect("pick scored"),
                                        );
                                        c[6 + usize::from(p.m == q.m)] = 1;
                                    }
                                }
                            }
                        }
                        for (slice, yes) in [true, creature_amount].into_iter().enumerate() {
                            if yes {
                                for k in 0..COUNTS.len() {
                                    part[slice][k] += c[k];
                                }
                            }
                        }
                    }
                    part
                })
                .collect();
            for part in parts {
                for (slice, counts) in part.iter().enumerate() {
                    for k in 0..COUNTS.len() {
                        sets[slice][k] += counts[k];
                    }
                }
            }
        }
        println!("set {dir}: {:?}", sets[0]);
        for (slice, counts) in sets.iter().enumerate() {
            for k in 0..COUNTS.len() {
                totals[slice][k] += counts[k];
            }
        }
    }
    for (name, c) in SLICES.iter().zip(&totals) {
        println!("SLICE {name}");
        for (label, n) in COUNTS.iter().zip(c) {
            println!("  {label}: {n}");
        }
    }
}

/// One scene read the v3 way: the census's row with the spell's resolution
/// followed (`Stats::resolve`), as text per candidate and as the row.
struct Read3 {
    lines: Vec<String>,
    row: Option<Vec<u8>>,
    /// The kind of the stops that sent the row back to the taps, by count.
    stops: Vec<(String, u64)>,
}

impl Read3 {
    /// The slot of the candidate that taps exactly `taps` (as `taps_text`
    /// writes it, in the row's class order), where there is one.
    fn slot_of(&self, names: &[String], taps: &str) -> Option<usize> {
        let row = self.row.as_ref()?;
        baylee_mana_net::shape3::candidates_of(row)
            .position(|(bytes, _)| taps_text(names, &bytes[..mana4::CLASSES]) == taps)
    }
}

fn read3(scene: &Scene, format: u8, answers: mana4::Answers) -> (Read3, Vec<String>) {
    use baylee_mana_net::shape3;
    let mut session = table(
        (&scene.hand, &scene.board),
        (&[], &scene.opponent_board),
        None,
    );
    let after = spend(&mut session, scene.spent);
    let (view, legal) = reach_after(&mut session, scene.when, after);
    let card = find(&view, scene.spell);
    let names = class_names(&view, &legal);
    let mut stats = Stats::default();
    stats.emit = true;
    stats.outside = true;
    stats.format = format;
    stats.resolve = Some(answers);
    analyse(&session, &view, &legal, card, None, &mut stats);
    let row_bytes = shape3::ROW_BYTES;
    let row: Option<Vec<u8>> =
        (stats.rows.len() >= row_bytes).then(|| stats.rows[..row_bytes].to_vec());
    let stops: Vec<(String, u64)> = stats
        .counts
        .iter()
        .filter(|(key, _)| {
            key.starts_with("v3_stop")
                || key.starts_with("skip")
                || *key == "trivial"
                || *key == "v3_rows_fallback"
                || *key == "v3_rows_resolved"
        })
        .map(|(key, &count)| (key.clone(), count))
        .collect();
    let mut lines = vec![format!(
        "== {} [{:?}, format {format}, {answers:?}] spell {} | classes {names:?}",
        scene.name, scene.when, scene.spell
    )];
    for object in view.battlefield.iter().filter(|o| !o.counters.is_empty()) {
        lines.push(format!(
            "   on the table: {} {:?}",
            object.name, object.counters
        ));
    }
    for (key, count) in &stops {
        lines.push(format!("   census: {key} = {count}"));
    }
    if let Some(row) = &row {
        let net = Net::from_bytes(baylee_mana_net::model::EMBEDDED).expect("the built-in model");
        let pick = net.row_pick(shape3::v2_row(row)).map(|(slot, _)| slot);
        // `MANA_V3_NET=<net.bmn>`: a `BMN3` net's pick on the serve inputs (what a client computes).
        let p7 = std::env::var_os("MANA_V3_NET")
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| baylee_mana_net::net3::Net::from_bytes(&bytes).ok());
        let p7_pick = p7
            .as_ref()
            .and_then(|net| net.row_pick(row, false))
            .map(|(slot, _)| slot);
        let fell = shape3::fell_back(row);
        lines.push(format!(
            "   v3 row: {} (amounts after {:?})",
            if fell {
                "FALLBACK to the taps"
            } else {
                "resolved"
            },
            &shape3::amounts_after(row)[..names.len()]
        ));
        for (slot, (bytes, extra)) in shape3::candidates_of(row).enumerate() {
            let v2 = shape2::walk_vector(bytes);
            let v3 = shape3::walk_vector(bytes, extra);
            let base = shape2::DEMANDS - 1 + shape2::PAIRS;
            let bits = v2[..base].iter().filter(|&&bit| bit != 0).count();
            lines.push(format!(
                "   cand {slot}: taps [{}]{} | v2: pay+pair {bits} creat {} power {} taps {} | v3: mana left {} (static {}){} later {} | v2 {} v3 {}{}",
                taps_text(&names, &bytes[..mana4::CLASSES]),
                if shape3::planner(bytes) { " PLANNER" } else { "" },
                v2[base],
                v2[base + 1],
                -v2[base + 4],
                v3[base + 4],
                extra[shape3::extra::STATIC_LEFT],
                if fell { " [fallback: taps]" } else { "" },
                extra[shape3::extra::FUTURE],
                if bytes[at::LABEL_FLAGS] == FLAG_DOMINATED { "DOMINATED" } else { "front" },
                if shape3::dominated(extra) { "DOMINATED" } else { "front" },
                format!(
                    "{}{}",
                    if pick == Some(slot) { " <- C1 PICK" } else { "" },
                    if p7_pick == Some(slot) { " <- P7 PICK" } else { "" },
                ),
            ));
        }
    } else {
        lines.push("   (no v3 row: trivial or skipped)".to_owned());
    }
    (Read3 { lines, row, stops }, names)
}

/// Prints every scene's v3 vectors beside its v2 ones, strict and default.
#[test]
#[ignore = "a report: cargo test ... harabaz_v3 -- --ignored --nocapture"]
fn harabaz_v3() {
    let filter = std::env::var("HARABAZ_ONLY").ok();
    for scene in scenes() {
        if filter.as_deref().is_some_and(|f| !scene.name.contains(f)) {
            continue;
        }
        for answers in [mana4::Answers::Strict, mana4::Answers::Default] {
            for line in read3(&scene, 0, answers).0.lines {
                println!("{line}");
            }
        }
    }
}

/// The two rows the fix is for: the land payment dominates the source that
/// grows with the spell. In the mode that follows the resolution to its end.
#[test]
fn the_payment_that_keeps_the_growing_source_dominates() {
    use baylee_mana_net::shape3;
    let all = scenes();
    let scene = |name: &str| {
        all.iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("{name}"))
    };
    for (name, keeps, spends) in [
        (
            "main1: druid + 1 ally, 2 Plains, ally cost 2",
            "2:2xPlains",
            "1:1xHarabaz Druid",
        ),
        (
            "cradle: Gaea's Cradle + Grizzly Bears on board + 2 Forest, cast Grizzly Bears",
            "2:2xForest",
            "1:2xForest+1:1xGaea's Cradle",
        ),
    ] {
        let mut read = None;
        for answers in [mana4::Answers::Strict, mana4::Answers::Default] {
            let (got, names) = read3(scene(name), 0, answers);
            for line in &got.lines {
                println!("{line}");
            }
            let resolved = got.row.as_ref().is_some_and(|row| !shape3::fell_back(row));
            if resolved {
                read = Some((got, names, answers));
                break;
            }
        }
        let (got, names, answers) =
            read.unwrap_or_else(|| panic!("{name}: no mode resolved the row"));
        println!("{name}: resolved with {answers:?}");
        let row = got.row.as_ref().expect("a row");
        let keeps_slot = got
            .slot_of(&names, keeps)
            .unwrap_or_else(|| panic!("no candidate {keeps}"));
        let spends_slot = got
            .slot_of(&names, spends)
            .unwrap_or_else(|| panic!("no candidate {spends}"));
        assert!(
            !shape3::dominated(shape3::slot(row, keeps_slot).1),
            "{name}: {keeps} is dominated"
        );
        assert!(
            shape3::dominated(shape3::slot(row, spends_slot).1),
            "{name}: {spends} is not dominated"
        );
    }
}

/// Cavern of Souls: one basic land beside it, a two-mana creature of its
/// chosen type. Both payments pay; the one that spends the Cavern's restricted
/// mana makes the spell uncounterable and must dominate the one that spends
/// its colourless mana (the same taps otherwise).
#[test]
fn the_cavern_payment_that_makes_the_spell_uncounterable_dominates() {
    let scene = Scene {
        name: "cavern: Cavern of Souls + Forest, cast Grizzly Bears (a Bear)",
        hand: vec!["Grizzly Bears"],
        board: vec!["Cavern of Souls", "Forest"],
        opponent_board: Vec::new(),
        when: When::Main1,
        spent: &[],
        spell: "Grizzly Bears",
    };
    let (got, _) = read3(&scene, 0, mana4::Answers::Strict);
    for line in &got.lines {
        println!("{line}");
    }
    let row = got.row.expect("a v3 row");
    let riders: Vec<u8> = baylee_mana_net::shape3::candidates_of(&row)
        .map(|(_, extra)| extra[baylee_mana_net::shape3::extra::RIDERS])
        .collect();
    let dominated: Vec<bool> = baylee_mana_net::shape3::candidates_of(&row)
        .map(|(_, extra)| baylee_mana_net::shape3::dominated(extra))
        .collect();
    assert_eq!(riders.len(), 2);
    // Exactly the payment with the rider is on the front, the other dominated.
    assert_eq!(dominated.iter().filter(|&&d| d).count(), 1);
    assert!(riders.iter().zip(&dominated).all(|(&r, &d)| (r == 0) == d));
}

/// Sources that are gone or stay tapped next turn: the payment that taps them
/// is dominated by the one that does not, in the mode that resolves.
#[test]
fn the_payment_that_spends_a_source_that_is_gone_next_turn_is_dominated() {
    use baylee_mana_net::shape3;
    let all = scenes();
    for (name, source) in [
        (
            "later: Mana Vault + 2 Forest, cast Grizzly Bears",
            "Mana Vault",
        ),
        (
            "later: Lotus Petal + Forest, cast Llanowar Elves",
            "Lotus Petal",
        ),
    ] {
        let scene = all.iter().find(|s| s.name == name).expect("scene");
        let (got, names) = read3(scene, 0, mana4::Answers::Strict);
        for line in &got.lines {
            println!("{line}");
        }
        let row = got.row.as_ref().expect("a row");
        assert!(!shape3::fell_back(row), "{name}");
        let mut spends = 0;
        for (bytes, extra) in shape3::candidates_of(row) {
            let text = taps_text(&names, &bytes[..mana4::CLASSES]);
            let uses = text.contains(source);
            assert_eq!(shape3::dominated(extra), uses, "{name}: {text}");
            spends += usize::from(uses);
        }
        assert_eq!(spends, 1, "{name}");
    }
}
