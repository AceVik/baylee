//! A source in our hand, a legal cast and an aligned E11 candidate are
//! separate observations. None says the spell resolved or was selected.
use super::{
    EncodedCandidates4, EncodedState4, Pending, PlayerAction, PlayerView, aligned_spell, card,
    creature_types, lord, pack_object_id, visible,
};
use std::collections::BTreeMap;

#[derive(Default, serde::Serialize)]
pub(super) struct HandSources {
    menus_with_source: u64,
    source_copies: u64,
    menus_with_legal: u64,
    legal_copies: u64,
    menus_with_candidate: u64,
    candidate_copies: u64,
}

#[derive(serde::Serialize)]
pub(super) enum Offer {
    Held,
    Legal,
    Candidate(usize),
}

impl HandSources {
    /// Keep the generation and candidate index only for the in-memory replay.
    pub(super) fn observe(
        &mut self,
        view: &PlayerView,
        pending: &Pending,
        state: &EncodedState4,
        menu: &EncodedCandidates4,
    ) -> BTreeMap<u64, Offer> {
        let mut sources = BTreeMap::new();
        let Pending::Priority { legal, .. } = pending else {
            return sources;
        };
        let identities = visible(view);
        let mut allowed = 0;
        let mut offered = 0;
        for held in &view.hand {
            let id = pack_object_id(held.id);
            if !matches!(identities.get(&id), Some(Some(_)))
                || creature_types(held).is_none()
                || card(held.card.index)
                    .and_then(|def| lord::lord_type(def.abilities_for_face(0)))
                    .is_none()
            {
                continue;
            }
            let mut stage = Offer::Held;
            if legal.castable.contains(&held.id) {
                allowed += 1;
                stage = Offer::Legal;
                if let Some(index) = menu.candidates.iter().position(|item| {
                    matches!(item.action, Some(PlayerAction::CastSpell { card }) if card == held.id)
                }) && aligned_spell(state, &identities, menu, index, held) {
                    offered += 1;
                    stage = Offer::Candidate(index);
                }
            }
            sources.insert(id, stage);
        }
        self.menus_with_source += u64::from(!sources.is_empty());
        self.source_copies += sources.len() as u64;
        self.menus_with_legal += u64::from(allowed > 0);
        self.legal_copies += allowed;
        self.menus_with_candidate += u64::from(offered > 0);
        self.candidate_copies += offered;
        sources
    }
}
