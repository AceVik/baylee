//! Where the dialog stands, how its cards are shown and in which order, for
//! each kind of question as its player arranged it.
//!
//! A look round the piles keeps the rectangle it always had
//! ([`ClientSettings::zone_browser`]). A question stands where its kind was
//! last put; one that was never moved comes to the middle of the band, and
//! where that would hide what it is about, against the first edge that does
//! not.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use crate::settings::ClientSettings;
use baylee_client_core::browser::frame::Dock;
use baylee_client_core::browser::habit::{Habit, LOOKING, Share};
use baylee_client_core::browser::{Placement, SortKey};

/// Where the dialog of the question that waits stands.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Stand {
    /// In the middle, as it opens.
    #[default]
    Centre,
    /// Where it was dragged to.
    At(Share),
    /// Against an edge.
    Docked(Dock),
}

impl Stand {
    /// What was remembered; `None` for a kind that was never moved.
    fn kept(habit: Habit) -> Option<Self> {
        habit
            .dock
            .map(Self::Docked)
            .or_else(|| habit.share.map(Self::At))
    }

    /// The rectangle, how it is docked, in `band`.
    #[must_use]
    pub fn place(self, band: (f32, f32)) -> (Placement, Option<Dock>) {
        self.holding(band, f32::INFINITY)
    }

    /// The same, but no higher than `most` unless it is docked: what the
    /// cards in it need.
    #[must_use]
    pub fn holding(self, band: (f32, f32), most: f32) -> (Placement, Option<Dock>) {
        match self {
            Self::Centre => (Placement::centred_holding(band, most), None),
            Self::At(share) => (share.holding(band, most), None),
            Self::Docked(dock) => (Placement::docked(dock, band, None), Some(dock)),
        }
    }
}

/// Where a look round the piles was left standing, no higher than `most`.
#[must_use]
pub fn looked_from(
    browser: &Browser,
    settings: &ClientSettings,
    band: (f32, f32),
    most: f32,
) -> (Placement, Option<Dock>) {
    let dock = settings.zone_habits.get(LOOKING).and_then(|h| h.dock);
    match dock {
        Some(dock) => (Placement::docked(dock, band, None), Some(dock)),
        None => (
            browser.placement_holding(band, settings.zone_browser, most),
            None,
        ),
    }
}

/// Whether the list holds so few cards that they are shown as cards.
#[must_use]
pub fn is_few(duel: &crate::Duel) -> bool {
    duel.view.as_ref().is_some_and(|view| {
        duel.browser.lists_at_most(
            baylee_client_core::browser::FEW,
            view,
            duel.interaction.as_ref(),
        )
    })
}

/// Which shape the list is drawn in. Along the lower edge there is no height
/// for rows: the cards stand side by side there. A `few` cards are shown as
/// cards until the player wants them otherwise.
#[must_use]
pub fn view_mode(
    browser: &Browser,
    settings: &ClientSettings,
    dock: Option<Dock>,
    few: bool,
) -> ViewMode {
    if dock == Some(Dock::Bottom) {
        return ViewMode::Grid;
    }
    let habit = settings.zone_habits.get(browser.habit());
    if few {
        return habit.and_then(|habit| habit.few).unwrap_or(ViewMode::Grid);
    }
    habit
        .and_then(|habit| habit.view)
        .unwrap_or(settings.zone_view)
}

/// Changes what is remembered for the dialog that stands now. Whether that is
/// anything new; the caller saves.
fn remember(browser: &Browser, settings: &mut ClientSettings, change: impl Fn(&mut Habit)) -> bool {
    let now = settings.zone_habits.get(browser.habit()).copied();
    let mut next = now.unwrap_or_default();
    change(&mut next);
    if now.unwrap_or_default() == next {
        return false;
    }
    settings
        .zone_habits
        .insert(browser.habit().to_owned(), next);
    true
}

/// The player chose a shape for the list, which holds only a `few` cards now
/// or is long.
pub fn show_as(browser: &Browser, settings: &mut ClientSettings, mode: ViewMode, few: bool) {
    if few {
        if remember(browser, settings, |habit| habit.few = Some(mode)) {
            settings.save();
        }
    } else if browser.answering() {
        if remember(browser, settings, |habit| habit.view = Some(mode)) {
            settings.save();
        }
    } else if settings.zone_view != mode {
        settings.zone_view = mode;
        settings.save();
    }
}

/// The player ordered the list; a question's kind keeps that.
pub fn keep_the_order(browser: &Browser, settings: &mut ClientSettings) {
    let sort: (SortKey, bool) = (browser.sort(), browser.descending());
    if browser.answering() && remember(browser, settings, |habit| habit.sort = Some(sort)) {
        settings.save();
    }
}

/// Whether the player may put the dialog elsewhere. The sheet of the triggers
/// and a short offer of targets stand where there is room for them.
#[must_use]
pub fn is_the_players(duel: &crate::Duel) -> bool {
    let compact = duel.view.as_ref().is_some_and(|view| {
        duel.browser
            .compact_targets(view, duel.interaction.as_ref())
    });
    duel.browser.is_open() && duel.trigger_sheet.is_none() && !compact
}

/// The edge the dialog stands against now.
#[must_use]
pub fn docked(duel: &crate::Duel, settings: &ClientSettings) -> Option<Dock> {
    if duel.browser.for_choice() {
        return match duel.tray_stand {
            Stand::Docked(dock) => Some(dock),
            Stand::Centre | Stand::At(_) => None,
        };
    }
    settings.zone_habits.get(LOOKING).and_then(|h| h.dock)
}

/// The rectangle the dialog had before it was put against an edge.
#[must_use]
pub fn free(duel: &crate::Duel, settings: &ClientSettings, band: (f32, f32)) -> Placement {
    if duel.browser.for_choice() {
        let habit = settings.zone_habits.get(duel.browser.habit());
        return habit
            .and_then(|habit| habit.share)
            .map_or_else(|| Placement::centred(band), |share| share.within(band));
    }
    duel.browser.placement(band, settings.zone_browser)
}

/// Puts the dialog at `place`, or against `dock`, and keeps that for its kind.
/// Nothing is written to disk here: a drag comes through on every frame.
pub fn put(
    duel: &mut crate::Duel,
    settings: &mut ClientSettings,
    place: Placement,
    dock: Option<Dock>,
    band: (f32, f32),
) {
    if duel.browser.for_choice() {
        let share = Share::of(place, band);
        duel.tray_stand = dock.map_or(Stand::At(share), Stand::Docked);
        remember(&duel.browser, settings, |habit| {
            habit.dock = dock;
            // Against an edge it keeps the size it goes back to.
            if dock.is_none() {
                habit.share = Some(share);
            }
        });
        return;
    }
    if dock.is_none() {
        settings.zone_browser = Some(place);
    }
    remember(&duel.browser, settings, |habit| habit.dock = dock);
}

/// The first of the middle, the right, the left and the lower edge that hides
/// nothing of `seen`, in the band's coordinates; the middle where all do.
#[must_use]
fn clear_of(seen: &[Rect], band: (f32, f32)) -> Stand {
    let hides = |place: Placement| {
        let over = Rect::from_corners(
            Vec2::new(place.left, place.top),
            Vec2::new(place.left + place.width, place.top + place.height),
        );
        seen.iter().any(|card| !card.intersect(over).is_empty())
    };
    [
        Stand::Centre,
        Stand::Docked(Dock::Right),
        Stand::Docked(Dock::Left),
        Stand::Docked(Dock::Bottom),
    ]
    .into_iter()
    .find(|stand| !hides(stand.place(band).0))
    .unwrap_or_default()
}

/// Lays the dialog of a question that has just come out as its player likes
/// it for that kind, before it is drawn.
pub fn lay_out_the_dialog(
    mut duel: ResMut<crate::Duel>,
    settings: Res<ClientSettings>,
    cards: Query<(Entity, &crate::table::CardVisual)>,
    places: Query<&GlobalTransform>,
    camera: Query<(&Camera, &GlobalTransform), With<crate::table::TableCamera>>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
) {
    if !duel.browser.is_new() {
        return;
    }
    let duel = &mut *duel;
    duel.browser.opens_anew();
    let habit = settings
        .zone_habits
        .get(duel.browser.habit())
        .copied()
        .unwrap_or_default();
    if let Some((key, descending)) = habit.sort {
        duel.browser.sort_as(key, descending);
    }
    duel.tray_stand = Stand::kept(habit).unwrap_or_else(|| {
        let Some(window) = crate::hud::scale::window_space(&windows, ui.as_deref()) else {
            return Stand::Centre;
        };
        let scale = ui.as_deref().map_or(1.0, |ui| ui.0);
        let top = Vec2::Y * crate::hud::sheet_edges(window).0;
        let about = asks_about(duel);
        let seen: Vec<Rect> = cards
            .iter()
            .filter(|(_, card)| about.contains(&card.object))
            .filter_map(|(card, _)| crate::input::card_on_screen(card, &places, &camera))
            .map(|rect| Rect::from_corners(rect.min / scale - top, rect.max / scale - top))
            .collect();
        clear_of(&seen, band_in(window))
    });
}

/// The outline of the edge a dragged dialog would stand against if it were let
/// go of now.
#[derive(Component)]
pub struct DockGhost(Dock);

/// Shows that outline, and takes it away again.
pub fn show_the_dock(
    mut commands: Commands,
    duel: Res<crate::Duel>,
    bands: Query<Entity, With<TrayBand>>,
    ghosts: Query<(Entity, &DockGhost)>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
) {
    let want = duel
        .tray_drag
        .filter(|drag| drag.kind == crate::hud::TrayDragKind::Move)
        .and_then(|drag| {
            let window = crate::hud::scale::window_space(&windows, ui.as_deref())?;
            let at = drag.last - Vec2::Y * crate::hud::sheet_edges(window).0;
            let band = band_in(window);
            let dock = baylee_client_core::browser::habit::dock_at((at.x, at.y), band)?;
            Some((dock, band))
        });
    if ghosts.iter().next().map(|(_, ghost)| ghost.0) == want.map(|(dock, _)| dock) {
        return;
    }
    for (ghost, _) in &ghosts {
        commands.entity(ghost).try_despawn();
    }
    let (Some((dock, band)), Some(over)) = (want, bands.iter().next()) else {
        return;
    };
    let place = Placement::docked(dock, band, None);
    let ghost = commands
        .spawn((
            DockGhost(dock),
            Node {
                position_type: PositionType::Absolute,
                left: px(place.left),
                top: px(place.top),
                width: px(place.width),
                height: px(place.height),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(TRAY_RADIUS)),
                ..default()
            },
            BackgroundColor(palette::CANDLE_WASH),
            BorderColor::all(palette::CANDLE),
            Pickable::IGNORE,
        ))
        .id();
    crate::hud::add_child_if_alive(&mut commands, over, ghost);
}

/// The cards at the table the question is about: the one that asks, and what
/// it offers there.
fn asks_about(duel: &crate::Duel) -> Vec<ObjectId> {
    let Some(asked) = duel.interaction.as_ref() else {
        return Vec::new();
    };
    let source = asked.note().and_then(|note| note.source).or_else(|| {
        let targeting = duel.view.as_ref()?.targeting.as_ref()?;
        Some(targeting.source.id)
    });
    source
        .into_iter()
        .chain(asked.selectable().iter().copied())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAND: (f32, f32) = (1720.0, 830.0);

    fn card(left: f32, top: f32) -> Rect {
        Rect::from_corners(Vec2::new(left, top), Vec2::new(left + 90.0, top + 126.0))
    }

    #[test]
    fn a_question_that_was_never_moved_hides_nothing_it_is_about() {
        assert_eq!(clear_of(&[], BAND), Stand::Centre);
        assert_eq!(clear_of(&[card(20.0, 300.0)], BAND), Stand::Centre);
        let middle = card(800.0, 300.0);
        assert_eq!(clear_of(&[middle], BAND), Stand::Docked(Dock::Right));
        let right = card(1500.0, 300.0);
        assert_eq!(clear_of(&[middle, right], BAND), Stand::Docked(Dock::Left));
        let left = card(100.0, 300.0);
        assert_eq!(
            clear_of(&[middle, right, left], BAND),
            Stand::Docked(Dock::Bottom)
        );
        let low = card(800.0, 700.0);
        assert_eq!(
            clear_of(&[middle, right, left, low], BAND),
            Stand::Centre,
            "covered everywhere, it stands where it is expected"
        );
    }

    #[test]
    fn what_was_arranged_for_one_kind_is_found_again() {
        let share = Share::of(Placement::centred(BAND), BAND);
        let habit = Habit {
            share: Some(share),
            ..Habit::default()
        };
        assert_eq!(Stand::kept(Habit::default()), None);
        assert_eq!(Stand::kept(habit), Some(Stand::At(share)));
        let docked = Habit {
            dock: Some(Dock::Left),
            ..habit
        };
        assert_eq!(Stand::kept(docked), Some(Stand::Docked(Dock::Left)));
    }
}
