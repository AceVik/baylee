//! A single retained result. The public inputs are small enough to compare
//! directly. No clock, replay offset, private hand or network sequence key.

use super::{Combat, CounterKind, Forecast, ObjectId, PlayerView, PublicObject};
use crate::{Interaction, interaction::CombatFocus};
use baylee_core::ids::PlayerId;
use baylee_view::CombatView;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Stats {
    id: ObjectId,
    controller: PlayerId,
    power: Option<i16>,
    toughness: Option<i16>,
    marked: u16,
    keywords: u128,
    loyalty: Option<u16>,
    defense: Option<u16>,
    shield: bool,
}

impl Stats {
    fn of(o: &PublicObject) -> Self {
        Self {
            id: o.id,
            controller: o.controller,
            power: o.power,
            toughness: o.toughness,
            marked: o.damage,
            keywords: o.keywords,
            loyalty: o.loyalty,
            defense: o
                .battle_protector
                .map(|_| o.counter_count(CounterKind::Defense)),
            shield: o.counter_count(CounterKind::Shield) > 0,
        }
    }
}

struct Previous {
    shared_turn: Option<(PlayerId, PlayerId)>,
    archenemy: Option<baylee_view::ArchenemyTable>,
    board: Vec<Stats>,
    life: Vec<(PlayerId, i32)>,
    standing: CombatView,
    draft: Vec<(ObjectId, CombatFocus)>,
    focus: CombatFocus,
    result: Option<Forecast>,
}

/// Reuse damage calculations while only hover, filters or animations change.
#[derive(Default)]
pub struct ForecastCache(Option<Previous>);

impl ForecastCache {
    /// Recalculate on any change to a declaration or the values it uses.
    pub fn read(&mut self, view: &PlayerView, i: &Interaction) -> Option<&Forecast> {
        let draft = i.assignments();
        let focus = i.combat_focus();
        let board = || view.battlefield.iter().map(Stats::of);
        let life = || view.seats.iter().map(|s| (s.player, s.life));
        let shared_turn = view.active_partner.map(|p| (view.active, p));
        if self.0.as_ref().is_none_or(|old| {
            old.focus != focus
                || old.shared_turn != shared_turn
                || old.archenemy != view.archenemy()
                || old.draft != draft
                || old.standing != view.combat
                || board().ne(old.board.iter().copied())
                || life().ne(old.life.iter().copied())
        }) {
            self.0 = Some(Previous {
                shared_turn,
                archenemy: view.archenemy(),
                board: board().collect(),
                life: life().collect(),
                standing: view.combat.clone(),
                draft,
                focus,
                result: Forecast::read(view, &Combat::read(view, Some(i))),
            });
        }
        self.0.as_ref()?.result.as_ref()
    }
}
