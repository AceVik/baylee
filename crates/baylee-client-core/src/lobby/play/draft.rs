//! The table a host is making: what he said to each question of the
//! Create-table page, and what the room is asked for.
//!
//! The type, the decks and the modes are three answers and none sets another.
//! Where a type leaves no room for what he said (seven chairs at a
//! Two-Headed Giant), the draft keeps the wish beside the number that holds
//! and gives it back with the type that takes it.

use super::ClockChoice;
use super::kinds::{COMMON_FORMATS, Kind, MODES, format_life};
use crate::i18n::{Lang, Phrase};
use crate::lobby::gateway_info::Hosts;
use crate::lobby::shelf::format_label;
use crate::lobby::tablerules::RulesPress;
use crate::lobby::{MAX_CHAIRS, MIN_CHAIRS};
use baylee_cards::formats::same_format;
use baylee_core::preset::{
    LoopPolicy, RoomSetup, SpecialGameType, TableFormat, TableMode, TableModes, TraitorSettings,
};

/// The Create-table page's answers besides the two text fields (the name and
/// the password are the lobby's own [`super::super::Field::RoomName`] and
/// [`super::super::Field::RoomPassword`], so they type like every field).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableDraft {
    /// What is played.
    pub kind: Kind,
    /// Into how many teams, where the type has teams.
    pub teams: usize,
    /// What is added.
    pub modes: TableModes,
    /// Automatic repetition handling, disabled for a new table.
    pub loop_policy: LoopPolicy,
    /// Chairs, as many as the type takes.
    pub players: usize,
    /// Starting life: each player's, or each team's where it shares one.
    pub life: i32,
    /// Free mulligans.
    pub mulligans: u8,
    /// A listed clock or the host's exact duration.
    pub clock: ClockChoice<usize>,
    /// Whether players without a chair may watch the table, where the host
    /// said so here; see [`Self::watchable`].
    pub spectators: Option<bool>,
    /// Which formats it admits, whose bans hold and whether they must be kept
    /// ([`crate::lobby::tablerules`]).
    pub rules: baylee_cardtext::RulesPick,
    /// Whether a table that names no format reads each deck by its own.
    pub mixed: bool,
    /// The Baron's starting life where the host set one; else
    /// [`Self::baron_life`] says it.
    pub baron: Option<i32>,
    /// Rounds nobody attacks the Baron's side in, at a Traitor table.
    pub truce: u16,
    /// What the type of now leaves no room for.
    pub wished: Wished,
}

/// What a host said that the type he then chose cannot hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wished {
    /// Chairs.
    pub players: Option<usize>,
    /// Starting life.
    pub life: Option<i32>,
}

/// One choice in the row of decks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decks {
    /// Decks of this format.
    Of(String),
    /// Decks of any format, each read by its own.
    Mixed,
    /// Whatever the host's deck is.
    Host,
}

impl Decks {
    /// Its name.
    #[must_use]
    pub fn label(&self, lang: Lang) -> String {
        match self {
            Self::Of(format) if same_format(format, "highlander") => {
                Phrase::DecksHighlanderName.text(lang).to_string()
            }
            Self::Of(format) => format_label(lang, format),
            Self::Mixed => Phrase::FormatMixed.text(lang).to_string(),
            Self::Host => Phrase::RulesByHost.text(lang).to_string(),
        }
    }

    /// One line for somebody who never built such a deck; empty for a format
    /// that has none here.
    #[must_use]
    pub fn about(&self, lang: Lang) -> &'static str {
        match self {
            Self::Of(format) => COMMON_FORMATS
                .iter()
                .find(|(key, _)| same_format(key, format))
                .map_or("", |(_, about)| about.text(lang)),
            Self::Mixed => Phrase::DecksMixed.text(lang),
            Self::Host => Phrase::DecksHost.text(lang),
        }
    }
}

impl Default for TableDraft {
    /// Four chairs, everybody for themselves, at the room's own rules.
    fn default() -> Self {
        let room = RoomSetup::default();
        Self {
            kind: Kind::FreeForAll,
            teams: 2,
            modes: TableModes::default(),
            loop_policy: LoopPolicy::Off,
            players: 4,
            life: room.starting_life,
            mulligans: room.free_mulligans,
            clock: ClockChoice::Preset(0),
            spectators: None,
            rules: baylee_cardtext::RulesPick::default(),
            mixed: false,
            baron: None,
            truce: TraitorSettings::default().truce_rounds,
            wished: Wished::default(),
        }
    }
}

impl TableDraft {
    /// A new table for decks of `format`, at the life it starts with.
    #[must_use]
    pub fn with_decks(format: &str) -> Self {
        let mut draft = Self::default();
        draft.bring(&Decks::Of(format.to_string()));
        draft
    }

    /// A new table of this type.
    #[must_use]
    pub fn of(kind: Kind) -> Self {
        let mut draft = Self::default();
        draft.play(kind);
        draft
    }

    /// The table a room is: its rules, as many chairs, their teams, and what
    /// it holds a deck to.
    #[must_use]
    pub fn of_room(
        setup: &RoomSetup,
        chairs: usize,
        teams: usize,
        rules: baylee_cardtext::RulesPick,
    ) -> Self {
        let traitor = match &setup.game_type {
            Some(SpecialGameType::Traitor(traitor)) => traitor.clone(),
            _ => TraitorSettings::default(),
        };
        let mut draft = Self {
            kind: Kind::of_room(setup, teams > 1),
            teams: teams.max(2),
            modes: setup.modes.clone(),
            rules,
            mixed: setup.format == TableFormat::Mixed,
            loop_policy: setup.loop_policy.unwrap_or(LoopPolicy::Off),
            players: chairs,
            life: setup.starting_life,
            mulligans: setup.free_mulligans,
            truce: traitor.truce_rounds,
            ..Self::default()
        };
        let usual = draft.baron_life();
        draft.baron = traitor.baron_life.filter(|life| *life != usual);
        draft
    }

    /// The Baron's starting life: twice everybody else's until it is set.
    #[must_use]
    pub fn baron_life(&self) -> i32 {
        self.baron.unwrap_or(self.life * 2).clamp(1, 999)
    }

    /// The settings of a type that has a name of its own on the wire.
    fn special(&self) -> Option<SpecialGameType> {
        let mut special = SpecialGameType::of(self.kind.game(self.players)?)?;
        if let SpecialGameType::Traitor(settings) = &mut special {
            *settings = TraitorSettings {
                starting_life: Some(self.life.clamp(1, 999)),
                baron_life: Some(self.baron_life()),
                truce_rounds: self.truce,
            };
        }
        Some(special)
    }

    /// Whether the table may be watched: what the host said, else as long as
    /// it has no password. Whoever locks a table wants it to themselves, and
    /// one that is open again is watched again.
    #[must_use]
    pub const fn watchable(&self, password: &str) -> bool {
        match self.spectators {
            Some(said) => said,
            None => password.is_empty(),
        }
    }

    /// Whether it admits Commander decks and no others: what a team's sixty
    /// life is for. A gateway reads every deck at sixty as one.
    fn commanders(&self) -> bool {
        let formats = &self.rules.formats;
        !formats.is_empty()
            && formats
                .iter()
                .all(|one| same_format(&one.format, "commander"))
    }

    /// The life its decks start at under its type, where they say one: a
    /// table that goes by the host's deck says none, and formats that differ
    /// (or any format) start at the basic twenty.
    #[must_use]
    pub fn usual_life(&self) -> Option<i32> {
        if self.kind.shares_life() {
            return Some(if self.commanders() { 60 } else { 30 });
        }
        let mut lives = self
            .rules
            .formats
            .iter()
            .map(|one| format_life(&one.format));
        match lives.next() {
            None => self.mixed.then_some(20),
            Some(first) => Some(if lives.all(|life| life == first) {
                first
            } else {
                20
            }),
        }
    }

    /// Whether the table may start at `life`. A shared total is one of two.
    #[must_use]
    pub const fn starts_at(&self, life: i32) -> bool {
        if self.kind.shares_life() {
            matches!(life, 30 | 60)
        } else {
            1 <= life && life <= 999
        }
    }

    /// Plays `kind`, keeping everything that still fits. Chairs and life that
    /// do not are kept as wishes ([`Wished`]), and come back with a type that
    /// takes them.
    pub fn play(&mut self, kind: Kind) {
        if kind == self.kind {
            return;
        }
        let own = self.usual_life() != Some(self.life);
        self.kind = kind;
        let wished = self.wished.players.take().unwrap_or(self.players);
        self.players = kind.nearest(wished);
        if self.players != wished {
            self.wished.players = Some(wished);
        }
        self.keep_teams();
        let wished = self.wished.life.take().or(own.then_some(self.life));
        match wished {
            Some(life) if self.starts_at(life) => self.life = life,
            _ => {
                self.wished.life = wished;
                self.life = self.usual_life().unwrap_or(self.life);
            }
        }
    }

    /// Seats `chairs`, or as many as the type takes.
    pub fn seat(&mut self, chairs: usize) {
        self.players = self.kind.nearest(chairs.clamp(MIN_CHAIRS, MAX_CHAIRS));
        self.wished.players = None;
        self.keep_teams();
    }

    /// The next number of chairs up or down that the type takes.
    pub fn step_players(&mut self, more: bool) {
        let mut seats = self.kind.seats();
        let next = if more {
            seats.find(|n| *n > self.players)
        } else {
            seats.filter(|n| *n < self.players).last()
        };
        if let Some(next) = next {
            self.seat(next);
        }
    }

    /// Divides the chairs into `teams`, where they can be.
    pub fn divide(&mut self, teams: usize) {
        if self.kind.divisions(self.players).contains(&teams) {
            self.teams = teams;
        }
    }

    fn keep_teams(&mut self) {
        let divisions = self.kind.divisions(self.players);
        if let Some(usual) = divisions.first()
            && !divisions.contains(&self.teams)
        {
            self.teams = *usual;
        }
    }

    /// Plays decks of one choice, at the life they start with.
    pub fn bring(&mut self, decks: &Decks) {
        let press = match decks {
            Decks::Of(format) => {
                self.rules.formats.clear();
                RulesPress::Format(format.clone())
            }
            Decks::Mixed => RulesPress::AnyFormat,
            Decks::Host => RulesPress::ByHost,
        };
        self.press_decks(&press, &[]);
    }

    /// A press on the sheet of formats and bans, over this page: the table
    /// starts at what its decks start at, unless the host set the life.
    /// `false` as [`Self::press_rules`] says it.
    pub fn press_decks(&mut self, press: &RulesPress, lists: &[baylee_cardtext::ListRow]) -> bool {
        let taken = self.press_rules(press, lists);
        if matches!(
            press,
            RulesPress::Format(_) | RulesPress::AnyFormat | RulesPress::ByHost
        ) && let Some(life) = self.usual_life()
        {
            self.life = life;
            self.wished.life = None;
        }
        taken
    }

    /// The choices of the row of decks, each with whether it is the table's:
    /// the common ones of `known`, whatever else the table admits, and decks
    /// of any format.
    #[must_use]
    pub fn decks(&self, known: &[String]) -> Vec<(Decks, bool)> {
        let formats = &self.rules.formats;
        let held = |key: &str| formats.iter().any(|one| same_format(&one.format, key));
        let common = COMMON_FORMATS
            .iter()
            .map(|(key, _)| *key)
            .filter(|key| known.iter().any(|format| same_format(format, key)) || held(key));
        let mut row: Vec<(Decks, bool)> = common
            .map(|key| (Decks::Of(key.to_string()), held(key)))
            .collect();
        for one in formats {
            let shown = |(key, _): &(&str, Phrase)| same_format(key, &one.format);
            if !COMMON_FORMATS.iter().any(shown) {
                row.push((Decks::Of(one.format.clone()), true));
            }
        }
        row.push((Decks::Mixed, formats.is_empty() && self.mixed));
        if formats.is_empty() && !self.mixed {
            row.push((Decks::Host, true));
        }
        row
    }

    /// How a table that names no format reads a deck's.
    #[must_use]
    pub const fn format(&self) -> TableFormat {
        if self.mixed {
            TableFormat::Mixed
        } else {
            TableFormat::Host
        }
    }

    /// Whether `mode` is switched on and goes with the type.
    #[must_use]
    pub fn adds(&self, mode: TableMode) -> bool {
        self.modes.has(mode) && self.kind.takes(mode)
    }

    /// Takes back what `hosts` does not open: a gateway is never asked for a
    /// type or a mode it does not name.
    pub fn only(&mut self, hosts: &Hosts) {
        if !self.kind.row().offered(hosts) {
            self.play(Kind::FreeForAll);
        }
        for mode in TableMode::ALL {
            if !hosts.adds(mode) {
                self.modes.switch(mode, false);
            }
        }
    }

    /// The modes the room is asked for: the ones that go with the type.
    fn played(&self) -> TableModes {
        let mut modes = self.modes.clone();
        for mode in TableMode::ALL {
            if !self.kind.takes(mode) {
                modes.switch(mode, false);
            }
        }
        modes
    }

    /// The room's rules this draft asks for.
    #[must_use]
    pub fn setup(&self) -> RoomSetup {
        RoomSetup {
            two_headed_giant: self.kind == Kind::Giant,
            game_type: self.special(),
            loop_policy: Some(self.loop_policy),
            starting_life: self.life.clamp(1, 999),
            free_mulligans: self.mulligans.min(7),
            seats: Vec::new(),
            format: self.format(),
            modes: self.played(),
        }
    }

    /// Each chair's team, for a type that has teams to deal.
    #[must_use]
    pub fn sides(&self) -> Vec<u8> {
        self.kind.sides(self.players, self.teams)
    }

    /// Who plays whom: "2 against 2", "a duel", "everyone for themselves".
    #[must_use]
    pub fn who(&self, lang: Lang) -> String {
        match self.kind {
            Kind::FreeForAll if self.players == 2 => Phrase::SaidDuel.text(lang).to_string(),
            Kind::FreeForAll => Phrase::SaidFreeForAll.text(lang).to_string(),
            Kind::Teams => against(lang, &self.sides()),
            _ => self.kind.row().name.text(lang).to_string(),
        }
    }

    /// The decks in the table's sentence: "Commander", "Modern and Pauper".
    fn said_decks(&self, lang: Lang) -> String {
        let mut names = self
            .rules
            .formats
            .iter()
            .map(|one| format_label(lang, &one.format));
        match (names.next(), names.next(), names.count()) {
            (None, ..) if self.mixed => Phrase::SaidMixed.text(lang).to_string(),
            (None, ..) => Phrase::SaidHost.text(lang).to_string(),
            (Some(one), None, _) => one,
            (Some(one), Some(two), 0) => Phrase::SaidAnd.fill(lang, &[&one, &two]),
            (Some(one), Some(two), more) => format!("{one}, {two} +{more}"),
        }
    }

    /// The life it starts at, as players say it: "40 life", "60 life per
    /// team".
    #[must_use]
    pub fn life_words(&self, lang: Lang) -> String {
        let phrase = if self.kind.shares_life() {
            Phrase::SaidLifeShared
        } else {
            Phrase::SaidLife
        };
        phrase.fill(lang, &[&self.life.to_string()])
    }

    /// The table in one sentence: "Commander for 4, everyone for themselves,
    /// 40 life, with Planechase."
    #[must_use]
    pub fn sentence(&self, lang: Lang) -> String {
        self.said(lang, None, None, true)
    }

    /// [`Self::sentence`], with what the draft cannot know: the format of the
    /// deck a waiting table's host has brought, and the teams he arranged by
    /// hand. `adds` says the modes too.
    pub(super) fn said(
        &self,
        lang: Lang,
        decks: Option<String>,
        who: Option<String>,
        adds: bool,
    ) -> String {
        let decks = decks.unwrap_or_else(|| self.said_decks(lang));
        let players = self.players.to_string();
        let who = who.unwrap_or_else(|| self.who(lang));
        let life = self.life_words(lang);
        let modes = MODES
            .iter()
            .filter(|row| adds && self.adds(row.mode))
            .map(|row| row.said.text(lang))
            .collect::<Vec<_>>();
        match all_of(lang, &modes) {
            None => Phrase::SaidTable.fill(lang, &[&decks, &players, &who, &life]),
            Some(modes) => {
                Phrase::SaidTableWith.fill(lang, &[&decks, &players, &who, &life, &modes])
            }
        }
    }
}

/// Everything of a list: "one", "one and two", "one, two and three".
fn all_of(lang: Lang, words: &[&str]) -> Option<String> {
    let (last, before) = words.split_last()?;
    let before = before
        .iter()
        .map(|word| (*word).to_owned())
        .reduce(|said, next| Phrase::SaidList.fill(lang, &[&said, &next]));
    Some(match before {
        None => (*last).to_owned(),
        Some(before) => Phrase::SaidAnd.fill(lang, &[&before, last]),
    })
}

/// The teams by their size: "3 against 2", "2 against 2 against 2".
#[must_use]
pub fn against(lang: Lang, sides: &[u8]) -> String {
    let teams = sides.iter().copied().max().unwrap_or(0);
    (1..=teams)
        .map(|team| {
            let one = |n: usize, side: &u8| n + usize::from(*side == team);
            sides.iter().fold(0, one).to_string()
        })
        .reduce(|said, size| Phrase::SaidAgainst.fill(lang, &[&said, &size]))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_s_own_rules_are_what_a_plain_table_asks_for() {
        let draft = TableDraft::default();
        let plain = RoomSetup {
            loop_policy: Some(LoopPolicy::Off),
            ..RoomSetup::default()
        };
        assert_eq!(draft.setup(), plain);
        assert_eq!(draft.rules, baylee_cardtext::RulesPick::default());
        // A named format is the table's and changes nothing of the setup.
        let commander = TableDraft::with_decks("commander");
        assert_eq!(commander.setup(), plain);
        assert_eq!(commander.rules.formats[0].format, "commander");
    }

    #[test]
    fn a_format_brings_its_life_and_a_type_keeps_the_host_s_own() {
        let mut draft = TableDraft::with_decks("commander");
        assert_eq!(draft.life, 40);
        draft.play(Kind::Giant);
        assert_eq!(draft.life, 60, "two commanders share sixty");
        draft.bring(&Decks::Of("modern".into()));
        assert_eq!(draft.life, 30);
        draft.play(Kind::Teams);
        assert_eq!(draft.life, 20);
        draft.life = 35;
        draft.play(Kind::FreeForAll);
        assert_eq!(draft.life, 35, "his own stays");
        draft.play(Kind::Giant);
        assert_eq!((draft.life, draft.wished.life), (30, Some(35)));
        draft.play(Kind::Teams);
        assert_eq!((draft.life, draft.wished.life), (35, None));
        draft.bring(&Decks::Of("commander".into()));
        assert_eq!(draft.life, 40, "other decks, other life");
        draft.bring(&Decks::Mixed);
        assert_eq!((draft.life, draft.format()), (20, TableFormat::Mixed));
        draft.bring(&Decks::Host);
        assert_eq!((draft.life, draft.format()), (20, TableFormat::Host));
    }

    #[test]
    fn chairs_a_type_does_not_take_come_back_with_one_that_does() {
        let mut draft = TableDraft::with_decks("modern");
        draft.seat(7);
        draft.play(Kind::Giant);
        assert_eq!((draft.players, draft.wished.players), (4, Some(7)));
        draft.play(Kind::Teams);
        assert_eq!((draft.players, draft.wished.players), (7, None));
        draft.seat(6);
        draft.divide(3);
        assert_eq!(draft.sides(), [1, 1, 2, 2, 3, 3]);
        draft.seat(8);
        assert_eq!(draft.teams, 2, "eight are not three teams");
        draft.play(Kind::Giant);
        draft.seat(4);
        draft.play(Kind::FreeForAll);
        assert_eq!(draft.players, 4, "chosen anew, nothing is waiting");
        draft.step_players(false);
        assert_eq!(draft.players, 3);
        draft.step_players(false);
        draft.step_players(false);
        assert_eq!(draft.players, 2);
        draft.step_players(true);
        assert_eq!(draft.players, 3);
    }

    #[test]
    fn modes_stand_beside_every_type_and_only_where_they_are_played() {
        let mut draft = TableDraft::with_decks("commander");
        draft.modes.switch(TableMode::Planechase, true);
        draft.modes.switch(TableMode::FiveLands, true);
        draft.play(Kind::Giant);
        assert!(draft.setup().modes.five_lands && draft.setup().two_headed_giant);
        draft.play(Kind::Draft);
        assert!(!draft.adds(TableMode::Planechase));
        assert!(draft.setup().modes.is_none());
        draft.play(Kind::FreeForAll);
        assert!(draft.adds(TableMode::Planechase), "still switched on");
        let mut lands = TableModes::default();
        lands.switch(TableMode::FiveLands, true);
        draft.only(&Hosts::with_modes(lands));
        assert!(!draft.adds(TableMode::Planechase) && draft.adds(TableMode::FiveLands));
    }

    #[test]
    fn the_table_is_said_in_one_sentence() {
        let mut draft = TableDraft::with_decks("commander");
        draft.modes.switch(TableMode::Planechase, true);
        let de = |draft: &TableDraft| draft.sentence(Lang::De);
        assert_eq!(
            de(&draft),
            "Commander für 4, jeder gegen jeden, 40 Leben, mit Planechase."
        );
        draft.modes.switch(TableMode::FiveLands, true);
        draft.play(Kind::Giant);
        assert_eq!(
            de(&draft),
            "Commander für 4, Zweiköpfiger Riese, 60 Leben je Team, \
             mit Planechase und fünf Standardländern."
        );
        draft.modes.switch(TableMode::SameDeck, true);
        assert!(
            de(&draft)
                .ends_with("mit Planechase, fünf Standardländern und demselben Deck für alle.")
        );
        let mut draft = TableDraft::with_decks("modern");
        draft.press_decks(&RulesPress::Format("pauper".into()), &[]);
        draft.seat(6);
        draft.play(Kind::Teams);
        draft.divide(3);
        assert_eq!(
            de(&draft),
            "Modern und Pauper für 6, 2 gegen 2 gegen 2, 20 Leben."
        );
        draft.bring(&Decks::Mixed);
        draft.play(Kind::FreeForAll);
        draft.seat(2);
        assert_eq!(
            draft.sentence(Lang::En),
            "Mixed decks for 2, a duel, 20 life."
        );
    }

    #[test]
    fn the_row_of_decks_shows_what_the_table_admits() {
        let known = ["commander", "modern", "vintage"].map(String::from);
        let lit = |draft: &TableDraft| -> Vec<String> {
            draft
                .decks(&known)
                .into_iter()
                .filter(|(_, on)| *on)
                .map(|(decks, _)| decks.label(Lang::En))
                .collect()
        };
        let mut draft = TableDraft::with_decks("commander");
        assert_eq!(draft.decks(&known).len(), 3, "commander, modern, mixed");
        assert_eq!(lit(&draft), ["Commander"]);
        draft.press_decks(&RulesPress::Format("vintage".into()), &[]);
        assert_eq!(lit(&draft), ["Commander", "Vintage"]);
        assert_eq!(draft.life, 20, "forty and twenty are the basic twenty");
        draft.bring(&Decks::Host);
        assert_eq!(lit(&draft).len(), 1);
        for (decks, _) in draft.decks(&known) {
            assert!(!decks.about(Lang::De).is_empty(), "{decks:?}");
        }
    }
}
