//! A [`DecisionContext`] rebuilt from the [`DecisionNote`] a seat is sent
//! beside its question, for a house that answers over a socket
//! (`baylee_seat::HouseMind`).
//!
//! The in-process house reads the engine's context; a seat reads the note
//! and this rebuilds the same context from the card registry: the asking
//! ability's effects from the printed card (or token) and the ability's
//! place in its list, the chosen mode's, and for a resolving ability only
//! the part of its program still to run. What the registry cannot give
//! back — an ability a continuous effect grants, a reflexive trigger's
//! body — is left empty, as the in-process house leaves an ability it
//! cannot read, and the answer falls back to the view as before.

use crate::HeuristicAgent;
use crate::intelligence::DeckIntel;
use baylee_cards_dsl::{AbilityDef, CardDef, CopyMod, Effect};
use baylee_core::ids::{CardIndex, SeatSet};
use baylee_core::preset::AIProfile;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::engine::{
    DecisionContext, DecisionNote, NotedToken, OfferedToken, OfferedTokens, TokensInsteadNote,
    ability_effects,
};
use baylee_engine::object::PrintedFace;
use baylee_view::PlayerView;

/// The context a note names, owned, so a [`DecisionContext`] can borrow it.
#[derive(Clone, Debug, Default)]
pub struct Noted {
    note: DecisionNote,
    effects: Vec<Effect>,
    copying: Option<&'static [CopyMod]>,
    tokens_instead: Option<OfferedTokens>,
}

impl Noted {
    /// The largest X a note is read with. A note comes over a socket, and
    /// the house prices an X it is told in arithmetic of its own; no table
    /// announces one near this, and a larger one is read as this.
    pub const X_CEILING: u32 = u16::MAX as u32;

    /// Rebuilds what `note` names. Whatever the note says, this does not
    /// panic: an index past its list, a card the registry does not hold or
    /// holds without a face, and an X past [`Self::X_CEILING`] are read as
    /// nothing or as the ceiling.
    #[must_use]
    pub fn new(mut note: DecisionNote) -> Self {
        note.x = note.x.min(Self::X_CEILING);
        note.x_targets = note.x_targets.map(|count| count.min(Self::X_CEILING));
        let effects = asking_effects(&note);
        let copying = note.copying.then(|| copy_mods(&note).unwrap_or(&[]));
        let tokens_instead = note.tokens_instead.as_ref().map(offered_tokens);
        Self {
            note,
            effects,
            copying,
            tokens_instead,
        }
    }

    /// The note this was rebuilt from.
    #[must_use]
    pub const fn note(&self) -> &DecisionNote {
        &self.note
    }

    /// The context, as the in-process house would be handed it.
    #[must_use]
    pub fn context(&self) -> DecisionContext<'_> {
        let note = &self.note;
        DecisionContext {
            // Told to this seat only as its own (`Engine::decision_note_for`).
            actor: None,
            source: note.source,
            printed: note
                .printed
                .and_then(|(card, face)| PrintedFace::new(card, face)),
            provenance: None,
            ability_index: note.ability,
            mode: note.mode.and_then(|m| usize::try_from(m).ok()),
            whole_spell: note.whole_spell,
            effects: &self.effects,
            cost: note.cost,
            cast_mode: note.cast_mode,
            alternative_cost: note.alternative_cost,
            life_x: note.life_x,
            x: note.x,
            x_targets: note.x_targets,
            second_instance: note.second_instance,
            first_targets: &note.first_targets,
            copying: self.copying,
            tokens_instead: self.tokens_instead.as_ref(),
            optional_mana_offer: None,
            event_object: None,
            kicked: matches!(
                note.cast_mode,
                Some(baylee_engine::choice::CastModeKind::Kicked)
            ),
        }
    }
}

/// The printed list the asking ability is in: a token's, or a card face's.
fn printed_list(note: &DecisionNote) -> Option<&'static [AbilityDef]> {
    if let Some(token) = note.token {
        return baylee_cards::tokens::by_token_id(token).map(|def| def.abilities);
    }
    let (card, face) = note.printed?;
    face_abilities(card, face)
}

/// The abilities printed on `face` of `card`, or `None` where the registry
/// holds no such card or one with no face to read
/// (`CardDef::abilities_for_face` reads face 0 unasked).
fn face_abilities(card: CardIndex, face: u8) -> Option<&'static [AbilityDef]> {
    abilities_of(baylee_cards::by_index(card)?, face)
}

/// [`face_abilities`] of a definition in hand.
fn abilities_of(def: &CardDef, face: u8) -> Option<&'static [AbilityDef]> {
    (!def.faces.is_empty()).then(|| def.abilities_for_face(usize::from(face)))
}

/// The effects the asking ability or spell asks with, what is still to run
/// of them where it is resolving.
fn asking_effects(note: &DecisionNote) -> Vec<Effect> {
    let Some(list) = printed_list(note) else {
        return Vec::new();
    };
    let mode = note.mode.and_then(|m| usize::try_from(m).ok());
    let ability = match note.ability {
        Some(at) => usize::try_from(at).ok().and_then(|at| list.get(at)),
        // A spell names no ability: its face's spell ability asks.
        None => list.iter().find(|a| {
            matches!(
                a,
                AbilityDef::Spell { .. } | AbilityDef::ModalSpell { .. } | AbilityDef::Modal { .. }
            )
        }),
    };
    let Some(ability) = ability else {
        return Vec::new();
    };
    let effects = ability_effects(ability, mode);
    match note.done {
        // The engine runs a resolution over the flattened list
        // (`resolve::flatten`), and counts its place in that.
        Some(done) => {
            let program = baylee_engine::resolve::flatten(effects);
            usize::try_from(done)
                .ok()
                .and_then(|done| program.get(done..))
                .map_or_default(<[Effect]>::to_vec)
        }
        None => effects.to_vec(),
    }
}

/// What an offer comes to, as the engine lists it.
fn offered_tokens(note: &TokensInsteadNote) -> OfferedTokens {
    let list = |kinds: &[(NotedToken, u32)]| {
        kinds
            .iter()
            .map(|&(kind, count)| {
                let kind = match kind {
                    NotedToken::Token(id) => baylee_cards::tokens::by_token_id(id)
                        .map_or(OfferedToken::Unnamed, OfferedToken::Def),
                    NotedToken::Card(card, face) => OfferedToken::Card(card, face),
                    NotedToken::Chosen => OfferedToken::Chosen,
                    NotedToken::Unnamed => OfferedToken::Unnamed,
                };
                (kind, count)
            })
            .collect()
    };
    OfferedTokens {
        declined: list(&note.declined),
        accepted: list(&note.accepted),
        order: note.order,
    }
}

/// The copy modifications the note says are printed for its source.
fn copy_mods(note: &DecisionNote) -> Option<&'static [CopyMod]> {
    let (card, face, at) = note.copy_mods?;
    match face_abilities(card, face)?.get(usize::try_from(at).ok()?)? {
        AbilityDef::CopyOnEnter { mods, .. } => Some(*mods),
        _ => None,
    }
}

/// The view the house answers from in a seat's chair, made from the view a
/// seat is sent: what `Session::agent_view` leaves out of a house chair's
/// view, left out again. The clock's remainder (wall time is not an input
/// to a house decision, #87), what the seat's standing policies answered
/// (told to the player, not to a decision), and who asked whom for a hand.
/// The hands teammates show the seat stay where its level plays as a team,
/// as the table's own house reads them (`AIProfile::TEAM_PLAY`); the frozen
/// reference keeps only what a rule reveals to everyone.
#[must_use]
pub fn seated_view(mut view: PlayerView, profile: AIProfile) -> PlayerView {
    view.decision_remaining_ms = None;
    view.policy_acts.clear();
    if !profile.plays(AIProfile::TEAM_PLAY) {
        view.shared_hands.retain(|hand| hand.public);
    }
    view.hand_shared_with = SeatSet::new();
    view.hand_requests = SeatSet::new();
    view.hand_requested = SeatSet::new();
    view
}

/// What the house answers in a seat's chair, from what the seat holds: the
/// view it is sent ([`seated_view`]), the note beside its question and the
/// deck it brought. The table's own house chair answers the same question
/// from the engine's context and the host's report of the same deck, and
/// the two agree (`baylee-seat`'s `seated_house` test). Without a deck the
/// answer is given without the report, as a seat that knows none.
#[must_use]
pub fn answer_as_seated(
    agent: &HeuristicAgent,
    view: PlayerView,
    pending: &Pending,
    note: Option<&DecisionNote>,
    deck: Option<&DeckIntel>,
) -> PlayerAction {
    let view = seated_view(view, agent.profile());
    let noted = Noted::new(note.cloned().unwrap_or_default());
    match deck {
        Some(deck) => agent.act_with_own_deck(&view, pending, &noted.context(), deck),
        None => agent.act_with_context(&view, pending, &noted.context()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_engine::engine::TokenOfferOrder;

    /// A definition with no face is read as no list, where
    /// `CardDef::abilities_for_face` would index past it.
    #[test]
    fn a_card_with_no_face_is_read_as_nothing() {
        assert!(CardDef::DEFAULT.faces.is_empty());
        assert_eq!(abilities_of(&CardDef::DEFAULT, 0), None);
        assert_eq!(abilities_of(&CardDef::DEFAULT, u8::MAX), None);
    }

    /// An X or a target count from a hostile note is read as the ceiling,
    /// and every index past its list as nothing.
    #[test]
    fn a_hostile_note_is_read_within_bounds() {
        let elves = baylee_cards::decks::by_name("Llanowar Elves").expect("in the pool");
        let noted = Noted::new(DecisionNote {
            printed: Some((elves, u8::MAX)),
            ability: Some(u32::MAX),
            mode: Some(u32::MAX),
            done: Some(u32::MAX),
            x: u32::MAX,
            x_targets: Some(u32::MAX),
            copying: true,
            copy_mods: Some((elves, u8::MAX, u32::MAX)),
            ..DecisionNote::default()
        });
        let context = noted.context();
        assert_eq!(context.x, Noted::X_CEILING);
        assert_eq!(context.x_targets, Some(Noted::X_CEILING));
        assert!(context.effects.is_empty());
        assert_eq!(context.copying, Some(&[][..]));
        let unknown = Noted::new(DecisionNote {
            printed: Some((CardIndex::new(u32::MAX), 0)),
            token: None,
            ..DecisionNote::default()
        });
        assert!(unknown.context().effects.is_empty());
        let no_token = Noted::new(DecisionNote {
            token: Some(u16::MAX),
            ability: Some(0),
            ..DecisionNote::default()
        });
        assert!(no_token.context().effects.is_empty());
    }

    /// The tokens of an offer read as the engine lists them, and one the
    /// registry does not hold as unnamed.
    #[test]
    fn the_tokens_of_an_offer_are_rebuilt_from_the_registry() {
        let clue = (0..u16::MAX)
            .find(|&id| {
                baylee_cards::tokens::by_token_id(id)
                    .is_some_and(|token| std::ptr::eq(token, &raw const baylee_cards::tokens::CLUE))
            })
            .expect("a Clue in the registry");
        let noted = Noted::new(DecisionNote {
            tokens_instead: Some(TokensInsteadNote {
                declined: vec![(NotedToken::Token(u16::MAX), u32::MAX)],
                accepted: vec![(NotedToken::Token(clue), 2), (NotedToken::Chosen, 1)],
                order: TokenOfferOrder::After,
            }),
            ..DecisionNote::default()
        });
        let context = noted.context();
        let offer = context.tokens_instead.expect("the offer");
        assert_eq!(offer.declined, [(OfferedToken::Unnamed, u32::MAX)]);
        let clue = OfferedToken::Def(&baylee_cards::tokens::CLUE);
        assert_eq!(offer.accepted, [(clue, 2), (OfferedToken::Chosen, 1)]);
        assert_eq!(offer.order, TokenOfferOrder::After);
    }
}
