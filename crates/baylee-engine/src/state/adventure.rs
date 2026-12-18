//! Private, frozen Adventure setup. No runtime callbacks or scripted rules.

use super::{CardLookup, GameState, SetupError};
use crate::{object::ObjectKind, zone::ZoneLocation};
use baylee_core::{
    ids::PlayerId,
    preset::{AdventureStart, AdventureToken},
};

impl GameState {
    /// Draw the seat's normal opening hand from the shuffled library,
    /// reserving one existing copy if the player selected a signature.
    /// Always choose the same physical copy independent of the shuffle.
    /// Swapping it to the top preserves the random order distribution of
    /// the remaining cards, even when the deck contains four copies.
    pub(crate) fn deal_opening(&mut self, player: PlayerId, cards: u8, starts: &[AdventureStart]) {
        if let Some(signature) = starts
            .iter()
            .find(|start| start.seat == player.get())
            .and_then(|start| start.signature)
        {
            let zone = ZoneLocation::Library(player);
            if let Some((index, _)) = self
                .zones
                .list(zone)
                .iter()
                .enumerate()
                .filter(|&(_, &id)| {
                    self.object(id)
                        .and_then(|o| o.card)
                        .is_some_and(|c| c.index == signature)
                })
                .min_by_key(|&(_, id)| *id)
            {
                let library = self.zones.list_mut(zone);
                let last = library.len() - 1;
                library.swap(index, last);
            }
        }
        self.draw_cards(player, usize::from(cards));
    }

    /// The tokens already exist before turn one, so this placement must
    /// not synthesize entry triggers or a token-creation spell effect.
    pub(super) fn seed_adventure(
        &mut self,
        starts: &[AdventureStart],
        lookup: &impl CardLookup,
    ) -> Result<(), SetupError> {
        for start in starts {
            let player = PlayerId::new(start.seat);
            for (enabled, kind) in [
                (start.companion, AdventureToken::Companion),
                (start.treasure, AdventureToken::Treasure),
                (start.food, AdventureToken::Food),
            ] {
                if !enabled {
                    continue;
                }
                let token = lookup
                    .adventure_token(kind)
                    .filter(|token| lookup.token_id(token).is_some())
                    .ok_or(SetupError::UnsupportedSupply)?;
                let name = self.names.intern(token.name);
                let base = self.token_base(token, None);
                let id = self.create_bare(
                    player,
                    ObjectKind::Permanent,
                    name,
                    ZoneLocation::Battlefield,
                );
                let object = self.object_mut(id).expect("new opening token exists");
                object.token = Some(token);
                object.base = base;
                // Through the door, so a projection that reads `Tapped` sees it.
                if kind == AdventureToken::Treasure {
                    self.set_tapped(id, true);
                }
            }
        }
        Ok(())
    }
}
