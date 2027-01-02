//! The lobby's menus and popovers from a `⋯` or a caret (the shell design,
//! §2.4 Menu; N-3): one open at a time, drawn at the screen's top level so
//! no panel's clip cuts it, spawned hidden, measured, and placed on the next
//! frame under its opener's right edge — flipped up where the window ends.
//!
//! What is open is [`LobbyState::menu`]; a press anywhere else (the scrim
//! behind every menu) closes it.

#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::shellkit::controls::Kit;
use crate::shellkit::surfaces::{self, MenuItem};
use crate::shellkit::{Role, tokens};

/// Which menu is open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ShellMenu {
    /// The tables list's sort.
    TableSort,
    /// Play the house's difficulty caret.
    Difficulty,
    /// The Play hero's `⋯` (Change deck · Edit) on narrow frames.
    Hero,
    /// A seat's `⋯` in the room (host), by seat.
    Seat(u8),
    /// An empty seat's AI ▾ in the room, by seat.
    SeatAi(u8),
    /// The chair sheet's adapter select (the settings file's profiles).
    ChairAdapter,
    /// The chair sheet's Add an adapter.
    ChairAdd,
    /// The chair sheet's model select.
    ChairModel,
    /// The chair sheet's effort select.
    ChairEffort,
    /// The agent sheet's deck select.
    // PLATFORM(browser): no agent of this machine is seated there, and no
    // other sheet has one.
    #[cfg_attr(
        any(target_arch = "wasm32", target_os = "android", target_os = "ios"),
        expect(dead_code)
    )]
    ChairDeck,
    /// The years the draft's sets are cut to.
    DraftYear,
    /// The settings' microphones, loudspeakers or cameras.
    CallDevice(crate::social::call::state::Kind),
    /// A gateway's `⋯`, by its place in [`LobbyState::displayed_gateways`].
    Gateway(usize),
}

impl ShellMenu {
    /// Whether this menu hangs from a select in a sheet, and so is drawn
    /// over the sheet ([`draw_select`]).
    pub(crate) const fn over_a_sheet(self) -> bool {
        matches!(
            self,
            Self::ChairAdapter
                | Self::ChairAdd
                | Self::ChairModel
                | Self::ChairEffort
                | Self::ChairDeck
        )
    }
}

/// The entity a menu hangs from: placed under its right edge.
#[derive(Component, Clone, Copy)]
pub(crate) struct MenuAnchor(pub Entity);

/// A menu waiting to be placed (spawned hidden, measured first).
#[derive(Component)]
pub(crate) struct Unplaced;

/// A select's menu ([`draw_select`]): as wide as its opener at least, under
/// its left edge (under the right edge of an opener narrower than a row
/// reads, as every other menu hangs from its button), no higher than the
/// window leaves it, and scrolling past that.
#[derive(Component, Clone, Copy)]
pub(crate) struct SelectMenu;

/// A menu that may be higher than its window leaves it, a select's or one with
/// something to read over its items: it scrolls then, with the bar named here
/// beside it.
#[derive(Component, Clone, Copy)]
pub(crate) struct ScrollingMenu {
    bar: Entity,
}

/// The scrollbar's width at the right edge of a menu that scrolls.
const MENU_BAR: f32 = 6.0;
/// How much of the window's height a menu with something to read over its
/// items may take, in hundredths. Half of the rest is what it keeps clear of
/// the window's lower end, so the highest of them stands in the middle.
const HEADED_HIGHEST: f32 = 94.0;
/// What a select's menu keeps clear of the window's edge.
const SELECT_EDGE: f32 = 12.0;
/// The least height a select's menu is held to, however little room the
/// window leaves: a few rows to scroll through.
const SELECT_LEAST: f32 = 160.0;
/// The least width of a select's menu, hung from an opener narrower than a
/// row reads (the sheet's Add button).
const SELECT_NARROWEST: f32 = 240.0;

#[derive(Component, Default)]
pub(crate) struct Opening(pub(super) f32);

/// Remembers the open menu's animation progress across UI rebuilds so that
/// keyboard navigation or background updates do not restart its arrival motion.
#[derive(Resource, Default)]
pub(crate) struct MenuMemory {
    pub(super) menu: Option<ShellMenu>,
    pub(super) front_menu: bool,
    pub(super) opening: f32,
    /// The width and the height the open select's menu was held to when it
    /// was placed, for the menu a rebuild puts in its place to start with:
    /// it is then placed in its first frame, not measured twice.
    pub(super) select: Option<(f32, f32)>,
}

/// Draws `items` as the open menu hanging from `anchor`, with a scrim that
/// closes it, at the root of the tree.
pub(super) fn draw<'a>(
    commands: &mut Commands,
    root: Entity,
    kit: Kit,
    anchor: Entity,
    items: impl IntoIterator<Item = MenuItem<'a, Press>>,
) {
    hang(commands, root, kit, anchor, items, Over::Nothing);
}

/// [`draw`] with something to read over the items: `head`, which is spawned
/// already and takes no press. A sentence in it takes three lines in one
/// language and two in another, so on a phone the whole can be higher than the
/// window: it scrolls then, from `scroll`, where it was left.
pub(super) fn draw_headed<'a>(
    commands: &mut Commands,
    root: Entity,
    kit: Kit,
    anchor: Entity,
    head: Entity,
    items: impl IntoIterator<Item = MenuItem<'a, Press>>,
    scroll: &Scrolled,
) {
    let over = Over::Head(head, scroll.get(List::Menu));
    hang(commands, root, kit, anchor, items, over);
}

/// Draws `items` as the menu of the select `anchor` in a sheet: over the
/// sheet, as wide as the select and under its left edge, and scrolling
/// (from `scroll`, where it was left) where it holds more rows than the
/// window leaves room for. One of two dozen models is a list to read down,
/// not a field of chips.
pub(crate) fn draw_select<'a>(
    commands: &mut Commands,
    root: Entity,
    kit: Kit,
    anchor: Entity,
    items: impl IntoIterator<Item = MenuItem<'a, Press>>,
    scroll: &Scrolled,
) {
    hang(
        commands,
        root,
        kit,
        anchor,
        items,
        Over::Select(scroll.get(List::Menu)),
    );
}

/// What makes a menu more than its items, and how far it was scrolled.
#[derive(Clone, Copy)]
enum Over {
    Nothing,
    /// Something to read over them.
    Head(Entity, f32),
    /// The select it belongs to.
    Select(f32),
}

fn hang<'a>(
    commands: &mut Commands,
    root: Entity,
    kit: Kit,
    anchor: Entity,
    items: impl IntoIterator<Item = MenuItem<'a, Press>>,
    over: Over,
) {
    // A select's menu stands over the sheet its select is in.
    let select = matches!(over, Over::Select(_));
    let z = if select {
        tokens::z::SHEET + 2
    } else {
        tokens::z::POPOVER
    };
    let scrim = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(z - 1),
            Press::Shared(SharedPress::CloseMenu),
        ))
        .id();
    let menu = surfaces::menu(commands, kit, items);
    super::orders::items_of(commands, menu, &super::orders::MENU, "items");
    if let Over::Head(head, _) = over {
        commands.entity(menu).insert_children(0, &[head]);
    }
    commands.entity(menu).insert((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            max_height: if matches!(over, Over::Head(..)) {
                vh(HEADED_HIGHEST)
            } else {
                Val::Auto
            },
            flex_direction: FlexDirection::Column,
            min_width: kit.m.px(240.0),
            row_gap: kit.m.px(3.0),
            padding: UiRect::all(kit.m.px(8.0)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(tokens::RADIUS_CONTROL)),
            ..default()
        },
        MenuAnchor(anchor),
        Unplaced,
        Opening::default(),
        UiTransform::from_translation(Val2::px(0.0, -5.0)),
        Visibility::Hidden,
        GlobalZIndex(z),
    ));
    commands.entity(root).add_children(&[scrim, menu]);
    let (Over::Head(_, left_at) | Over::Select(left_at)) = over else {
        return;
    };
    // The bar is no child of the menu (a scrolling node's children scroll
    // with it): it stands at the root and `place` puts it at the menu's
    // right edge, off the window until then.
    let bar = super::scrollbars::track(commands, menu, false);
    commands.entity(bar).insert((
        super::scrollbars::OnlyWhenNeeded,
        super::scrollbars::StableGutter,
        Visibility::Hidden,
        GlobalZIndex(z + 1),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: px(-100),
            top: px(0),
            width: px(MENU_BAR),
            height: px(0),
            border_radius: BorderRadius::all(px(MENU_BAR * 0.5)),
            ..default()
        },
    ));
    commands.entity(root).add_child(bar);
    commands.entity(menu).insert((
        ScrollingMenu { bar },
        Scrollable(List::Menu),
        ScrollPosition(Vec2::new(0.0, left_at)),
    ));
    if select {
        commands.entity(menu).insert(SelectMenu);
    }
    commands.queue(move |world: &mut World| {
        let open = world.get_resource::<LobbyState>().and_then(|s| s.menu);
        let held = world
            .get_resource::<MenuMemory>()
            .filter(|memory| memory.menu == open)
            .and_then(|memory| memory.select);
        if let Some(mut node) = world.get_mut::<Node>(menu) {
            node.overflow = Overflow::scroll_y();
            if let Some((width, height)) = held {
                node.min_width = px(width);
                node.max_height = px(height);
            }
        }
    });
}

/// Layout has already run. Move the whole measured menu, including text
/// and hit targets, by the same physical offset for this frame.
pub(super) fn translate_tree(
    transforms: &mut Query<&mut UiGlobalTransform>,
    children: &Query<&Children>,
    entity: Entity,
    delta: Vec2,
) {
    if delta == Vec2::ZERO {
        return;
    }
    for target in std::iter::once(entity).chain(children.iter_descendants(entity)) {
        if let Ok(mut t) = transforms.get_mut(target) {
            *t = UiGlobalTransform::from(bevy::math::Affine2 {
                matrix2: t.matrix2,
                translation: t.translation + delta,
            });
        }
    }
}

/// Where a menu's upper edge stands: `below` its opener, `above` it where it
/// would end lower than it may, and over it where neither side has the room.
fn upper_edge(below: f32, above: f32, lowest: f32) -> f32 {
    if below > lowest && above >= 0.0 {
        above
    } else {
        below.min(lowest.max(0.0))
    }
}

/// Places each unplaced menu under its anchor's right edge, flipped above it
/// when it would leave the window, and shows it in the same frame.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn place(
    mut commands: Commands,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    mut menus: Query<
        (
            Entity,
            &MenuAnchor,
            &ComputedNode,
            &mut Node,
            &mut Visibility,
            &UiTransform,
            Has<SelectMenu>,
            Option<&ScrollingMenu>,
        ),
        With<Unplaced>,
    >,
    mut bars: Query<&mut Node, (Without<Unplaced>, With<bevy::ui_widgets::Scrollbar>)>,
    mut memory: ResMut<MenuMemory>,
    children: Query<&Children>,
    mut tree: ParamSet<(
        Query<(&ComputedNode, &UiGlobalTransform), Without<Unplaced>>,
        Query<&mut UiGlobalTransform>,
    )>,
) {
    let Some(window) = windows.iter().next() else {
        return;
    };
    let (width, height) = crate::hud::scale::desktop_dimensions(window, ui.as_deref());
    for (entity, anchor, computed, mut node, mut shown, transform, select, scrolls) in &mut menus {
        let anchor_info = {
            let anchors = tree.p0();
            anchors.get(anchor.0).ok().map(|(at, place)| {
                (
                    at.size() * at.inverse_scale_factor,
                    place.translation * at.inverse_scale_factor,
                )
            })
        };
        let Some((anchor_size, mid)) = anchor_info else {
            // The opener is gone: nothing to hang from.
            commands.entity(entity).try_remove::<Unplaced>();
            continue;
        };
        let scale = computed.inverse_scale_factor;
        let size = computed.size() * scale;
        if size.x <= 0.0 {
            continue; // not measured yet
        }
        let right = mid.x + anchor_size.x / 2.0;
        let below = mid.y + anchor_size.y / 2.0 + 4.0;
        if select {
            // As wide as its select, and no higher than the larger of the
            // rooms under and over it; measured again with those before it
            // is placed.
            let over = mid.y - anchor_size.y / 2.0 - 4.0;
            let room = (height - below).max(over) - SELECT_EDGE;
            let held = (anchor_size.x.max(SELECT_NARROWEST), room.max(SELECT_LEAST));
            if node.min_width != px(held.0) || node.max_height != px(held.1) {
                node.min_width = px(held.0);
                node.max_height = px(held.1);
                memory.select = Some(held);
                continue;
            }
        }
        let above = mid.y - anchor_size.y / 2.0 - 4.0 - size.y;
        let left = if select && anchor_size.x >= SELECT_NARROWEST {
            (mid.x - anchor_size.x / 2.0).clamp(0.0, (width - size.x).max(0.0))
        } else {
            (right - size.x).clamp(0.0, (width - size.x).max(0.0))
        };
        let clear = if scrolls.is_some() && !select {
            height * (100.0 - HEADED_HIGHEST) / 200.0
        } else {
            0.0
        };
        let top = upper_edge(below, above, height - clear - size.y);
        if node.left != px(left) || node.top != px(top) {
            node.left = px(left);
            node.top = px(top);
            if scale > 0.0 {
                let mut transforms = tree.p1();
                if let Ok(cur_at) = transforms.get(entity) {
                    let cur_min = cur_at.translation * scale - size * 0.5;
                    let arrival = match transform.translation.y {
                        Val::Px(y) => y,
                        _ => 0.0,
                    };
                    let delta = (Vec2::new(left, top + arrival) - cur_min) / scale;
                    translate_tree(&mut transforms, &children, entity, delta);
                }
            }
        }
        if let Some(menu) = scrolls
            && let Ok(mut bar) = bars.get_mut(menu.bar)
        {
            bar.left = px(left + size.x - MENU_BAR - 3.0);
            bar.top = px(top + 8.0);
            bar.height = px((size.y - 16.0).max(0.0));
        }
        *shown = Visibility::Inherited;
        commands.entity(entity).try_remove::<Unplaced>();
    }
}

/// One menu item, its press, no key cap.
pub(crate) fn item(text: &str, press: Press) -> MenuItem<'_, Press> {
    MenuItem {
        glyph: None,
        text,
        keys: None,
        destructive: false,
        action: press,
    }
}

/// The destructive item, last after a rule.
pub(super) fn danger(text: &str, press: Press) -> MenuItem<'_, Press> {
    MenuItem {
        glyph: None,
        text,
        keys: None,
        destructive: true,
        action: press,
    }
}

/// Gentle arrival after placement, independent of the display refresh rate.
pub(super) fn animate(
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    state: Res<LobbyState>,
    mut memory: ResMut<MenuMemory>,
    mut menus: Query<(&mut Opening, &mut UiTransform, &Visibility)>,
) {
    if memory.menu != state.menu || memory.front_menu != state.front_menu {
        memory.menu = state.menu;
        memory.front_menu = state.front_menu;
        memory.opening = 0.0;
        memory.select = None;
    }
    for (mut opening, mut transform, visible) in &mut menus {
        if opening.0 < memory.opening {
            opening.0 = memory.opening;
        }
        let next = if prefs.all().reduce_motion {
            1.0
        } else if *visible == Visibility::Hidden {
            opening.0
        } else {
            opening.0 + (1.0 - opening.0) * (1.0 - (-24.0 * time.delta_secs()).exp())
        };
        opening.0 = if next > 0.995 { 1.0 } else { next };
        memory.opening = opening.0;
        let translation = Val2::px(0.0, -5.0 * (1.0 - opening.0));
        if transform.translation != translation {
            transform.translation = translation;
        }
    }
}

/// Mark the currently selected option through both fill and a check mark.
pub(crate) fn selected(commands: &mut Commands, wanted: Press) {
    commands.queue(move |world: &mut World| {
        let row = world
            .query::<(Entity, &Press, &Role)>()
            .iter(world)
            .find(|(_, action, role)| **action == wanted && **role == Role::MenuItem)
            .map(|(id, _, _)| id);
        let Some(row) = row else {
            return;
        };
        world.entity_mut(row).insert((
            BackgroundColor(tokens::SELECTED),
            crate::ambience::Feel::tinting_to(tokens::SELECTED, tokens::PRIMARY),
        ));
        let icon = world
            .get::<Children>(row)
            .and_then(|children| children.iter().next())
            .and_then(|lead| world.get::<Children>(lead))
            .and_then(|children| children.iter().next());
        if let Some(icon) = icon
            && let Some(mut text) = world.get_mut::<Text>(icon)
        {
            text.0 = "\u{f00c}".into();
        }
    });
}

#[cfg(test)]
mod tests;
