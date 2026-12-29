//! What the table itself says while its player sorts: each seat's plate what
//! its total would come to, and, with the sheet folded away, each card the
//! place of its trigger.
//!
//! Both are separate things that lie on the table's picture and never on a
//! card's: a number stands over its card's far edge. They hang from the
//! overlay and not from what they speak of, which is drawn anew with every
//! view, and they stand over the veil.

#[allow(clippy::wildcard_imports)] // the sheet's own vocabulary
use super::*;
use crate::hud::LifeCell;
use baylee_core::ids::PlayerId;

/// What one seat's total would come to.
#[derive(Clone, PartialEq, Debug)]
struct Total {
    player: PlayerId,
    mark: Option<char>,
    before: String,
    after: String,
    /// The player is out, in this ink: paler where they only may be.
    falls: Option<Color>,
}

/// What the sheet has worked out and the table tells. Written with the sheet.
#[derive(Resource, Clone, PartialEq, Debug, Default)]
pub struct Telling {
    totals: Vec<Total>,
    /// The places of the rows each source has, while the sheet is folded.
    places: Vec<(ObjectId, Vec<usize>)>,
    zoom: f32,
}

impl Telling {
    pub(super) fn of(
        drawn: &Drawn<'_>,
        runs: &[Vec<ObjectId>],
        outlook: &outlook::Outlook,
        look: Look,
    ) -> Self {
        let totals = outlook
            .forecast
            .total
            .iter()
            .filter_map(|m| {
                let (mark, before, after) = if m.life != 0 {
                    (None, m.life_after - m.life, m.life_after)
                } else if m.poison != 0 {
                    (Some('\u{f780}'), m.poison_after - m.poison, m.poison_after)
                } else {
                    return None;
                };
                Some(Total {
                    player: m.who,
                    mark,
                    before: before.to_string(),
                    after: after.to_string(),
                    falls: m.falls.then(|| outlook::feared(drawn, palette::DOCK_INK)),
                })
            })
            .collect();
        let mut places: Vec<(ObjectId, Vec<usize>)> = Vec::new();
        if drawn.sheet.desk.folded {
            for (at, run) in runs.iter().enumerate() {
                for object in run {
                    let source = drawn
                        .grid
                        .view
                        .trigger_order
                        .iter()
                        .find(|trigger| trigger.handle == *object)
                        .and_then(crate::triggersheet::source_of);
                    let Some(source) = source else {
                        continue;
                    };
                    match places.iter_mut().find(|(known, _)| *known == source) {
                        Some((_, of)) if of.last() == Some(&(at + 1)) => {}
                        Some((_, of)) => of.push(at + 1),
                        None => places.push((source, vec![at + 1])),
                    }
                }
            }
        }
        Self {
            totals,
            places,
            zoom: look.zoom,
        }
    }
}

impl Telling {
    /// The places of every card that is drawn: one stands for its copies.
    fn cards(&self, duel: &crate::Duel) -> Vec<(ObjectId, Vec<usize>)> {
        let mut cards: Vec<(ObjectId, Vec<usize>)> = Vec::new();
        for (source, places) in &self.places {
            let object = duel
                .board
                .as_ref()
                .map_or(*source, |board| board.drawn_object(*source));
            match cards.iter_mut().find(|(known, _)| *known == object) {
                Some((_, of)) => of.extend(places),
                None => cards.push((object, places.clone())),
            }
        }
        for (_, places) in &mut cards {
            places.sort_unstable();
            places.dedup();
        }
        cards
    }
}

/// The layer both stand in.
#[derive(Component)]
pub struct GhostLayer;

/// A total beside a seat's life.
#[derive(Component)]
pub struct TriggerGhost(PlayerId);

/// A place over a card.
#[derive(Component)]
pub struct TriggerPlace(ObjectId);

/// The most places written over one card.
const PLACES: usize = 3;
/// Room between a pill and what it speaks of.
const OFF: f32 = 3.0;

/// The pills that stand, with their places.
type Stood<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static TriggerGhost>,
        Option<&'static TriggerPlace>,
        &'static Node,
        &'static Visibility,
    ),
>;

/// Where a pill stood before its words changed: a new node has no measure
/// yet, and would be gone for a frame.
fn stood(
    before: &Stood,
    of: impl Fn(Option<&TriggerGhost>, Option<&TriggerPlace>) -> bool,
) -> Option<(Val, Val, Visibility)> {
    before
        .iter()
        .find(|(ghost, place, ..)| of(*ghost, *place))
        .map(|(_, _, node, shown)| (node.left, node.top, *shown))
}

/// Draws what the table tells, and takes it down with the question.
#[allow(clippy::too_many_arguments)] // a Bevy system: each is what it reads
pub fn tell_the_table(
    mut commands: Commands,
    duel: Res<crate::Duel>,
    telling: Option<Res<Telling>>,
    fonts: Option<Res<UiFonts>>,
    roots: Query<Entity, With<crate::hud::HudRoot>>,
    layers: Query<Entity, With<GhostLayer>>,
    before: Stood,
    mut told: Local<Option<Telling>>,
) {
    let stands = duel.trigger_sheet.is_some() && !duel.triggers.goes_unseen();
    let want = telling
        .as_deref()
        .filter(|_| stands)
        .filter(|telling| !telling.totals.is_empty() || !telling.places.is_empty());
    if want == told.as_ref() && layers.is_empty() == want.is_none() {
        return;
    }
    for layer in &layers {
        commands.entity(layer).try_despawn();
    }
    *told = want.cloned();
    let (Some(telling), Some(fonts), Some(root)) = (want, fonts, roots.iter().next()) else {
        return;
    };
    let pen = Pen {
        fonts: &fonts,
        zoom: telling.zoom,
    };
    let layer = commands
        .spawn((
            GhostLayer,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                ..default()
            },
            // Over the veil and under every panel.
            ZIndex(crate::hud::Z_VEIL + 1),
            Pickable::IGNORE,
        ))
        .id();
    crate::hud::add_child_if_alive(&mut commands, root, layer);
    for total in &telling.totals {
        let at = stood(&before, |ghost, _| {
            ghost.is_some_and(|ghost| ghost.0 == total.player)
        });
        let pill = spawn_total(&mut commands, pen, total, at);
        commands.entity(layer).add_child(pill);
    }
    for (object, places) in telling.cards(&duel) {
        let at = stood(&before, |_, place| {
            place.is_some_and(|place| place.0 == object)
        });
        let pill = spawn_places(&mut commands, pen, object, &places, at);
        commands.entity(layer).add_child(pill);
    }
}

fn spawn_total(
    commands: &mut Commands,
    pen: Pen<'_>,
    total: &Total,
    at: Option<(Val, Val, Visibility)>,
) -> Entity {
    let pill = spawn_pill(commands, pen.zoom, false, at);
    if let Some(glyph) = total.mark {
        let glyph = mark(commands, pen, glyph, 11.0, SOFT);
        commands.entity(pill).add_child(glyph);
    }
    let before = format!("{} \u{2192}", total.before);
    let before = say(commands, pen, &before, (13.0, SOFT), false, false);
    let after = if let Some(ink) = total.falls {
        mark(commands, pen, '\u{f54c}', 13.0, ink)
    } else {
        say(
            commands,
            pen,
            &total.after,
            (14.0, Color::WHITE),
            true,
            false,
        )
    };
    commands
        .entity(pill)
        .insert(TriggerGhost(total.player))
        .add_children(&[before, after]);
    pill
}

fn spawn_places(
    commands: &mut Commands,
    pen: Pen<'_>,
    object: ObjectId,
    places: &[usize],
    at: Option<(Val, Val, Visibility)>,
) -> Entity {
    let mut says = places
        .iter()
        .take(PLACES)
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" \u{b7} ");
    if places.len() > PLACES {
        says.push('\u{2026}');
    }
    let pill = spawn_pill(commands, pen.zoom, true, at);
    let words = say(commands, pen, &says, (13.0, Color::WHITE), true, false);
    commands
        .entity(pill)
        .insert(TriggerPlace(object))
        .add_child(words);
    pill
}

/// A pill of the sheet's own ground, at the place of the one before it, or
/// hidden until it has been measured and put where it belongs.
fn spawn_pill(
    commands: &mut Commands,
    zoom: f32,
    round: bool,
    stood: Option<(Val, Val, Visibility)>,
) -> Entity {
    let (left, top, shown) = stood.unwrap_or((px(0), px(0), Visibility::Hidden));
    let length = |of: f32| px(of * zoom);
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left,
                top,
                min_width: length(if round { 24.0 } else { 0.0 }),
                height: length(24.0),
                padding: UiRect::horizontal(length(if round { 6.0 } else { 9.0 })),
                column_gap: length(4.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(palette::DOCK_GROUND.with_alpha(0.96)),
            BorderColor::all(SOFT.with_alpha(0.7)),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.45),
                px(0),
                length(2.0),
                px(0),
                length(8.0),
            ),
            shown,
            Pickable::IGNORE,
        ))
        .id()
}

/// The pills, by whom or what they speak of.
type Pills<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static TriggerGhost>,
        Option<&'static TriggerPlace>,
        &'static ComputedNode,
        &'static mut Node,
        &'static mut Visibility,
    ),
    Or<(With<TriggerGhost>, With<TriggerPlace>)>,
>;

/// A node as it is seen, in the overlay's own measure.
fn seen(node: &ComputedNode, at: &UiGlobalTransform) -> Option<Rect> {
    let scale = node.inverse_scale_factor;
    let size = node.size() * scale;
    (size.x > 0.0 && size.y > 0.0).then(|| Rect::from_center_size(at.translation * scale, size))
}

/// Where a pill of this size stands at a plate, whose figure's middle this is
/// and which leans so: beside the plate as it lies, on its upper side where it
/// can, so that it covers nothing the plate says. `None` where neither side
/// has room in the window and beside the sheet.
fn at_plate(
    middle: Vec2,
    (half, across): (f32, Vec2),
    size: Vec2,
    space: Vec2,
    panel: Option<Rect>,
) -> Option<Rect> {
    let up = across.normalize_or(Vec2::Y);
    let up = if up.y > 0.0 { -up } else { up };
    let reach = half + OFF + (up.abs() * size / 2.0).element_sum();
    [up, -up]
        .into_iter()
        .map(|side| Rect::from_center_size(middle + side * reach, size))
        .find(|at| {
            at.min.cmpge(Vec2::ZERO).all()
                && at.max.cmple(space).all()
                && panel.is_none_or(|panel| panel.intersect(*at).is_empty())
        })
}

/// Where a pill of this size stands at a card: over it, or beside or under it
/// where the window ends there or it would lie on another card, for nothing
/// lies on a card's picture. Where all is full it stands over it after all.
fn beside(over: Rect, size: Vec2, space: Vec2, cards: &[Rect]) -> Rect {
    let half = size / 2.0;
    let (least, most) = (half + OFF, (space - half - OFF).max(half + OFF));
    let middle = over.center();
    let above = Vec2::new(middle.x, over.min.y - half.y - OFF);
    let below = Vec2::new(middle.x, over.max.y + half.y + OFF);
    let right = Vec2::new(over.max.x + half.x + OFF, middle.y);
    let left = Vec2::new(over.min.x - half.x - OFF, middle.y);
    let place = |at: Vec2| {
        let across = at.x.clamp(least.x, most.x);
        Rect::from_center_size(Vec2::new(across, at.y), size)
    };
    let stands =
        |at: &Rect| at.min.y >= 0.0 && at.max.y <= space.y && at.intersect(over).is_empty();
    let sides = [above, right, left, below].map(place);
    let free = |at: &&Rect| stands(at) && cards.iter().all(|card| card.intersect(**at).is_empty());
    let whole = |at: &&Rect| stands(at);
    let ends = [sides[0], sides[3]];
    *sides
        .iter()
        .find(free)
        .or_else(|| ends.iter().find(whole))
        .unwrap_or(&ends[0])
}

/// Keeps every pill at what it speaks of: the plates move with the window and
/// the cards with the camera. One the sheet would cover is not shown at all.
#[allow(clippy::too_many_arguments)] // a Bevy system: each is what it reads
pub fn place_the_ghosts(
    mut pills: Pills,
    cells: Query<(&LifeCell, &ComputedNode, &UiGlobalTransform)>,
    panels: Query<(&ComputedNode, &UiGlobalTransform), With<TrayPanel>>,
    cards: Query<(Entity, &crate::table::CardVisual)>,
    places: Query<&GlobalTransform>,
    camera: Query<(&Camera, &GlobalTransform), With<crate::table::TableCamera>>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
) {
    if pills.is_empty() {
        return;
    }
    let space = windows.iter().next().map_or(Vec2::ZERO, |window| {
        crate::hud::scale::space(window, ui.as_deref())
    });
    let scale = ui.as_deref().map_or(1.0, |ui| ui.0);
    let panel = panels.iter().next().and_then(|(node, at)| seen(node, at));
    let on_screen = |card: Entity| {
        crate::input::card_on_screen(card, &places, &camera).map(|rect| Rect {
            min: rect.min / scale,
            max: rect.max / scale,
        })
    };
    let every: Vec<Rect> = if pills.iter().any(|(_, place, ..)| place.is_some()) {
        cards
            .iter()
            .filter_map(|(card, _)| on_screen(card))
            .collect()
    } else {
        Vec::new()
    };
    for (ghost, place, node, mut style, mut shown) in &mut pills {
        let size = node.size() * node.inverse_scale_factor;
        let stands = match (ghost, place) {
            _ if size.x <= 0.0 => None,
            (Some(TriggerGhost(player)), _) => cells
                .iter()
                .find(|(cell, ..)| cell.player == *player)
                .and_then(|(_, node, at)| {
                    let cell = seen(node, at)?;
                    let leans = (cell.half_size().y, at.matrix2.y_axis);
                    at_plate(cell.center(), leans, size, space, panel)
                }),
            (_, Some(TriggerPlace(object))) => cards
                .iter()
                .find(|(_, card)| card.object == *object)
                .and_then(|(card, _)| on_screen(card))
                .map(|over| beside(over, size, space, &every))
                .filter(|at| panel.is_none_or(|panel| panel.intersect(*at).is_empty())),
            _ => None,
        };
        let want = match stands {
            Some(at) => {
                // Whole pixels: a card that breathes would make it tremble.
                let (left, top) = (px(at.min.x.round()), px(at.min.y.round()));
                if style.left != left || style.top != top {
                    style.left = left;
                    style.top = top;
                }
                Visibility::Inherited
            }
            None => Visibility::Hidden,
        };
        if *shown != want {
            *shown = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(x: f32, y: f32) -> Rect {
        Rect::from_center_size(Vec2::new(x, y), Vec2::new(70.0, 90.0))
    }

    const PILL: Vec2 = Vec2::splat(24.0);
    const WINDOW: Vec2 = Vec2::new(800.0, 600.0);

    /// A number stands at its own card and on no card at all, whichever side
    /// is taken.
    #[test]
    fn a_number_lies_on_no_card() {
        let mine = card(400.0, 300.0);
        let around = [card(400.0, 205.0), card(475.0, 300.0), card(325.0, 300.0)];
        for taken in 0..=around.len() {
            let mut cards = vec![mine];
            cards.extend(&around[..taken]);
            let at = beside(mine, PILL, WINDOW, &cards);
            for card in &cards {
                assert!(card.intersect(at).is_empty(), "{taken}: {at:?}");
            }
            assert!(at.center().distance(mine.center()) < 70.0);
        }
    }

    /// It is seen whole at every edge of the window.
    #[test]
    fn a_pill_stays_in_the_window() {
        for (x, y) in [(5.0, 20.0), (795.0, 20.0), (5.0, 580.0), (795.0, 580.0)] {
            let over = card(x, y);
            let at = beside(over, PILL, WINDOW, &[over]);
            assert!(at.min.cmpge(Vec2::ZERO).all() && at.max.cmple(WINDOW).all());
        }
    }

    /// Round a ring the plates lean every way: what a pill says never lies on
    /// the plate, whose strip runs on to both sides of the figure.
    #[test]
    fn a_total_lies_beside_its_plate_whichever_way_that_leans() {
        let size = Vec2::new(80.0, 24.0);
        let middle = WINDOW / 2.0;
        for step in 0_u8..16 {
            let turn = Vec2::from_angle(std::f32::consts::TAU * f32::from(step) / 16.0);
            let at = at_plate(middle, (15.0, turn), size, WINDOW, None).expect("room");
            for corner in [
                at.min,
                at.max,
                Vec2::new(at.min.x, at.max.y),
                Vec2::new(at.max.x, at.min.y),
            ] {
                let off = (corner - middle).dot(turn).abs();
                assert!(off >= 15.0 + OFF - 0.01, "{step}: {off}");
            }
            assert!(
                at.center().y <= middle.y + 0.01,
                "{step}: on its upper side"
            );
        }
    }

    /// Where the sheet stands over one side the other is taken, and where it
    /// stands over both there is no pill.
    #[test]
    fn a_total_keeps_clear_of_the_sheet() {
        let size = Vec2::new(80.0, 24.0);
        let middle = WINDOW / 2.0;
        let plate = (15.0, Vec2::Y);
        let above = Rect::new(0.0, 0.0, WINDOW.x, middle.y - 10.0);
        let at = at_plate(middle, plate, size, WINDOW, Some(above)).expect("under it");
        assert!(at.min.y > middle.y);
        let all = Rect::from_corners(Vec2::ZERO, WINDOW);
        assert_eq!(at_plate(middle, plate, size, WINDOW, Some(all)), None);
    }
}
