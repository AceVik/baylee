//! The shelf's standing orders and the hidden Traitor's local switch.
//!
//! They stood in the answers' row until 26.12.2026, and only while this seat
//! was not asked: the moment it was, they were gone and "Skip turn" stood
//! under the pointer that had come to turn them off. They are the left half
//! of the row at the shelf's right end now ([`super::tray`]), icons like the
//! doors beside them, and there as long as this player has a seat in a live
//! game. No question moves them.
//!
//! The two pass switches are standing orders of the account
//! (`prefs::AutoRules::skip_opponent_turns` and `pass_stack`), the same two
//! the settings list under *Automation* and the keymap has a row for, so a
//! press here and one there are one write. What they pass and what they never
//! answer is `automation::auto_answer`'s, and `docs/keyboard-map/turn.md`
//! §Automation says why that is safe to leave on.
//!
//! A mouse is answered on the **press**, and the press is read before the
//! standing orders act on the same frame (`run_autopilot`): off is off from
//! there on. A finger is answered when it lifts, because one that rests asks
//! what the switch is ([`crate::ui_button::TouchHelp`]) and must not have
//! pressed it by then; what it rests on passes nothing meanwhile ([`Resting`]).

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;
use crate::ui_button::{Clicks, TouchHelp};
use baylee_client_core::prefs::{AutoRule, AutoRules};
use bevy::a11y::AccessibilityNode;
use bevy::ecs::system::SystemParam;
use bevy::picking::events::PointerPress;
use bevy::picking::pointer::PointerButton;
use bevy::ui::Pressed;

/// The two switches, in the order the shelf draws them.
pub(in crate::hud) const SWITCHES: [AutoRule; 2] =
    [AutoRule::SkipOpponentTurns, AutoRule::PassStack];

/// A standing order or a stop that belongs to this game alone.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum ShelfSwitch {
    /// One of the account's two standing orders.
    Order(AutoRule),
    /// Hold priority whenever the player can turn their card up.
    KeepRevealReady,
}

// The control names are also read by the table harness.
impl std::fmt::Debug for ShelfSwitch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Order(rule) => write!(f, "ShelfSwitch({rule:?})"),
            Self::KeepRevealReady => f.write_str("ShelfSwitch(KeepRevealReady)"),
        }
    }
}

impl Duel {
    /// The switch is there between questions, even on another player's turn.
    pub(crate) fn reveal_switch(&self) -> Option<bool> {
        let view = self.view.as_ref()?;
        (stand(self)
            && view.my_role == Some(baylee_core::preset::Role::Traitor)
            && view.table?.roles?.revealed.is_none())
        .then_some(self.keep_reveal_ready)
    }

    pub(crate) fn toggle_reveal_switch(&mut self) {
        if let Some(on) = self.reveal_switch() {
            self.keep_reveal_ready = !on;
        }
    }
}

/// The switches and what they were last drawn for. The row outlives every
/// rebuild around it, and what a press changes is written into it in place.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct SwitchPair {
    lang: Lang,
    controls: Controls,
    reveal: Option<bool>,
}

/// Between the switches and the doors: wider than between two doors, because
/// what a switch does goes on after the press.
const PAIR_GAP: f32 = 14.0;

/// The small one on the stack's mark.
const CORNER_PT: f32 = 7.5;

/// How far the stack's mark steps aside for the small one, so that the two
/// stand in the middle of their button together: twice the step, since it is
/// the padding of what is centred.
const ASIDE: Vec2 = Vec2::new(6.0, 4.0);

/// Whether the switches stand: this player has a seat in a game that goes on.
/// Whose turn it is and what is asked is not looked at.
pub(super) fn stand(duel: &Duel) -> bool {
    duel.view.is_some()
        && duel.ending().is_none()
        && duel.replay.is_none()
        && !duel.watching
        && !duel.my_seat_eliminated()
}

/// How the two stand: in the doors' row.
fn root_node() -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        column_gap: px(icons::ICON_GAP),
        // The row's own gap makes up the rest of the wider one.
        margin: UiRect::right(px(PAIR_GAP - icons::ICON_GAP)),
        ..default()
    }
}

/// What the two take of the row, with the gap that parts them from the doors.
pub(super) fn width(controls: Controls, reveal: bool) -> f32 {
    let gaps = if reveal { 2.0 } else { 1.0 };
    (gaps + 1.0) * controls.icon() + gaps * icons::ICON_GAP + PAIR_GAP
}

/// What each switch is called: shorter than its row in the settings.
pub(super) const fn name(rule: ShelfSwitch) -> Phrase {
    match rule {
        ShelfSwitch::KeepRevealReady => Phrase::KeepRevealReady,
        ShelfSwitch::Order(AutoRule::SkipOpponentTurns) => Phrase::AutoPassTurnsSwitch,
        ShelfSwitch::Order(_) => Phrase::AutoPassStackSwitch,
    }
}

/// What each does, in one sentence.
const fn does(rule: ShelfSwitch) -> Phrase {
    match rule {
        ShelfSwitch::KeepRevealReady => Phrase::KeepRevealReadyHint,
        ShelfSwitch::Order(AutoRule::SkipOpponentTurns) => Phrase::AutoPassTurnsHint,
        ShelfSwitch::Order(_) => Phrase::AutoPassStackHint,
    }
}

/// A switch's tooltip and its accessible name: whether it is on and what a
/// press does, then what the order is.
pub(super) fn words(
    lang: Lang,
    rule: ShelfSwitch,
    on: bool,
    key: Option<&str>,
) -> (crate::hud::Hint, AccessibilityNode) {
    let state = if on {
        Phrase::ShelfTipOn
    } else {
        Phrase::ShelfTipOff
    };
    let says = format!("{}\n{}", state.text(lang), does(rule).text(lang));
    let (hint, mut spoken) = icons::tip(lang, name(rule).text(lang), key, &says);
    spoken.set_role(accesskit::Role::Switch);
    spoken.set_toggled(accesskit::Toggled::from(on));
    (hint, spoken)
}

/// Stands the switches in the row at the shelf's right end, takes them away
/// with the seat, and writes a switch's state into it wherever it was
/// changed: here, in the settings or by a key.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a Bevy system
pub fn sync_switches(
    mut commands: Commands,
    duel: Res<Duel>,
    fonts: Res<UiFonts>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    prefs: Res<crate::prefs::Prefs>,
    ui: Option<Res<UiScale>>,
    input: Option<Res<crate::shellkit::InputClass>>,
    strip: Query<Entity, With<tray::TrayStrip>>,
    mut pair: Query<(Entity, &mut SwitchPair)>,
    mut switches: Query<(
        &ShelfSwitch,
        &mut crate::hud::Hint,
        &mut AccessibilityNode,
        &mut Node,
        &mut BorderColor,
        &mut Feel,
        &Children,
    )>,
    mut inks: Query<&mut TextColor>,
) {
    let Ok(strip) = strip.single() else {
        return;
    };
    let standing = pair.single_mut().ok();
    let controls = Controls::of(&duel, input.as_deref(), ui.as_deref());
    // A phone has them in its menu.
    if !stand(&duel) || controls.phone {
        if let Some((pair, _)) = standing {
            commands.entity(pair).try_despawn();
        }
        return;
    }
    let next = SwitchPair {
        lang: settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang)),
        controls,
        reveal: duel.reveal_switch(),
    };
    let said = |rule: ShelfSwitch| {
        let (on, action) = match rule {
            ShelfSwitch::Order(order) => (order.get(prefs.auto()), order.action()),
            ShelfSwitch::KeepRevealReady => (
                next.reveal.unwrap_or(false),
                Some(baylee_client_core::prefs::Action::KeepRevealReady),
            ),
        };
        let key = action.and_then(|action| icons::key(Some(&prefs), next.controls, action));
        (on, words(next.lang, rule, on, key.as_deref()))
    };
    match standing {
        Some((_, mut pair))
            if pair.controls == next.controls && pair.reveal.is_some() == next.reveal.is_some() =>
        {
            if !pair.set_if_neq(next) && !prefs.is_changed() {
                return;
            }
            for (&rule, mut hint, mut spoken, mut node, mut edge, mut feel, marks) in &mut switches
            {
                let (on, (words, name)) = said(rule);
                if !hint.set_if_neq(words) {
                    continue;
                }
                let look = Look::lit(on);
                *spoken = name;
                node.border = UiRect::all(px(look.rim()));
                *edge = BorderColor::all(look.edge());
                feel.base = look.ground();
                for mark in marks {
                    if let Ok(mut ink) = inks.get_mut(*mark) {
                        ink.set_if_neq(TextColor(look.ink()));
                    }
                }
            }
        }
        standing => {
            if let Some((pair, _)) = standing {
                commands.entity(pair).try_despawn();
            }
            let pair = commands.spawn((next, root_node(), Pickable::IGNORE)).id();
            for rule in SWITCHES
                .into_iter()
                .map(ShelfSwitch::Order)
                .chain(next.reveal.map(|_| ShelfSwitch::KeepRevealReady))
            {
                let (on, words) = said(rule);
                let button = switch(&mut commands, &fonts, next.controls, rule, on);
                commands.entity(button).insert(words);
                commands.entity(pair).add_child(button);
            }
            // Left of whatever doors stand already.
            commands.entity(strip).insert_children(0, &[pair]);
        }
    }
}

/// One switch, without its words.
fn switch(
    commands: &mut Commands,
    fonts: &UiFonts,
    controls: Controls,
    rule: ShelfSwitch,
    on: bool,
) -> Entity {
    let look = Look::lit(on);
    let stack = rule == ShelfSwitch::Order(AutoRule::PassStack);
    let mark = match rule {
        ShelfSwitch::KeepRevealReady => glyph::EYE,
        ShelfSwitch::Order(AutoRule::PassStack) => glyph::LIBRARY,
        ShelfSwitch::Order(_) => glyph::FORWARD_FAST,
    };
    let button = icons::icon_button(commands, fonts, controls, mark, look);
    commands.entity(button).insert(rule);
    if stack {
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.padding.right = px(ASIDE.x);
                node.padding.bottom = px(ASIDE.y);
            });
        let corner = icons::icon_ink(commands, fonts, glyph::FORWARD_FAST, CORNER_PT, look);
        // From the button's middle, which a ring twice as wide does not move,
        // and into the corner the stack's lowest card leaves open.
        commands.entity(corner).insert(Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(50),
            margin: UiRect::new(px(2), px(0), px(3), px(0)),
            ..default()
        });
        commands.entity(button).add_child(corner);
    }
    button
}

/// Flips a switch: a mouse's on its primary press, a finger's when it lifts
/// (the module's doc says why). A sheet or a menu standing over the shelf
/// takes the press itself, so nothing else has to be asked here.
pub fn press_switches(
    mut presses: MessageReader<PointerPress>,
    mut taps: Clicks<ShelfSwitch>,
    switches: Query<&ShelfSwitch>,
    parents: Query<&ChildOf>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut duel: ResMut<Duel>,
) {
    let mut toggle = |switch| match switch {
        ShelfSwitch::Order(rule) => rule.toggle(&mut prefs.edit().auto),
        ShelfSwitch::KeepRevealReady => duel.toggle_reveal_switch(),
    };
    for press in presses.read() {
        if press.button != PointerButton::Primary || press.pointer.id.is_touch() {
            continue;
        }
        if let Some(&rule) = crate::input::find_in_lineage(press.entity, &switches, &parents) {
            toggle(rule);
        }
    }
    for (pointer, rule) in taps.read_from() {
        if pointer.is_touch() {
            toggle(rule);
        }
    }
}

/// The switches a finger is on. Whether it means to press or to ask is known
/// when it lifts, and an order must not pass anything under it before that.
#[derive(SystemParam)]
pub struct Resting<'w, 's> {
    touch: Option<Res<'w, TouchHelp>>,
    under: Query<'w, 's, &'static ShelfSwitch, With<Pressed>>,
}

impl Resting<'_, '_> {
    /// Keep a reveal open also under a finger that may be turning the stop on.
    pub(crate) fn holds_reveal(&self, duel: &Duel) -> bool {
        use baylee_engine::choice::GrantedActionKind;
        let touching = self.touch.as_ref().is_some_and(|touch| touch.active())
            && self
                .under
                .iter()
                .any(|switch| *switch == ShelfSwitch::KeepRevealReady);
        crate::hud::granted_offers(duel)
            .iter()
            .any(|g| match g.effect {
                GrantedActionKind::ForcedTraitor { .. } => true,
                GrantedActionKind::RevealTraitor { .. } => duel.keep_reveal_ready || touching,
                _ => false,
            })
    }

    /// The standing orders as they hold right now.
    #[must_use]
    pub fn hold(&self, orders: &AutoRules) -> AutoRules {
        let mut orders = *orders;
        if self.touch.as_ref().is_some_and(|touch| touch.active()) {
            for &switch in &self.under {
                if let ShelfSwitch::Order(rule) = switch
                    && rule.get(&orders)
                {
                    rule.toggle(&mut orders);
                }
            }
        }
        orders
    }
}
