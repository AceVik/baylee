//! What a table holds a deck to, as this player reads it and as its host
//! changes it: the formats admitted, whose bans hold for each, and whether
//! they must be kept or only warn (`docs/protocol/bans.md` §"Ban lists").
//!
//! The gateway decides; this says it in the player's words and turns a press
//! into the choice that is sent. A gateway before 0.5.0 says it in two fields
//! and takes no other choice than a list ([`TableRules::all`],
//! [`Lobby::choose_room_rules`]).

use super::{GameSummary, Lobby, LobbyRequest, TableRules, shelf};
use crate::i18n::{Lang, Phrase};
use baylee_cards::formats::{EUROPEAN_HIGHLANDER, FREEFORM, same_format};
use baylee_cardtext::{
    BansFrom, FormatPick, FormatTerms, HeldList, ListRow, MAX_ADMITTED_FORMATS, RulesPick,
    TableTerms,
};
use baylee_core::preset::TableFormat;
use std::borrow::Cow;

/// The formats only a client that is not of paper plays: no table offers one.
const DIGITAL: [&str; 7] = [
    "alchemy",
    "brawl",
    "competitivebrawl",
    "future",
    "gladiator",
    "historic",
    "timeless",
];

/// Whose bans a host picks in one press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BansChoice {
    /// The table's, for a format that had its own.
    AsTable,
    /// The format's own.
    Format,
    /// None.
    None,
    /// The list at this place in [`crate::deckbuilder::DeckBuilder::lists`].
    List(usize),
}

impl TableRules {
    /// Whether the gateway knows all a host can pick here.
    #[must_use]
    pub const fn full(&self) -> bool {
        self.terms.is_some()
    }

    /// All the table holds a deck to, also where an older gateway says it in
    /// a format and a list.
    #[must_use]
    pub fn all(&self) -> Cow<'_, TableTerms> {
        if let Some(terms) = &self.terms {
            return Cow::Borrowed(terms);
        }
        let list = self.list.as_ref().map(|list| HeldList {
            id: None,
            builtin: list.builtin,
            name: list.name.clone(),
            version: list.version,
        });
        let official = list
            .as_ref()
            .is_some_and(|list| list.builtin && list.name == self.format);
        Cow::Owned(TableTerms {
            formats: self
                .format
                .iter()
                .map(|format| FormatTerms {
                    format: format.clone(),
                    ..FormatTerms::default()
                })
                .collect(),
            bans: match &list {
                Some(_) if !official => BansFrom::List,
                _ => BansFrom::Format,
            },
            strict: list.is_some(),
            list: list.filter(|_| !official),
        })
    }

    /// The same as the choice a host changes and sends back.
    #[must_use]
    pub fn pick(&self) -> RulesPick {
        let terms = self.all();
        let id = |list: &Option<HeldList>| list.as_ref().and_then(|list| list.id.clone());
        RulesPick {
            formats: terms
                .formats
                .iter()
                .map(|one| FormatPick {
                    format: one.format.clone(),
                    bans: one.bans,
                    list_id: id(&one.list),
                })
                .collect(),
            bans: terms.bans,
            list_id: id(&terms.list),
            strict: terms.strict,
        }
    }
}

/// Whether the table takes a deck of `format`, as far as its format goes.
#[must_use]
pub fn admits(game: &GameSummary, format: &str) -> bool {
    let terms = game.rules.all();
    if terms.formats.is_empty() || game.setup.two_headed_giant {
        return super::play::table_format(game)
            .is_none_or(|table| super::play::fits(table, format));
    }
    terms
        .formats
        .iter()
        .any(|one| one.format == FREEFORM || same_format(&one.format, format))
}

/// The formats a table admits by name, in words: "Modern, Commander". `None`
/// where it names none and goes by its host's deck or takes any.
#[must_use]
pub fn formats_words(lang: Lang, terms: &TableTerms) -> Option<String> {
    let names: Vec<String> = terms
        .formats
        .iter()
        .map(|one| shelf::format_label(lang, &one.format))
        .collect();
    (!names.is_empty()).then(|| names.join(", "))
}

/// The table's format for its row and its title: the ones it admits, of many
/// the first two and how many more, else the one
/// [`super::play::table_format`] reads off its setup and its host.
#[must_use]
pub fn table_words(lang: Lang, game: &GameSummary) -> Option<String> {
    let mut terms = game.rules.all().into_owned();
    let more = terms.formats.len().saturating_sub(2);
    terms.formats.truncate(2);
    let named = formats_words(lang, &terms).filter(|_| !game.setup.two_headed_giant);
    let named = named.map(|named| match more {
        0 => named,
        more => format!("{named} +{more}"),
    });
    named
        .or_else(|| super::play::table_format(game).map(|format| shelf::format_label(lang, format)))
}

/// What a list is called to this player: an official one by its format, an
/// own one by its name, and one they may not read by whose it is.
#[must_use]
pub fn list_words(lang: Lang, list: Option<&HeldList>) -> String {
    match list.and_then(|list| Some((list.builtin, list.name.as_deref()?))) {
        Some((true, format)) => crate::deckcheck::format_name(format, lang).to_string(),
        Some((false, name)) => name.to_string(),
        None => Phrase::RulesHostsList.text(lang).to_string(),
    }
}

fn source_words(lang: Lang, (bans, list): (BansFrom, Option<&HeldList>)) -> String {
    match bans {
        BansFrom::Format => Phrase::RulesOfficial.text(lang).to_string(),
        BansFrom::None => Phrase::ListNone.text(lang).to_string(),
        BansFrom::List => list_words(lang, list),
    }
}

/// Whose bans hold, in words: one name where it is one for every format, and
/// each format's own beside it where they differ ("Modern: Official,
/// Commander: House rules").
#[must_use]
pub fn bans_words(lang: Lang, terms: &TableTerms) -> String {
    let each: Vec<(&str, String)> = terms
        .formats
        .iter()
        .map(|one| {
            let said = source_words(lang, terms.bans_of(&one.format));
            (one.format.as_str(), said)
        })
        .collect();
    match each.split_first() {
        None => source_words(lang, (terms.bans, terms.list.as_ref())),
        Some((first, rest)) if rest.iter().all(|one| one.1 == first.1) => first.1.clone(),
        Some(_) => each
            .iter()
            .map(|(format, said)| format!("{}: {said}", shelf::format_label(lang, format)))
            .collect::<Vec<_>>()
            .join(", "),
    }
}

/// Whether they must be kept or only warn, in words.
#[must_use]
pub fn strict_words(lang: Lang, strict: bool) -> &'static str {
    if strict {
        Phrase::RulesStrict
    } else {
        Phrase::RulesLenient
    }
    .text(lang)
}

/// What a ban list is worth at the table, as part of a sentence.
#[must_use]
pub fn strict_said(lang: Lang, strict: bool) -> &'static str {
    if strict {
        Phrase::SaidStrict
    } else {
        Phrase::SaidLenient
    }
    .text(lang)
}

/// Where bans come from, as part of a sentence.
fn source_said(lang: Lang, source: (BansFrom, Option<&HeldList>)) -> String {
    match source.0 {
        BansFrom::Format => Phrase::SaidOfficial.text(lang).to_string(),
        BansFrom::None => Phrase::SaidNoBans.text(lang).to_string(),
        BansFrom::List => source_words(lang, source),
    }
}

/// The bans in the details' one line: what they are worth, and whose they are
/// where they are not the format's own.
#[must_use]
pub fn bans_said(lang: Lang, terms: &TableTerms) -> String {
    let strict = strict_said(lang, terms.strict);
    let own = |source: (BansFrom, _)| source.0 == BansFrom::Format;
    let plain = match terms.formats.as_slice() {
        [] => own((terms.bans, terms.list.as_ref())),
        formats => formats.iter().all(|one| own(terms.bans_of(&one.format))),
    };
    if plain {
        return Phrase::RoomRulesList.fill(lang, &[strict]);
    }
    let said = match terms.formats.as_slice() {
        [one, ..] => source_said(lang, terms.bans_of(&one.format)),
        [] => source_said(lang, (terms.bans, terms.list.as_ref())),
    };
    Phrase::RoomRulesList.fill(lang, &[&format!("{said}, {strict}")])
}

/// The table's rules for a deck in one line: "Modern, Commander · Ban list:
/// Official · Only a warning". Without a format it begins at the ban list,
/// for the line above says which one the table goes by.
#[must_use]
pub fn line(lang: Lang, terms: &TableTerms) -> String {
    let mut said: Vec<String> = formats_words(lang, terms).into_iter().collect();
    said.push(bans_line(lang, terms));
    said.join(" \u{b7} ")
}

/// [`line`] without the formats, for a place that has just said them.
#[must_use]
pub fn bans_line(lang: Lang, terms: &TableTerms) -> String {
    let bans = Phrase::RoomRulesList.fill(lang, &[&bans_words(lang, terms)]);
    format!("{bans} \u{b7} {}", strict_words(lang, terms.strict))
}

/// One press on the sheet that sets them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RulesPress {
    /// No format by name: the host's deck decides.
    ByHost,
    /// No format by name, and every deck is read by its own.
    AnyFormat,
    /// Admits this format, or no longer.
    Format(String),
    /// Whose bans hold: for one format, or with `None` for every one.
    Bans(Option<String>, BansChoice),
    /// Whether they must be kept.
    Strict(bool),
}

impl super::play::TableDraft {
    /// Holds every deck to one list, as the room's assistant is asked to: an
    /// official one with its format, an own one for all, both to be kept.
    /// `None` lifts every ban and turns no deck away, whatever its format.
    pub fn hold_to(&mut self, list: Option<&ListRow>) {
        let rules = &mut self.rules;
        for one in &mut rules.formats {
            one.bans = None;
            one.list_id = None;
        }
        rules.list_id = None;
        let Some(list) = list else {
            rules.bans = BansFrom::None;
            rules.strict = false;
            return;
        };
        rules.strict = true;
        let of_it = |one: &FormatPick| same_format(&one.format, &list.format);
        if list.format != FREEFORM && !rules.formats.iter().any(of_it) {
            rules.formats.clear();
        }
        if list.builtin {
            rules.bans = BansFrom::Format;
            rules.formats = vec![FormatPick {
                format: list.format.clone(),
                ..FormatPick::default()
            }];
        } else {
            rules.bans = BansFrom::List;
            rules.list_id = Some(list.id.clone());
        }
    }

    /// Takes one press. `false` where it changes nothing because the table
    /// admits no more formats ([`MAX_ADMITTED_FORMATS`]).
    pub fn press_rules(&mut self, press: &RulesPress, lists: &[ListRow]) -> bool {
        let rules = &mut self.rules;
        match press {
            RulesPress::ByHost | RulesPress::AnyFormat => {
                rules.formats.clear();
                self.mixed = *press == RulesPress::AnyFormat;
            }
            RulesPress::Format(format) => {
                let held = |one: &FormatPick| same_format(&one.format, format);
                if rules.formats.iter().any(held) {
                    rules.formats.retain(|one| !held(one));
                } else if rules.formats.len() < MAX_ADMITTED_FORMATS {
                    rules.formats.push(FormatPick {
                        format: format.clone(),
                        ..FormatPick::default()
                    });
                } else {
                    return false;
                }
                // One format has one list: the row for a format's own shows
                // only beside others, and a choice made there may not hold on
                // where nobody can see it.
                if let [only] = rules.formats.as_mut_slice()
                    && let Some(bans) = only.bans.take()
                {
                    rules.bans = bans;
                    rules.list_id = only.list_id.take();
                }
            }
            RulesPress::Bans(format, choice) => {
                let (bans, list_id) = match choice {
                    BansChoice::AsTable => (None, None),
                    BansChoice::Format => (Some(BansFrom::Format), None),
                    BansChoice::None => (Some(BansFrom::None), None),
                    BansChoice::List(at) => {
                        let Some(list) = lists.get(*at) else {
                            return true;
                        };
                        (Some(BansFrom::List), Some(list.id.clone()))
                    }
                };
                match format {
                    None => {
                        rules.bans = bans.unwrap_or_default();
                        rules.list_id = list_id;
                    }
                    Some(format) => {
                        for one in &mut rules.formats {
                            if one.format == *format {
                                one.bans = bans;
                                one.list_id.clone_from(&list_id);
                            }
                        }
                    }
                }
            }
            RulesPress::Strict(strict) => rules.strict = *strict,
        }
        true
    }
}

/// The lists a host can pick for `format`, or with `None` for every format:
/// his own and the ones shared with him, by their place in `lists`. An
/// official list is [`BansChoice::Format`] and is not offered twice.
pub fn lists_for<'a>(
    lists: &'a [ListRow],
    format: Option<&'a str>,
) -> impl Iterator<Item = (usize, &'a ListRow)> {
    lists.iter().enumerate().filter(move |(_, list)| {
        let fits = |format| list.format == FREEFORM || same_format(&list.format, format);
        !list.builtin && format.is_none_or(fits)
    })
}

/// A choice as the table would say it, for the line under it: names out of
/// `lists`, and out of `now` for a list only the table still knows.
#[must_use]
pub fn terms_of(pick: &RulesPick, lists: &[ListRow], now: Option<&TableTerms>) -> TableTerms {
    let held = |id: &Option<String>| -> Option<HeldList> {
        let id = id.as_deref()?;
        if let Some(list) = lists.iter().find(|list| list.id == id) {
            return Some(HeldList {
                id: Some(id.to_string()),
                builtin: list.builtin,
                name: Some(if list.builtin {
                    list.format.clone()
                } else {
                    list.name.clone()
                }),
                version: None,
            });
        }
        now.into_iter()
            .flat_map(|terms| {
                let each = terms.formats.iter().map(|one| one.list.as_ref());
                each.chain([terms.list.as_ref()]).flatten()
            })
            .find(|list| list.id.as_deref() == Some(id))
            .cloned()
    };
    TableTerms {
        formats: pick
            .formats
            .iter()
            .map(|one| FormatTerms {
                format: one.format.clone(),
                bans: one.bans,
                list: held(&one.list_id),
            })
            .collect(),
        bans: pick.bans,
        list: held(&pick.list_id),
        strict: pick.strict,
    }
}

impl Lobby {
    /// The formats a table can admit, as the sheet offers them: paper's, each
    /// once.
    #[must_use]
    pub fn admittable_formats(&self) -> Vec<String> {
        let mut keys = self.builder.format_choices();
        keys.retain(|key| {
            key != FREEFORM && key != EUROPEAN_HIGHLANDER && !DIGITAL.contains(&key.as_str())
        });
        keys
    }

    /// What `draft` holds a deck to, as a value: "Commander: official, only
    /// a warning".
    #[must_use]
    pub fn draft_rules_value(&self, draft: &super::play::TableDraft) -> String {
        let lang = self.lang;
        let terms = terms_of(&draft.rules, self.builder.lists(), None);
        let strict = strict_said(lang, terms.strict);
        let each: Vec<(String, String)> = terms
            .formats
            .iter()
            .map(|one| {
                let bans = source_said(lang, terms.bans_of(&one.format));
                (shelf::format_label(lang, &one.format), bans)
            })
            .collect();
        let Some((first, rest)) = each.split_first() else {
            let decks = if draft.mixed {
                Phrase::FormatMixed
            } else {
                Phrase::RulesByHost
            };
            let bans = source_said(lang, (terms.bans, terms.list.as_ref()));
            return format!("{}: {bans}, {strict}", decks.text(lang));
        };
        if rest.iter().all(|one| one.1 == first.1) {
            let names: Vec<&str> = each.iter().map(|one| one.0.as_str()).collect();
            return format!("{}: {}, {strict}", names.join(", "), first.1);
        }
        let each: Vec<String> = each
            .iter()
            .map(|(name, bans)| format!("{name}: {bans}"))
            .collect();
        format!("{}, {strict}", each.join(" \u{b7} "))
    }

    /// A draft's rules in the line the room will say of them.
    #[must_use]
    pub fn draft_rules_line(&self, draft: &super::play::TableDraft) -> String {
        let now = self
            .room_edit
            .as_ref()
            .and_then(|room| self.games.iter().find(|game| game.id == room.id))
            .map(|game| game.rules.all());
        let terms = terms_of(&draft.rules, self.builder.lists(), now.as_deref());
        let said = line(self.lang, &terms);
        if !terms.formats.is_empty() || draft.setup().two_headed_giant {
            return said;
        }
        let by = if draft.setup().format == TableFormat::Mixed {
            Phrase::RulesAnyFormat
        } else {
            Phrase::RulesByHost
        };
        format!("{} \u{b7} {said}", by.text(self.lang))
    }

    /// The host's choice of what the room holds a deck to. A gateway that
    /// knows only one list for all is asked for that where the choice comes to
    /// it, and else this says so and asks nothing: it would pass over the
    /// choice and take the table's list away.
    pub fn choose_room_rules(&mut self, game_id: &str, rules: RulesPick) -> Option<LobbyRequest> {
        let game = self.games.iter().find(|game| game.id == game_id)?;
        if !game.rules.full() {
            return match self.as_one_list(&rules) {
                Ok(list_id) => self.choose_room_list(game_id, list_id),
                Err(why) => {
                    self.note(why);
                    None
                }
            };
        }
        if self.busy || !self.has_a_performer() {
            return None;
        }
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Some(LobbyRequest::ChooseRoomRules {
            game_id: game_id.to_string(),
            rules,
        })
    }

    /// The choice as the one list, or none, an older gateway can hold a table
    /// to, or what to say where it is more than that.
    fn as_one_list(&self, rules: &RulesPick) -> Result<Option<String>, Phrase> {
        if *rules == RulesPick::default() {
            return Ok(None);
        }
        let format = match rules.formats.as_slice() {
            [] => None,
            [one] if one.bans.is_none() => Some(one.format.as_str()),
            _ => return Err(Phrase::RulesOlderGateway),
        };
        let rows = self.builder.lists();
        let list = match rules.bans {
            _ if !rules.strict => None,
            BansFrom::None => None,
            BansFrom::Format => rows
                .iter()
                .find(|row| row.builtin && Some(row.format.as_str()) == format),
            BansFrom::List => rows
                .iter()
                .find(|row| Some(&row.id) == rules.list_id.as_ref())
                .filter(|row| format.is_none_or(|format| row.format == format)),
        };
        list.map(|row| Some(row.id.clone()))
            .ok_or(Phrase::RulesOlderGateway)
    }

    /// **Apply** on the sheet over a room this client hosts. A change between
    /// "as the host's deck" and "any format" is the room's setup, which goes
    /// first; the rest follows it ([`Self::take_pending_setup`]).
    pub fn apply_rules(&mut self, table: &super::play::TableDraft) -> Option<LobbyRequest> {
        let draft = self.room_edit.as_ref().filter(|draft| draft.host)?;
        let id = draft.id.clone();
        if draft.update.setup.format != table.setup().format {
            return self.apply_table(table);
        }
        self.choose_room_rules(&id, table.rules.clone())
    }
}
