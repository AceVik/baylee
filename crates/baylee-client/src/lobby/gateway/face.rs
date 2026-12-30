//! The panel of the front door that holds the choice.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;
use crate::hud::glyph;
use crate::lobby::front::faces::{field, field_metrics, refused_guest_door, status};
use crate::lobby::front::{door, keys as stops};
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::{Frame as Class, surfaces, tokens};

fn column(commands: &mut Commands, gap: Val) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: gap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// The room there is for the panel.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::lobby) enum Room {
    /// This much inside the panel, down to the legal line.
    Phone { width: f32, height: f32 },
    /// A window this high, whose page scrolls when it has to.
    Desk { height: f32 },
}

/// The gateway picker: its title, the search where there is something to
/// search, the cards, and the panel that takes an address. Answers with what
/// an open menu hangs from.
pub(in crate::lobby) fn face(
    commands: &mut Commands,
    card: Entity,
    state: &LobbyState,
    kit: Kit,
    scrolled_to: &Scrolled,
    room: Room,
) -> Option<Entity> {
    let lang = state.lobby.lang();
    let phone = kit.m.frame == Class::Phone;
    let apart = titles_apart(state, kit, room);
    let title = title_row(commands, state, kit, apart);
    commands.entity(card).add_child(title);
    if let Some(world) = local_world(commands, state, kit) {
        commands.entity(card).add_child(world);
    } else if !phone {
        let hint = if state.central_ready() {
            Phrase::GatewayHintCentral
        } else {
            Phrase::GatewayHint
        };
        let hint = surfaces::prose(commands, kit, hint.text(lang), true);
        commands.entity(card).add_child(hint);
    }
    let some = !state.displayed_gateways().is_empty();
    let asks = state.asks_for_an_address();
    let mut anchor = None;
    // A phone has room for one of the two.
    if some && !(phone && asks) {
        let list = column(commands, kit.m.px(8.0));
        commands
            .entity(list)
            .entry::<Node>()
            .and_modify(move |mut node| node.margin.top = kit.m.px(if phone { 6.0 } else { 8.0 }));
        if state.gateways_searched() {
            let search = search(commands, state, kit);
            // The first cards' tabs stand out over their edge.
            let tab = card::Size::of(kit).tab;
            commands
                .entity(search)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.margin.bottom = px(tab);
                });
            commands.entity(list).add_child(search);
        }
        let room = match room {
            Room::Phone { width, height } => Room::Phone {
                width,
                height: height - over_the_cards(state, kit, apart),
            },
            desk @ Room::Desk { .. } => desk,
        };
        let (grid, hangs) = grid::grid(commands, state, kit, scrolled_to, room);
        anchor = hangs;
        commands.entity(list).add_child(grid);
        commands.entity(card).add_child(list);
    }
    if asks {
        let panel = panel(commands, state, kit, some);
        commands.entity(card).add_child(panel);
    }
    if !state.central_admitting()
        && let Some(said) = status(commands, state, kit)
    {
        commands.entity(card).add_child(said);
    }
    if let Some(guest) = refused_guest_door(commands, state, kit) {
        commands.entity(card).add_child(guest);
    }
    anchor
}

/// How much of a phone's panel stands over its cards: the title, what a
/// developer's own world and a refusal take, and the search.
fn over_the_cards(state: &LobbyState, kit: Kit, apart: bool) -> f32 {
    let row = kit.m.scaled(6.0);
    // The largest title stands a little higher than a finger's size.
    let mut over = kit.m.hit + 2.0 * row + kit.m.scaled(3.0);
    if apart {
        over += kit.m.hit + row;
    }
    if state.stack_gateway.is_some() {
        over += kit.m.control + row;
    }
    if !state.central_admitting() && !state.lobby.status().is_empty() {
        over += kit.m.hit + row;
    }
    if state.gateways_searched() {
        over += kit.m.control + kit.m.scaled(8.0) + card::Size::of(kit).tab;
    }
    over
}

/// The least room, at the plain text size, that holds the title and the way back
/// to the sign-in beside each other in every language.
const TITLE_IN_ONE: f32 = 560.0;

/// Whether the way back to the sign-in stands in a row of its own under the
/// title, on a phone too narrow for both.
fn titles_apart(state: &LobbyState, kit: Kit, room: Room) -> bool {
    matches!(room, Room::Phone { width, .. } if width < TITLE_IN_ONE * kit.m.factor)
        && state.central_off()
}

fn title_row(commands: &mut Commands, state: &LobbyState, kit: Kit, apart: bool) -> Entity {
    let lang = state.lobby.lang();
    let title = super::super::parts::title_lockup(
        commands,
        kit,
        '\u{f1eb}',
        Phrase::ChooseGateway.text(lang),
    )
    .0;
    let head = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(12.0),
                flex_wrap: FlexWrap::Wrap,
                row_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let right = commands
        .spawn((
            Node {
                width: if apart { percent(100) } else { auto() },
                justify_content: JustifyContent::SpaceBetween,
                margin: UiRect::left(auto()),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head).add_children(&[title, right]);
    // The way back to the sign-in: whoever came past it, or was signed out
    // onto this list, has an account to reach again.
    if state.central_off() {
        let at_rest = !state.lobby.busy() && state.adding.is_none();
        let sign_in = door::link(
            commands,
            kit,
            Phrase::CentralSignInInstead.text(lang),
            door::Look::Underlined,
            (
                Press::Front(if at_rest {
                    FrontPress::BackToCentral
                } else {
                    FrontPress::Nothing
                }),
                stops::stop(state, "central"),
            ),
        );
        commands.entity(right).add_child(sign_in);
    }
    if !state.displayed_gateways().is_empty() {
        let again = small_button(
            commands,
            kit,
            glyph::REFRESH,
            Phrase::GatewayRefresh.text(lang),
            picker_ready(state),
            (
                Press::Front(FrontPress::RefreshGateways),
                stops::stop(state, "gateway-refresh"),
            ),
        );
        commands.entity(right).add_child(again);
    }
    head
}

/// An icon that says what it does when pointed at.
fn small_button(
    commands: &mut Commands,
    kit: Kit,
    sign: char,
    hint: &str,
    live: bool,
    action: impl Bundle,
) -> Entity {
    let look = kit.look();
    let side = if kit.m.touch() {
        kit.m.hit
    } else {
        kit.m.scaled(32.0)
    };
    let sign = commands
        .spawn((
            Text::new(sign.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text * 0.9),
            TextColor(if live { look.muted } else { look.disabled }),
            Pickable::IGNORE,
        ))
        .id();
    let button = commands
        .spawn((
            Node {
                width: px(side),
                height: px(side),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Pickable::default(),
            bevy::picking::hover::PickingInteraction::default(),
            super::super::hint::HoverHint(hint.to_owned()),
        ))
        .id();
    if live {
        commands.entity(button).insert((
            action,
            crate::ambience::Feel::tinting_to(Color::NONE, look.accent.with_alpha(0.18)),
        ));
    } else {
        commands.entity(button).insert(controls::Disabled);
    }
    commands.entity(button).add_child(sign);
    button
}

/// The development stack's own world, for whoever started one.
fn local_world(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Option<Entity> {
    let lang = state.lobby.lang();
    let url = state.stack_gateway.as_ref()?;
    let save = !state.displayed_gateways().contains(url);
    let address = url.trim_start_matches("http://");
    let title = Phrase::AdventureEntry.text(lang);
    let label = if save {
        format!("{title} · {address} · {}", Phrase::SaveGateway.text(lang))
    } else {
        format!("{title} · {address}")
    };
    let live = if state.central_admitting() || state.lobby.busy() || state.adding.is_some() {
        Live::No(Phrase::VeilTalking.text(lang))
    } else {
        Live::Yes
    };
    Some(controls::wide_button(
        commands,
        kit,
        &label,
        Weight::Primary,
        live,
        None,
        (
            Press::Front(FrontPress::StackGateway { save }),
            stops::stop(state, "stack-gateway"),
        ),
    ))
}

/// The search over the cards, from [`gateway_list::SEARCH_FROM`] gateways on.
fn search(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    use super::super::field::{FieldStops, text_field_with};
    let lang = state.lobby.lang();
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let look = FieldLook {
        buffer: state.lobby.buffer(Field::GatewaySearch),
        focused: state.lobby.caret_in(Field::GatewaySearch),
        mask: None,
        press: Press::Shared(SharedPress::Focus(Field::GatewaySearch)),
        lead: Some(glyph::MAGNIFIER),
        hint: Some(Phrase::GatewaySearchPlaceholder.text(lang)),
        tail: None,
    };
    let field = stops::field_stop(state, Field::GatewaySearch).map(|field| FieldStops {
        field,
        typed: Some(Field::GatewaySearch),
        eye: None,
    });
    let search = text_field_with(commands, kit.fonts, field_metrics(kit), "", &look, field);
    commands
        .entity(search)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_grow = 1.0;
            node.flex_basis = px(0);
            node.min_width = px_fixed(120.0);
        });
    commands.entity(row).add_child(search);
    if !state.lobby.field(Field::GatewaySearch).is_empty() {
        let clear = small_button(
            commands,
            kit,
            glyph::CLOSE,
            Phrase::GatewayClearSearch.text(lang),
            true,
            (
                Press::Front(FrontPress::ClearGatewaySearch),
                stops::stop(state, "gateway-clear"),
            ),
        );
        commands.entity(row).add_child(clear);
    }
    row
}

/// What an address looks like, in the empty field. The name is one of those
/// kept for examples (RFC 2606).
const EXAMPLE: &str = "https://baylee.example.org";

/// The panel that takes an address. Where gateways are saved it was asked
/// for and can be sent away again.
fn panel(commands: &mut Commands, state: &LobbyState, kit: Kit, some: bool) -> Entity {
    let lang = state.lobby.lang();
    let look = kit.look();
    let phone = kit.m.frame == Class::Phone;
    let panel = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(kit.m.px(if phone { 10.0 } else { 14.0 })),
                row_gap: kit.m.px(if phone { 8.0 } else { 10.0 }),
                margin: UiRect::top(kit.m.px(if phone { 2.0 } else { 6.0 })),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(look.plate.pane[1]),
            BorderColor::all(look.plate.rim),
            surfaces::elevation_control(),
            Pickable::IGNORE,
        ))
        .id();
    if !some {
        let head = controls::label(
            commands,
            kit,
            Phrase::GatewayNoneSaved.text(lang),
            kit.m.text,
            look.ink,
        );
        commands.entity(head).insert((
            crate::hud::tf_bold(kit.fonts, kit.m.text),
            TextLayout::default(),
        ));
        let hint = surfaces::prose(commands, kit, Phrase::GatewayNoneSavedHint.text(lang), true);
        commands.entity(panel).add_children(&[head, hint]);
    }
    let row = address_row(commands, state, kit, some);
    commands.entity(panel).add_child(row);
    // The page's policy names the approved gateways, and the browser asks no other.
    if crate::settings::page_origin().is_some() && super::super::central::here() {
        let reach = surfaces::prose(commands, kit, Phrase::WebApprovedGateways.text(lang), true);
        commands.entity(panel).add_child(reach);
    }
    panel
}

/// The address field and its buttons; the one that sends the panel away only
/// where there are cards behind it (`some`).
fn address_row(commands: &mut Commands, state: &LobbyState, kit: Kit, some: bool) -> Entity {
    let lang = state.lobby.lang();
    let address = field(
        commands,
        state,
        kit,
        Field::Gateway,
        Phrase::GatewayAddress,
        Some(EXAMPLE),
        None,
        None,
    );
    commands
        .entity(address)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_grow = 1.0;
            node.min_width = px(0);
        });
    let busy = if state.central_ready() {
        state.central_admitting()
    } else {
        state.lobby.busy()
    };
    let live = if busy || state.adding.is_some() {
        Live::No(Phrase::VeilTalking.text(lang))
    } else if state.lobby.field(Field::Gateway).trim().is_empty() {
        Live::No(Phrase::GatewayAddressFirst.text(lang))
    } else {
        Live::Yes
    };
    let save = controls::button_with_icon(
        commands,
        kit,
        glyph::PLUS,
        Phrase::SaveGateway.text(lang),
        Weight::Primary,
        live,
        None,
        (
            Press::Front(FrontPress::AddGateway),
            stops::stop(state, "save"),
        ),
    );
    let stacked = kit.m.frame == Class::Compact;
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: if stacked {
                    AlignItems::Stretch
                } else {
                    AlignItems::FlexEnd
                },
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(8.0),
                flex_direction: if stacked {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_child(address);
    if some {
        let cancel = controls::button(
            commands,
            kit,
            Phrase::ActCancel.text(lang),
            Weight::Ghost,
            Live::Yes,
            None,
            (
                Press::Front(FrontPress::AddPanel(false)),
                stops::stop(state, "cancel"),
            ),
        );
        commands.entity(row).add_child(cancel);
    }
    commands.entity(row).add_child(save);
    row
}

/// The panel's button is grey while the field is empty. The field draws what
/// is typed in place, without a new tree; the first and the last letter need
/// one.
pub(super) fn save_wakes(mut state: ResMut<LobbyState>, mut was: Local<bool>) {
    let empty = state.lobby.field(Field::Gateway).trim().is_empty();
    if std::mem::replace(&mut *was, empty) != empty && state.asks_for_an_address() {
        state.set_changed();
    }
}
