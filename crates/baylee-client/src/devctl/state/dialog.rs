//! The zone dialog in `/state`: what it stands on, and its controls by name.
use super::{ComputedNode, UiGlobalTransform};
use crate::Duel;
use crate::hud::tray::{
    TrayAct, TrayAll, TrayHelp, TrayNoneBack, TrayPile, TrayTaken, TrayUndo, WaitingBar,
};
use crate::hud::{TrayMaximise, TrayMinimise, TraySort, TrayTab, TrayView};
use baylee_client_core::browser::BrowseZone;
use bevy::prelude::*;

/// Every control of the dialog that is neither a card nor an answer.
type Control = AnyOf<(
    &'static TrayPile,
    &'static TrayTab,
    &'static TrayView,
    &'static TraySort,
    &'static TrayTaken,
    &'static TrayMinimise,
    &'static TrayMaximise,
    &'static TrayAll,
    &'static TrayUndo,
    &'static TrayNoneBack,
    &'static WaitingBar,
)>;

/// What stands beside the list, or narrows it.
type Aside = AnyOf<(&'static TrayAct, &'static TrayHelp)>;

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Dialog<'w, 's> {
    controls: Query<'w, 's, (Control, &'static ComputedNode, &'static UiGlobalTransform)>,
    /// The chips and the statistics, and the assistant: each names itself.
    asides: Query<'w, 's, (Aside, &'static ComputedNode, &'static UiGlobalTransform)>,
}

impl Dialog<'_, '_> {
    /// `Pile(All)`, `Tick(Graveyard(0))`, `View(Grid)`, `Taken(12)`, …
    pub(super) fn named(&self) -> impl Iterator<Item = (String, &ComputedNode, Vec2)> {
        let asides = self.asides.iter().map(|((act, help), node, at)| {
            let name = act.map_or_else(
                || help.map_or_else(String::new, |help| format!("Help({help:?})")),
                |act| format!("Act({act:?})"),
            );
            (name, node, at.translation)
        });
        let controls = self.controls.iter().map(|(control, node, at)| {
            let (pile, tick, view, sort, taken, minimise, maximise, all, undo, back, _) = control;
            let zone = |zone: Option<BrowseZone>| {
                zone.map_or_else(|| "All".to_owned(), |zone| format!("{zone:?}"))
            };
            let name = if let Some(tick) = tick {
                format!("Tick({})", zone(tick.zone))
            } else if let Some(pile) = pile {
                format!("Pile({})", zone(pile.zone))
            } else if let Some(view) = view {
                format!("View({:?})", view.mode)
            } else if let Some(sort) = sort {
                if sort.reverse { "Reverse" } else { "Sort" }.to_owned()
            } else if let Some(taken) = taken {
                format!("Taken({})", taken.object.slot())
            } else if minimise.is_some() {
                "Minimise".to_owned()
            } else if maximise.is_some() {
                "Maximise".to_owned()
            } else if all.is_some() {
                "TakeAll".to_owned()
            } else if undo.is_some() {
                "UndoTaken".to_owned()
            } else if back.is_some() {
                "NoneBack".to_owned()
            } else {
                "WaitingBar".to_owned()
            };
            (name, node, at.translation)
        });
        controls.chain(asides)
    }
}

/// `"browser"`.
pub(super) fn json(duel: &Duel) -> serde_json::Value {
    serde_json::json!({
        "open": duel.browser.is_open(),
        "typing": duel.browser.is_typing(),
        "filter": duel.browser.filter(),
        "piles": duel.browser.ticked().iter().map(|zone| format!("{zone:?}")).collect::<Vec<_>>(),
        "side_by_side": duel.browser.sides().is_some(),
        "comparing": duel.browser.compares(),
        "compared": duel.browser.compared().iter().map(|id| id.slot()).collect::<Vec<_>>(),
        "for_choice": duel.browser.for_choice(),
        "put_aside": duel.question_is_aside(),
        "spot": duel.browser.spot().map(|spot| format!("{spot:?}")),
        "peek": duel.browser.peek().map(|zone| format!("{zone:?}")),
        "stands": format!("{:?}", duel.tray_stand),
    })
}
