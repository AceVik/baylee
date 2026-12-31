//! What a type alone asks: the Baron's life, how the hidden teams are cut,
//! how far an Emperor's spells reach, who is the archenemy. A row of [`super::kinds::KINDS`] names
//! its questions and the page asks them under the tiles, so a type brings a
//! new one by an entry here and by nothing on the page.

use super::TableDraft;
use super::kinds::Kind;
use crate::i18n::{Lang, Phrase};
use crate::lobby::GameSummary;
use baylee_cardtext::RulesPick;
use baylee_core::preset::{
    ArchenemySettings, EmperorRange, EmperorSettings, GameType, HiddenTeamsSettings, LoopPolicy,
    RoomSetup, SpecialGameType, TableMode, TraitorSettings,
};

/// One question of a type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Own {
    /// The Baron's starting life.
    BaronLife,
    /// Rounds nobody attacks the Baron's side in.
    Truce,
    /// How many sit on each hidden team.
    Sizes,
    /// Among how many of the top cards a player's team card lies.
    Depth,
    /// How far spells and abilities reach.
    Range,
    /// On which chair the archenemy sits.
    Boss,
    /// The archenemy's starting life.
    BossLife,
}

/// How a question is asked, and its answer of now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// A number with one less and one more, and the widest it gets.
    Number(String, &'static str),
    /// One of many that are turned through, and the widest of them.
    Turned(String, String),
    /// One of a few beside each other, each with whether it holds.
    OneOf(Vec<(String, bool)>),
}

/// The answers a new table has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// The Baron's starting life where the host set one; else
    /// [`TableDraft::baron_life`] says it.
    pub baron: Option<i32>,
    /// Rounds of truce.
    pub truce: u16,
    /// The hidden teams' sizes, the largest first; as many as the chairs.
    pub sizes: Vec<u8>,
    /// Among how many of the top cards a team card lies.
    pub depth: u16,
    /// How far an Emperor table's spells reach.
    pub range: EmperorRange,
    /// The archenemy's chair, from zero.
    pub boss: usize,
    /// The archenemy's starting life where the host set one; else
    /// [`TableDraft::boss_life`] says it.
    pub boss_life: Option<i32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            baron: None,
            truce: TraitorSettings::default().truce_rounds,
            sizes: Vec::new(),
            depth: DEPTH,
            range: EmperorRange::default(),
            boss: 0,
            boss_life: None,
        }
    }
}

/// Among how many cards a team card lies until the host says otherwise.
const DEPTH: u16 = 10;
/// As deep as the page lets it lie: a deck of forty. The least is two, for the
/// top card alone shows every team at the first draw.
const DEEPEST: u16 = 40;
const TRUCES: u16 = 10;

const RANGES: [(EmperorRange, Phrase); 2] = [
    (EmperorRange::Wide, Phrase::EmperorWide),
    (EmperorRange::Official, Phrase::EmperorOfficial),
];

/// What a listed or waiting table's type alone asks, answered in words
/// ([`TableDraft::own_words`]).
#[must_use]
pub fn own_words(lang: Lang, game: &GameSummary, all: bool) -> Vec<String> {
    TableDraft::of_room(&game.setup, game.seats.len(), 0, RulesPick::default()).own_words(lang, all)
}

/// Every way to cut `chairs` into teams, each once and the largest team
/// first: the even ones and two teams before three, then the uneven ones, then
/// whatever leaves somebody alone, and last everybody alone.
#[must_use]
pub fn cuts(chairs: usize) -> Vec<Vec<u8>> {
    fn cut(out: &mut Vec<Vec<u8>>, sizes: &mut Vec<u8>, left: u8, most: u8) {
        if left == 0 {
            if sizes.len() > 1 {
                out.push(sizes.clone());
            }
            return;
        }
        for size in (1..=left.min(most)).rev() {
            sizes.push(size);
            cut(out, sizes, left - size, size);
            sizes.pop();
        }
    }
    let chairs = u8::try_from(chairs).unwrap_or(u8::MAX).min(8);
    let mut out = Vec::new();
    cut(&mut out, &mut Vec::new(), chairs, chairs);
    out.sort_by_key(|sizes| {
        let (most, least) = (sizes[0], sizes[sizes.len() - 1]);
        (most == 1, least == 1, most - least, sizes.len())
    });
    out
}

/// A question with what is answered: "Range: Official", or for one that is a
/// sentence with its number in it that sentence.
fn said_of(lang: Lang, own: Own, said: &str) -> String {
    match own {
        Own::Depth => own.name().fill(lang, &[said]),
        _ => Phrase::OwnSaid.fill(lang, &[own.name().text(lang), said]),
    }
}

/// "3 + 3".
fn sum(sizes: &[u8]) -> String {
    let sizes: Vec<String> = sizes.iter().map(u8::to_string).collect();
    sizes.join(" + ")
}

/// The one after `at` of `count`, or the one before, round and round.
const fn turned(at: usize, count: usize, on: bool) -> usize {
    if count == 0 {
        0
    } else if on {
        (at + 1) % count
    } else {
        (at + count - 1) % count
    }
}

impl Settings {
    /// Those `setup` names, and the usual ones of every other type.
    pub(super) fn of_room(setup: &RoomSetup) -> Self {
        let mut own = Self::default();
        match &setup.game_type {
            Some(SpecialGameType::Traitor(traitor)) => {
                own.baron = traitor.baron_life;
                own.truce = traitor.truce_rounds;
            }
            Some(SpecialGameType::HiddenTeams(teams)) => {
                own.sizes.clone_from(&teams.sizes);
                own.depth = teams.top_cards;
            }
            Some(SpecialGameType::Emperor(emperor)) => own.range = emperor.range,
            Some(SpecialGameType::Archenemy(archenemy)) => {
                own.boss = usize::from(archenemy.boss);
                own.boss_life = archenemy.boss_life;
            }
            Some(SpecialGameType::Star) | None => {}
        }
        own
    }
}

impl Own {
    /// What it is called.
    #[must_use]
    pub const fn name(self) -> Phrase {
        match self {
            Self::BaronLife => Phrase::BaronLife,
            Self::Truce => Phrase::TruceSetting,
            Self::Sizes => Phrase::KindTeams,
            Self::Depth => Phrase::TeamCardDepth,
            Self::Range => Phrase::EmperorRange,
            Self::Boss => Phrase::ArchenemySeat,
            Self::BossLife => Phrase::ArchenemyLife,
        }
    }

    /// The words before what answers it and those after.
    #[must_use]
    pub fn words(self, lang: Lang) -> (String, String) {
        const HERE: &str = "\u{fffc}";
        let words = match self {
            Self::Depth => self.name().fill(lang, &[HERE]),
            _ => self.name().text(lang).to_owned(),
        };
        let (before, after) = words.split_once(HERE).unwrap_or((&words, ""));
        (before.trim().to_owned(), after.trim().to_owned())
    }
}

impl TableDraft {
    /// The type as a room names it, for one that has a name of its own there.
    pub(super) fn special(&self) -> Option<SpecialGameType> {
        let own = &self.own;
        match self.kind.game(self.players)? {
            GameType::Duel | GameType::FreeForAll | GameType::Teams | GameType::TwoHeadedGiant => {
                None
            }
            GameType::Star => Some(SpecialGameType::Star),
            // The life of the page is each ally's.
            GameType::Archenemy => Some(SpecialGameType::Archenemy(ArchenemySettings {
                boss: u8::try_from(own.boss).unwrap_or(0),
                boss_life: Some(self.boss_life()),
                ally_life: Some(self.life.clamp(1, 999)),
            })),
            GameType::Traitor => Some(SpecialGameType::Traitor(TraitorSettings {
                starting_life: Some(self.life.clamp(1, 999)),
                baron_life: Some(self.baron_life()),
                truce_rounds: own.truce,
            })),
            GameType::Emperor => Some(SpecialGameType::Emperor(EmperorSettings {
                range: own.range,
            })),
            GameType::HiddenTeams => Some(SpecialGameType::HiddenTeams(HiddenTeamsSettings {
                sizes: own.sizes.clone(),
                top_cards: own.depth,
            })),
        }
    }

    /// The Baron's starting life: twice everybody else's until it is set.
    #[must_use]
    pub fn baron_life(&self) -> i32 {
        self.own.baron.unwrap_or(self.life * 2).clamp(1, 999)
    }

    /// The archenemy's starting life: twice each ally's until it is set.
    #[must_use]
    pub fn boss_life(&self) -> i32 {
        self.own.boss_life.unwrap_or(self.life * 2).clamp(1, 999)
    }

    /// What whoever wears the crown starts with, where that is not what
    /// everybody else does.
    #[must_use]
    pub fn crown_life(&self) -> Option<i32> {
        match self.kind {
            Kind::Traitor => Some(self.baron_life()),
            Kind::Archenemy => Some(self.boss_life()),
            _ => None,
        }
    }

    /// The chairs that wear a crown where the type says or the host chose who
    /// does.
    #[must_use]
    pub fn crowned(&self) -> Vec<usize> {
        if self.kind == Kind::Archenemy {
            vec![self.own.boss]
        } else {
            self.kind.row().crowned.to_vec()
        }
    }

    /// Whether its spells reach only so many seats (CR 801). Such a table
    /// plays no plane, and a loop ends it in a draw.
    fn near_only(&self) -> bool {
        self.kind == Kind::Emperor && self.own.range == EmperorRange::Official
    }

    /// Whether `mode` can be switched on beside its type and what that asks.
    #[must_use]
    pub fn takes(&self, mode: TableMode) -> bool {
        self.kind.takes(mode) && !(mode == TableMode::Planechase && self.near_only())
    }

    /// Why `mode` cannot be switched on, where it cannot.
    #[must_use]
    pub fn refused(&self, lang: Lang, mode: TableMode) -> Option<String> {
        if self.takes(mode) {
            None
        } else if self.kind.takes(mode) {
            let wide = said_of(lang, Own::Range, Phrase::EmperorWide.text(lang));
            Some(Phrase::ModeOnlyWith.fill(lang, &[&wide]))
        } else {
            let kind = self.kind.row().name.text(lang);
            Some(Phrase::ModeNotWith.fill(lang, &[kind]))
        }
    }

    /// How it ends a loop: as the host said, where he has the choice.
    #[must_use]
    pub fn loops(&self) -> LoopPolicy {
        if self.near_only() {
            LoopPolicy::CompRulesDraw
        } else {
            self.loop_policy
        }
    }

    /// Why the host has no choice there, where he has none.
    #[must_use]
    pub fn loops_forced(&self, lang: Lang) -> Option<String> {
        self.near_only().then(|| {
            let near = self.own_said(lang, Own::Range);
            Phrase::ModeNotWith.fill(lang, &[&near])
        })
    }

    /// What its type alone asks, in the page's order.
    #[must_use]
    pub fn asks(&self) -> &'static [Own] {
        self.kind.row().own
    }

    /// One of those questions with its answer of now.
    #[must_use]
    pub fn asked(&self, lang: Lang, own: Own) -> Asked {
        let own_is = &self.own;
        match own {
            Own::BaronLife => Asked::Number(self.baron_life().to_string(), "999"),
            Own::BossLife => Asked::Number(self.boss_life().to_string(), "999"),
            Own::Truce => Asked::Number(own_is.truce.to_string(), "10"),
            Own::Depth => Asked::Number(own_is.depth.to_string(), "40"),
            Own::Sizes => {
                let widest = cuts(self.players)
                    .iter()
                    .filter(|sizes| !sizes.contains(&1))
                    .map(|sizes| sum(sizes))
                    .max_by_key(String::len);
                Asked::Turned(sum(&own_is.sizes), widest.unwrap_or_default())
            }
            Own::Range => Asked::OneOf(
                RANGES
                    .iter()
                    .map(|(range, name)| (name.text(lang).to_owned(), *range == own_is.range))
                    .collect(),
            ),
            Own::Boss => Asked::OneOf(
                (0..self.players)
                    .map(|at| {
                        let name = if at == self.you {
                            Phrase::SeatYou.text(lang).to_owned()
                        } else {
                            (at + 1).to_string()
                        };
                        (name, at == own_is.boss)
                    })
                    .collect(),
            ),
        }
    }

    /// One more or one less of a number, or the next or the last of many.
    pub fn turn(&mut self, own: Own, on: bool) {
        let by = |value: u16, least: u16, most: u16| {
            if on {
                value.saturating_add(1).min(most)
            } else {
                value.saturating_sub(1).max(least)
            }
        };
        let life = |life: i32| Some((life + if on { 5 } else { -5 }).clamp(5, 995));
        match own {
            Own::BaronLife => self.own.baron = life(self.baron_life()),
            Own::BossLife => self.own.boss_life = life(self.boss_life()),
            Own::Truce => self.own.truce = by(self.own.truce, 0, TRUCES),
            Own::Depth => self.own.depth = by(self.own.depth, 2, DEEPEST.max(self.own.depth)),
            Own::Sizes => {
                let cuts = cuts(self.players);
                let at = cuts.iter().position(|sizes| *sizes == self.own.sizes);
                let next = at.map_or(0, |at| turned(at, cuts.len(), on));
                if let Some(sizes) = cuts.into_iter().nth(next) {
                    self.own.sizes = sizes;
                }
            }
            Own::Range => {
                let at = RANGES
                    .iter()
                    .position(|(range, _)| *range == self.own.range);
                self.answer(own, turned(at.unwrap_or(0), RANGES.len(), on));
            }
            Own::Boss => self.answer(own, turned(self.own.boss, self.players, on)),
        }
    }

    /// The answer at `at` of a question that shows its few answers.
    pub fn answer(&mut self, own: Own, at: usize) {
        match own {
            Own::Range => {
                if let Some((range, _)) = RANGES.get(at) {
                    self.own.range = *range;
                }
            }
            Own::Boss => {
                if at < self.players {
                    self.own.boss = at;
                }
            }
            Own::BaronLife | Own::Truce | Own::Sizes | Own::Depth | Own::BossLife => {}
        }
    }

    /// One sentence about the answers, for a type whose questions need one.
    #[must_use]
    pub fn own_help(&self, lang: Lang) -> Option<String> {
        match self.kind {
            Kind::Emperor => {
                let help = match self.own.range {
                    EmperorRange::Wide => Phrase::EmperorWideHelp,
                    EmperorRange::Official => Phrase::EmperorOfficialHelp,
                };
                Some(help.text(lang).to_owned())
            }
            _ => None,
        }
    }

    /// An answer in a line of other things: "3 + 3", "Range: Official".
    #[must_use]
    pub fn own_said(&self, lang: Lang, own: Own) -> String {
        let named = |said: &str| said_of(lang, own, said);
        match self.asked(lang, own) {
            Asked::Number(said, _) => named(&said),
            Asked::Turned(said, _) => said,
            Asked::OneOf(all) => {
                let now = all.iter().find(|(_, holds)| *holds);
                named(now.map_or("", |(name, _)| name))
            }
        }
    }

    /// Its answers in words: all of them for whoever sits at the table, and
    /// for a list what is not as a new table has it, how the teams are cut
    /// among it.
    #[must_use]
    pub fn own_words(&self, lang: Lang, all: bool) -> Vec<String> {
        let usual = Settings::default();
        self.asks()
            .iter()
            .filter(|own| match own {
                _ if all => **own != Own::Boss,
                Own::BaronLife => self.own.baron.is_some(),
                Own::Truce => self.own.truce != usual.truce,
                Own::Sizes => true,
                Own::Depth => self.own.depth != usual.depth,
                Own::Range => self.own.range != usual.range,
                // Its chair wears the crown, and says so.
                Own::Boss => false,
                Own::BossLife => self.own.boss_life.is_some(),
            })
            .map(|own| self.own_said(lang, *own))
            .collect()
    }

    /// Cuts the hidden teams anew where they are not as many as the chairs,
    /// and keeps the archenemy at the table.
    pub(super) fn keep_own(&mut self) {
        self.own.boss = self.own.boss.min(self.players.saturating_sub(1));
        if self.kind != Kind::Hidden {
            return;
        }
        let settings = HiddenTeamsSettings {
            sizes: self.own.sizes.clone(),
            top_cards: self.own.depth,
        };
        if !settings.valid_for(self.players)
            && let Some(first) = cuts(self.players).into_iter().next()
        {
            self.own.sizes = first;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby::play::against;

    #[test]
    fn hidden_teams_are_cut_in_every_way_and_follow_the_chairs() {
        for (chairs, ways) in (2..=8).zip([1, 2, 4, 6, 10, 14, 21]) {
            let cuts = cuts(chairs);
            assert_eq!(cuts.len(), ways);
            for sizes in cuts {
                let settings = HiddenTeamsSettings {
                    sizes,
                    top_cards: 10,
                };
                assert!(settings.valid_for(chairs), "{settings:?}");
            }
        }
        let mut draft = TableDraft::of(Kind::Hidden);
        draft.seat(6);
        assert_eq!(draft.own.sizes, [3, 3]);
        draft.turn(Own::Sizes, true);
        assert_eq!(draft.own_said(Lang::En, Own::Sizes), "2 + 2 + 2");
        draft.turn(Own::Sizes, false);
        draft.turn(Own::Sizes, false);
        assert_eq!(draft.own.sizes, [1; 6], "round to the last");
        draft.seat(3);
        assert_eq!(draft.own.sizes, [2, 1]);
        draft.seat(4);
        assert_eq!(draft.own.sizes, [2, 2]);
        draft.turn(Own::Depth, false);
        assert_eq!(
            draft.own_words(Lang::De, false),
            ["2 + 2", "Teamkarte in den obersten 9 Karten"]
        );
    }

    /// Whoever is alone wears the crown on whatever chair the host gives them.
    #[test]
    fn the_archenemy_sits_where_the_host_says_and_stays_at_the_table() {
        let mut draft = TableDraft::of(Kind::Archenemy);
        assert_eq!((draft.players, draft.crowned()), (4, vec![0]));
        assert_eq!(draft.sides(), [2, 1, 1, 1]);
        draft.answer(Own::Boss, 3);
        assert_eq!(
            (draft.sides(), draft.crowned()),
            (vec![1, 1, 1, 2], vec![3])
        );
        draft.answer(Own::Boss, 4);
        assert_eq!(draft.own.boss, 3, "no such chair");
        draft.you = 1;
        let Asked::OneOf(chairs) = draft.asked(Lang::En, Own::Boss) else {
            panic!("the chairs");
        };
        let said: Vec<&str> = chairs.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(said, ["1", "You", "3", "4"]);
        draft.seat(3);
        assert_eq!(draft.crowned(), [2]);
        assert_eq!(draft.setup().validate_for_host(3), Ok(()));
    }

    /// Each answer goes to the room, comes back from it as it was sent, and is
    /// one core takes.
    #[test]
    fn every_type_s_own_answers_go_to_the_room_and_come_back() {
        for kind in Kind::ALL {
            let mut draft = TableDraft::of(kind);
            if draft.asks().is_empty() {
                continue;
            }
            for turns in 0..3 {
                let setup = draft.setup();
                // Only an Emperor table has its teams on its chairs.
                let teams = kind == Kind::Emperor;
                let core = GameType::validate_room(&setup, draft.players, teams);
                assert_eq!(core, Ok(draft.kind.game(draft.players).unwrap()));
                let sides = usize::from(teams) * 2;
                let back = TableDraft::of_room(&setup, draft.players, sides, draft.rules.clone());
                assert_eq!(back.own, draft.own, "{kind:?} {turns}");
                assert_eq!(back.kind, kind);
                for own in draft.asks() {
                    draft.turn(*own, true);
                }
            }
        }
    }

    /// The official range plays no plane and ends a loop in a draw, and both
    /// come back with the wide one.
    #[test]
    fn the_official_range_takes_what_it_cannot_play_out_of_the_way() {
        let mut draft = TableDraft::of(Kind::Emperor);
        draft.modes.switch(TableMode::Planechase, true);
        draft.modes.switch(TableMode::SameDeck, true);
        assert!(draft.setup().modes.planechase.is_some());
        draft.answer(Own::Range, 1);
        assert!(!draft.adds(TableMode::Planechase) && draft.adds(TableMode::SameDeck));
        let why = draft.refused(Lang::En, TableMode::Planechase);
        assert_eq!(why.as_deref(), Some("Only with Range: Wide."));
        assert_eq!(draft.loops(), LoopPolicy::CompRulesDraw);
        let setup = draft.setup();
        assert!(
            matches!(&setup.game_type, Some(special @ SpecialGameType::Emperor(_)) if special.limits_range())
        );
        assert_eq!(
            GameType::validate_room(&setup, 6, true),
            Ok(GameType::Emperor)
        );
        draft.answer(Own::Range, 0);
        assert!(draft.setup().modes.planechase.is_some());
        assert_eq!(draft.loops(), LoopPolicy::Off);
    }

    #[test]
    fn a_question_is_named_with_its_answer() {
        let mut draft = TableDraft::of(Kind::Traitor);
        assert!(draft.own_words(Lang::En, false).is_empty());
        draft.turn(Own::BaronLife, true);
        assert_eq!(draft.own.baron, Some(85));
        assert_eq!(draft.own_words(Lang::De, false), ["Leben des Barons: 85"]);
        assert_eq!(draft.own_words(Lang::De, true).len(), draft.asks().len());
        // Twice what each ally has, whatever the decks and the page say.
        let mut draft = TableDraft::with_decks("commander");
        draft.play(Kind::Archenemy);
        assert_eq!((draft.life, draft.boss_life()), (40, 80));
        draft.life = 25;
        assert_eq!(draft.own_words(Lang::En, true), ["Archenemy’s life: 50"]);
        assert!(draft.own_help(Lang::De).is_none());
        let named = Own::Range.words(Lang::De);
        assert_eq!(named, ("Reichweite".to_owned(), String::new()));
        for lang in Lang::ALL {
            let (before, after) = Own::Depth.words(lang);
            assert!(
                !before.is_empty() && !format!("{before}{after}").contains('$'),
                "{lang:?}"
            );
        }
        let (before, after) = Own::Depth.words(Lang::De);
        assert_eq!(
            (before.as_str(), after.as_str()),
            ("Teamkarte in den obersten", "Karten")
        );
        assert_eq!(against(Lang::En, &[1, 1, 2, 2]), "2 against 2");
    }
}
