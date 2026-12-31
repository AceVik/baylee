//! What is said at the table while its chat is shut: a speech bubble at the
//! chat's button in the tray, with who and the first words. It comes up softly,
//! stands a moment, longer under the pointer, and goes; the button's count is
//! what stays. The one notice of a table's messages in a game: the lane shows
//! none of them ([`super::from_the_chat`]).
//!
//! It stands over the hand's ledge and so never on its buttons, and a card under
//! it keeps its click.

#[allow(clippy::wildcard_imports)] // the lane's own vocabulary
use super::*;
use crate::hud::{HAND_ZONE_H, MenuAction, MenuButton, UI_SCALE, palette, tf_bold};
use crate::ui_button::{GivesWay, UiButton};
use baylee_client_core::i18n::ChatPhrase;
use baylee_protocol::social::Conv;
use bevy::picking::hover::{HoverMap, Hovered, PreviousHoverMap};
use bevy::ui::UiGlobalTransform;

/// How long it stands, comes and goes, in seconds.
const STANDS: f32 = 5.0;
const COMES: f32 = 0.22;
const GOES: f32 = 0.18;
/// Its greatest width, and its corners.
const WIDTH: f32 = 264.0;
const CORNER: f32 = 9.0;
/// The side of the square whose corner is its tail, and how far that reaches.
const TAIL: f32 = 12.0;
const REACH: f32 = 8.0;

/// The bubble, and what it says.
#[derive(Resource, Default)]
pub(crate) struct Bubble {
    said: Option<Said>,
    drawn: Option<Look>,
    parts: Option<Parts>,
    phone: Option<card::Card>,
}

struct Parts {
    words: Entity,
    clip: Entity,
    disc: Entity,
    handle: Option<String>,
    count: Entity,
}

struct Said {
    toast: ChatToast,
    /// How many messages it stands for, this one included.
    count: u32,
    /// How long it still stands, and how much of it is to be seen.
    left: f32,
    shown: f32,
}

/// What it was drawn from.
#[derive(Clone, PartialEq)]
struct Look {
    toast: ChatToast,
    count: u32,
    lang: Lang,
    quote: bool,
    m: ShellMetrics,
    at: Place,
}

/// Where it stands: from the window's right edge and foot, and its tail from
/// its own right end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    pub(super) right: f32,
    pub(super) bottom: f32,
    pub(super) tail: f32,
}

/// A press on it opens the chat.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SpeechBubble;

/// The colours of a part of it, before it fades.
#[derive(Component, Clone, Copy)]
pub(super) struct Full {
    ground: Option<Color>,
    edge: Option<Color>,
    ink: Option<Color>,
}

/// Whether this is about the table's own conversation, or the team's.
pub(super) fn is_the_tables(about: &About) -> bool {
    matches!(about, About::Chat(Conv::Table { .. } | Conv::Team { .. }))
}

/// The lane starts its IDs at one. Zero belongs to the table bubble.
pub(super) const TABLE_MESSAGE: u64 = 0;
impl Bubble {
    pub(super) fn remaining(&self) -> Option<f32> {
        self.said.as_ref().map(|said| said.left / STANDS)
    }

    pub(super) fn dismiss(&mut self) {
        self.said = None;
    }

    /// Says it, and counts on where it still says the one before.
    pub(super) fn say(&mut self, toast: ChatToast) {
        let before = self.said.take().filter(|said| said.left > 0.0);
        self.said = Some(Said {
            toast,
            count: before.as_ref().map_or(0, |said| said.count) + 1,
            left: STANDS,
            shown: before.map_or(0.0, |said| said.shown),
        });
    }

    /// Takes it away once what it says is read, or the table is left.
    pub(super) fn settle(&mut self, gone: impl Fn(&About) -> bool) {
        if self
            .said
            .as_ref()
            .is_some_and(|said| gone(&said.toast.about))
        {
            self.said = None;
        }
    }
}

/// Where it stands over the chat's button on a canvas of this size.
pub(super) fn place(button: Rect, canvas: Vec2) -> Place {
    let right = crate::hud::EDGE;
    let foot = canvas.y - button.min.y + REACH + 1.0;
    let tail = canvas.x - right - button.center().x - TAIL / 2.0;
    Place {
        right,
        bottom: foot.max(HAND_ZONE_H + 2.0).round(),
        tail: tail.clamp(CORNER, WIDTH - CORNER - TAIL).round(),
    }
}

/// Its time: it runs while nobody points at it.
pub(super) fn step(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    pointed: Query<&Hovered, With<SpeechBubble>>,
    notices: Res<Notices>,
    mut bubble: ResMut<Bubble>,
) {
    let Some(said) = bubble.bypass_change_detection().said.as_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    if notices.hidden_bubble.is_none()
        && (!notices.on_glass || notices.lane.up(notices.held).next().is_none())
        && !pointed.iter().any(|over| over.0)
        && notices.pressed.is_none()
    {
        said.left -= dt;
    }
    said.shown = match (said.left > 0.0, still) {
        (true, true) => 1.0,
        (false, true) => 0.0,
        (true, false) => (said.shown + dt / COMES).min(1.0),
        (false, false) => said.shown - dt / GOES,
    };
    if said.left <= 0.0 && said.shown <= 0.0 {
        bubble.said = None;
    }
}

/// What is no part of the interface: a card or a pile on the table.
type OnTheTable = (Without<Node>, Without<TextSpan>, Without<Window>);

/// Opens the chat on what it says. A card or a pile that lies under the
/// pointer has the click, and it is not taken twice; a button of the game has
/// it already ([`GivesWay`]).
pub(super) fn presses(
    mut clicks: Clicks<SpeechBubble>,
    (now, before): (Option<Res<HoverMap>>, Option<Res<PreviousHoverMap>>),
    things: Query<(), OnTheTable>,
    hand: Query<(), With<crate::hud::HandCardVisual>>,
    mut host: Option<ResMut<SocialHost>>,
    mut ui: Option<ResMut<ChatUi>>,
    mut bubble: ResMut<Bubble>,
) {
    if clicks.read().is_empty() {
        return;
    }
    // A finger is gone from the map of the frame it lets go in.
    let under = now
        .iter()
        .flat_map(|map| map.values())
        .chain(before.iter().flat_map(|map| map.values()))
        .flat_map(|over| over.keys())
        .any(|entity| things.contains(*entity) || hand.contains(*entity));
    if under && bubble.phone.is_none() {
        return;
    }
    if let Some(said) = bubble.said.take() {
        go(
            &said.toast.about,
            host.as_deref_mut(),
            ui.as_deref_mut(),
            None,
        );
    }
}

/// Draws it at the button, when what it says or the button's place changes.
#[allow(clippy::too_many_arguments)] // a Bevy system: the bubble, its button and what it is drawn with
pub(super) fn draw(
    mut commands: Commands,
    mut bubble: ResMut<Bubble>,
    host: Option<Res<SocialHost>>,
    fonts: Option<Res<UiFonts>>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    input: Option<Res<crate::shellkit::InputClass>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    buttons: Query<(&MenuButton, &ComputedNode, &UiGlobalTransform)>,
    roots: Query<Entity, With<SpeechBubble>>,
    notices: Res<Notices>,
) {
    let machine = host.as_deref().and_then(SocialHost::machine);
    let window = windows.iter().next();
    let phone = notices.on_glass;
    let button = buttons
        .iter()
        .find(|(button, node, _)| button.action == MenuAction::ToggleChat && node.size().x > 0.0)
        .map(|(_, node, at)| {
            let scale = node.inverse_scale_factor();
            Rect::from_center_size(at.translation * scale, node.size() * scale)
        });
    let look = bubble
        .said
        .as_ref()
        .filter(|_| !phone || notices.lane.up(notices.held).next().is_none())
        .zip(
            button
                .or_else(|| phone.then_some(Rect::default()))
                .zip(window),
        )
        .map(|(said, (button, window))| Look {
            toast: said.toast.clone(),
            count: said.count,
            lang: settings.as_deref().map_or(Lang::En, |s| Lang::of(&s.lang)),
            quote: machine.is_none_or(|m| m.prefs().toast_text),
            m: notices.drawn.as_ref().map_or_else(
                || {
                    crate::update::overlay_metrics(
                        Some(window),
                        ui.as_deref(),
                        settings.as_deref(),
                        input.as_deref(),
                    )
                },
                |d| d.m,
            ),
            at: place(button, crate::hud::scale::space(window, ui.as_deref())),
        });
    if look == bubble.drawn && (look.is_none() || !roots.is_empty()) {
        return;
    }
    let Some(fonts) = fonts else {
        return;
    };
    let retain = bubble
        .drawn
        .as_ref()
        .zip(look.as_ref())
        .is_some_and(|(a, b)| {
            a.lang == b.lang
                && a.at == b.at
                && a.m == b.m
                && a.toast.about == b.toast.about
                && a.quote == b.quote
        })
        && !roots.is_empty();
    if !retain {
        for root in &roots {
            commands.entity(root).try_despawn();
        }
        bubble.parts = None;
        bubble.phone = None;
    }
    if let Some(look) = &look {
        let kit = Kit {
            fonts: &fonts,
            m: look.m,
            language: look.lang,
        };
        if phone {
            on_glass(&mut commands, kit, machine, look, &mut bubble.phone);
            bubble.drawn = Some(look.clone());
            return;
        }
        let who = machine
            .and_then(|m| m.toast_line(&look.toast, kit.language))
            .map(|(person, _)| person);
        let words = card::social(&mut commands, kit, machine, &look.toast);
        // The whole bubble is one press.
        commands.entity(words).insert(Pickable::IGNORE);
        if let Some(parts) = bubble.parts.as_mut() {
            commands.entity(parts.clip).add_child(words);
            commands.entity(parts.words).try_despawn();
            parts.words = words;
        } else {
            bubble.parts = Some(spawn(&mut commands, kit, look, words));
        }
        let parts = bubble.parts.as_mut().expect("bubble has its frame");
        parts.portrait(&mut commands, kit, who.as_ref());
        let count = if look.count > 1 {
            format!("+{}", look.count - 1)
        } else {
            String::new()
        };
        commands.entity(parts.count).insert(Text::new(count));
    }
    bubble.drawn = look;
}

/// On a phone the tray's chat button lives in a closed menu. Use the same
/// compact face and gestures as other notices, with the bubble's own clock.
fn on_glass(
    commands: &mut Commands,
    kit: Kit,
    machine: Option<&baylee_client_core::social::Social>,
    look: &Look,
    card: &mut Option<card::Card>,
) {
    let mut preview = Lane::default();
    preview.file(
        look.toast.about.clone(),
        What::Social(look.toast.clone()),
        false,
    );
    let mut item = preview.up(false).next().expect("one table message").clone();
    item.id = TABLE_MESSAGE;
    item.count = look.count;
    if let Some(face) = card {
        card::patch(commands, kit, machine, face, &item);
        card::fold(commands, face, look.count, 0, false);
        return;
    }
    let face = card::draw(commands, kit, machine, &item, false);
    let factor = kit.m.factor;
    commands
        .entity(face.root)
        .remove::<NoticePress>()
        .insert((
            SpeechBubble,
            Hovered::default(),
            crate::social::window::ChatSurface,
            movement::Plate(TABLE_MESSAGE),
            GlobalZIndex(0),
            ZIndex(1),
        ))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.position_type = PositionType::Absolute;
            n.right = Val::Percent(50.);
            n.width = px(280. * factor);
            n.margin.right = px(-140. * factor);
            n.top = px(8. * factor);
        });
    *card = Some(face);
}

impl Parts {
    fn portrait(
        &mut self,
        commands: &mut Commands,
        kit: Kit,
        who: Option<&baylee_protocol::social::Person>,
    ) {
        if self.handle.as_deref() == who.map(|p| p.handle.as_str()) {
            return;
        }
        commands.entity(self.disc).despawn_children();
        self.handle = who.map(|p| p.handle.clone());
        let Some(person) = who else { return };
        let face =
            crate::shellkit::avatar::disc(commands, kit.fonts, &person.handle, 40. * kit.m.factor);
        if person.guest {
            commands
                .entity(face)
                .insert(crate::lobby::ranked_profile::Guest);
        }
        commands.entity(face).insert((
            crate::social::person_link(person),
            Pickable {
                is_hoverable: true,
                should_block_lower: false,
            },
        ));
        commands.entity(self.disc).add_child(face);
    }
}

#[allow(clippy::too_many_lines)] // The plate, its contents and its tail.
fn spawn(commands: &mut Commands, kit: Kit, look: &Look, words: Entity) -> Parts {
    let said = commands
        .spawn((
            Node {
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                // Two lines, and nothing of a third.
                max_height: px_fixed((kit.m.small * UI_SCALE * 2.4).ceil()),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(words)
        .id();
    let root = commands
        .spawn((
            SpeechBubble,
            (UiButton, GivesWay),
            Hovered::default(),
            crate::social::window::ChatSurface,
            Node {
                position_type: PositionType::Absolute,
                right: px_fixed(look.at.right),
                bottom: px_fixed(look.at.bottom),
                max_width: px_fixed(WIDTH),
                min_width: px_fixed(look.at.tail + TAIL + CORNER),
                align_items: AlignItems::Center,
                column_gap: px_fixed(8.0),
                padding: UiRect::axes(px_fixed(11.0), px_fixed(7.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(CORNER)),
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_LINE),
            // On the table's own rung, under whatever the game puts up.
            GlobalZIndex(0),
            ZIndex(1),
            // What lies under it is asked as well.
            Pickable {
                should_block_lower: false,
                is_hoverable: true,
            },
        ))
        .id();
    let disc = commands
        .spawn((
            Node {
                width: kit.m.px(40.),
                height: kit.m.px(40.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(disc);
    if let About::Chat(Conv::Team { .. }) = look.toast.about {
        let team = commands
            .spawn((
                Text::new(ChatPhrase::TabTeam.text(kit.language)),
                tf_bold(kit.fonts, kit.m.small),
                TextColor(crate::social::rows::TEAM_INK),
                TextLayout::no_wrap(),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(team);
    }
    commands.entity(root).add_child(said);
    let count = commands
        .spawn((
            Text::default(),
            tf_bold(kit.fonts, kit.m.small),
            TextColor(palette::CANDLE),
            TextLayout::no_wrap(),
            Node {
                width: kit.m.px(28.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(count);
    let tail = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px_fixed(look.at.tail),
                bottom: px_fixed(-TAIL / 2.0),
                width: px_fixed(TAIL),
                height: px_fixed(TAIL),
                border: UiRect {
                    right: px_fixed(1.0),
                    bottom: px_fixed(1.0),
                    ..UiRect::ZERO
                },
                ..default()
            },
            UiTransform::from_rotation(Rot2::degrees(45.0)),
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_LINE),
            ZIndex(-1),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(tail);
    Parts {
        words,
        clip: said,
        disc,
        count,
        handle: None,
    }
}

type RestingBubble = (With<SpeechBubble>, Without<movement::Slide>);

type Part<'a> = (
    Option<&'a Full>,
    Option<&'a mut BackgroundColor>,
    Option<&'a mut BorderColor>,
    Option<&'a mut TextColor>,
    Option<&'a mut ImageNode>,
);

/// Lets every part of it come and go together: `bevy_ui` has no opacity for a
/// whole tree.
pub(super) fn fade(
    mut commands: Commands,
    bubble: Res<Bubble>,
    notices: Res<Notices>,
    mut roots: Query<(Entity, &mut UiTransform), RestingBubble>,
    children: Query<&Children>,
    mut parts: Query<Part>,
) {
    let Some(said) = &bubble.said else {
        return;
    };
    let alpha = said.shown.clamp(0.0, 1.0);
    let thin = |color: Color| color.with_alpha(color.alpha() * alpha);
    for (root, mut transform) in &mut roots {
        if notices.pressed.is_none() {
            transform.set_if_neq(UiTransform::from_translation(Val2::px(
                24. * (1. - alpha),
                0.,
            )));
        }
        for part in std::iter::once(root).chain(children.iter_descendants(root)) {
            let Ok((full, ground, edge, ink, picture)) = parts.get_mut(part) else {
                continue;
            };
            let full = full.copied().unwrap_or_else(|| {
                let full = Full {
                    ground: ground.as_ref().map(|c| c.0),
                    edge: edge.as_ref().map(|c| c.top),
                    ink: ink.as_ref().map(|c| c.0),
                };
                commands.entity(part).insert(full);
                full
            });
            if let Some(mut image) = picture
                && (image.color.alpha() - alpha).abs() > f32::EPSILON
            {
                image.color.set_alpha(alpha);
            }
            if let (Some(mut ground), Some(was)) = (ground, full.ground) {
                ground.set_if_neq(BackgroundColor(thin(was)));
            }
            if let (Some(mut edge), Some(was)) = (edge, full.edge) {
                edge.set_if_neq(BorderColor::all(thin(was)));
            }
            if let (Some(mut ink), Some(was)) = (ink, full.ink) {
                ink.set_if_neq(TextColor(thin(was)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Over the ledge with its buttons, inside the window, its tail on the
    /// chat's button, wherever that stands in the row.
    #[test]
    fn it_stands_over_the_ledge_with_its_tail_on_the_button() {
        for (w, h) in [(1280.0, 720.0), (1920.0, 1080.0), (900.0, 600.0)] {
            for from_right in [60.0, 120.0, 180.0] {
                let centre = Vec2::new(w - from_right, h - HAND_ZONE_H + 20.0);
                let button = Rect::from_center_size(centre, Vec2::splat(26.0));
                let at = place(button, Vec2::new(w, h));
                assert!(at.bottom >= HAND_ZONE_H, "never on the ledge: {at:?}");
                let tail = w - at.right - at.tail - TAIL / 2.0;
                assert!((tail - centre.x).abs() <= 1.0, "{tail} {centre}");
                assert!(at.right >= 0.0 && at.right + WIDTH <= w);
            }
        }
    }
}
