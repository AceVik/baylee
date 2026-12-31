//! A table without a server: what is wrong with its decks, and its game.
//!
//! Played alone the client asks both itself. At a LAN party the table's engine
//! does, beside the host, for everybody. Neither has a gateway's catalog, so a
//! format's verdict stays visibly unchecked where one would be needed.

use crate::deckcheck::{saved_deck, saved_report_under};
use baylee_cards::decks::LoadedDeck;
use baylee_cards::formats::{DeckSize, FREEFORM, admitted, two_headed_giant};
use baylee_cardtext::{BansFrom, DeckWarning, FormatPick, ListRules, Problem, RulesPick};
use baylee_core::preset::{GamePreset, HouseRules, RoomSetup, SeatController};

/// A deck by its rows, as its owner keeps it.
#[derive(Clone, Copy, Debug)]
pub struct Rows<'a> {
    /// The format it names, or the one its shape suggests.
    pub format: &'a str,
    /// The main deck, commanders included.
    pub cards: &'a [String],
    /// The sideboard.
    pub sideboard: &'a [String],
    /// The commanders by name.
    pub commanders: &'a [String],
}

impl Rows<'_> {
    fn deck(self) -> Option<LoadedDeck> {
        saved_deck(self.cards, self.sideboard, self.commanders)
    }

    /// The format it is held to, where the host named the admitted ones.
    fn admitted(self, rules: &RulesPick) -> Option<&FormatPick> {
        let count = |rows: &[String]| -> usize {
            rows.iter()
                .filter_map(|row| baylee_core::deckrow::parse(row).ok())
                .map(|row| row.count as usize)
                .sum()
        };
        let size = DeckSize {
            main: count(self.cards),
            side: count(self.sideboard),
            leaders: self.commanders.len(),
        };
        let formats = rules.formats.iter().map(|one| one.format.as_str());
        rules.formats.get(admitted(formats, self.format, size)?)
    }
}

/// A chair with what its decks are judged by.
#[derive(Clone, Debug)]
pub struct Chair<'a> {
    /// Every deck it may play as things stand: none, one, or the several one
    /// is drawn of when the game starts.
    pub decks: Vec<Rows<'a>>,
    /// Its team.
    pub team: Option<u8>,
}

impl<'a> Chair<'a> {
    /// Its deck, where it is settled which.
    fn deck(&self) -> Option<Rows<'a>> {
        match self.decks[..] {
            [deck] => Some(deck),
            _ => None,
        }
    }
}

/// What the format of the table at `at` finds wrong with that chair's deck;
/// for a chair of several, with any of them, as far as they are held to one
/// format.
///
/// `rules` go first: the format they admit the deck in, and whether its bans
/// hold. Without one, a table whose settings name no format plays that of the
/// deck in the `lead` chair, unless that is freeform; then each deck is held
/// to its own. The bans are the ones compiled in.
#[must_use]
pub fn deck_warning(
    setup: &RoomSetup,
    rules: &RulesPick,
    chairs: &[Chair<'_>],
    lead: Option<usize>,
    at: usize,
) -> Option<DeckWarning> {
    let mut whole: Option<DeckWarning> = None;
    for deck in &chairs.get(at)?.decks {
        let Some(one) = warning_of(setup, rules, chairs, lead, at, *deck) else {
            continue;
        };
        match &mut whole {
            None => whole = Some(one),
            Some(warning) if warning.format == one.format => {
                warning.emperor |= one.emperor;
                warning.unchecked |= one.unchecked;
                warning.catalog_missing |= one.catalog_missing;
                add(&mut warning.problems, one.problems);
            }
            Some(warning) => warning.emperor |= one.emperor,
        }
    }
    whole
}

#[test]
fn official_range_warns_even_when_the_barred_card_is_in_the_sideboard() {
    use baylee_core::preset::{EmperorRange, EmperorSettings, SpecialGameType};
    let refused = baylee_cards::all()
        .find(|card| baylee_engine::emperor::unsupported(card).is_some())
        .unwrap();
    let sideboard = [format!("1 {}", refused.name())];
    let cards = ["60 Forest".into()];
    let chairs = [Chair {
        decks: vec![Rows {
            format: FREEFORM,
            cards: &cards,
            sideboard: &sideboard,
            commanders: &[],
        }],
        team: None,
    }];
    let warns = |range| {
        let setup = RoomSetup {
            game_type: Some(SpecialGameType::Emperor(EmperorSettings { range })),
            ..RoomSetup::default()
        };
        deck_warning(&setup, &RulesPick::default(), &chairs, None, 0)
            .is_some_and(|warning| warning.against_the_deck())
    };
    assert!(!warns(EmperorRange::Wide));
    assert!(warns(EmperorRange::Official));
}

/// Adds what is not said yet.
fn add(problems: &mut Vec<Problem>, more: Vec<Problem>) {
    for problem in more {
        if !problems.contains(&problem) {
            problems.push(problem);
        }
    }
}

fn warning_of(
    setup: &RoomSetup,
    rules: &RulesPick,
    chairs: &[Chair<'_>],
    lead: Option<usize>,
    at: usize,
    deck: Rows<'_>,
) -> Option<DeckWarning> {
    let admitted = deck.admitted(rules);
    let bans = admitted.and_then(|one| one.bans).unwrap_or(rules.bans);
    let mut format = admitted
        .map(|one| one.format.as_str())
        .or_else(|| {
            lead.filter(|_| setup.format.is_host())
                .and_then(|lead| chairs.get(lead)?.deck())
                .map(|deck| deck.format)
                .filter(|format| *format != FREEFORM)
        })
        .unwrap_or(deck.format);
    if setup.two_headed_giant {
        if setup.starting_life == 60 {
            format = "commander";
        } else if format == "commander" {
            format = "freeform";
        }
    }
    let lifted = ListRules::default();
    let mut report = saved_report_under(
        format,
        deck.cards,
        deck.sideboard,
        deck.commanders,
        None,
        (bans == BansFrom::None).then_some(&lifted),
    );
    add(
        &mut report.problems,
        team_problems(setup, chairs, at, deck, format),
    );
    let mut warning = DeckWarning::from_report(format, report);
    if setup
        .game_type
        .as_ref()
        .is_some_and(baylee_core::preset::SpecialGameType::limits_range)
        && let Some(loaded) = deck.deck()
        && baylee_engine::emperor::unavailable(
            loaded
                .main
                .iter()
                .chain(&loaded.commanders)
                .chain(&loaded.sideboard)
                .map(|card| card.index),
            baylee_cards::by_index,
        )
        .is_some()
    {
        warning
            .get_or_insert_with(|| DeckWarning {
                format: format.to_owned(),
                ..DeckWarning::default()
            })
            .emperor = true;
    }
    warning
}

/// What a deck breaks together with a teammate's: beside each one the partner
/// may bring; with none, by itself.
fn team_problems(
    setup: &RoomSetup,
    chairs: &[Chair<'_>],
    at: usize,
    deck: Rows<'_>,
    format: &str,
) -> Vec<Problem> {
    if !setup.two_headed_giant {
        return Vec::new();
    }
    let team = chairs[at].team;
    let Some(deck) = deck.deck() else {
        return Vec::new();
    };
    let mut beside: Vec<_> = chairs
        .iter()
        .enumerate()
        .find(|(i, other)| {
            !setup.modes.same_deck && *i != at && team.is_some() && other.team == team
        })
        .into_iter()
        .flat_map(|(_, other)| &other.decks)
        .filter(|other| setup.format.is_host() || other.format == format)
        .map(|other| other.deck())
        .collect();
    if beside.is_empty() {
        beside.push(None);
    }
    let mut problems = Vec::new();
    for partner in &beside {
        add(
            &mut problems,
            two_headed_giant(&deck, partner.as_ref(), format, setup.starting_life == 60),
        );
    }
    problems
}

/// Who plays a chair of a game about to begin.
#[derive(Clone, Debug)]
pub struct Seated<'a> {
    /// Its deck, read.
    pub deck: &'a LoadedDeck,
    /// A person or the house.
    pub controller: SeatController,
    /// Its team.
    pub team: Option<u8>,
}

/// The game of a new table: the chairs in seat order under the table's
/// settings, checked as a whole.
///
/// # Errors
/// Why these settings make no game.
pub fn new_game(seed: u64, chairs: &[Seated<'_>], setup: &RoomSetup) -> Result<GamePreset, String> {
    let decks: Vec<&LoadedDeck> = chairs.iter().map(|chair| chair.deck).collect();
    let mut preset = baylee_cards::decks::preset_for_all(seed, &decks);
    // A table asks the order of triggers and how a trampler divides its
    // damage, this one too (`docs/protocol.md`).
    preset.house_rules = HouseRules::new_table();
    for (spec, chair) in preset.seats.iter_mut().zip(chairs) {
        spec.controller = chair.controller.clone();
        spec.team = chair.team;
    }
    baylee_cards::decks::apply_room_setup(&mut preset, setup)?;
    if let Some(name) =
        baylee_engine::emperor::unavailable_at_table(&preset, baylee_cards::by_index)
    {
        return Err(format!("Unavailable in Emperor: {name}"));
    }
    preset.validate().map_err(|why| why.to_string())?;
    Ok(preset)
}
