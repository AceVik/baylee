//! An absolute child of the composer. The results alone scroll.
mod card;
mod sheet;
use super::{ChatUi, Field, Kind, Social, offer, result, window};
use crate::hud::{UiFonts, glyph, icon_tf, tf, tf_bold};
use crate::social::{
    rows::Inks,
    zoom::{a_sheet, fpx, z, zpx},
};
use crate::ui_button::UiButton;
use baylee_client_core::{
    i18n::Lang,
    social::{ChatPhrase as P, ChatView, Suggest},
};
use bevy::{
    prelude::*,
    ui::{RelativeCursorPosition, ScrollPosition},
};
use window::{ChatPress, ChatSurface};

#[derive(Component)]
struct Overlay;
#[derive(Component)]
struct Selected;
#[derive(Component)]
struct Results;

pub(in crate::social) fn install(app: &mut App) {
    app.add_systems(Update, (super::loading::update, super::replays::watch));
    app.add_systems(Update, card::editions);
    app.add_systems(Update, super::decks::update);
    app.add_systems(Update, (super::faces::settings, super::faces::counts));
    app.add_systems(Update, super::stickers::animate);
    app.add_systems(PostUpdate, fit.before(bevy::ui::UiSystems::Prepare))
        .add_systems(
            PostUpdate,
            (reveal, inspect).after(bevy::ui::UiSystems::PostLayout),
        );
}

type CardRows<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ChatPress,
        &'static UiGlobalTransform,
        &'static ComputedNode,
    ),
    With<crate::social::rows::ChatCardLink>,
>;

// Pin the card on a deck row for a finger, keyboard or controller. The
// normal preview releases it as soon as the row leaves the panel.
fn inspect(
    mut ui: ResMut<ChatUi>,
    pinned: Option<ResMut<window::preview::Pinned>>,
    rows: CardRows,
) {
    let Some(pick) = ui.bypass_change_detection().inspect.take() else {
        return;
    };
    if let Some(mut pin) = pinned
        && ui.shown()
        && let Some((id, _, at, size)) = rows
            .iter()
            .find(|(_, press, ..)| matches!(press, ChatPress::Suggestion(p) if p == &pick))
    {
        let point = at.translation * size.inverse_scale_factor();
        pin.0 = pin.0.is_none_or(|(e, _)| e != id).then_some((id, point));
    }
}

// The parent of the composer contains the whole conversation, also in a room.
fn fit(
    mut panels: Query<(&ChildOf, &mut Node), With<Overlay>>,
    parents: Query<&ChildOf>,
    sizes: Query<&ComputedNode>,
) {
    for (parent, mut panel) in &mut panels {
        let Ok(column) = parents.get(parent.parent()) else {
            continue;
        };
        let Ok(size) = sizes.get(column.parent()) else {
            continue;
        };
        let height = size.size().y * size.inverse_scale_factor() * 0.72;
        if height > 0. && panel.height != px(height) {
            panel.height = px(height);
        }
    }
}

fn reveal(
    selected: Query<(Entity, &ComputedNode, &UiGlobalTransform), Added<Selected>>,
    parents: Query<&ChildOf>,
    mut lists: Query<(&mut ScrollPosition, &ComputedNode, &UiGlobalTransform), With<Results>>,
) {
    for (id, node, at) in &selected {
        let Some(list) = parents.iter_ancestors(id).find(|&e| lists.contains(e)) else {
            continue;
        };
        if let Ok((mut scroll, list, middle)) = lists.get_mut(list) {
            let by = crate::shellkit::focus::out_of_view((node, at), (list, middle));
            if by != 0. {
                scroll.y = (scroll.y + by).max(0.);
            }
        }
    }
}

#[derive(Default)]
pub(in crate::social) struct Mounted(Option<Parts>);

struct Parts {
    root: Entity,
    query: Entity,
    results: Entity,
    head: u64,
    text: String,
    rows: Vec<(u64, Entity)>,
    /// What a sheet's highlight moves over, each with its colour at rest.
    tiles: Vec<(Entity, Color)>,
    lit: Option<usize>,
    foot: Entity,
    last: Option<(u64, super::loading::Status)>,
}

struct Paint<'a> {
    status: super::loading::Status,
    fonts: &'a UiFonts,
    lang: Lang,
    inks: Inks,
    m: &'a Social,
    s: &'a Suggest,
    decks: Option<&'a super::decks::Book>,
    replays: Option<&'a super::replays::Selection>,
    stickers: Option<&'a super::stickers::Shelf>,
    picture: bool,
}

impl Mounted {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::social) fn sync(
        &mut self,
        c: &mut Commands,
        parent: Entity,
        fonts: &UiFonts,
        lang: Lang,
        m: &Social,
        ui: &ChatUi,
        inks: Inks,
    ) {
        let shown = ui.typing && ui.field == Field::Composer && ui.shown() && ui.sheet.is_none();
        let Some(s) = m.composer().suggestions().filter(|_| shown) else {
            if let Some(old) = self.0.take() {
                c.entity(old.root).try_despawn();
            }
            return;
        };
        let invite = offer(m).is_some() || s.kind == Kind::Invitation;
        let picture = ui.media_ready
            && crate::filepick::AVAILABLE
            && m.target_conv(m.composer().target())
                .is_some_and(|conv| m.media_allowed(&conv));
        let target = m
            .target_conv(m.composer().target())
            .map_or_else(String::new, |conv| {
                window::view_name(m, &ChatView::of(&conv), lang)
            });
        let head = window::key_of(&(
            s.kind,
            invite,
            picture,
            &target,
            lang.code(),
            a_sheet(),
            s.kind == Kind::Card && s.query.is_empty(),
            s.caption,
            s.reacting.is_some(),
        ));
        let draw = Paint {
            status: ui.links.status(),
            fonts,
            lang,
            inks,
            m,
            s,
            decks: ui.decks.as_ref(),
            replays: ui.share.as_ref(),
            stickers: ui.stickers.as_ref(),
            picture,
        };
        if self.0.as_ref().is_some_and(|p| p.head != head)
            && let Some(old) = self.0.take()
        {
            c.entity(old.root).try_despawn();
        }
        let parts = self
            .0
            .get_or_insert_with(|| draw.mount(c, parent, head, invite, &target));
        let mut text = s.query.text().to_owned();
        if !s.inline {
            text.insert(s.query.cursor(), '│');
        }
        if s.query.is_empty() {
            text.push_str(
                if s.caption {
                    P::LinkCaption
                } else {
                    P::LinkSearch
                }
                .text(lang),
            );
        }
        if parts.text != text {
            c.entity(parts.query).insert(Text::new(&text));
            parts.text = text;
        }
        let now = (m.revision(), draw.status);
        if parts.last != Some(now) {
            draw.rows(c, parts);
            parts.last = Some(now);
        }
    }
}

fn tab(kind: Kind) -> (char, P) {
    match kind {
        Kind::Card => (glyph::HAND, P::LinkCard),
        Kind::Deck => (glyph::LIBRARY, P::LinkDeck),
        Kind::Replay => (glyph::PLAY, P::LinkReplay),
        Kind::Player => (glyph::PERSON, P::LinkPlayer),
        Kind::Invitation => (glyph::FRIENDS, P::LinkInvite),
        Kind::Face => (glyph::HEART, P::LinkFaces),
        Kind::Sticker => (glyph::DIAMOND, P::LinkStickers),
    }
}

impl Paint<'_> {
    fn label(&self, c: &mut Commands, parent: Entity, text: &str, ink: Color, size: f32) -> Entity {
        let id = c
            .spawn((
                Text::new(text),
                TextLayout::no_wrap(),
                tf(self.fonts, z(size)),
                TextColor(ink),
                Node {
                    min_width: px(0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        c.entity(parent).add_child(id);
        id
    }

    fn button(
        &self,
        c: &mut Commands,
        parent: Entity,
        press: ChatPress,
        icon: char,
        ink: Color,
        bg: Color,
    ) -> Entity {
        let id = c
            .spawn((
                UiButton,
                press,
                Node {
                    min_width: fpx(44.),
                    height: fpx(44.),
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: zpx(4.),
                    border_radius: BorderRadius::all(zpx(8.)),
                    ..default()
                },
                BackgroundColor(bg),
                crate::ambience::Feel::tinting_to(bg, self.inks.accent.with_alpha(0.16)),
                children![(
                    Text::new(icon.to_string()),
                    icon_tf(self.fonts, z(11.)),
                    TextColor(ink),
                    Pickable::IGNORE
                )],
            ))
            .id();
        c.entity(parent).add_child(id);
        id
    }

    #[allow(clippy::too_many_lines)] // The panel's four fixed bands in reading order.
    fn mount(
        &self,
        c: &mut Commands,
        parent: Entity,
        head: u64,
        invite: bool,
        target: &str,
    ) -> Parts {
        let inks = self.inks;
        let root = c
            .spawn((
                Overlay,
                ChatSurface,
                RelativeCursorPosition::default(),
                Pickable::default(),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: percent(100),
                    left: px(0),
                    right: px(0),
                    height: Val::Vh(48.),
                    max_height: Val::Vh(72.),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::horizontal(zpx(6.)),
                    border: UiRect::all(px(1)),
                    overflow: Overflow::clip(),
                    border_radius: BorderRadius::top(zpx(crate::shellkit::tokens::RADIUS_PANEL)),
                    ..default()
                },
                BackgroundColor(inks.ground.with_alpha(1.)),
                crate::shellkit::glass::ground_of(
                    inks.hour.look(),
                    crate::shellkit::glass::Density::Solid,
                ),
                crate::shellkit::glass::rim_of(inks.hour.look()),
                crate::shellkit::surfaces::elevation_popover(),
                window::stacked(30),
            ))
            .id();
        c.entity(parent).add_child(root);
        let tabs = c
            .spawn(Node {
                height: fpx(44.),
                flex_shrink: 0.,
                column_gap: zpx(2.),
                ..default()
            })
            .id();
        c.entity(root).add_child(tabs);
        let kinds = if self.s.reacting.is_some() {
            &[Kind::Face][..]
        } else if matches!(self.s.kind, Kind::Face | Kind::Sticker) {
            &[Kind::Face, Kind::Sticker][..]
        } else {
            Kind::available(invite)
        };
        for &kind in kinds {
            let (sign, word) = tab(kind);
            let active = kind == self.s.kind;
            let ink = if active { inks.accent } else { inks.soft };
            let bg = if active {
                ink.with_alpha(0.12)
            } else {
                Color::NONE
            };
            let press = if self.s.reacting.is_some() {
                ChatPress::LinkSearch
            } else {
                ChatPress::LinkKind(kind)
            };
            let id = self.button(c, tabs, press, sign, ink, bg);
            c.entity(id).entry::<Node>().and_modify(|mut n| {
                n.flex_basis = px(0);
                n.flex_grow = 1.;
                n.overflow = Overflow::clip();
            });
            self.label(c, id, word.text(self.lang), ink, 11.);
            c.entity(id)
                .insert(crate::social::hint_bundle(word.text(self.lang)));
        }
        if self.picture
            && self.s.reacting.is_none()
            && !matches!(self.s.kind, Kind::Face | Kind::Sticker)
        {
            let label = crate::filepick::title().text(self.lang);
            let button = crate::social::sheet::button(
                c,
                self.fonts,
                label,
                crate::social::media::Press::Pick,
                false,
            );
            c.entity(button).insert(crate::social::hint_bundle(label));
            c.entity(tabs).add_child(button);
        }
        let top = c
            .spawn(Node {
                height: fpx(44.),
                flex_shrink: 0.,
                ..default()
            })
            .id();
        c.entity(root).add_child(top);
        let search = self.button(
            c,
            top,
            ChatPress::LinkSearch,
            glyph::MAGNIFIER,
            inks.accent,
            inks.field,
        );
        c.entity(search)
            .insert(crate::shellkit::pointer::Writable)
            .entry::<Node>()
            .and_modify(|mut n| {
                n.flex_grow = 1.;
                n.flex_shrink = 1.;
                n.justify_content = JustifyContent::Start;
                n.padding = UiRect::horizontal(zpx(10.));
            });
        let query = self.label(c, search, "", inks.ink, 13.);
        self.button(
            c,
            top,
            ChatPress::Share,
            glyph::CLOSE,
            inks.soft,
            Color::NONE,
        );
        let results = c
            .spawn((
                Results,
                crate::hud::Scrolls,
                ScrollPosition::default(),
                Node {
                    flex_grow: 1.,
                    min_height: px(0),
                    overflow: Overflow::scroll_y(),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
            ))
            .id();
        let foot = c
            .spawn(Node {
                height: zpx(24.),
                flex_shrink: 0.,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(zpx(8.)),
                border: UiRect::top(px(1)),
                ..default()
            })
            .insert(BorderColor::all(inks.line))
            .id();
        c.entity(root).add_children(&[results, foot]);
        let enter = self.label(c, foot, self.enter().text(self.lang), inks.accent, 11.);
        self.label(c, foot, target, inks.soft, 11.);
        Parts {
            root,
            head,
            query,
            results,
            text: String::new(),
            rows: Vec::new(),
            tiles: Vec::new(),
            lit: None,
            foot: enter,
            last: None,
        }
    }

    /// What Enter does with the highlighted result.
    fn enter(&self) -> P {
        if self.s.reacting.is_some() {
            P::FaceReact
        } else if matches!(self.s.kind, Kind::Card | Kind::Player | Kind::Face) {
            P::LinkInsert
        } else if matches!(self.s.kind, Kind::Deck | Kind::Replay) && !self.s.caption {
            P::LinkPreview
        } else {
            P::LinkSend
        }
    }

    /// Three bars stand where the first rows will.
    fn skeleton(&self, c: &mut Commands) -> Entity {
        let id = c
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: zpx(18.),
                padding: UiRect::all(zpx(14.)),
                ..default()
            })
            .id();
        for width in [65, 48, 59] {
            let bar = c
                .spawn((
                    Node {
                        width: percent(width),
                        height: zpx(12.),
                        border_radius: BorderRadius::all(zpx(5.)),
                        ..default()
                    },
                    BackgroundColor(self.inks.soft.with_alpha(0.13)),
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(id).add_child(bar);
        }
        id
    }

    fn rows(&self, c: &mut Commands, parts: &mut Parts) {
        let s = self.s;
        let ready = self.status == super::loading::Status::Ready;
        if ready && s.kind == Kind::Card && s.query.is_empty() {
            self.groups(c, parts);
            return;
        }
        if ready && !s.items.is_empty() && self.sheeted() {
            self.sheet(c, parts);
            return;
        }
        parts.tiles.clear();
        let count = if ready { s.items.len().max(1) } else { 1 };
        for (_, e) in parts.rows.drain(count.min(parts.rows.len())..) {
            c.entity(e).try_despawn();
        }
        for i in 0..count {
            let pick = if ready { result(self.m, i) } else { None };
            let lit = i == s.highlight;
            let edition = self.edition(i);
            let key = window::key_of(&(&pick, lit, self.status, edition));
            if parts.rows.get(i).is_some_and(|(k, _)| *k == key) {
                continue;
            }
            let id = if let Some(pick) = pick {
                let bg = if lit { self.inks.lit } else { Color::NONE };
                let row = c
                    .spawn((
                        UiButton,
                        ChatPress::Suggestion(pick.clone()),
                        Node {
                            height: fpx(44.),
                            flex_shrink: 0.,
                            align_items: AlignItems::Center,
                            padding: UiRect::horizontal(zpx(10.)),
                            overflow: Overflow::clip(),
                            border_radius: BorderRadius::all(zpx(8.)),
                            ..default()
                        },
                        BackgroundColor(bg),
                        crate::ambience::Feel::tinting_to(bg, self.inks.accent.with_alpha(0.2)),
                    ))
                    .id();
                if !self.card(c, row, &pick) {
                    self.portrait(c, row, i);
                    self.label(c, row, &pick.label, self.inks.ink, 13.);
                }
                if lit {
                    c.entity(row).insert(Selected);
                }
                row
            } else if self.status == super::loading::Status::Skeleton {
                self.skeleton(c)
            } else {
                let words = match self.status {
                    super::loading::Status::Failed => P::LinkError.text(self.lang),
                    super::loading::Status::Waiting => "",
                    _ => P::LinkEmpty.text(self.lang),
                };
                c.spawn((
                    Text::new(words),
                    tf(self.fonts, z(13.)),
                    TextColor(self.inks.soft),
                    Node {
                        margin: UiRect::all(Val::Auto),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id()
            };
            if let Some(slot) = parts.rows.get_mut(i) {
                c.entity(slot.1).try_despawn();
                *slot = (key, id);
            } else {
                parts.rows.push((key, id));
            }
            c.entity(parts.results).insert_child(i, id);
        }
    }

    fn edition(&self, i: usize) -> Option<(&str, usize)> {
        let baylee_client_core::social::SuggestItem::Card(slot) = self.s.items.get(i)? else {
            return None;
        };
        self.m.composer().edition(*slot)
    }

    fn portrait(&self, c: &mut Commands, row: Entity, i: usize) {
        use baylee_client_core::social::SuggestItem;
        if let Some(SuggestItem::Choice(index)) = self.s.items.get(i)
            && let Some(card) = self
                .decks
                .and_then(|book| book.cover(*index))
                .or_else(|| self.replays.and_then(|r| r.cover(*index)))
        {
            let art = crate::lobby::hover_of_index(card);
            let img = crate::lobby::thumbnails::spawn_sized(c, &art, zpx(28.), zpx(40.), zpx(3.));
            c.entity(row)
                .add_child(img)
                .insert((
                    art,
                    crate::social::rows::ChatCardLink {
                        card,
                        face: 0,
                        print: None,
                    },
                ))
                .entry::<Node>()
                .and_modify(|mut n| n.column_gap = zpx(8.));
        }
        if let Some(SuggestItem::Player(slot)) = self.s.items.get(i)
            && let Some(p) = self.m.composer().candidates().players.get(*slot)
        {
            let disc = crate::shellkit::avatar::disc(c, self.fonts, &p.name, z(30.));
            c.entity(disc)
                .entry::<Node>()
                .and_modify(|mut n| n.margin = UiRect::right(zpx(9.)));
            c.entity(row).add_child(disc);
            if let Some(tag) = &p.tag {
                crate::social::rows::person_link(c, row, &p.name, self.m.person(tag).guest, true);
            }
        }
    }
}
