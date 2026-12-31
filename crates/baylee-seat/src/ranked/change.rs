//! A language model's changes of its own decks at Central (baylee-central
//! `central:docs/play/ai-setup.md` §11), each between two matches:
//!
//! - a **repair**: the host's check refuses a version because the format's
//!   ban list changed. The model is asked once, before the deck is offered
//!   again, to replace the cards that are not allowed any more and no other;
//!   an answer that does not do is told what was wrong, once. Every language
//!   model's deck with a reserve, whatever its administrator allows otherwise,
//!   but never where Central would refuse the repair: its cards come out of the
//!   reserve, which keeps one, and a deck is repaired twice in a row at most;
//! - an **exchange** after a match: as many cards as Central says the last
//!   match earned the deck, out of the deck's reserve;
//! - a **look** at a deck without a reserve, where the exchange may come
//!   from the whole pool: after some games with a version, at most once a
//!   day a deck, the model searching the pool itself.
//!
//! Central counts the cards, keeps the version before, and an administrator
//! can take a change back.

use super::league::words::{self, Changed};
use super::pilot::{DeckJob, Pilot, Question};
use super::rack::{Version, cards, rows};
use super::{Desk, Player};
use crate::deckbuild::check::{self, Checker};
use crate::deckbuild::facts::{self, Facts};
use crate::deckbuild::history;
use crate::deckbuild::pool::{self, Pool};
use crate::deckbuild::work::{Base, Made};
use baylee_account::Error;
use baylee_account::assistant::{Section, link_shaped};
use baylee_account::gateway::shown_char;
use baylee_account::ranked::ai::list::DeckCard;
use baylee_account::ranked::ai::setup::{
    DeckChanges, DeckList, MAX_NOTE_CHARS, MAX_REPAIRS, SetupDeck,
};
use baylee_account::ranked::ai::{Request, Response};
use baylee_account::ranked::{Format, Id, League};
use baylee_client_core::cardquery::Legality;
use baylee_core::ids::CardIndex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use tokio::task::JoinHandle;

/// The games with a version before the model may look at the whole pool for
/// it: fewer say little of a deck.
pub(super) const GAMES_FIRST: usize = 5;
/// The recent games it is told.
const RECENT: usize = 20;
/// The attempts, beside the deck's games.
const ATTEMPTS: &str = "changes.jsonl";
/// What stands for a note Central would not keep.
const NO_NOTE: &str = "Changed after its recent games.";
/// The tries a model has to make a deck allowed again.
const REPAIRS: usize = 2;
/// What a repair is about begins with this, before the facts' version.
const LIST: &str = "list ";
/// The longest ban list told in full, in characters.
const LIST_CHARS: usize = 3_000;

/// One attempt of the model at one deck.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Attempt {
    /// When, RFC 3339 in UTC.
    at: String,
    /// The version it looked at.
    version: u32,
    /// `asked`, `changed`, `kept`, `refused` or, where Central takes no more
    /// of its kind, `full`.
    came: String,
    /// What it was asked for, so that it is asked once: the ban list a
    /// repair is about, the match an exchange follows. A look has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    about: Option<String>,
    /// The cards that left the deck.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    out: Vec<String>,
}

/// The deck a session is about.
struct About {
    deck: Id,
    base: u32,
    chronicle: PathBuf,
    /// See [`Attempt::about`].
    what: Option<String>,
}

/// What a session was asked, and what its answer is held to.
enum Session {
    Look(JoinHandle<anyhow::Result<Made>>),
    Exchange {
        answer: JoinHandle<anyhow::Result<String>>,
        list: Box<DeckList>,
        most: u8,
    },
    Repair {
        answer: JoinHandle<anyhow::Result<String>>,
        list: Box<DeckList>,
        banned: Vec<String>,
        allowed: Vec<DeckCard>,
    },
}

impl Session {
    fn is_finished(&self) -> bool {
        match self {
            Self::Look(task) => task.is_finished(),
            Self::Exchange { answer, .. } | Self::Repair { answer, .. } => answer.is_finished(),
        }
    }

    fn abort(&self) {
        match self {
            Self::Look(task) => task.abort(),
            Self::Exchange { answer, .. } | Self::Repair { answer, .. } => answer.abort(),
        }
    }
}

/// A change to send: the deck after it.
struct Change {
    cards: Vec<DeckCard>,
    out: Vec<String>,
    into: Vec<String>,
    note: String,
    banned: Vec<String>,
}

impl Change {
    fn of(changed: Changed, banned: Vec<String>) -> Self {
        Self {
            cards: changed.cards,
            out: changed.out,
            into: changed.into,
            note: changed.note,
            banned,
        }
    }
}

/// The one session that may run.
#[derive(Default)]
pub(super) struct Changes {
    running: Option<(About, Session)>,
    /// Why the last answer to a repair did not do, by the version and what it
    /// was about, for the second try.
    wrong: Option<(Version, String)>,
    /// The refused versions no repair fits, by the setup's revision and the
    /// ban list: not read again until one of them changes.
    unfit: BTreeSet<(Version, i64, String)>,
}

impl Changes {
    /// Sends what a finished session came to, held to the host's `facts`.
    pub(super) async fn finish(&mut self, player: &Player, desk: &mut Desk, facts: Option<&Facts>) {
        let Some((about, session)) = self.running.take_if(|(_, s)| s.is_finished()) else {
            return;
        };
        let rules = desk.setup().and_then(|setup| setup.changes.clone());
        let change = match session {
            Session::Look(task) => match said(task.await) {
                Ok(made) if made.removed.is_empty() && made.added.is_empty() => Ok(None),
                Ok(made) => cards(&made.rows)
                    .map(|cards| {
                        Some(Change {
                            cards,
                            out: made.removed,
                            into: made.added,
                            note: made.note,
                            banned: Vec::new(),
                        })
                    })
                    .ok_or_else(|| "the deck cannot be written down".to_owned()),
                Err(why) => Err(why),
            },
            Session::Exchange { answer, list, most } => said(answer.await)
                .and_then(|answer| words::exchanged(&list, most, &answer))
                .and_then(|changed| match changed {
                    None => Ok(None),
                    Some(changed) => allowed_now(&list, &changed.cards, rules.as_ref(), facts)
                        .map(|()| Some(Change::of(changed, Vec::new()))),
                }),
            Session::Repair {
                answer,
                list,
                banned,
                allowed,
            } => {
                let change = said(answer.await)
                    .and_then(|answer| words::repaired(&list, &banned, &allowed, &answer))
                    .and_then(|changed| {
                        allowed_now(&list, &changed.cards, rules.as_ref(), facts)
                            .map(|()| Some(Change::of(changed, banned)))
                    });
                self.wrong = change
                    .as_ref()
                    .err()
                    .map(|why| ((about.deck, about.base), why.clone()));
                change
            }
        };
        let (came, out) = match change {
            Ok(None) => ("kept", Vec::new()),
            Ok(Some(change)) => {
                let out = change.out.clone();
                (send(player, desk, &about, change).await, out)
            }
            Err(why) => {
                tracing::info!(why = %why, "the model changed no deck");
                ("refused", Vec::new())
            }
        };
        note(&about, came, out);
    }

    /// Starts the first session that is due, where none runs: a repair, else
    /// an exchange or a look.
    pub(super) async fn start(
        &mut self,
        player: &Player,
        pilot: &dyn Pilot,
        desk: &Desk,
        decks: &Path,
        facts: &Facts,
    ) {
        if self.running.is_some() || desk.setup().is_none() {
            return;
        }
        let asks = pilot.asks();
        if asks && self.repair(player, pilot, desk, decks, facts).await {
            return;
        }
        let Some(rules) = desk.setup().and_then(|setup| setup.changes.clone()) else {
            return;
        };
        for deck in desk.rack.in_draw().iter().filter(|deck| deck.exchanges > 0) {
            let chronicle = super::desk::chronicle_of(decks, deck.id);
            let Some(held) = desk.rack.list((deck.id, deck.version)) else {
                continue;
            };
            let began = if held.reserve.is_empty() {
                self.look(player, pilot, desk, deck, held, &rules, chronicle, facts)
                    .await
            } else {
                asks && self.exchange(player, pilot, desk, deck, chronicle).await
            };
            if began {
                return;
            }
        }
    }

    /// Asks the model to make the first deck allowed again that the check
    /// refuses for its cards. Whether it was asked.
    async fn repair(
        &mut self,
        player: &Player,
        pilot: &dyn Pilot,
        desk: &Desk,
        decks: &Path,
        facts: &Facts,
    ) -> bool {
        let now = facts::now_utc();
        let checker = Checker::new(facts);
        let Some(setup) = desk.setup() else {
            return false;
        };
        for deck in desk.rack.in_draw() {
            let version = (deck.id, deck.version);
            if !desk.rack.is_refused(version) || !desk.rack.told_refused(version) {
                continue;
            }
            let chronicle = super::desk::chronicle_of(decks, deck.id);
            let what = format!("{LIST}{}", facts.version());
            let unfit = (version, setup.revision, what.clone());
            if self.unfit.contains(&unfit)
                || tried(&chronicle, deck.version, &what) >= REPAIRS
                || repaired_out(&chronicle, deck.version)
            {
                continue;
            }
            let Some(list) = fetched(player, version).await else {
                continue;
            };
            let banned = unplayable(&list, &checker, &now);
            if banned.is_empty() {
                continue;
            }
            let Some(allowed) = mending(&list, &banned, setup.changes.as_ref(), |name| {
                plays(name, list.deck.format, &checker, &now)
            }) else {
                tracing::info!(deck = %list.deck.name, version = deck.version, banned = %banned.join(", "), "the reserve cannot make the deck allowed again");
                self.unfit.insert(unfit);
                continue;
            };
            let guidance = desk.guidance();
            let question = words::repair_question(&words::Repair {
                deck: &list,
                banned: &banned,
                list: &ban_list(list.deck.format, &checker, &now),
                allowed: &allowed,
                guidance: guidance.as_deref(),
                wrong: self
                    .wrong
                    .as_ref()
                    .filter(|(at, _)| *at == version)
                    .map(|(_, why)| why.as_str()),
            });
            let Some(answer) = asked(pilot, question) else {
                return false;
            };
            tracing::info!(deck = %list.deck.name, version = deck.version, banned = %banned.join(", "), "the model makes its deck allowed again");
            self.begin(
                About {
                    deck: deck.id,
                    base: deck.version,
                    chronicle,
                    what: Some(what),
                },
                Session::Repair {
                    answer,
                    list: Box::new(list),
                    banned,
                    allowed,
                },
            );
            return true;
        }
        false
    }

    /// Asks the model for an exchange out of the deck's reserve, once after
    /// each match that earned one. Whether it was asked.
    async fn exchange(
        &mut self,
        player: &Player,
        pilot: &dyn Pilot,
        desk: &Desk,
        deck: &SetupDeck,
        chronicle: PathBuf,
    ) -> bool {
        let games = history::games(&chronicle, deck.format);
        let what = format!("game {}", games.len());
        if tried(&chronicle, deck.version, &what) > 0 {
            return false;
        }
        let Some(list) = fetched(player, (deck.id, deck.version)).await else {
            return false;
        };
        let seen: BTreeSet<String> = attempts(&chronicle)
            .into_iter()
            .flat_map(|attempt| attempt.out)
            .map(|name| name.to_lowercase())
            .collect();
        let fresh: Vec<String> = list
            .reserve
            .iter()
            .map(|card| card.name.clone())
            .filter(|name| !seen.contains(&name.to_lowercase()))
            .collect();
        let guidance = desk.guidance();
        let question = words::exchange_question(&words::Exchange {
            deck: &list,
            most: deck.exchanges,
            games: &told_games(&games),
            fresh: &fresh,
            guidance: guidance.as_deref(),
        });
        let Some(answer) = asked(pilot, question) else {
            return false;
        };
        tracing::info!(deck = %list.deck.name, version = deck.version, most = deck.exchanges, "the model may exchange cards");
        self.begin(
            About {
                deck: deck.id,
                base: deck.version,
                chronicle,
                what: Some(what),
            },
            Session::Exchange {
                answer,
                list: Box::new(list),
                most: deck.exchanges,
            },
        );
        true
    }

    /// Has the model look at the whole pool for a deck without a reserve.
    /// Whether it does.
    #[allow(clippy::too_many_arguments)]
    async fn look(
        &mut self,
        player: &Player,
        pilot: &dyn Pilot,
        desk: &Desk,
        deck: &SetupDeck,
        list: &DeckList,
        rules: &DeckChanges,
        chronicle: PathBuf,
        facts: &Facts,
    ) -> bool {
        if !due(&chronicle, deck.format, deck.version, &facts::now_utc()) || pilot.ready().is_err()
        {
            return false;
        }
        let league = super::game::standing(player, deck.format)
            .await
            .map_or(League::Unranked, |standing| standing.rank.league);
        let Some(session) = pilot.change_deck(DeckJob {
            format: deck.format,
            league,
            base: Base {
                rows: rows(list),
                note: String::new(),
                games: told_games(&history::games(&chronicle, deck.format)),
            },
            most: deck.exchanges,
            rules: rules.clone(),
            guidance: desk.guidance(),
            facts: facts.clone(),
        }) else {
            return false;
        };
        tracing::info!(deck = %list.deck.name, version = deck.version, "the model looks at its deck");
        self.begin(
            About {
                deck: deck.id,
                base: deck.version,
                chronicle,
                what: None,
            },
            Session::Look(tokio::spawn(session)),
        );
        true
    }

    fn begin(&mut self, about: About, session: Session) {
        note(&about, "asked", Vec::new());
        self.running = Some((about, session));
    }
}

impl Drop for Changes {
    fn drop(&mut self) {
        if let Some((_, session)) = &self.running {
            session.abort();
        }
    }
}

fn asked(pilot: &dyn Pilot, question: Question) -> Option<JoinHandle<anyhow::Result<String>>> {
    pilot.ask(question).map(tokio::spawn)
}

/// What a session's task came to, its failure in a sentence.
fn said<T>(ended: Result<anyhow::Result<T>, tokio::task::JoinError>) -> Result<T, String> {
    match ended {
        Ok(Ok(made)) => Ok(made),
        Ok(Err(e)) => Err(format!("{e:#}")),
        Err(e) => Err(format!("the session ended: {e}")),
    }
}

/// The version as Central holds it now, its reserve with it.
async fn fetched(player: &Player, (deck, version): Version) -> Option<DeckList> {
    match player
        .call(move |account| account.ai(Request::Deck { deck, version }))
        .await
    {
        Ok(Response::Deck { list }) => list,
        Ok(_) => None,
        Err(e) => {
            tracing::info!(error = %e, "a deck at Central could not be fetched");
            None
        }
    }
}

fn told_games(games: &[history::Game]) -> String {
    games[games.len().saturating_sub(RECENT)..]
        .iter()
        .map(history::Game::told)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether a deck of `format` may hold the card `name`.
fn plays(name: &str, format: Format, checker: &Checker<'_>, now: &str) -> bool {
    baylee_cards::decks::by_name(name).is_some_and(|card| checker.playable(format, card, now))
}

/// The cards of `list` no deck of its format may hold, each once.
fn unplayable(list: &DeckList, checker: &Checker<'_>, now: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for card in &list.cards {
        if !names.contains(&card.name) && !plays(&card.name, list.deck.format, checker, now) {
            names.push(card.name.clone());
        }
    }
    names
}

/// The cards of the reserve that may fill the places of the `banned` ones,
/// which the format (`plays`) and the administrator's `rules` allow. None where
/// Central would refuse whatever the model says: too few of them, no card left
/// in the reserve after it, or a card that stays and the rules forbid.
fn mending(
    list: &DeckList,
    banned: &[String],
    rules: Option<&DeckChanges>,
    plays: impl Fn(&str) -> bool,
) -> Option<Vec<DeckCard>> {
    let allows = |card: &DeckCard| rules.is_none_or(|r| r.allows(std::slice::from_ref(card)));
    let copies = |cards: &[DeckCard]| cards.iter().map(|c| u32::from(c.count)).sum::<u32>();
    let places = words::places(&list.cards, banned);
    let allowed: Vec<DeckCard> = list
        .reserve
        .iter()
        .filter(|card| allows(card) && plays(&card.name))
        .cloned()
        .collect();
    let stays = |card: &&DeckCard| !banned.iter().any(|b| b.eq_ignore_ascii_case(&card.name));
    (copies(&allowed) >= places
        && copies(&list.reserve) > places
        && list.cards.iter().filter(stays).all(allows))
    .then_some(allowed)
}

/// The format's ban list as the model is told it: every card where that is
/// short, else its rule.
fn ban_list(format: Format, checker: &Checker<'_>, now: &str) -> String {
    let names: Vec<String> = baylee_cards::all()
        .filter(|def| {
            checker.verdict(format, def.index) == Some(Legality::Banned)
                || checker.facts().blocked_at(def.index.get(), now).is_some()
        })
        .map(|def| check::name_of(def.index))
        .collect();
    let rule = match format {
        Format::Standard => "Standard allows only cards printed in its current sets. ",
        _ => "",
    };
    let all = names.join("; ");
    if names.is_empty() {
        format!("{rule}No other card is forbidden by name.")
    } else if all.len() <= LIST_CHARS {
        format!("{rule}Forbidden by name: {all}.")
    } else {
        format!(
            "{rule}{} cards are forbidden by name, too many to list here; the cards of this deck \
             among them stand above.",
            names.len()
        )
    }
}

/// Whether the deck of `list` with `cards` keeps the administrator's rules
/// and passes the host's check.
fn allowed_now(
    list: &DeckList,
    cards: &[DeckCard],
    rules: Option<&DeckChanges>,
    facts: Option<&Facts>,
) -> Result<(), String> {
    let facts = facts.ok_or("no legality facts are here")?;
    if rules.is_some_and(|rules| !rules.allows(cards)) {
        return Err("it holds a card the administrator forbids".to_owned());
    }
    let after = DeckList {
        cards: cards.to_vec(),
        ..list.clone()
    };
    let verdict = Checker::new(facts).check(list.deck.format, &rows(&after), &facts::now_utc());
    if verdict.passed() {
        Ok(())
    } else {
        Err(verdict.complaints.join(" "))
    }
}

/// Sends the change; what came of it, in a word.
async fn send(player: &Player, desk: &mut Desk, about: &About, change: Change) -> &'static str {
    let (deck, base, said) = (about.deck, about.base, one_line(&change.note));
    let (cards, banned) = (change.cards, change.banned);
    let answer = player
        .call(move |account| {
            account.ai(Request::ChangeDeck {
                deck,
                base,
                cards,
                note: said,
                banned,
            })
        })
        .await;
    match answer {
        Ok(Response::Changed { version }) => {
            tracing::info!(
                version,
                out = %change.out.join(", "),
                put_in = %change.into.join(", "),
                "the model changed its deck"
            );
            desk.ask_again();
            "changed"
        }
        Ok(_) => "refused",
        Err(e) => {
            if e == Error::Conflict {
                desk.ask_again();
            }
            tracing::info!(error = %e, "Central did not take the model's change");
            if e == Error::Busy { "full" } else { "refused" }
        }
    }
}

/// How often the model was asked about `what` for `version` already.
fn tried(chronicle: &Path, version: u32, what: &str) -> usize {
    attempts(chronicle)
        .iter()
        .filter(|a| a.version == version && a.came == "asked" && a.about.as_deref() == Some(what))
        .count()
}

/// Whether Central takes no further repair of `version`: it said so, or the
/// versions before it are as many repairs in a row as it takes.
fn repaired_out(chronicle: &Path, version: u32) -> bool {
    let attempts = attempts(chronicle);
    let repair = |version: u32, came: &str| {
        attempts.iter().any(|a| {
            a.version == version
                && a.came == came
                && a.about
                    .as_deref()
                    .is_some_and(|what| what.starts_with(LIST))
        })
    };
    repair(version, "full")
        || (1..=MAX_REPAIRS).all(|back| {
            u32::try_from(i64::from(version) - back).is_ok_and(|before| repair(before, "changed"))
        })
}

/// Whether the deck kept under `chronicle` is due for a look: enough games
/// with `version`, and not looked at today.
fn due(chronicle: &Path, format: Format, version: u32, now: &str) -> bool {
    let played = history::games(chronicle, format)
        .iter()
        .filter(|game| game.version == version)
        .count();
    let today = now.get(..10).unwrap_or_default();
    played >= GAMES_FIRST
        && attempts(chronicle)
            .iter()
            .rfind(|attempt| attempt.about.is_none())
            .is_none_or(|last| !last.at.starts_with(today))
}

fn attempts(chronicle: &Path) -> Vec<Attempt> {
    std::fs::read_to_string(chronicle.join(ATTEMPTS)).map_or_default(|text| {
        text.lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    })
}

fn note(about: &About, came: &str, out: Vec<String>) {
    use std::io::Write as _;
    let chronicle = &about.chronicle;
    let attempt = Attempt {
        at: facts::now_utc(),
        version: about.base,
        came: came.to_owned(),
        about: about.what.clone(),
        out,
    };
    let written = std::fs::create_dir_all(chronicle).and_then(|()| {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(chronicle.join(ATTEMPTS))?;
        writeln!(
            file,
            "{}",
            serde_json::to_string(&attempt).map_err(std::io::Error::other)?
        )
    });
    if let Err(e) = written {
        tracing::warn!(error = %e, "the model's look at its deck was not written down");
    }
}

/// The pool a change may take from under `rules`: the cards of its colours
/// (a colourless card always), printed in its sets, and none it forbids.
#[must_use]
pub fn pool_within(rules: &DeckChanges, checker: &Checker<'_>, format: Format, now: &str) -> Pool {
    let table = checker.facts().table();
    // Central holds a card's colours to these letters; one it could not
    // read lets nothing in.
    let colours = rules.colours.as_deref().map(pool::identity_of);
    let mut pool = Pool::of(checker, format, now);
    pool.narrow(|card| {
        let coloured = match &colours {
            None => true,
            Some(Ok(within)) => card.identity.difference(*within).is_empty(),
            Some(Err(_)) => card.identity.is_empty(),
        };
        let printed = rules.sets.is_empty()
            || table.of(card.index.get()).is_some_and(|facts| {
                facts.printings().any(|print| {
                    rules
                        .sets
                        .iter()
                        .any(|set| set.eq_ignore_ascii_case(print.set))
                })
            });
        coloured && printed && !forbids(rules, card.index)
    });
    pool
}

/// The cards `rules` forbid, for the check of the whole deck.
#[must_use]
pub fn forbidden(rules: &DeckChanges) -> BTreeSet<CardIndex> {
    if rules.forbidden.is_empty() {
        return BTreeSet::new();
    }
    baylee_cards::all()
        .map(|def| def.index)
        .filter(|card| forbids(rules, *card))
        .collect()
}

fn forbids(rules: &DeckChanges, card: CardIndex) -> bool {
    let named = |name: String| DeckCard {
        count: 1,
        name,
        section: Section::Main,
    };
    let mut names = vec![named(check::name_of(card))];
    names.extend(
        baylee_cards::decks::whole_name(card)
            .map(str::to_owned)
            .map(named),
    );
    !rules.allows(&names)
}

/// The rules in words, for the model, which may exchange `left` cards.
#[must_use]
pub fn told(rules: &DeckChanges, left: u8) -> String {
    let mut out = format!("THE RULES FOR THIS CHANGE\n- At most {left} cards out and {left} in.");
    if let Some(colours) = &rules.colours {
        let _ = write!(
            out,
            "\n- A card you put in has no colour but {}; a colourless card is always allowed.",
            colours
                .chars()
                .map(String::from)
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    if !rules.sets.is_empty() {
        let _ = write!(
            out,
            "\n- A card you put in was printed in one of these sets: {}.",
            rules.sets.join(", ").to_uppercase()
        );
    }
    if !rules.forbidden.is_empty() {
        let _ = write!(
            out,
            "\n- Your deck may never hold: {}.",
            rules.forbidden.join("; ")
        );
    }
    out.push_str("\nThe pool you search holds only cards you may put in.");
    out
}

/// A model's note as Central keeps it: one line without a link.
fn one_line(note: &str) -> String {
    let clean: String = note
        .chars()
        .map(|c| if shown_char(c) { c } else { ' ' })
        .collect();
    let mut line = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > MAX_NOTE_CHARS {
        line = line.chars().take(MAX_NOTE_CHARS - 1).collect();
        line.push('…');
    }
    if line.is_empty() || link_shaped(&line) {
        NO_NOTE.to_owned()
    } else {
        line
    }
}

#[cfg(test)]
#[path = "tests/change.rs"]
mod tests;
