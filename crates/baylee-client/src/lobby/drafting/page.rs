//! The page: its frame, its head, and which of the draft's screens is on it.
use super::act::Action;
use super::bits::{Page, button, column, grow, label, notice, row};
use super::desk::Ask;
use super::live::{ClockBar, DraftClock, PATIENCE, countdown, share, urgency};
use super::{build, door, pack, pod, rounds};
use crate::hud::palette;
use crate::lobby::{LobbyState, Scrolled, orders, press::Press};
use crate::shellkit::{
    Frame, Role, controls,
    controls::{Kit, Live, Weight},
    glass, header as kit_header, px_fixed,
};
use baylee_cards::draft::{DraftPhase, DraftTable};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;

/// Where in the draft the page stands, on the page itself. What has to
/// happen once for a new pack reads it from there.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Place {
    pub single: bool,
    pub phase: Option<DraftPhase>,
    pub seated: bool,
    pub round: u8,
    pub pick: u8,
}

/// The strip under the lobby's header while a draft runs and its page is
/// not the one on the screen.
pub(in crate::lobby) fn strip(c: &mut Commands, root: Entity, state: &LobbyState, kit: Kit) {
    let desk = &state.draft;
    let Some(table) = desk.data.current.as_ref() else {
        return;
    };
    if build::standing(state) {
        let said = over_the_builder(state, kit.lang());
        if !said.is_empty() {
            let bar = kit_header::strip(c, kit, &said, &[]);
            c.entity(root).add_child(bar);
        }
        return;
    }
    if !goes_on_elsewhere(state, table) {
        return;
    }
    let lang = kit.lang();
    let said = match table.view.as_ref() {
        None => Phrase::DraftNowPod.text(lang).to_owned(),
        Some(view) => match view.phase {
            DraftPhase::Picking => {
                Phrase::DraftNowPick.fill(lang, &[&view.round.to_string(), &view.pick.to_string()])
            }
            DraftPhase::Building => Phrase::DraftNowBuild.text(lang).to_owned(),
            DraftPhase::Complete => Phrase::DraftNowRound.fill(lang, &[&table.round.to_string()]),
        },
    };
    let back = controls::button_compact(
        c,
        kit,
        None,
        Phrase::ShellReturn.text(lang),
        Weight::Gold,
        Live::Yes,
        Press::Draft(Action::Open),
    );
    let bar = kit_header::strip(c, kit, &said, &[back]);
    c.entity(root).add_child(bar);
}

/// Whether the player's draft runs while another page is on the screen.
fn goes_on_elsewhere(state: &LobbyState, table: &DraftTable) -> bool {
    !state.draft.visible(state) && !table.done && super::Desk::reachable(state)
}

/// The same way back for the painted home, whose beam has one place for what
/// waits and no strip below it.
pub(in crate::lobby) fn waits(state: &LobbyState) -> Option<(&'static str, Press)> {
    let table = state.draft.data.current.as_ref()?;
    (goes_on_elsewhere(state, table) && !build::standing(state)).then(|| {
        (
            Phrase::DraftReturn.text(state.lobby.lang()),
            Press::Draft(Action::Open),
        )
    })
}

/// What the draft says over its deck builder, which has no line of its own
/// for a lost connection, nor for a deck the gateway would not take. The
/// builder is drawn again whole when it changes.
pub(crate) fn over_the_builder(state: &LobbyState, lang: Lang) -> String {
    let desk = &state.draft;
    if !build::standing(state) {
        return String::new();
    }
    if desk.line_down() {
        format!(
            "{} {}",
            Phrase::DraftLineLost.text(lang),
            Phrase::DraftHousePicks.text(lang)
        )
    } else {
        desk.error.clone()
    }
}

pub(in crate::lobby) fn draw(
    c: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    scroll: &Scrolled,
) {
    let page = Page { state, kit, scroll };
    let running = state.draft.data.current.is_some();
    let (edge, gap) = if running {
        page.air()
    } else {
        (kit.m.body, kit.m.gap)
    };
    let panel = c
        .spawn((
            Role::Panel,
            Node {
                width: percent(100),
                min_height: px_fixed(0.),
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px_fixed(edge.max(8.)), px_fixed(edge)),
                row_gap: px_fixed(gap),
                overflow: Overflow::clip(),
                ..default()
            },
            glass::pane(glass::Density::Reading),
            Place {
                single: page.one_column(),
                phase: state.draft.view().map(|view| view.phase),
                seated: running,
                round: state.draft.view().map_or(0, |view| view.round),
                pick: state.draft.view().map_or(0, |view| view.pick),
            },
        ))
        .id();
    c.entity(root).add_child(panel);
    let Some(table) = state.draft.data.current.as_ref() else {
        door::draw(c, root, panel, page);
        return;
    };
    match table.view.as_ref() {
        None => pod::draw(c, panel, page, table),
        Some(view) if view.phase == DraftPhase::Picking => {
            pack::draw(c, root, panel, page, table, view);
        }
        Some(view) if view.phase == DraftPhase::Building => {
            rounds::building(c, panel, page, table, view);
        }
        Some(view) => rounds::draw(c, panel, page, table, view),
    }
}

/// The head of a running draft: the way out on the left, then `fill`, and
/// the clock on the right.
pub(super) fn head(
    c: &mut Commands,
    panel: Entity,
    page: Page,
    fill: impl FnOnce(&mut Commands, Entity),
) -> Entity {
    let head = row(c, panel, page, false);
    if page.phone() {
        // The line is as low as its words; the button's target reaches over
        // its edges.
        c.entity(head)
            .entry::<Node>()
            .and_modify(|mut n| n.height = px_fixed(28.));
        let leave = controls::button_compact(
            c,
            page.kit,
            None,
            page.say(Phrase::DraftLeave),
            Weight::Ghost,
            Live::Yes,
            Press::Draft(Action::Ask(Ask::Leave)),
        );
        orders::stop(c, leave, &orders::DRAFT, "leave");
        c.entity(head).add_child(leave);
    } else {
        button(
            c,
            head,
            page,
            page.say(Phrase::DraftLeave),
            (Weight::Ghost, Live::Yes),
            Action::Ask(Ask::Leave),
            "leave",
        );
    }
    fill(c, head);
    grow(c, head);
    let time = clock(c, page.state, page.kit);
    c.entity(head).add_children(&time);
    head
}

/// The seconds left and how much of the step they are. Nothing where no
/// time runs.
pub(crate) fn clock(c: &mut Commands, state: &LobbyState, kit: Kit) -> Vec<Entity> {
    let desk = &state.draft;
    let Some(left) = desk.clock else {
        return Vec::new();
    };
    let ink = urgency(left);
    let text = controls::label(c, kit, &countdown(left), kit.m.text, ink);
    c.entity(text).insert(DraftClock);
    let track = c
        .spawn((
            Node {
                display: if kit.m.frame == Frame::Phone {
                    Display::None
                } else {
                    Display::Flex
                },
                width: px_fixed(120.),
                height: px_fixed(4.),
                flex_shrink: 0.,
                border_radius: BorderRadius::all(px_fixed(2.)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(crate::shellkit::tokens::CONTROL),
            Pickable::IGNORE,
        ))
        .id();
    let fill = c
        .spawn((
            ClockBar,
            Node {
                width: share(left, desk.full_time()),
                height: percent(100),
                border_radius: BorderRadius::all(px_fixed(2.)),
                ..default()
            },
            BackgroundColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(track).add_child(fill);
    vec![text, track]
}

/// What went wrong, under the head.
pub(super) fn notices(c: &mut Commands, panel: Entity, page: Page) {
    let desk = &page.state.draft;
    if desk.line_down() || desk.moved || !desk.error.is_empty() {
        let line = row(c, panel, page, true);
        trouble(c, line, page);
    }
}

/// What went wrong, on `line`. The page of a pack has it in its foot: a
/// line that came and went above the cards would change their size.
pub(super) fn trouble(c: &mut Commands, line: Entity, page: Page) {
    let desk = &page.state.draft;
    if desk.line_down() {
        label(
            c,
            line,
            page,
            page.say(Phrase::DraftLineLost),
            page.kit.m.text,
            palette::ACTIVE,
        );
        if !page.phone() {
            label(
                c,
                line,
                page,
                page.say(Phrase::DraftHousePicks),
                page.kit.m.small,
                crate::shellkit::tokens::MUTED,
            );
        }
        if desk.failures >= PATIENCE {
            button(
                c,
                line,
                page,
                page.say(Phrase::ShellRetryNow),
                (Weight::Secondary, Live::Yes),
                Action::Retry,
                "retry",
            );
        }
    } else if !desk.error.is_empty() {
        notice(c, line, page, &desk.error, palette::DANGER);
    } else if desk.moved {
        label(
            c,
            line,
            page,
            page.say(Phrase::DraftMoved),
            page.kit.m.text,
            palette::ACTIVE,
        );
    }
}

/// Cards the notice about the house's picks names.
const NAMED: usize = 5;

/// What the house picked while nobody looked, until it was read.
pub(super) fn away(c: &mut Commands, panel: Entity, page: Page) {
    let desk = &page.state.draft;
    let lang = page.lang();
    let away = desk.journey.away();
    if !away.is_empty() {
        // A whole pack was missed at the most before anyone looks again; more
        // than a few names would push the cards off the page.
        let mut names: Vec<String> = away
            .iter()
            .take(NAMED)
            .map(|card| pack::title(page.state, *card))
            .collect();
        if away.len() > NAMED {
            names.push(format!("+{}", away.len() - NAMED));
        }
        let line = row(c, panel, page, false);
        let said = column(c, line, 0.);
        c.entity(said)
            .entry::<Node>()
            .and_modify(|mut n| n.flex_shrink = 1.);
        super::bits::words(
            c,
            said,
            page,
            // Many a card's own name has a comma in it.
            &Phrase::DraftAway.fill(lang, &[&names.join(" · ")]),
            page.kit.m.text,
            palette::ACTIVE,
        );
        let close = crate::lobby::parts::icon_button(
            c,
            page.kit,
            crate::hud::glyph::CLOSE,
            Press::Draft(Action::Dismiss),
        );
        orders::stop(c, close, &orders::DRAFT, "away");
        c.entity(line).add_child(close);
    }
}
