//! The hand as a drawer on a phone (DESIGN-v8 WA11; the rules in
//! `client-core::handdrawer`): the hand zone and the actions bar slide down
//! together until only the bar stands at the bottom edge, and the table
//! takes the height (`Canvas::with_drawer`). A tab on the bar's top edge,
//! at its right end,
//! says how many cards are in the hand and how many of them are castable;
//! a tap on it, a swipe up or down on it, or `I` opens and shuts the drawer.
//!
//! The slide goes through the client's own animation path: a fraction
//! eased over `SLIDE_SECS` (0.28 s) and written to the nodes' `UiTransform`
//! only while it moves; reduced motion is the cut. Nothing in the hand
//! moves under the finger: a press on a card that is sliding is the card's.
//! Elsewhere only a confirmed empty hand folds itself away. A new
//! card brings the row back without requiring any action.

use crate::shellkit::phone;
use crate::ui_button::UiButton;
use baylee_client_core::handdrawer::{eased, slide};
use baylee_client_core::tableview::TableFrame;
use bevy::prelude::*;

use crate::hud::{HandScroll, UiFonts, btn_radius, icon_tf, palette, tf_bold};
use crate::{Duel, DuelPhase};

pub mod carry;
mod title;

/// The tab on the actions bar's top edge.
#[derive(Component)]
pub struct HandTab;

/// How wide and tall the tab is, logical pixels: a 44-px target under the
/// finger is its hit area (`Touch`), the drawn tab a little smaller.
pub const TAB_W: f32 = 96.0;
const TAB_H: f32 = 22.0;

/// What the tab was last drawn from.
#[derive(Resource, Default, Clone, PartialEq, Debug)]
pub struct HandTabRevision {
    shown: bool,
    cards: usize,
    castable: usize,
    open: bool,
}

/// Whether the window is a phone's: the one frame with a drawer.
fn on_a_phone(windows: &Query<&Window>, ui: Option<&UiScale>) -> bool {
    windows.single().is_ok_and(|w| {
        TableFrame::of(
            crate::hud::scale::desktop_space(w, ui).x,
            crate::hud::scale::desktop_space(w, ui).y,
        ) == TableFrame::Phone
    })
}

/// How much of the hand still stands over the window's foot when a phone's
/// drawer is down: enough of each card to say its name and its cost, and the
/// air a playable one rises into.
pub const PEEK: f32 = phone::HAND + phone::HAND_AIR;

/// How far a hand that peeks stands over its own row, which leaves more air
/// over the cards than a phone has.
const LIFT: f32 = super::hand::HAND_HEADROOM - phone::HAND_AIR;

/// How much higher a card that can be played now stands in a hand that is
/// down, so it is seen without opening the hand.
const PLAYABLE_RAISE: f32 = phone::HAND_AIR - 1.0;

/// How far down the zone and the bar stand when the drawer is drawn
/// `shown` open and `keeps` of the hand stay up when it is shut: nothing
/// open, the rest of the cards' height shut.
#[must_use]
pub fn drop_at(shown: f32, keeps: f32) -> f32 {
    (crate::hud::HAND_ZONE_H - crate::hud::LEDGE_H - keeps) * (1.0 - eased(shown))
}

/// How much of the hand stays up when its drawer is shut: a player's own
/// cards peek on a phone, and a hand nobody plays from goes down whole.
pub(crate) fn keeps(duel: &Duel, phone: bool) -> f32 {
    if phone && !duel.watching && duel.replay.is_none() && !empty_hand(duel) {
        PEEK
    } else {
        0.0
    }
}

/// Whether the hand is down and only peeks: a tap on it opens it, and plays
/// nothing.
pub(crate) fn peeks(duel: &Duel) -> bool {
    duel.hand_keeps > 0.0 && !duel.hand_drawn_open
}

/// How far over its row a card of the hand stands while the hand is down: a
/// little further where it can be played now.
pub(crate) fn raise_of(duel: &Duel, object: baylee_core::ids::ObjectId) -> f32 {
    if duel.hand_keeps <= 0.0 || duel.hand_shown >= 1.0 {
        return 0.0;
    }
    let playable = duel.board.as_ref().is_some_and(|board| {
        board
            .hand
            .iter()
            .any(|card| card.id == object && (card.playable || card.reachable))
    });
    // The chosen card rises out of the row by itself: with both, the bar would
    // lie over its name.
    let chosen = duel.armed.as_ref().is_some_and(|a| a.object == object);
    let more = match (chosen, playable) {
        (true, _) => PLAYABLE_RAISE - super::hand::ARMED_RAISE,
        (false, true) => PLAYABLE_RAISE,
        (false, false) => 0.0,
    };
    -(LIFT + more) * (1.0 - eased(duel.hand_shown))
}

/// Never infer an empty hand from a missing view or a hidden hand. The
/// visible row and its seat's public count must both agree.
pub(crate) fn empty_hand(duel: &Duel) -> bool {
    !duel.watching
        && duel.replay.is_none()
        && duel.view.as_ref().is_some_and(|view| {
            let seat = duel.perspective.shown(view);
            crate::shown_hand(view, duel.perspective).is_empty()
                && view
                    .seats
                    .iter()
                    .any(|s| s.player == seat && s.hand_count == 0)
        })
}

/// One offset for the HUD and for the world-space plates that must clear it.
pub(crate) fn hand_drop(duel: &Duel, phone: bool) -> f32 {
    if phone || duel.watching || duel.replay.is_some() || duel.hand_drawn_open || empty_hand(duel) {
        drop_at(duel.hand_shown, keeps(duel, phone))
    } else {
        0.
    }
}

/// Where a phone's bar begins in a window `height` units high: it rides the
/// hand.
#[must_use]
pub fn bar_top(height: f32, duel: &Duel) -> f32 {
    let hand = crate::hud::HAND_ZONE_H - crate::hud::LEDGE_H - hand_drop(duel, true);
    height - (crate::hud::PHONE_FLOOR - PEEK + hand)
}

/// How high a phone's bar reaches where the hand comes to rest: over the
/// peeking cards, or over the whole hand while a question holds it open. A
/// sheet over the table stands on it and hides no question.
pub(crate) fn floor(duel: &Duel) -> f32 {
    if duel.hand_drawer_open() {
        crate::hud::PHONE_FLOOR - PEEK + crate::hud::HAND_ZONE_H - crate::hud::LEDGE_H
    } else {
        crate::hud::PHONE_FLOOR
    }
}

/// A node outside the HUD's tree that rides the drawer all the same: the
/// replay bar and its seat picker, which stand on the shelf's place.
#[derive(Component)]
pub struct RidesTheHand;

/// A node that might ride the drawer, as the slide reads it.
type Rider<'a> = (
    &'a Node,
    &'a mut UiTransform,
    Option<&'a ChildOf>,
    Has<HandScroll>,
    (Has<HandTab>, Has<RidesTheHand>),
);

/// Whether a node rides the drawer: the hand zone, the tab, and every panel
/// of the HUD's that stands on the hand zone's top — the actions bar, the
/// players' and the pool's strips, the tray's row, the burger's menu, the
/// drawer of answers, the log's panel: a node of the HUD's own whose bottom
/// is pinned from the bar's bottom up to a strip's height over the zone,
/// and whose top is free. Read off the node, so a panel added on the bar
/// later rides it too; a dialog pinned top and bottom does not.
#[must_use]
pub fn rides(node: &Node, on_the_hud: bool, scroll: bool, tab: bool) -> bool {
    if scroll || tab {
        return true;
    }
    let Val::Px(bottom) = node.bottom else {
        return false;
    };
    let low = crate::hud::HAND_ZONE_H - crate::hud::LEDGE_H - 1.0;
    let high = crate::hud::HAND_ZONE_H + RIDE_REACH;
    on_the_hud
        && node.position_type == PositionType::Absolute
        && node.top == Val::Auto
        && (low..=high).contains(&bottom)
}

/// How far over the hand zone's top a panel may be pinned and still ride
/// it: a strip's height and its lip.
const RIDE_REACH: f32 = 48.0;

/// What of a frame says that the player is done with the open hand.
#[derive(Default)]
pub struct InHand {
    cards: usize,
    paying: bool,
}

impl InHand {
    fn of(duel: &Duel) -> Self {
        Self {
            cards: duel.view.as_ref().map_or(0, |view| view.hand.len()),
            paying: duel.armed.is_some() || duel.drafting(),
        }
    }

    /// A card has left the hand, or the player has begun to pay for one: the
    /// table is what is looked at next, the lands above all.
    fn lets_it_sink(&self, before: &Self) -> bool {
        self.cards < before.cards || (self.paying && !before.paying)
    }
}

/// Slides the drawer toward where it stands and writes the zone's, the
/// bar's and the tab's place while it moves. Writes nothing at rest.
///
/// A replay folds the hand on every frame, a desktop's too: it is open
/// where the perspective shows a hand and the viewer has not folded it
/// (`replay_bar::BarUi::hand_open`), and the table takes the height.
#[allow(clippy::needless_pass_by_value, clippy::too_many_arguments)] // a Bevy system
pub fn slide_the_hand(
    mut duel: ResMut<Duel>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    mut nodes: Query<Rider>,
    huds: Query<(), With<crate::hud::HudRoot>>,
    phase: Option<Res<State<DuelPhase>>>,
    bar: Option<Res<crate::hud::replay_bar::BarUi>>,
    mut before: Local<InHand>,
) {
    let phone = on_a_phone(&windows, ui.as_deref());
    let now = InHand::of(&duel);
    if phone && now.lets_it_sink(&before) {
        duel.hand_drawer.swipe(false);
    }
    *before = now;
    // Open while the table is still being prepared under its cover: the
    // entrance shows the whole screen as it will first be played.
    let playing =
        phase.is_some_and(|p| matches!(p.get(), DuelPhase::Playing | DuelPhase::Finished));
    let spectator = duel.spectator_layout();
    let replay = duel
        .replay
        .as_ref()
        .map(|status| bar.as_deref().is_none_or(|bar| bar.hand_open(status)));
    let open = match replay {
        Some(open) => !playing || open,
        // Folded, unless an administrator reads every hand there
        // (`hud::administrator`). A phone gives it the table's height only
        // when it is asked for.
        None if spectator => {
            !playing || (duel.shows_every_hand() && (!phone || duel.hand_drawer_open()))
        }
        None if !phone && empty_hand(&duel) => {
            !playing
                || baylee_client_core::handdrawer::needs_the_hand(
                    duel.view.as_ref(),
                    duel.interaction
                        .as_ref()
                        .map(baylee_client_core::Interaction::pending),
                )
        }
        None => !phone || !playing || duel.hand_drawer_open(),
    };
    if duel.hand_drawn_open != open {
        duel.hand_drawn_open = open;
    }
    let keeps = keeps(&duel, phone);
    if (duel.hand_keeps - keeps).abs() > f32::EPSILON {
        duel.hand_keeps = keeps;
    }
    let speed = prefs.as_ref().map_or(1., |p| p.all().motion_speed.factor());
    let still = !playing || prefs.is_some_and(|p| p.all().reduce_motion);
    let shown = slide(duel.hand_shown, open, time.delta_secs() * speed, still);
    if (shown - duel.hand_shown).abs() > f32::EPSILON {
        duel.hand_shown = shown;
    }
    let drop = hand_drop(&duel, phone);
    for (node, mut transform, parent, scroll, (tab, rider)) in &mut nodes {
        let on_the_hud = parent.is_some_and(|p| huds.contains(p.parent()));
        if !rider && !rides(node, on_the_hud, scroll, tab) {
            continue;
        }
        transform.set_if_neq(UiTransform {
            translation: Val2::px(0.0, drop),
            ..default()
        });
    }
}

/// How far a finger travels up or down over the hand for a swipe, in the
/// canvas's units.
const SWIPE: f32 = 28.0;

/// A swipe over a phone's hand: up opens it, down lets it sink. One across
/// is the row's own scroll (`touch::reading`), and a finger that reads a card
/// swipes nothing. A tap on the table over an open hand lets it sink too.
#[allow(clippy::needless_pass_by_value)] // a Bevy system
pub fn swipe_the_hand(
    touches: Option<Res<Touches>>,
    touched: Option<Res<crate::touch::Touched>>,
    hovers: Option<Res<bevy::picking::hover::HoverMap>>,
    panels: Query<(), With<Node>>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    mut duel: ResMut<Duel>,
) {
    let (Some(touches), Some(space)) = (
        touches,
        crate::hud::scale::window_space(&windows, ui.as_deref()),
    ) else {
        return;
    };
    if duel.hand_keeps <= 0.0 {
        return;
    }
    let scale = ui.map_or(1.0, |ui| ui.0.max(f32::EPSILON));
    let cards = space.y - crate::hud::HAND_ZONE_H + hand_drop(&duel, true) + crate::hud::LEDGE_H;
    for touch in touches.iter_just_released() {
        if duel.hand_carried {
            continue;
        }
        let reads = touched
            .as_ref()
            .is_some_and(|touched| touched.reading.read_by(touch.id()));
        let way = touch.distance() / scale;
        let finger = bevy::picking::pointer::PointerId::Touch(touch.id());
        let on_the_table = || {
            let hits = hovers.as_ref().and_then(|hovers| hovers.get(&finger));
            hits.is_none_or(|hits| !hits.keys().any(|hit| panels.contains(*hit)))
        };
        if !reads
            && duel.hand_drawer_open()
            && way.length() < SWIPE * 0.5
            && touch.start_position().y / scale < cards - crate::hud::LEDGE_H
            && on_the_table()
        {
            duel.hand_drawer.swipe(false);
            continue;
        }
        if reads
            || touch.start_position().y / scale < cards
            || way.y.abs() < SWIPE
            || way.y.abs() < way.x.abs() * 1.2
        {
            continue;
        }
        duel.hand_drawer.swipe(way.y < 0.0);
    }
}

/// Registers the final drawer placement after every retained HUD tree has
/// been rebuilt. A newly spawned rider carries `UiTransform::default()`;
/// placing it before that rebuild would show a folded hand open for one frame.
pub fn register(app: &mut App) {
    app.add_systems(
        Update,
        (carry::carry_a_card, swipe_the_hand, carry::forget_the_carry)
            .chain()
            .after(crate::input::pointer)
            .run_if(not(in_state(DuelPhase::Closed))),
    );
    app.add_systems(
        Update,
        (title::name_the_hand_anew, title::title_the_hand)
            .chain()
            .after(crate::hud::sync_overlay)
            .run_if(not(in_state(DuelPhase::Closed))),
    );
    app.add_systems(
        PostUpdate,
        (crate::hud::apply_hand_scroll, slide_the_hand)
            .chain()
            .before(bevy::ui::UiSystems::Prepare)
            .run_if(not(in_state(DuelPhase::Closed))),
    );
}

/// Stands the tab on a phone and takes it down elsewhere; rebuilt only when
/// what it says changes.
#[allow(clippy::needless_pass_by_value, clippy::too_many_arguments)] // a Bevy system
pub fn sync_hand_tab(
    mut commands: Commands,
    phase: Option<Res<State<DuelPhase>>>,
    fonts: Option<Res<UiFonts>>,
    duel: Res<Duel>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    mut revision: ResMut<HandTabRevision>,
    standing: Query<Entity, With<HandTab>>,
    outside: Option<Res<crate::outside::OuterKeys>>,
) {
    // Down while the settings cover the table (`lobby::table_settings`).
    let up = phase.is_some_and(|p| !matches!(p.get(), DuelPhase::Closed))
        && !outside.is_some_and(|o| o.settings_over_table || o.profile);
    // A hand that peeks is its own tab.
    let next = if up && on_a_phone(&windows, ui.as_deref()) && duel.hand_keeps <= 0.0 {
        let hidden = duel.administrator.as_ref().and_then(|a| a.shown());
        let cards = match hidden {
            Some(hidden) => hidden.seats.iter().map(|seat| seat.hand.len()).sum(),
            None => duel.view.as_ref().map_or(0, |v| v.hand.len()),
        };
        HandTabRevision {
            // An empty drawer has nothing to open. Its tab would take a
            // press just above the button that sends the answer.
            shown: hidden.is_some()
                || (!duel.my_seat_eliminated() && (!empty_hand(&duel) || duel.hand_drawer_open())),
            cards,
            castable: duel.castable_in_hand(),
            open: duel.hand_drawer_open(),
        }
    } else {
        HandTabRevision::default()
    };
    if *revision == next && (standing.iter().next().is_some() || !next.shown) {
        return;
    }
    revision.clone_from(&next);
    for e in &standing {
        commands.entity(e).try_despawn();
    }
    let Some(fonts) = fonts.filter(|_| next.shown) else {
        return;
    };
    let ground = palette::DIALOG.with_alpha(0.92);
    let tab = commands
        .spawn((
            HandTab,
            Node {
                position_type: PositionType::Absolute,
                // At the bar's right end: the players' strip stands along
                // its left and middle on a phone.
                bottom: px(crate::hud::HAND_ZONE_H),
                right: px(crate::hud::EDGE),
                width: px(TAB_W),
                height: px(TAB_H),
                column_gap: px(5.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::new(px(1), px(1), px(1), px(0)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(palette::DIALOG_LINE),
            palette::elevation_upward(),
            UiButton,
            crate::ambience::Feel::new(ground),
            GlobalZIndex(650),
        ))
        .observe(tab_down)
        .observe(tab_pressed)
        .id();
    let mut put = |text: String, font: TextFont, colour: Color| {
        let id = commands
            .spawn((Text::new(text), font, TextColor(colour), Pickable::IGNORE))
            .id();
        commands.entity(tab).add_child(id);
    };
    put(
        crate::hud::glyph::HAND.to_string(),
        icon_tf(&fonts, 10.0),
        palette::DIALOG_SOFT,
    );
    put(
        next.cards.to_string(),
        tf_bold(&fonts, 12.0),
        palette::DIALOG_INK,
    );
    if next.castable > 0 {
        // The castable ones in the playable gold the hand's halo is.
        put(
            format!("\u{b7} {}", next.castable),
            tf_bold(&fonts, 12.0),
            palette::ACTIVE,
        );
    }
    put(
        if next.open {
            crate::hud::glyph::CHEVRON_DOWN
        } else {
            crate::hud::glyph::CHEVRON_UP
        }
        .to_string(),
        icon_tf(&fonts, 10.0),
        palette::DIALOG_SOFT,
    );
}

/// Where the finger went down on the tab.
#[derive(Resource, Default)]
pub struct TabPress(Option<Vec2>);

fn tab_down(press: On<PointerPress>, mut at: ResMut<TabPress>) {
    at.0 = Some(press.pointer.position);
}

/// The tab let go of: a swipe up opens and down shuts — a travel of a third
/// of the tab's height or more —, a tap toggles. One handler, so a swipe is
/// never also a tap.
fn tab_pressed(mut click: On<PointerClick>, mut at: ResMut<TabPress>, mut duel: ResMut<Duel>) {
    click.propagate(false);
    let dy =
        at.0.take()
            .map_or(0.0, |down| click.pointer.position.y - down.y);
    if dy.abs() >= swipe_travel() {
        duel.hand_drawer.swipe(dy < 0.0);
    } else {
        duel.toggle_hand_drawer();
    }
}

/// How far a finger travels on the tab for a swipe, logical pixels.
#[must_use]
pub const fn swipe_travel() -> f32 {
    TAB_H / 3.0
}
