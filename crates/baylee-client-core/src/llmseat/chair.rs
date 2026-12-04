//! The chair's sheet (`docs/llm-seat.md` §"A language model at your
//! table"): what a host is choosing for a chair before *Seat* makes it the
//! chair's plan, and which ready-made adapters the sheet offers to add.
//!
//! The sheet holds a draft. Nothing it changes starts or stops a bridge:
//! only *Seat* hands the draft to [`super::seating::Seating`], so a host
//! can try an adapter, a model and an effort without a bridge being started
//! again at every choice.

use super::detect::Found;
use super::seating::{ChairModel, Planned, Preset, endpoint};
use super::{CliTool, Profile, Provider, SeatSettings};

/// The deck the sheet chose for the chair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftDeck {
    /// The one the chair has: nothing chosen in the sheet.
    Kept,
    /// The account's deck at this place of the lobby's decks.
    Account(usize),
    /// The acceptance deck at this place of [`super::seating::DECKS`].
    Acceptance(usize),
}

/// What the chair's sheet holds while it is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChairDraft {
    /// The chair it is about.
    pub chair: u32,
    /// The profile, model and effort chosen; `None` while the settings
    /// file has no profile to play.
    pub model: Option<ChairModel>,
    /// The deck chosen.
    pub deck: DraftDeck,
}

impl ChairDraft {
    /// The sheet as it opens on `chair`: what the chair plays where a model
    /// is planned there already, else the file's first choice
    /// ([`first_profile`]), else nothing.
    #[must_use]
    pub fn open(chair: u32, planned: Option<&Planned>, settings: Option<&SeatSettings>) -> Self {
        let model = planned.map(|p| p.model.clone()).or_else(|| {
            settings
                .and_then(first_profile)
                .map(|(name, profile)| ChairModel::of(name, profile))
        });
        Self {
            chair,
            model,
            deck: DraftDeck::Kept,
        }
    }

    /// Fits the draft to the file as it now reads: a profile that is gone
    /// from it gives way to the file's first choice, and a draft without a
    /// profile takes the first one the file gained. Whether it changed.
    pub fn refit(&mut self, settings: Option<&SeatSettings>) -> bool {
        let still_there = self
            .model
            .as_ref()
            .is_some_and(|m| settings.is_some_and(|s| s.profiles.contains_key(&m.profile)));
        if still_there {
            return false;
        }
        let next = settings
            .and_then(first_profile)
            .map(|(name, profile)| ChairModel::of(name, profile));
        let changed = next != self.model;
        self.model = next;
        changed
    }

    /// Plays `profile` (named `name`) as the file has it.
    pub fn pick(&mut self, name: &str, profile: &Profile) {
        if self.model.as_ref().is_none_or(|m| m.profile != name) {
            self.model = Some(ChairModel::of(name, profile));
        }
    }

    /// Whether *Seat* would change what `planned` already plays: another
    /// profile, model or effort, or a deck chosen in the sheet. A chair
    /// with no plan always changes (it gains one) while the draft has a
    /// model.
    #[must_use]
    pub fn changes(&self, planned: Option<&Planned>) -> bool {
        match (&self.model, planned) {
            (None, _) => false,
            (Some(_), None) => true,
            (Some(model), Some(planned)) => *model != planned.model || self.deck != DraftDeck::Kept,
        }
    }
}

/// The profile a new chair plays: the file's default where it names one
/// the file has, else its first.
#[must_use]
pub fn first_profile(settings: &SeatSettings) -> Option<(&str, &Profile)> {
    settings
        .default
        .as_deref()
        .and_then(|name| settings.profiles.get_key_value(name))
        .or_else(|| settings.profiles.iter().next())
        .map(|(name, profile)| (name.as_str(), profile))
}

/// The CLI tool `profile` plays through, for a `cli` profile.
#[must_use]
pub fn tool_of(profile: &Profile) -> Option<CliTool> {
    (profile.provider == Provider::Cli)
        .then(|| endpoint(profile, None).tool)
        .flatten()
}

/// The ready-made adapters the sheet offers to add, in the order offered:
/// first each agent CLI `found` on this machine that no profile of the file
/// plays through yet, then each API adapter the file has no profile for
/// (the same protocol at the same address). A CLI that is not installed is
/// not offered: a profile for it could not play.
#[must_use]
pub fn addable(settings: Option<&SeatSettings>, found: &dyn Fn(CliTool) -> bool) -> Vec<Preset> {
    let has = |wanted: &dyn Fn(&Profile) -> bool| {
        settings.is_some_and(|s| s.profiles.values().any(wanted))
    };
    let mut out: Vec<Preset> = Preset::ALL
        .into_iter()
        .filter(|preset| {
            preset
                .tool()
                .is_some_and(|tool| found(tool) && !has(&|p| tool_of(p) == Some(tool)))
        })
        .collect();
    out.extend(Preset::ALL.into_iter().filter(|preset| {
        if preset.tool().is_some() {
            return false;
        }
        let made = preset.profile();
        !has(&|p| p.provider == made.provider && p.base_url == made.base_url)
    }));
    out
}

/// Adds `preset`'s profile to `settings` ([`Preset::add_to`]), naming the
/// program of a CLI that was `found` off `PATH` so the bridge runs that
/// one ([`Found::command`]); the profile's name.
pub fn add(preset: Preset, settings: &mut SeatSettings, found: Option<&Found>) -> String {
    let name = preset.add_to(settings);
    if let (Some(command), Some(profile)) = (
        found.and_then(Found::command),
        settings.profiles.get_mut(&name),
    ) && profile.provider == Provider::Cli
    {
        profile.command = Some(command);
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn settings(json: &str) -> SeatSettings {
        serde_json::from_str(json).unwrap()
    }

    fn two() -> SeatSettings {
        settings(
            r#"{"default": "sonnet",
                "profiles": {"claude-code": {"provider": "cli", "model": "claude:opus"},
                             "sonnet": {"provider": "anthropic",
                                        "model": "claude-sonnet-5-5", "effort": "high"}}}"#,
        )
    }

    /// A new chair opens on the file's default profile, as the profile has
    /// it; a file with no default on its first.
    #[test]
    fn a_new_chair_opens_on_the_files_default_profile() {
        let file = two();
        let draft = ChairDraft::open(2, None, Some(&file));
        let model = draft.model.unwrap();
        assert_eq!(model.profile, "sonnet");
        assert_eq!(model.model, "claude-sonnet-5-5");
        assert_eq!(model.effort.as_deref(), Some("high"));
        let mut no_default = file;
        no_default.default = None;
        let draft = ChairDraft::open(2, None, Some(&no_default));
        assert_eq!(draft.model.unwrap().profile, "claude-code");
    }

    /// A chair a model already plays opens on what it plays, whatever the
    /// file's default is, and Seat changes nothing until something is
    /// chosen.
    #[test]
    fn a_planned_chair_opens_on_its_plan_and_changes_nothing_untouched() {
        let file = two();
        let planned = Planned {
            model: ChairModel {
                profile: "claude-code".into(),
                model: "claude:sonnet".into(),
                effort: None,
            },
            deck: "Allytifact".into(),
            version: 3,
        };
        let mut draft = ChairDraft::open(1, Some(&planned), Some(&file));
        assert_eq!(draft.model.as_ref(), Some(&planned.model));
        assert!(!draft.changes(Some(&planned)));
        draft.deck = DraftDeck::Acceptance(1);
        assert!(draft.changes(Some(&planned)), "a deck chosen is a change");
        draft.deck = DraftDeck::Kept;
        draft.pick("sonnet", &file.profiles["sonnet"]);
        assert!(draft.changes(Some(&planned)), "another profile is one");
        // Picking the profile it already plays keeps the model chosen over it.
        let mut same = ChairDraft::open(1, Some(&planned), Some(&file));
        same.pick("claude-code", &file.profiles["claude-code"]);
        assert_eq!(same.model.unwrap().model, "claude:sonnet");
    }

    /// No file, or a file without profiles: the sheet has nothing to play
    /// and Seat nothing to do; the first adapter added becomes the draft.
    #[test]
    fn a_draft_without_a_profile_takes_the_first_one_added() {
        let mut draft = ChairDraft::open(0, None, None);
        assert_eq!(draft.model, None);
        assert!(!draft.changes(None));
        let mut file = SeatSettings::default();
        assert!(!draft.refit(Some(&file)), "still nothing to play");
        let name = add(Preset::Anthropic, &mut file, None);
        assert!(draft.refit(Some(&file)));
        assert_eq!(draft.model.as_ref().unwrap().profile, name);
        assert!(draft.changes(None));
    }

    /// A profile removed from the file under the open sheet (from the
    /// settings panel, or by hand) gives way to the file's first choice.
    #[test]
    fn a_profile_gone_from_the_file_gives_way() {
        let mut file = two();
        let mut draft = ChairDraft::open(0, None, Some(&file));
        assert!(!draft.refit(Some(&file)), "nothing changed on disk");
        file.profiles.remove("sonnet");
        assert!(draft.refit(Some(&file)));
        assert_eq!(draft.model.as_ref().unwrap().profile, "claude-code");
        file.profiles.clear();
        assert!(draft.refit(Some(&file)));
        assert_eq!(draft.model, None);
    }

    /// The sheet offers the CLIs this machine has and the file does not
    /// play yet, before the API adapters it has no profile for.
    #[test]
    fn only_installed_clis_and_missing_adapters_are_offered() {
        let file = two();
        let found = |tool: CliTool| matches!(tool, CliTool::Claude | CliTool::Codex);
        let offered = addable(Some(&file), &found);
        assert_eq!(
            offered,
            [
                // Claude Code is installed, and the file already plays it.
                Preset::Codex,
                // Anthropic at Anthropic's own address is the file's sonnet.
                Preset::OpenAi,
                Preset::DeepSeek,
                Preset::DeepSeekAnthropic,
                Preset::LmStudio,
            ]
        );
        // An empty machine and no file: every API adapter, no CLI.
        let none = addable(None, &|_| false);
        assert!(none.iter().all(|preset| preset.tool().is_none()));
        assert_eq!(none.len(), 5);
    }

    /// A CLI found off `PATH` is added with its whole path as the profile's
    /// program, since the bridge would not find it; one on `PATH` and an
    /// API adapter name none.
    #[test]
    fn a_cli_found_off_path_is_added_with_its_program() {
        let mut file = SeatSettings::default();
        let off = Found {
            program: PathBuf::from("/opt/homebrew/bin/codex"),
            on_path: false,
        };
        let name = add(Preset::Codex, &mut file, Some(&off));
        assert_eq!(
            file.profiles[&name].command.as_deref(),
            Some("/opt/homebrew/bin/codex")
        );
        let on = Found {
            program: PathBuf::from("/usr/local/bin/claude"),
            on_path: true,
        };
        let name = add(Preset::ClaudeCode, &mut file, Some(&on));
        assert_eq!(file.profiles[&name].command, None);
        let name = add(Preset::OpenAi, &mut file, Some(&off));
        assert_eq!(file.profiles[&name].command, None, "an API has no program");
        // What was written is a file the bridge reads.
        let text = serde_json::to_string(&file).unwrap();
        assert!(SeatSettings::parse(&text).is_ok(), "{text}");
    }
}
