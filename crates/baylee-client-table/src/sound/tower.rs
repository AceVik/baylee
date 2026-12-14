//! Tower Run, the equipment drawer and the shared reward dialog.
use super::{
    Effects,
    bank::{Clip, Voice},
};
use baylee_client_core::audiomix::Channel;
use bevy::prelude::*;

/// Every distinct interaction or confirmed progression moment in Tower Run.
// Browser Echoes is coming soon; desktop `lobby::echoes::native` emits the lobby cues.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TowerSound {
    /// Opening Echoes of the Tower.
    Open,
    /// Switching between Overview, Collection, Ranking, or Bag filters/pages.
    Tab,
    /// Selecting a relic, starter preview, or reward card.
    Select,
    /// Enrolling in a new expedition with a chosen Commander.
    DraftStart,
    /// Authoritative shop purchase confirmed.
    Buy,
    /// Authoritative relic sale confirmed.
    Sell,
    /// Authoritative merchant shelf reroll confirmed.
    Reroll,
    /// Freezing the merchant shelf.
    Freeze,
    /// Unfreezing the merchant shelf.
    Thaw,
    /// Equipping or swapping a relic into an active loadout slot.
    Equip,
    /// Storing a relic back into the inventory bag.
    Store,
    /// Automatic 3-of-a-kind fusion or Mythic potion ascension.
    Fusion,
    /// Post-duel reward / loot chest unveiled.
    RewardReveal,
    /// Claiming chosen reward cards into the expedition pool.
    RewardClaim,
    /// Entering or resuming a Tower duel.
    StageEnter,
    /// Toggling the in-duel Run Equipment drawer.
    DrawerOpen,
    /// Choosing an active potion or relic ability in a duel.
    ItemUse,
    /// Authority conflict or unavailable action feedback.
    Refused,
}

impl TowerSound {
    /// Every Tower sound, for the tests that walk them all.
    #[cfg(test)]
    pub const ALL: [Self; 18] = [
        Self::Open,
        Self::Tab,
        Self::Select,
        Self::DraftStart,
        Self::Buy,
        Self::Sell,
        Self::Reroll,
        Self::Freeze,
        Self::Thaw,
        Self::Equip,
        Self::Store,
        Self::Fusion,
        Self::RewardReveal,
        Self::RewardClaim,
        Self::StageEnter,
        Self::DrawerOpen,
        Self::ItemUse,
        Self::Refused,
    ];
}

impl TowerSound {
    const fn channel(self) -> Channel {
        match self {
            Self::Open
            | Self::DraftStart
            | Self::Fusion
            | Self::RewardReveal
            | Self::StageEnter => Channel::Atmosphere,
            Self::ItemUse => Channel::Battlefield,
            _ => Channel::Interface,
        }
    }

    const fn voice(self) -> Voice {
        match self {
            Self::Open => Clip::Spell.at(0.20, 0.74),
            Self::Tab => Clip::Tab.at(0.13, 1.0),
            Self::Select => Clip::Select.at(0.16, 1.0),
            Self::DraftStart => Clip::Reward.at(0.23, 1.17),
            Self::Buy => Clip::Purse.at(0.34, 1.12),
            Self::Sell => Clip::Purse.at(0.28, 0.80),
            Self::Reroll => Clip::Turn.at(0.19, 0.84),
            Self::Freeze => Clip::Frost.at(0.20, 1.0),
            Self::Thaw => Clip::Frost.at(0.17, 0.74),
            Self::Equip => Clip::Clasp.at(0.21, 1.0),
            Self::Store => Clip::Clasp.at(0.17, 0.81),
            Self::Fusion => Clip::Gain.at(0.27, 0.93),
            Self::RewardReveal => Clip::Reward.at(0.29, 1.0),
            Self::RewardClaim => Clip::Invite.at(0.20, 1.18),
            Self::StageEnter => Clip::First.at(0.25, 0.72),
            Self::DrawerOpen => Clip::Land.at(0.14, 0.94),
            Self::ItemUse => Clip::Spell.at(0.20, 1.05),
            Self::Refused => Clip::Refused.at(0.24, 1.0),
        }
    }
}

#[derive(Resource)]
struct Installed;

/// Register the event reader once, even when two views install this plugin.
pub fn install(app: &mut App) {
    if !app.world().contains_resource::<Installed>() {
        app.insert_resource(Installed)
            .add_message::<TowerSound>()
            .add_systems(PostUpdate, play_tower_sounds);
    }
}

fn play_tower_sounds(mut events: MessageReader<TowerSound>, mut effects: Effects) {
    // At most two different cues. Still consume the rest so a backlog
    // cannot leak a sequence of sounds into subsequent frames.
    let mut first = None;
    let mut full = false;
    for &cue in events.read() {
        if full || first == Some(cue) {
            continue;
        }
        effects.play(cue.voice(), cue.channel(), default());
        full = first.replace(cue).is_some();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tower_actions_have_distinct_voices_with_room_for_a_pair() {
        let mut used = Vec::new();
        for cue in TowerSound::ALL {
            let voice = cue.voice();
            assert!((0.05..=0.45).contains(&voice.gain), "{cue:?}");
            let key = (voice.clip, voice.speed.to_bits());
            assert!(!used.contains(&key), "{cue:?}");
            used.push(key);
        }
    }
}
