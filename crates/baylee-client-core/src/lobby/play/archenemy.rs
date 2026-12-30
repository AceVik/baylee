//! Public Archenemy settings in the creation sheet and room.
use super::{Lang, Phrase, RoomSetup, TableDraft, Template};
use baylee_core::preset::{ArchenemySettings, SpecialGameType};

/// A change to one of the four controls on the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArchenemyControl {
    /// Turn the variant on or off.
    Toggle,
    /// Move the solo player to a different chair.
    Seat,
    /// The archenemy's individual life total.
    BossLife,
    /// The life of each player on the team.
    AllyLife,
    /// Every seat shuffles a separate copy of the host's deck.
    SameDeck,
    /// Start with a basic land of each kind.
    FiveLands,
    /// Use the shared planar deck.
    Planes,
}

impl TableDraft {
    /// The displayed values follow the deck template until explicitly set.
    #[must_use]
    pub fn archenemy(&self) -> Option<ArchenemySettings> {
        match self.game_type {
            Some(SpecialGameType::Archenemy(settings)) => Some(settings),
            _ => None,
        }
    }

    /// The chair belongs to the table, independent of who sits in it.
    pub fn change_archenemy(&mut self, field: ArchenemyControl, more: bool) {
        if field == ArchenemyControl::Toggle {
            if self.archenemy().is_some() {
                self.game_type = None;
                self.modes = super::TableModes::default();
            } else if self.game_type.is_none() && self.template != Template::TwoHeadedGiant {
                self.players = self.players.clamp(3, 4);
                self.game_type = Some(SpecialGameType::Archenemy(ArchenemySettings::default()));
            }
            return;
        }
        let Some(SpecialGameType::Archenemy(settings)) = &mut self.game_type else {
            return;
        };
        let base = self.template.life();
        let change = |value: &mut Option<i32>, default: i32| {
            let life = (value.unwrap_or(default) + if more { 1 } else { -1 }).clamp(1, 999);
            *value = (life != default).then_some(life);
        };
        match field {
            ArchenemyControl::Toggle => (),
            ArchenemyControl::Seat => {
                let count = u8::try_from(self.players.clamp(3, 4)).unwrap_or(4);
                settings.boss = (settings.boss % count + if more { 1 } else { count - 1 }) % count;
            }
            ArchenemyControl::BossLife => change(&mut settings.boss_life, base * 2),
            ArchenemyControl::AllyLife => change(&mut settings.ally_life, base),
            ArchenemyControl::SameDeck => self.modes.same_deck = !self.modes.same_deck,
            ArchenemyControl::FiveLands => self.modes.five_lands = !self.modes.five_lands,
            ArchenemyControl::Planes => {
                self.modes.planechase = if self.modes.planechase.is_some() {
                    None
                } else {
                    super::TableModes::supported().planechase
                }
            }
        }
    }
}

/// A short room label, using one-based chair numbers like the other controls.
#[must_use]
pub fn archenemy_label(lang: Lang, setup: &RoomSetup) -> Option<String> {
    let Some(SpecialGameType::Archenemy(s)) = setup.game_type else {
        return None;
    };
    Some(format!(
        "{} {} · {} / {}",
        Phrase::ArchenemySeat.text(lang),
        u16::from(s.boss) + 1,
        s.boss_life.unwrap_or(setup.starting_life * 2),
        s.ally_life.unwrap_or(setup.starting_life)
    ))
}

#[test]
fn archenemy_editing_keeps_the_format_and_bounds_the_chair() {
    use ArchenemyControl::{AllyLife, BossLife, Seat, Toggle};
    let mut draft = TableDraft::of(Template::Commander, 2);
    draft.change_archenemy(Toggle, true);
    assert_eq!(draft.players, 3);
    draft.change_archenemy(Seat, false);
    draft.change_archenemy(BossLife, true);
    draft.change_archenemy(AllyLife, false);
    let s = draft.archenemy().unwrap();
    assert_eq!((s.boss, s.boss_life, s.ally_life), (2, Some(81), Some(39)));
    draft.set_players(6);
    assert_eq!(draft.players, 4);
    draft.change_archenemy(Seat, true);
    draft.set_players(3);
    assert_eq!(draft.archenemy().unwrap().boss, 0);
    draft.setup().validate_for_host(3).unwrap();
    for mode in [
        ArchenemyControl::SameDeck,
        ArchenemyControl::FiveLands,
        ArchenemyControl::Planes,
    ] {
        draft.change_archenemy(mode, true);
    }
    let setup = draft.setup();
    assert_eq!(setup.modes, super::TableModes::supported());
    setup.validate_for_host(3).unwrap();
    draft.pick(Template::TwoHeadedGiant);
    assert!(draft.archenemy().is_none());
}
