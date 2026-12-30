//! A team division is independent of the deck template and its life total.
use super::{Lang, Phrase, RoomSetup, TableDraft, Template};
use baylee_core::preset::{HiddenTeamsSettings, SpecialGameType};

/// The public settings in a table listing or the room's rules.
#[must_use]
pub fn hidden_teams_label(lang: Lang, setup: &RoomSetup) -> Option<String> {
    let SpecialGameType::HiddenTeams(d) = setup.game_type.as_ref()? else {
        return None;
    };
    let sizes = d
        .sizes
        .iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join(" + ");
    Some(format!(
        "{} · {sizes} · X = {}",
        Phrase::HiddenTeams.text(lang),
        d.top_cards
    ))
}

fn divisions(chairs: usize) -> Vec<Vec<u8>> {
    fn add(out: &mut Vec<Vec<u8>>, sizes: &mut Vec<u8>, left: u8, limit: u8) {
        if left == 0 {
            if sizes.len() > 1 {
                out.push(sizes.clone());
            }
            return;
        }
        for size in (1..=left.min(limit)).rev() {
            sizes.push(size);
            add(out, sizes, left - size, size);
            sizes.pop();
        }
    }
    let chairs = u8::try_from(chairs.clamp(2, 8)).expect("at most eight chairs");
    let mut out = Vec::new();
    add(&mut out, &mut Vec::new(), chairs, chairs);
    // The usual even divisions first, then the least uneven pairs.
    out.sort_by_key(|sizes| {
        (
            sizes.contains(&1),
            sizes[0] - sizes[sizes.len() - 1],
            sizes[0],
        )
    });
    out
}

impl TableDraft {
    /// Settings for this draft if teams are dealt in secret.
    #[must_use]
    pub fn hidden_division(&self) -> Option<&HiddenTeamsSettings> {
        match &self.game_type {
            Some(SpecialGameType::HiddenTeams(d)) => Some(d),
            _ => None,
        }
    }

    /// Changing the chair count keeps X and offers a fitting division.
    pub fn set_players(&mut self, chairs: usize) {
        if self.template == Template::TwoHeadedGiant {
            return;
        }
        if let Some(SpecialGameType::Archenemy(settings)) = &mut self.game_type {
            self.players = chairs.clamp(3, 4);
            if usize::from(settings.boss) >= self.players {
                settings.boss = 0;
            }
            return;
        }
        self.players = chairs.clamp(2, 8);
        if let Some(SpecialGameType::HiddenTeams(d)) = &mut self.game_type
            && !d.valid_for(self.players)
        {
            d.sizes = divisions(self.players).remove(0);
        }
    }

    /// Each partition once, plus the choice to play without a secret deal.
    pub fn step_division(&mut self, forward: bool) {
        if self.template == Template::TwoHeadedGiant
            || (self.game_type.is_some() && self.hidden_division().is_none())
        {
            return;
        }
        let choices = divisions(self.players);
        let current = self.hidden_division();
        let at = current
            .and_then(|d| {
                let mut sorted = d.sizes.clone();
                sorted.sort_unstable_by(|a, b| b.cmp(a));
                choices.iter().position(|v| *v == sorted)
            })
            .unwrap_or(choices.len());
        let next = if forward { at + 1 } else { at + choices.len() } % (choices.len() + 1);
        self.game_type = choices.get(next).map(|sizes| {
            SpecialGameType::HiddenTeams(HiddenTeamsSettings {
                sizes: sizes.clone(),
                top_cards: current.map_or(10, |d| d.top_cards),
            })
        });
    }

    /// X counts from the end of mulligans and cannot be zero.
    pub fn step_window(&mut self, more: bool) {
        if let Some(SpecialGameType::HiddenTeams(d)) = &mut self.game_type {
            d.top_cards = if more {
                d.top_cards.saturating_add(1)
            } else {
                d.top_cards.saturating_sub(1).max(1)
            };
        }
    }
}

#[test]
fn hidden_teams_offer_every_division_default_to_ten_and_keep_life_and_format() {
    for (chairs, expected) in (2..=8).zip([1, 2, 4, 6, 10, 14, 21]) {
        let mut table = TableDraft::of(Template::Commander, chairs);
        let mut seen = Vec::new();
        for x in 10..10 + expected {
            table.step_division(true);
            let d = table.hidden_division().unwrap();
            assert!(d.valid_for(chairs));
            assert_eq!(d.top_cards, x);
            assert!(!seen.contains(&d.sizes));
            seen.push(d.sizes.clone());
            assert_eq!(table.setup().starting_life, 40);
            assert!(hidden_teams_label(Lang::De, &table.setup()).is_some());
            table.step_window(true);
        }
        table.step_division(true);
        assert!(table.game_type.is_none());
        table.step_division(false);
        table.set_players(6);
        assert!(table.hidden_division().unwrap().valid_for(6));
        table.pick(Template::TwoHeadedGiant);
        table.step_division(true);
        assert!(table.game_type.is_none());
    }
}
