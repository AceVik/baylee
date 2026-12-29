//! The authenticated participant's presentation of ranked or Adventure seats. The
//! original `GameStatic` stays untouched for gameplay, diagnostics and records.
//!
//! Central says two things of a ranked game's seats that the host does not:
//! whose published handle each is, and which is an AI player and what kind
//! (`Roster`). Both are drawn from here only, and never written into the
//! roster the game itself reads.
use crate::Duel;
use baylee_client_core::aiplayers::{self, AiBadge, AiKind};
use baylee_client_core::i18n::Lang;
use baylee_core::ids::PlayerId;
use baylee_view::GameStatic;
use bevy::prelude::*;

type Handles = [Option<String>; 2];
/// Central's AI badges for the two seats, in seat order.
pub type Badges = [Option<AiBadge>; 2];

/// What Central says of one ranked game's two seats.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Roster {
    /// The game it is about.
    pub game: String,
    /// Each seat's published handle.
    pub handles: Handles,
    /// Each seat's AI badge, where it is an AI.
    pub ai: Badges,
}

/// The roster of the game's participants and the names drawn from it, with a revision that counts its changes.
#[derive(Default)]
pub struct Names {
    source: Option<Roster>,
    /// Opposing character or localized NPCs for one Adventure game.
    opponent: Option<(String, Vec<String>)>,
    display: Option<GameStatic>,
    /// The roster for sentences ([`Duel::told_statics`]), and what it was
    /// written for: the language, and the AI accounts named in it.
    told: Option<GameStatic>,
    told_for: Option<(Lang, Vec<PlayerId>)>,
    revision: u64,
}

impl Names {
    /// Only host static messages and a new Central answer refresh this snapshot.
    /// All UI frames borrow it. Reports and replays continue to read the raw one.
    pub(super) fn refresh(&mut self, raw: &GameStatic) {
        self.told_for = None;
        if let Some((_, labels)) = self
            .opponent
            .as_ref()
            .filter(|(game, _)| *game == raw.game_id)
        {
            if let Some(shown) = adventure_roster(raw, labels) {
                self.display = Some(shown);
            } else {
                self.forget_display();
            }
            return;
        }
        let Some(roster) = self.source.as_ref().filter(|r| r.game == raw.game_id) else {
            self.forget_display();
            return;
        };
        if raw.seats.len() != 2
            || ![0, 1]
                .iter()
                .all(|n| raw.seats.iter().any(|s| s.player.get() == *n))
        {
            self.forget_display();
            return;
        }
        let mut shown = raw.clone();
        // An AI player is a full player with its own handle, named as a
        // person is; its badge's mark stands beside the name, never in it.
        for s in &mut shown.seats {
            if let Some(handle) = &roster.handles[usize::from(s.player.get())] {
                s.display_name.clone_from(handle);
            }
        }
        self.display = Some(shown);
    }

    /// Whoever looks sees the names from now on, or no more.
    pub(super) fn look_again(&mut self) {
        self.told_for = None;
        self.revision = self.revision.wrapping_add(1);
    }

    fn forget_display(&mut self) {
        if self.display.take().is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
}

fn adventure_roster(raw: &GameStatic, labels: &[String]) -> Option<GameStatic> {
    let side = raw
        .seats
        .iter()
        .find(|seat| seat.player == raw.your_seat)?
        .team?;
    let mut shown = raw.clone();
    let mut opponents: Vec<_> = shown
        .seats
        .iter_mut()
        .filter(|seat| seat.team.is_some_and(|team| team != side))
        .collect();
    // Both sides can receive a practice ticket. At larger tables every
    // opposing seat is an NPC, and the number of seats can differ by side.
    if opponents.is_empty()
        || opponents.len() != labels.len()
        || (raw.seats.len() != 2 && opponents.iter().any(|seat| !seat.is_ai))
    {
        return None;
    }
    opponents.sort_unstable_by_key(|seat| seat.player);
    for (seat, label) in opponents.into_iter().zip(labels) {
        seat.display_name.clone_from(label);
    }
    Some(shown)
}

/// What the table shows of an AI in a seat: the kind its figure is drawn by,
/// and what Central says of it, at the reader's own ranked table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AiSign<'a> {
    /// The kind.
    pub kind: AiKind,
    /// Central's badge.
    pub badge: Option<&'a AiBadge>,
}

impl AiSign<'_> {
    /// `words` of the seat `called`, and what is known of its AI: the badge,
    /// or for an account without one the word for an AI at its name.
    pub(crate) fn hint(self, called: &str, lang: Lang, words: impl Fn(&str) -> String) -> String {
        let name = aiplayers::display_name(called);
        match self.badge {
            Some(badge) => format!("{}\n{}", words(name), aiplayers::spoken(badge, lang)),
            None if name != called => words(&aiplayers::named(called, lang)),
            None => words(called),
        }
    }
}

impl Duel {
    /// Bind the realm's translated names to the game on the accepted ticket.
    /// Each host refresh rebuilds the projection, leaving the raw roster intact.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn adventure_opponents(&mut self, game: String, labels: Vec<String>) {
        let names = &mut self.participant_names;
        names.opponent = Some((game, labels));
        names.revision = names.revision.wrapping_add(1);
        if let Some(raw) = &self.statics {
            names.refresh(raw);
        }
    }

    /// Whether who sits here is told as Central says it: to the players, and to
    /// an administrator who follows the game.
    fn told_who_sits(&self) -> bool {
        self.replay.is_none() && (!self.watching || self.sees_as_administrator())
    }

    /// Game state used solely for local presentation. An unbound or watching
    /// session sees the original host roster, including on replay.
    pub fn display_statics(&self) -> Option<&GameStatic> {
        let raw = self.statics.as_ref()?;
        if self.told_who_sits()
            && let Some(shown) = self
                .participant_names
                .display
                .as_ref()
                .filter(|s| s.game_id == raw.game_id)
        {
            return Some(shown);
        }
        Some(raw)
    }

    /// The AI badge Central gave `player`'s seat in this ranked game, for
    /// the reader's own table; none for a person, a watcher or a replay.
    pub fn ai_badge(&self, player: PlayerId) -> Option<&AiBadge> {
        let raw = self.statics.as_ref()?;
        if !self.told_who_sits() {
            return None;
        }
        self.participant_names.display.as_ref()?;
        let roster = self
            .participant_names
            .source
            .as_ref()
            .filter(|r| r.game == raw.game_id)?;
        roster.ai.get(usize::from(player.get()))?.as_ref()
    }

    /// What kind of AI plays `player`'s seat, for the figure drawn instead of
    /// a person's portrait: at the reader's own ranked table Central's badge,
    /// in a replay what the gateway recorded of the seat, and in any game the
    /// host's flag for a chair no person sits in. A name never decides it for
    /// an account; the host's own label of a delegated chair does say which
    /// of the two kinds of chair it is.
    pub fn ai_mark(&self, player: PlayerId) -> Option<AiKind> {
        if let Some(badge) = self.ai_badge(player) {
            return Some(badge.kind);
        }
        if self.is_ai_account(player) {
            return Some(AiKind::Model);
        }
        let mut seats = self.statics.as_ref()?.seats.iter();
        let seat = seats.find(|seat| seat.player == player)?;
        if crate::hud::glyph::model_seat(&seat.display_name) {
            Some(AiKind::Model)
        } else {
            seat.is_ai.then_some(AiKind::House)
        }
    }

    /// [`Self::ai_mark`] with Central's badge.
    pub fn ai_sign(&self, player: PlayerId) -> Option<AiSign<'_>> {
        let badge = self.ai_badge(player);
        let kind = self.ai_mark(player)?;
        Some(AiSign { kind, badge })
    }

    /// The sign of whoever plays the seat, for a list of players.
    pub fn figure(&self, player: PlayerId) -> char {
        self.ai_mark(player)
            .map_or(crate::hud::glyph::PERSON, crate::aibadge::glyph)
    }

    /// Whether an AI's own account holds the seat, which then has a name like
    /// a person's.
    pub fn is_ai_account(&self, player: PlayerId) -> bool {
        match &self.replay {
            Some(replay) => replay.origin.ai_seats.contains(&player),
            None => self.ai_badge(player).is_some(),
        }
    }

    /// The seats [`Self::is_ai_account`] says yes to, for the game's replay.
    pub fn ai_accounts(&self) -> Vec<u8> {
        let seats = self.statics.iter().flat_map(|game| &game.seats);
        seats
            .filter(|seat| self.is_ai_account(seat.player))
            .map(|seat| seat.player.get())
            .collect()
    }

    /// The shown roster for sentences and lists, where no figure stands
    /// beside a name: an AI account is called "Name (AI)" there.
    pub fn told_statics(&self) -> Option<&GameStatic> {
        let shown = self.display_statics()?;
        let told = self.participant_names.told.as_ref();
        Some(
            told.filter(|told| told.game_id == shown.game_id)
                .unwrap_or(shown),
        )
    }

    /// Writes [`Self::told_statics`] where it is not of this roster, language
    /// or these AI accounts; answers whether it had to.
    fn tell_names(&mut self, lang: Lang) -> bool {
        let Some(shown) = self.display_statics() else {
            return false;
        };
        // A bridge's chair in a replay is called what it is and has no tag.
        let named = |name: &str| aiplayers::display_name(name) != name;
        let accounts: Vec<_> = shown
            .seats
            .iter()
            .filter(|seat| named(&seat.display_name) && self.is_ai_account(seat.player))
            .map(|seat| seat.player)
            .collect();
        let want = (lang, accounts);
        if self.participant_names.told_for.as_ref() == Some(&want) {
            return false;
        }
        let told = (!want.1.is_empty()).then(|| {
            let mut told = shown.clone();
            for seat in &mut told.seats {
                if want.1.contains(&seat.player) {
                    seat.display_name = aiplayers::named(&seat.display_name, lang);
                }
            }
            told
        });
        let names = &mut self.participant_names;
        let changed = told.is_some() || names.told.is_some();
        names.told = told;
        names.told_for = Some(want);
        if changed {
            names.revision = names.revision.wrapping_add(1);
        }
        changed
    }

    /// How often the roster has changed.
    pub fn roster_revision(&self) -> u64 {
        self.participant_names.revision
    }

    /// The handles of the ranked game's participants, where the roster is for this game and is told to whoever looks.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn central_ranked_handles(&self) -> impl Iterator<Item = &str> {
        self.participant_names
            .source
            .as_ref()
            .filter(|roster| {
                self.told_who_sits()
                    && self
                        .statics
                        .as_ref()
                        .is_some_and(|raw| raw.game_id == roster.game)
            })
            .into_iter()
            .flat_map(|roster| roster.handles.iter().filter_map(Option::as_deref))
    }

    /// Takes the game's roster, or none, and rebuilds the displayed names if it changed.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn participant_labels(&mut self, source: Option<Roster>) {
        let names = &mut self.participant_names;
        if names.source == source {
            return;
        }
        names.source = source;
        names.display = None;
        names.told_for = None;
        names.revision = names.revision.wrapping_add(1);
        if let Some(raw) = self.statics.as_ref() {
            names.refresh(raw);
        }
    }
}

/// Keeps [`Duel::told_statics`] of the roster shown.
pub fn tell_the_names(mut duel: ResMut<Duel>, settings: Res<crate::settings::ClientSettings>) {
    let lang = Lang::of(&settings.lang);
    if duel.bypass_change_detection().tell_names(lang) {
        duel.set_changed();
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use baylee_core::ids::PlayerId;
    use baylee_view::SeatIdentity;

    fn roster(game: &str) -> GameStatic {
        GameStatic {
            view_version: baylee_view::VIEW_VERSION,
            game_id: game.into(),
            your_seat: PlayerId::new(1),
            seats: [1u8, 0]
                .map(|n| SeatIdentity {
                    player: PlayerId::new(n),
                    display_name: format!("Seat {n}"),
                    is_ai: false,
                    away: false,
                    team: None,
                    guest: false,
                })
                .into(),
            prints: Vec::new(),
            decision_secs: None,
            reconnect_secs: None,
            table_seed: 0,
        }
    }

    fn named(game: &str) -> Roster {
        Roster {
            game: game.into(),
            handles: [Some("Laurel#1234".into()), None],
            ai: [None, None],
        }
    }

    #[test]
    fn a_private_adventure_duel_labels_only_the_opposing_character_on_either_side() {
        for you in 0..=1 {
            let mut raw = roster("practice");
            raw.your_seat = PlayerId::new(you);
            for seat in &mut raw.seats {
                seat.team = Some(seat.player.get());
            }
            let mut duel = Duel {
                statics: Some(raw),
                ..Duel::default()
            };
            duel.adventure_opponents("practice".into(), vec!["Rae".into()]);
            let shown = duel.display_statics().unwrap();
            let rival = PlayerId::new(1 - you);
            assert_eq!(shown.seat_name(rival), "Rae");
            assert_eq!(shown.seat_name(shown.your_seat), format!("Seat {you}"));
            assert!(shown.seats.iter().all(|seat| !seat.is_ai));
            assert_ne!(duel.statics.as_ref().unwrap().seat_name(rival), "Rae");
            duel.watching = true;
            assert_ne!(duel.display_statics().unwrap().seat_name(rival), "Rae");
        }
    }

    #[test]
    fn an_asymmetric_encounter_names_each_opponent_in_seat_order() {
        let mut raw = roster("one");
        raw.seats = [4, 2, 0, 3, 1]
            .map(|n| SeatIdentity {
                player: PlayerId::new(n),
                display_name: format!("Seat {n}"),
                is_ai: n >= 3,
                away: n == 1,
                team: Some(u8::from(n >= 3)),
                guest: false,
            })
            .into();
        let mut duel = Duel {
            statics: Some(raw),
            ..Duel::default()
        };
        duel.adventure_opponents(
            "one".into(),
            vec!["Glockenhüter".into(), "Glaswächterin".into()],
        );
        let seat = |duel: &Duel, n| {
            duel.display_statics()
                .unwrap()
                .seat_name(PlayerId::new(n))
                .to_owned()
        };
        assert_eq!(seat(&duel, 0), "Seat 0");
        assert_eq!(seat(&duel, 1), "Seat 1");
        assert_eq!(seat(&duel, 2), "Seat 2");
        assert_eq!(seat(&duel, 3), "Glockenhüter");
        assert_eq!(seat(&duel, 4), "Glaswächterin");
        assert_eq!(
            duel.statics.as_ref().unwrap().seat_name(PlayerId::new(3)),
            "Seat 3"
        );
        duel.watching = true;
        assert_eq!(seat(&duel, 3), "Seat 3");
        duel.watching = false;
        duel.statics.as_mut().unwrap().game_id = "two".into();
        assert_eq!(seat(&duel, 4), "Seat 4");
    }

    /// An administrator who follows a ranked game reads the names its players do,
    /// whether or not the gateway shows them the hidden cards, and none at the
    /// table as a spectator sees it. A plain spectator reads none at all.
    #[test]
    fn a_followed_table_is_named_until_it_is_looked_at_as_a_spectator() {
        use crate::hud::administrator::tests::{told, watched};
        use baylee_client_core::administrator::{Told, Withheld};
        let shown = |duel: &Duel| {
            let name = duel.display_statics().unwrap().seat_name(PlayerId::new(0));
            (name.to_owned(), duel.central_ranked_handles().count())
        };
        let mut duel = watched(2);
        let game = duel.statics.as_ref().unwrap().game_id.clone();
        let plain = shown(&duel).0;
        assert_ne!(plain, "Laurel#1234");
        duel.participant_labels(Some(named(&game)));
        assert_eq!(shown(&duel), (plain.clone(), 0));

        duel.hear_hidden(Told::Unavailable(Withheld::SwitchedOff), 0.0);
        assert_eq!(shown(&duel), ("Laurel#1234".to_owned(), 1));

        duel.hear_hidden(told(2, 3, 3), 0.0);
        assert_eq!(shown(&duel), ("Laurel#1234".to_owned(), 1));
        let before = duel.participant_names.revision;
        assert!(duel.see_as_a_spectator());
        assert_eq!(shown(&duel), (plain, 0));
        assert_ne!(duel.participant_names.revision, before);
        assert!(duel.see_as_a_spectator());
        assert_eq!(shown(&duel), ("Laurel#1234".to_owned(), 1));
    }

    #[test]
    fn ranked_participant_names_stay_off_the_wire_and_follow_the_authenticated_game() {
        let game = uuid::Uuid::now_v7().to_string();
        let player = PlayerId::new(0);
        let mut duel = Duel {
            statics: Some(roster(&game)),
            ..Duel::default()
        };
        duel.participant_labels(Some(named(&game)));
        assert_eq!(
            duel.display_statics().unwrap().seat_name(player),
            "Laurel#1234"
        );
        assert_eq!(
            duel.display_statics().unwrap().seat_name(PlayerId::new(1)),
            "Seat 1"
        );
        let raw = duel.statics.as_ref().unwrap();
        assert_eq!(raw.seat_name(player), "Seat 0");
        assert!(!serde_json::to_string(raw).unwrap().contains("Laurel"));
        assert_eq!(
            duel.central_ranked_handles().collect::<Vec<_>>(),
            ["Laurel#1234"]
        );
        // A reconnect can resend GameStatic with refreshed card/away information.
        let mut refreshed = roster(&game);
        refreshed.seats[1].away = true;
        duel.participant_names.refresh(&refreshed);
        duel.statics = Some(refreshed);
        let shown = duel.display_statics().unwrap();
        assert!(shown.seats[1].away);
        assert_eq!(shown.seat_name(player), "Laurel#1234");
        duel.watching = true;
        assert_eq!(duel.display_statics().unwrap().seat_name(player), "Seat 0");
        assert_eq!(duel.central_ranked_handles().count(), 0);
        duel.watching = false;
        duel.statics = Some(roster(&uuid::Uuid::now_v7().to_string()));
        assert_eq!(duel.display_statics().unwrap().seat_name(player), "Seat 0");
        duel.participant_labels(None);
        duel.statics = Some(roster(&game));
        assert_eq!(duel.display_statics().unwrap().seat_name(player), "Seat 0");
        duel.participant_labels(Some(named(&game)));
        duel.rewind();
        assert_eq!(duel.display_statics().unwrap().seat_name(player), "Seat 0");
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod badge_tests {
    use super::*;
    use baylee_client_core::aiplayers::AiKind;
    use baylee_view::SeatIdentity;

    fn statics(game: &str) -> GameStatic {
        GameStatic {
            view_version: baylee_view::VIEW_VERSION,
            game_id: game.into(),
            your_seat: PlayerId::new(0),
            seats: [0u8, 1]
                .map(|n| SeatIdentity {
                    player: PlayerId::new(n),
                    display_name: format!("Seat {n}"),
                    is_ai: false,
                    away: false,
                    team: None,
                    guest: false,
                })
                .into(),
            prints: Vec::new(),
            decision_secs: None,
            reconnect_secs: None,
            table_seed: 0,
        }
    }

    fn house() -> AiBadge {
        AiBadge {
            kind: AiKind::House,
            label: "Haus-KI · Expert".into(),
        }
    }

    #[test]
    fn an_ai_seat_wears_its_badge_only_at_its_own_game_and_never_on_the_wire() {
        let game = uuid::Uuid::now_v7().to_string();
        let mut duel = Duel {
            statics: Some(statics(&game)),
            ..Duel::default()
        };
        let before = duel.roster_revision();
        duel.participant_labels(Some(Roster {
            game: game.clone(),
            handles: [None, Some("KI-Haus-Expert#0002".into())],
            ai: [None, Some(house())],
        }));
        assert_ne!(duel.roster_revision(), before, "the bars redraw for it");
        assert_eq!(duel.ai_badge(PlayerId::new(1)), Some(&house()));
        assert_eq!(duel.ai_badge(PlayerId::new(0)), None);
        // The AI is named by its own handle, as a person is; the badge
        // stands beside it.
        assert_eq!(
            duel.display_statics().unwrap().seat_name(PlayerId::new(1)),
            "KI-Haus-Expert#0002"
        );
        // The roster the game reads is untouched: the seat stays a remote
        // seat, and no badge is written into what a report or record keeps.
        let raw = duel.statics.as_ref().unwrap();
        assert!(!raw.seats.iter().any(|s| s.is_ai));
        assert!(!serde_json::to_string(raw).unwrap().contains("Haus-KI"));
        // The same answer again changes nothing.
        let settled = duel.roster_revision();
        duel.participant_labels(Some(Roster {
            game: game.clone(),
            handles: [None, Some("KI-Haus-Expert#0002".into())],
            ai: [None, Some(house())],
        }));
        assert_eq!(duel.roster_revision(), settled);
        duel.watching = true;
        assert_eq!(duel.ai_badge(PlayerId::new(1)), None);
        duel.watching = false;
        duel.statics = Some(statics(&uuid::Uuid::now_v7().to_string()));
        assert_eq!(duel.ai_badge(PlayerId::new(1)), None, "another game");
    }

    const AI: PlayerId = PlayerId::new(1);
    const PERSON: PlayerId = PlayerId::new(0);

    /// An AI's account is drawn as one and called one in a sentence, with a
    /// name like anybody's: only what Central said of the seat tells.
    #[test]
    fn an_ai_account_has_its_figure_and_the_word_in_sentences() {
        let game = uuid::Uuid::now_v7().to_string();
        let mut duel = Duel {
            statics: Some(statics(&game)),
            ..Duel::default()
        };
        assert!(!duel.tell_names(Lang::En), "nobody to mark");
        assert_eq!(duel.figure(AI), crate::hud::glyph::PERSON);
        duel.participant_labels(Some(Roster {
            game,
            handles: [None, Some("Nova#0a02".into())],
            ai: [
                None,
                Some(AiBadge {
                    kind: AiKind::Model,
                    label: String::new(),
                }),
            ],
        }));
        assert_eq!(duel.figure(AI), crate::hud::glyph::AI_MODEL);
        assert_eq!(duel.figure(PERSON), crate::hud::glyph::PERSON);
        assert_eq!(duel.ai_accounts(), [1]);
        let before = duel.roster_revision();
        assert!(duel.tell_names(Lang::En));
        assert_ne!(duel.roster_revision(), before, "the texts are written anew");
        let told = |duel: &Duel| duel.told_statics().unwrap().seat_name(AI).to_owned();
        assert_eq!(told(&duel), "Nova (AI)");
        assert_eq!(duel.told_statics().unwrap().seat_name(PERSON), "Seat 0");
        assert_eq!(duel.display_statics().unwrap().seat_name(AI), "Nova#0a02");
        assert!(!duel.tell_names(Lang::En), "once");
        assert!(duel.tell_names(Lang::De));
        assert_eq!(told(&duel), "Nova (KI)");
        let sign = duel.ai_sign(AI).unwrap();
        let hint = sign.hint("Nova#0a02", Lang::En, str::to_owned);
        assert_eq!(hint, "Nova\nAI player: Language model (language model)");
    }

    /// In a replay the gateway's record says which account was an AI's; the
    /// tape itself does not.
    #[test]
    fn a_replay_marks_the_ai_account_its_list_named() {
        use baylee_client_core::replay::{Perspective, Perspectives};
        let mut game = statics(&uuid::Uuid::now_v7().to_string());
        game.seats[1].display_name = "Nova#0a02".into();
        let mut replay = crate::replay::status_tests::status(
            0,
            2,
            Perspective::Seat(PERSON),
            Perspectives::LOCAL,
        );
        let mut duel = Duel {
            statics: Some(game),
            replay: Some(replay.clone()),
            ..Duel::default()
        };
        assert_eq!(duel.ai_mark(AI), None, "an older gateway says nothing");
        assert!(!duel.tell_names(Lang::En));
        replay.origin.ai_seats = vec![AI];
        duel.replay = Some(replay);
        assert_eq!(duel.ai_mark(AI), Some(AiKind::Model));
        assert_eq!(duel.ai_mark(PERSON), None);
        assert!(duel.tell_names(Lang::En));
        assert_eq!(duel.told_statics().unwrap().seat_name(AI), "Nova (AI)");
        let hint = duel.ai_sign(AI).unwrap();
        let hint = hint.hint("Nova#0a02", Lang::En, str::to_owned);
        assert_eq!(hint, "Nova (AI)");
    }

    /// A watcher has no badge of Central's; an AI's chair of a room is one by
    /// the host's flag, whatever it is called.
    #[test]
    fn a_watcher_sees_which_chairs_an_ai_plays() {
        let mut game = statics(&uuid::Uuid::now_v7().to_string());
        game.seats[0].display_name = "KI-Nova#0a02".into();
        game.seats[1].display_name = "Solid".into();
        game.seats[1].is_ai = true;
        let mut duel = Duel {
            statics: Some(game),
            watching: true,
            ..Duel::default()
        };
        assert_eq!(duel.ai_mark(AI), Some(AiKind::House));
        assert_eq!(duel.ai_mark(PERSON), None, "a name is no mark");
        duel.statics.as_mut().unwrap().seats[1].display_name = "LLM-Nova".into();
        assert_eq!(duel.ai_mark(AI), Some(AiKind::Model));
        assert!(!duel.tell_names(Lang::En), "its own label says it already");
    }
}
