//! One gateway as a card: its crest and its name, who is there and how good
//! the connection is, or, in their place, what stands in the way.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;
use crate::hud::{glyph, icon_tf, tf_bold};
use crate::shellkit::controls::Kit;
use crate::shellkit::look::Look;
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::{Frame as Class, tokens};
use baylee_client_core::lobby::gateway_crest::Crest;
use baylee_client_core::lobby::gateway_info::Behind;
use baylee_client_kit::elide::ElideText;

/// Font Awesome's circle-check, beside the official gateway's name.
const SEAL: char = '\u{f058}';
/// Font Awesome's network-wired: a gateway in the player's own network.
const NETWORK: char = '\u{f6ff}';
/// Font Awesome's star: the default.
const STAR: char = '\u{f005}';

/// The leading of every line on a card.
const LEADING: f32 = 1.2;

/// Why a card stands at the front of the list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mark {
    /// The player put it there.
    Default,
    /// The player was there last.
    Last,
}

/// What a gateway counts, in the order of [`Card::counts`].
const COUNTED: [(char, Phrase); 3] = [
    (glyph::FRIENDS, Phrase::GatewayOnlinePlayers),
    (glyph::CHAIR, Phrase::GatewayWaitingLabel),
    (glyph::PLAY, Phrase::GatewayRunningLabel),
];

/// How a gateway stands to this client.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Stand {
    /// It answered, and its games open here.
    Open,
    /// It has not answered yet.
    Asking,
    /// It does not answer.
    Down,
    /// It answered, and something about its version has to be said.
    Off(Warning),
}

/// What a card says of its gateway.
#[derive(Clone, PartialEq, Debug)]
pub(in crate::lobby) struct Card {
    /// Its place in [`LobbyState::displayed_gateways`].
    pub(super) at: usize,
    pub(super) url: String,
    pub(super) name: String,
    pub(super) stand: Stand,
    /// Players online, tables waiting, games running, as far as it said.
    pub(super) counts: Option<[Option<u32>; 3]>,
    pub(super) millis: Option<u32>,
    pub(super) mark: Option<Mark>,
    pub(super) official: bool,
    pub(super) ranked: bool,
    pub(super) local: bool,
    /// What stands in the numbers' place, when something has to be said.
    pub(super) said: Option<Said>,
    /// Its version, for the menu.
    pub(super) version: Option<String>,
}

impl Card {
    /// The card of the gateway at `at`.
    pub(in crate::lobby) fn of(state: &LobbyState, at: usize) -> Option<Self> {
        let gateways = state.displayed_gateways();
        let url = gateways.get(at)?;
        let probe = state.probes.get(url);
        let lang = state.lobby.lang();
        let stand = match probe {
            None | Some(Probe::Asking) => Stand::Asking,
            Some(probe) => {
                match probe.warning(baylee_protocol::PROTOCOL_VERSION, baylee_view::VIEW_VERSION) {
                    None => Stand::Open,
                    Some(Warning::Silent) => Stand::Down,
                    Some(warning) => Stand::Off(warning),
                }
            }
        };
        let info = match probe {
            Some(Probe::Known(info)) => Some(info),
            _ => None,
        };
        let mark = if state.picker.default.as_ref() == Some(url) {
            Some(Mark::Default)
        } else if state.uses.latest(gateways) == Some(url) {
            Some(Mark::Last)
        } else {
            None
        };
        Some(Self {
            at,
            name: gateway_list::display_name(url, probe).to_owned(),
            stand,
            counts: info
                .map(|info| [info.players_online, info.rooms_waiting, info.games_running])
                .filter(|counts| counts.iter().any(Option::is_some)),
            millis: state
                .picker
                .millis
                .get(url)
                .copied()
                .filter(|_| matches!(stand, Stand::Open | Stand::Off(_))),
            mark,
            official: gateway_list::is_official(url),
            ranked: info.is_some_and(|info| info.ranked),
            local: gateway_list::is_local(url),
            said: said(stand, state.updating, lang),
            version: info
                .map(baylee_client_core::lobby::gateway_info::GatewayInfo::short_version)
                .filter(|version| !version.is_empty()),
            url: url.clone(),
        })
    }

    /// Its address.
    pub(in crate::lobby) fn url(&self) -> &str {
        &self.url
    }

    /// The same gateway when it stopped answering since it was asked.
    pub(in crate::lobby) fn lost(mut self) -> Self {
        self.stand = Stand::Down;
        self.millis = None;
        self.said = None;
        self
    }

    /// Who is there, in words, for where there is no pointer to ask the
    /// numbers with.
    pub(super) fn counted(&self, lang: Lang) -> Option<String> {
        let counted: Vec<String> = self
            .counts?
            .into_iter()
            .zip(COUNTED)
            .filter_map(|(count, (_, phrase))| {
                // A line breaks between two counts, never inside one.
                let label = phrase.text(lang).replace(' ', "\u{a0}");
                Some(format!("{label}:\u{a0}{}", lang.grouped(count?.into())))
            })
            .collect();
        Some(counted.join("  ·  "))
    }

    /// Its place in [`LobbyState::displayed_gateways`].
    pub(in crate::lobby) const fn at(&self) -> usize {
        self.at
    }

    /// Whether nobody can go in there now.
    pub(super) fn grey(&self) -> bool {
        self.stand == Stand::Down
    }

    /// The colour of what is said in the numbers' place.
    fn tone(&self, look: &Look) -> Color {
        match self.stand {
            Stand::Off(_) => palette::ACTIVE,
            _ => look.muted,
        }
    }
}

/// What a card says where its numbers would be: how it is, and in a line of
/// its own what to do about it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Said {
    pub(super) is: &'static str,
    pub(super) then: Option<&'static str>,
}

impl Said {
    /// Both lines.
    pub(super) fn whole(self) -> String {
        match self.then {
            Some(then) => format!("{}\n{then}", self.is),
            None => self.is.to_owned(),
        }
    }
}

fn said(
    stand: Stand,
    updating: baylee_client_core::updating::Updating,
    lang: Lang,
) -> Option<Said> {
    let (is, then) = match stand {
        Stand::Open => return None,
        Stand::Asking => (Phrase::GatewayCheckingShort, None),
        Stand::Down => (Phrase::GatewayDown, None),
        Stand::Off(warning) => match warning.behind() {
            Some(Behind::Client) => (Phrase::GatewayTooNew, Some(updating.short())),
            Some(Behind::Gateway) => (Phrase::GatewayTooOld, Some(Phrase::GatewayOperatorUpdates)),
            None => (Phrase::GatewayVeryOld, Some(Phrase::GatewayOperatorUpdates)),
        },
    };
    Some(Said {
        is: is.text(lang),
        then: then.map(|then| then.text(lang)),
    })
}

/// A card's measures in the frame it is drawn for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Size {
    pub(super) phone: bool,
    pub(super) height: f32,
    crest: f32,
    pad: f32,
    /// Between the name's line and the one under it.
    between: f32,
    gap: f32,
    name: f32,
    small: f32,
    /// The width the three dots keep at the right edge.
    pub(super) more: f32,
    /// How far a card's tab stands out over its upper edge.
    pub(super) tab: f32,
}

impl Size {
    pub(super) fn of(kit: Kit) -> Self {
        let phone = kit.m.frame == Class::Phone;
        let (name, small) = if phone {
            (kit.m.text, kit.m.small)
        } else {
            (kit.m.text + 3.0, kit.m.small + 1.5)
        };
        // The name's line and under it what may stand there: two lines, or on
        // a phone the one that says what to do. Every card is as high as the
        // fullest.
        let (lines, between, air) = if phone {
            (1.0, 2.0, 5.0)
        } else {
            (2.0, 4.0, 8.0)
        };
        let line = LEADING * crate::hud::UI_SCALE;
        let (between, air) = (kit.m.scaled(between), kit.m.scaled(air));
        let height = line * (name + lines * small) + between + 2.0 * air;
        Self {
            phone,
            height: height.max(kit.m.hit).ceil(),
            crest: if phone {
                name * 2.6
            } else {
                kit.m.scaled(60.0)
            }
            .round(),
            pad: kit.m.scaled(if phone { 7.0 } else { 13.0 }),
            between,
            gap: kit.m.scaled(if phone { 8.0 } else { 12.0 }),
            name,
            small,
            more: if phone {
                kit.m.hit
            } else {
                kit.m.scaled(32.0).max(24.0)
            },
            tab: (small * 0.68).round(),
        }
    }
}

/// A gateway's card in the list, with its three dots: the cell of the grid,
/// and the dots, which its menu hangs from. `nth` is its place in the list.
pub(super) fn card(
    commands: &mut Commands,
    kit: Kit,
    card: &Card,
    nth: usize,
    live: bool,
) -> (Entity, Entity) {
    let size = Size::of(kit);
    let look = kit.look();
    let item = u16::try_from(nth).unwrap_or(u16::MAX);
    let first = card.mark.is_some();
    let rim = if first {
        look.accent.with_alpha(0.62)
    } else {
        look.plate.rim
    };
    let face = commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                column_gap: px(size.gap),
                padding: UiRect {
                    left: px(size.pad),
                    right: px(size.pad),
                    top: px(0),
                    bottom: px(0),
                },
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(look.plate.row[0]),
            BorderColor::all(rim),
            crate::ui_button::OwnTouch,
            motion::OfGateway(card.url.clone()),
            keys::card_stop(item),
        ))
        .id();
    surface(commands, face, kit, rim, live.then_some(card.at));
    let crest = crest::crest(
        commands,
        size.crest,
        crest::Shown {
            crest: Crest::of(&card.url),
            grey: card.grey(),
        },
    );
    if matches!(card.stand, Stand::Off(_)) {
        let badge = badge(commands, kit, size);
        commands.entity(crest).add_child(badge);
    }
    if live {
        // The address is nobody's first question: pointed at, the crest says it.
        commands.entity(crest).insert((
            passes_presses(),
            super::super::hint::HoverHint(card.url.clone()),
        ));
    }
    let words = words(commands, kit, card, size);
    commands.entity(face).add_children(&[crest, words]);
    let dots = dots(commands, kit, card, size, item, live);
    let cell = commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                min_width: px(0),
                ..default()
            },
            UiTransform::default(),
            motion::Comes {
                url: card.url.clone(),
                nth,
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(cell).add_children(&[face, dots]);
    if let Some(mark) = card.mark {
        let tab = tab(commands, kit, mark, size);
        commands.entity(cell).add_child(tab);
    }
    (cell, dots)
}

/// What a card's face does under a pointer and a press: it goes to the gateway
/// `goes_to` in the list, or waits while another one is being asked.
fn surface(commands: &mut Commands, face: Entity, kit: Kit, rim: Color, goes_to: Option<usize>) {
    let look = kit.look();
    let ground = look.plate.row[0];
    if let Some(at) = goes_to {
        commands.entity(face).insert((
            Pickable::default(),
            bevy::picking::hover::PickingInteraction::default(),
            Press::Front(FrontPress::SelectGateway(at)),
            crate::shellkit::controls::button_surface_gradient(
                look,
                crate::shellkit::controls::Weight::Secondary,
                false,
            ),
            crate::shellkit::surfaces::elevation_control(),
            crate::ambience::Feel::tinting_to(ground, look.plate.row[1]),
            crate::ambience::FeelBorder {
                rest: rim,
                hot: look.accent.with_alpha(0.95),
                press: look.accent,
            },
            crate::ambience::FeelShadow,
            crate::ambience::ClickPulse::secondary(look),
            crate::shellkit::sheen::Sheen,
        ));
    } else {
        commands.entity(face).insert((
            Pickable::default(),
            bevy::picking::hover::PickingInteraction::default(),
            crate::shellkit::controls::Disabled,
            crate::shellkit::surfaces::elevation_control_disabled(),
            super::super::hint::HoverHint(Phrase::VeilTalking.text(kit.lang()).to_string()),
        ));
    }
}

/// Hover without hold: pointing explains the thing, and a press goes on to
/// the card under it.
fn passes_presses() -> Pickable {
    Pickable {
        should_block_lower: false,
        is_hoverable: true,
    }
}

/// The three dots at a card's upper right corner; on a phone they take the
/// whole of its right edge, for a thumb.
fn dots(
    commands: &mut Commands,
    kit: Kit,
    card: &Card,
    size: Size,
    item: u16,
    live: bool,
) -> Entity {
    let look = kit.look();
    let mark = commands
        .spawn((
            Text::new(glyph::MORE.to_string()),
            icon_tf(kit.fonts, size.small * 1.15),
            TextColor(look.muted),
            Pickable::IGNORE,
        ))
        .id();
    let dots = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(if size.phone { 0.0 } else { 3.0 }),
                bottom: if size.phone { px(0) } else { auto() },
                right: px(if size.phone { 0.0 } else { 3.0 }),
                width: px(size.more),
                height: if size.phone { auto() } else { px(size.more) },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            motion::OfGateway(card.url.clone()),
        ))
        .id();
    if live {
        commands.entity(dots).insert((
            Pickable::default(),
            bevy::picking::hover::PickingInteraction::default(),
            crate::ambience::Feel::tinting_to(Color::NONE, look.accent.with_alpha(0.18)),
            Press::Shared(SharedPress::OpenMenu(menus::ShellMenu::Gateway(card.at))),
            keys::dots_stop(item),
            super::super::hint::HoverHint(Phrase::GatewayMenuHint.text(kit.lang()).to_string()),
        ));
    } else {
        commands.entity(dots).insert(Pickable::IGNORE);
    }
    commands.entity(dots).add_child(mark);
    dots
}

fn row(commands: &mut Commands, gap: f32) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                min_width: px(0),
                align_items: AlignItems::Center,
                column_gap: px(gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// Everything right of the crest.
fn words(commands: &mut Commands, kit: Kit, card: &Card, size: Size) -> Entity {
    let look = kit.look();
    let words = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: px(size.between),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let head = head(commands, kit, card, size);
    commands.entity(words).add_child(head);
    if let Some(said) = card.said {
        // A phone's card has one line for it: what to do says what is wrong.
        let text = if size.phone {
            said.then.unwrap_or(said.is).to_owned()
        } else {
            said.whole()
        };
        let sentence = commands
            .spawn((
                Text::new(text),
                tf(kit.fonts, size.small),
                bevy::text::LineHeight::RelativeToFont(LEADING),
                TextColor(card.tone(look)),
                Node {
                    margin: UiRect::right(px(if size.phone {
                        size.more - size.pad
                    } else {
                        0.0
                    })),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(words).add_child(sentence);
        return words;
    }
    let line = row(commands, size.small * if size.phone { 0.8 } else { 1.0 });
    if size.phone {
        // The dots take the right edge down to here.
        commands
            .entity(line)
            .entry::<Node>()
            .and_modify(move |mut node| node.padding.right = px(size.more - size.pad));
    }
    numbers(commands, kit, card, size, line);
    commands.entity(words).add_child(line);
    words
}

/// The warning on the crest of a gateway whose version does not fit.
fn badge(commands: &mut Commands, kit: Kit, size: Size) -> Entity {
    let look = kit.look();
    let side = (size.crest * 0.36).round();
    let sign = commands
        .spawn((
            Text::new(WARNING_GLYPH.to_string()),
            icon_tf(kit.fonts, side * 0.42),
            TextColor(palette::ACTIVE),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(-side * 0.18),
                bottom: px(-side * 0.12),
                width: px(side),
                height: px(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px(side)),
                ..default()
            },
            BackgroundColor(look.plate.pane[1].with_alpha(1.0)),
            BorderColor::all(palette::ACTIVE.with_alpha(0.7)),
            Pickable::IGNORE,
        ))
        .add_child(sign)
        .id()
}

/// Why a card stands in front, as a tab on its upper edge: over the name, and
/// on a phone, whose cards are low, at the other end over the dots.
fn tab(commands: &mut Commands, kit: Kit, mark: Mark, size: Size) -> Entity {
    let look = kit.look();
    let (sign, word) = match mark {
        Mark::Default => (STAR, Phrase::GatewayDefaultBadge),
        Mark::Last => (glyph::CLOCK, Phrase::GatewayLastUsedBadge),
    };
    let ink = look.plate.pane[1].with_alpha(1.0);
    let sign = commands
        .spawn((
            Text::new(sign.to_string()),
            icon_tf(kit.fonts, size.small * 0.74),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    let word = commands
        .spawn((
            Text::new(word.text(kit.lang()).to_owned()),
            TextLayout::no_wrap(),
            tf_bold(kit.fonts, size.small * 0.86),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(-size.tab),
                left: if size.phone {
                    auto()
                } else {
                    px(size.pad + size.crest + size.gap)
                },
                right: if size.phone { px(size.pad) } else { auto() },
                height: px(2.0 * size.tab),
                align_items: AlignItems::Center,
                column_gap: px(size.small * 0.36),
                padding: UiRect::axes(px(size.small * 0.6), px(0)),
                border_radius: BorderRadius::all(px(size.tab)),
                ..default()
            },
            BackgroundColor(look.accent),
            crate::shellkit::surfaces::elevation_control(),
            Pickable::IGNORE,
        ))
        .add_children(&[sign, word])
        .id()
}

/// The name, cut off where it is too long, and the official gateway's seal.
fn head(commands: &mut Commands, kit: Kit, card: &Card, size: Size) -> Entity {
    let look = kit.look();
    let head = row(commands, size.small * 0.5);
    commands
        .entity(head)
        .entry::<Node>()
        .and_modify(move |mut node| node.padding.right = px((size.more - size.pad).max(0.0)));
    let name = label(
        commands,
        kit,
        &card.name,
        size.name,
        if card.grey() { look.muted } else { look.ink },
    );
    commands.entity(head).add_child(name);
    let seal = if card.official {
        Some((SEAL, Phrase::GatewayOfficialBadge, look.accent))
    } else if card.local {
        Some((NETWORK, Phrase::GatewayLocalHint, look.muted))
    } else {
        None
    };
    if let Some((sign, hint, ink)) = seal {
        let seal = commands
            .spawn((
                Text::new(sign.to_string()),
                icon_tf(kit.fonts, size.small),
                TextColor(ink),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
                passes_presses(),
                super::super::hint::HoverHint(hint.text(kit.lang()).to_string()),
            ))
            .id();
        commands.entity(head).add_child(seal);
    }
    head
}

/// One line that ends in `…` where it does not fit.
fn label(commands: &mut Commands, kit: Kit, text: &str, size: f32, ink: Color) -> Entity {
    let cut = commands
        .spawn((
            Node {
                flex_shrink: 1.0,
                min_width: px(0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(text.to_owned()),
            ElideText::new(text),
            TextLayout::no_wrap(),
            tf_bold(kit.fonts, size),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(cut).add_child(words);
    cut
}

/// That ranked games are played there.
fn ranked(commands: &mut Commands, kit: Kit, size: Size) -> Entity {
    let look = kit.look();
    let cup = commands
        .spawn((
            Text::new(glyph::TROPHY.to_string()),
            icon_tf(kit.fonts, size.small * 0.84),
            TextColor(look.accent),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            Node {
                flex_shrink: 0.0,
                padding: UiRect::axes(px(size.small * 0.5), px(size.small * 0.14)),
                border_radius: BorderRadius::all(px(size.small)),
                ..default()
            },
            BackgroundColor(look.accent.with_alpha(0.16)),
            passes_presses(),
            super::super::hint::HoverHint(Phrase::GatewayRankedHint.text(kit.lang()).to_owned()),
        ))
        .add_child(cup)
        .id()
}

/// Who is there, and at the end of the line whether it is ranked, and the
/// bars.
fn numbers(commands: &mut Commands, kit: Kit, card: &Card, size: Size, line: Entity) {
    let look = kit.look();
    let lang = kit.lang();
    if let Some(counts) = card.counts {
        for ((sign, phrase), count) in COUNTED.into_iter().zip(counts) {
            let Some(count) = count else {
                continue;
            };
            let count = lang.grouped(count.into());
            let group = commands
                .spawn((
                    Node {
                        flex_shrink: 0.0,
                        align_items: AlignItems::Center,
                        column_gap: px(size.small * 0.4),
                        ..default()
                    },
                    passes_presses(),
                    super::super::hint::HoverHint(format!("{}: {count}", phrase.text(lang))),
                ))
                .id();
            let sign = commands
                .spawn((
                    Text::new(sign.to_string()),
                    icon_tf(kit.fonts, size.small * 0.88),
                    TextColor(look.muted),
                    Pickable::IGNORE,
                ))
                .id();
            let number = commands
                .spawn((
                    Text::new(count),
                    TextLayout::no_wrap(),
                    tf_bold(kit.fonts, size.small),
                    TextColor(look.ink),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(group).add_children(&[sign, number]);
            commands.entity(line).add_child(group);
        }
    }
    let bars = bars::bars(commands, kit, &card.url, card.millis, size.small);
    let right = commands
        .spawn((
            Node {
                margin: UiRect::left(auto()),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: px(size.small * 0.7),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if card.ranked {
        let ranked = ranked(commands, kit, size);
        commands.entity(right).add_child(ranked);
    }
    commands.entity(right).add_child(bars);
    commands.entity(line).add_child(right);
}

/// A gateway where a card has no room: its crest, its name and its bars. The
/// header's menu is made of these, so both speak one language.
pub(in crate::lobby) fn small(
    commands: &mut Commands,
    kit: Kit,
    card: &Card,
    press: Option<Press>,
) -> Entity {
    let look = kit.look();
    let size = Size::of(kit);
    let rim = if press.is_some() {
        look.plate.rim
    } else {
        look.accent.with_alpha(0.62)
    };
    let ground = look.plate.row[0];
    let height = (kit.m.text * 2.5).max(kit.m.hit);
    let small = commands
        .spawn((
            Node {
                width: percent(100),
                height: px(height),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: px(size.gap * 0.8),
                padding: UiRect::axes(px(size.gap * 0.7), px(0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(rim),
        ))
        .id();
    if let Some(press) = press {
        commands.entity(small).insert((
            press,
            Pickable::default(),
            bevy::picking::hover::PickingInteraction::default(),
            crate::shellkit::controls::button_surface_gradient(
                look,
                crate::shellkit::controls::Weight::Secondary,
                false,
            ),
            crate::ambience::Feel::tinting_to(ground, look.plate.row[1]),
            crate::ambience::FeelBorder {
                rest: rim,
                hot: look.accent.with_alpha(0.95),
                press: look.accent,
            },
            crate::ambience::ClickPulse::secondary(look),
            crate::shellkit::sheen::Sheen,
            super::super::hint::HoverHint(match &card.said {
                Some(said) => format!("{}\n{}", card.url, said.whole()),
                None => card.url.clone(),
            }),
        ));
    } else {
        commands.entity(small).insert(Pickable::IGNORE);
    }
    let crest = crest::crest(
        commands,
        (height * 0.74).round(),
        crest::Shown {
            crest: Crest::of(&card.url),
            grey: card.grey(),
        },
    );
    let name = label(
        commands,
        kit,
        &card.name,
        kit.m.text,
        if card.grey() { look.muted } else { look.ink },
    );
    commands
        .entity(name)
        .entry::<Node>()
        .and_modify(|mut node| node.flex_grow = 1.0);
    commands.entity(small).add_children(&[crest, name]);
    if matches!(card.stand, Stand::Off(_) | Stand::Down) {
        let mark = commands
            .spawn((
                Text::new(WARNING_GLYPH.to_string()),
                icon_tf(kit.fonts, kit.m.small),
                TextColor(card.tone(look)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(small).add_child(mark);
    }
    let bars = bars::bars(commands, kit, &card.url, card.millis, kit.m.small);
    commands.entity(small).add_child(bars);
    small
}
