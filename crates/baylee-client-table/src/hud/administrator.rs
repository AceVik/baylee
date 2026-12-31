//! Every seat's hand, face up, for an administrator who follows the game
//! unseen (`docs/protocol/watching.md` §"What the administrator sees").
//!
//! The hands stand where a player's own stands, in the room under the shelf
//! that a spectator's table keeps folded (`hand_drawer::slide_the_hand`): one
//! place for each seat, in one row or in two
//! ([`Dock::plan`]). Over each hand stand the seat's colour and name, how long
//! the game has been waiting for it, and the buttons that open its library and
//! its sideboard in the zone browser. A hand is redrawn when it changes and no
//! other with it, so a card under the pointer stays the card it was.
//!
//! What is drawn is [`Administrator::shown`] and nothing else. With the switch
//! thrown, and at every other table, there is no such node.

use super::{
    CardLook, EDGE, HAND_ZONE_H, Hint, HudRoot, LEDGE_H, MenuAction, MenuButton, TrayCard, UiFonts,
    Z_VEIL, btn_radius, card_radius, glyph, icon_tf, palette, revealed, spawn_card_art, tf_bold,
};
use crate::Duel;
use crate::ambience::Feel;
use crate::cardmat::{CardUiMaterial, UiCardMaterials, UiCards, finish_of};
use crate::textures::CardTextures;
use crate::ui_button::UiButton;
use baylee_client_core::BrowseZone;
use baylee_client_core::administrator::{Administrator, Cell, Dock, clock};
use baylee_client_core::i18n::{Lang, Phrase, seat_name};
use baylee_client_core::images::{ArtSize, ImageKey};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_view::{HiddenCard, HiddenSeat};
use bevy::prelude::*;

/// Over the hands and under them.
const PAD: f32 = 5.0;

/// The line over a hand.
const HEAD: f32 = 24.0;

/// The narrowest hand with room for its sideboard's button beside the name.
/// Under it the name keeps the room, and the zone browser's own tab opens the
/// sideboard.
const ROOMY: f32 = 230.0;

/// The room under the shelf.
const ROOM: f32 = HAND_ZONE_H - LEDGE_H;

/// The hands, all of them.
#[derive(Component)]
pub struct HandsDock;

/// One seat's place among them, and what it was drawn from.
#[derive(Component)]
pub struct DockSeat {
    /// Whose hand it is.
    pub player: PlayerId,
    drawn: Drawn,
}

/// One card of a hand.
#[derive(Component)]
pub struct DockCard;

/// How long the seat has been asked: the clock over its hand, and what it says
/// when it is pointed at.
#[derive(Component)]
pub struct AskedClock(PlayerId);

/// Everything a seat's place is drawn from. The clock is not in it: it runs
/// where it stands ([`run_the_clocks`]).
#[derive(Clone, PartialEq)]
struct Drawn {
    hand: Vec<ObjectId>,
    library: usize,
    sideboard: usize,
    asked: bool,
    name: String,
    lang: Lang,
    cell: Cell,
    card_w: f32,
    step: f32,
    /// How many of its pictures are there to draw.
    arrivals: usize,
    /// What a text face is drawn from ([`revealed::RevealFaces`]).
    faces: (u64, bool, bool),
}

/// The picture of `card` at `size`.
pub(super) fn art_of(card: &HiddenCard, size: ArtSize) -> Option<ImageKey> {
    let printed = card.card.map(|card| ImageKey::of(card, size));
    printed.or_else(|| Some(ImageKey::token(card.token?, size)))
}

/// The hands' own stores, for the pictures and the words on them.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Stores<'w> {
    textures: ResMut<'w, CardTextures>,
    assets: Res<'w, AssetServer>,
    fonts: Res<'w, UiFonts>,
    settings: Res<'w, crate::settings::ClientSettings>,
    materials: Option<ResMut<'w, UiCardMaterials>>,
    material_assets: Option<ResMut<'w, Assets<CardUiMaterial>>>,
    faces: revealed::RevealFaces<'w>,
}

/// Stands the hands up, redraws the ones that changed and takes them all away
/// when there is nothing to show.
pub fn sync(
    mut commands: Commands,
    duel: Res<Duel>,
    roots: Query<Entity, With<HudRoot>>,
    docks: Query<Entity, With<HandsDock>>,
    seats: Query<(Entity, &DockSeat)>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    mut stores: Stores,
) {
    let hidden = duel
        .administrator
        .as_ref()
        .and_then(Administrator::shown)
        .filter(|_| duel.shows_every_hand());
    let window =
        super::scale::window_space(&windows, ui.as_deref()).unwrap_or(Vec2::new(1280.0, 720.0));
    let room = (2.0f32.mul_add(-EDGE, window.x), 2.0f32.mul_add(-PAD, ROOM));
    let plan = hidden.and_then(|hidden| {
        let longest = hidden.seats.iter().map(|seat| seat.hand.len()).max()?;
        let plan = Dock::plan(hidden.seats.len(), longest, room, HEAD)?;
        Some((hidden, plan))
    });
    let (Some((hidden, plan)), Ok(root)) = (plan, roots.single()) else {
        for dock in &docks {
            commands.entity(dock).try_despawn();
        }
        return;
    };
    let dock = docks.iter().next().unwrap_or_else(|| {
        let dock = spawn_dock(&mut commands);
        super::add_child_if_alive(&mut commands, root, dock);
        dock
    });
    let lang = Lang::of(&stores.settings.lang);
    for (entity, seat) in &seats {
        if hidden.seat(seat.player).is_none() {
            commands.entity(entity).try_despawn();
        }
    }
    for (at, seat) in hidden.seats.iter().enumerate() {
        let arrivals = seat
            .hand
            .iter()
            .filter_map(|card| art_of(card, ArtSize::Small))
            .filter(|key| stores.textures.has_arrived(*key))
            .count();
        let drawn = Drawn {
            hand: seat.hand.iter().map(|card| card.id).collect(),
            library: seat.library.len(),
            sideboard: seat.sideboard.len(),
            asked: hidden.asked.iter().any(|asked| asked.player == seat.player),
            name: seat_name(lang, duel.told_statics(), seat.player),
            lang,
            cell: plan.cell(at),
            card_w: plan.card_w,
            step: plan.step(seat.hand.len()),
            arrivals,
            faces: stores.faces.revision(&stores.settings),
        };
        let standing = seats.iter().find(|(_, old)| old.player == seat.player);
        if standing.is_some_and(|(_, old)| old.drawn == drawn) {
            continue;
        }
        if let Some((old, _)) = standing {
            commands.entity(old).try_despawn();
        }
        let place = spawn_seat(&mut commands, &duel, seat, drawn, &mut stores);
        super::add_child_if_alive(&mut commands, dock, place);
    }
}

fn spawn_dock(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            HandsDock,
            super::hand_drawer::RidesTheHand,
            Node {
                position_type: PositionType::Absolute,
                left: px(EDGE),
                right: px(EDGE),
                bottom: px(0),
                height: px(ROOM),
                ..default()
            },
            UiTransform::default(),
            // Over the cloth the hand zone spreads, which is spawned anew
            // whenever a hand is and would come to lie on top.
            ZIndex(Z_VEIL),
            Pickable::IGNORE,
        ))
        .id()
}

fn spawn_seat(
    commands: &mut Commands,
    duel: &Duel,
    seat: &HiddenSeat,
    drawn: Drawn,
    stores: &mut Stores,
) -> Entity {
    let cell = drawn.cell;
    let place = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(cell.left),
                top: px(PAD + cell.top),
                width: px(cell.width),
                height: px(cell.height),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let head = spawn_head(commands, duel, seat.player, &drawn, &stores.fonts);
    commands.entity(place).add_child(head);
    let (width, height) = (drawn.card_w, drawn.card_w * 88.0 / 63.0);
    #[allow(clippy::cast_precision_loss)] // a hand of cards
    for (at, card) in seat.hand.iter().enumerate() {
        let node = Node {
            position_type: PositionType::Absolute,
            left: px(at as f32 * drawn.step),
            top: px(HEAD),
            width: px(width),
            height: px(height),
            border_radius: card_radius(width),
            ..default()
        };
        let picture = spawn_picture(commands, duel, card, (width, height), drawn.lang, stores);
        // The browser's own card: the pointer on it opens the table's preview,
        // and a press answers nothing.
        let held = commands
            .spawn((DockCard, TrayCard { object: card.id }, node))
            .add_child(picture)
            .id();
        commands.entity(place).add_child(held);
    }
    let player = seat.player;
    commands.entity(place).insert(DockSeat { player, drawn });
    place
}

/// The card itself, or its words where its picture is not there.
fn spawn_picture(
    commands: &mut Commands,
    duel: &Duel,
    card: &HiddenCard,
    (width, height): (f32, f32),
    lang: Lang,
    stores: &mut Stores,
) -> Entity {
    let (Some(key), Some(statics)) = (art_of(card, ArtSize::Small), duel.statics.as_ref()) else {
        return revealed::blank(commands, width, height);
    };
    let built = stores
        .faces
        .face(card.card, &stores.settings, &stores.textures, key);
    let image = stores.textures.get(key, statics, &stores.assets);
    let mut cards = match (&mut stores.materials, &mut stores.material_assets) {
        (Some(cache), Some(assets)) => Some(UiCards {
            cache: cache.as_mut(),
            assets: assets.as_mut(),
        }),
        _ => None,
    };
    let picture = spawn_card_art(
        commands,
        lang,
        image,
        built.as_ref(),
        width,
        height,
        crate::face::Detail::Compact,
        &stores.fonts,
        CardLook::art(key, finish_of(statics, Some(key))),
        cards.as_mut(),
        &crate::face::Widths::of(None),
    );
    commands.entity(picture).insert((
        Node {
            width: px(width),
            height: px(height),
            flex_shrink: 0.0,
            border_radius: card_radius(width),
            overflow: Overflow::clip(),
            ..default()
        },
        Pickable::IGNORE,
    ));
    picture
}

/// The line over a hand: whose it is, since when the seat is asked, and the
/// piles only an administrator opens.
fn spawn_head(
    commands: &mut Commands,
    duel: &Duel,
    player: PlayerId,
    drawn: &Drawn,
    fonts: &UiFonts,
) -> Entity {
    // Whoever follows sits nowhere, and the view says so in its own seat.
    let reader = duel.view.as_ref().map(|view| view.seat);
    let colour = reader.map_or(palette::DIALOG_SOFT, |reader| {
        super::seat_colour(reader, duel.statics.as_ref(), player)
    });
    let head = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                height: px(HEAD - 2.0),
                column_gap: px(5),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let bar = commands
        .spawn((
            Node {
                width: px(3),
                height: px(14),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px(1.5)),
                ..default()
            },
            BackgroundColor(colour),
            Pickable::IGNORE,
        ))
        .id();
    // The name gives way to everything beside it, and ends where it must.
    let name = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
            children![(
                Text::new(drawn.name.clone()),
                TextLayout::no_wrap(),
                tf_bold(fonts, 12.0),
                TextColor(palette::DIALOG_INK),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            )],
        ))
        .id();
    commands.entity(head).add_children(&[bar, name]);
    if drawn.asked {
        let asked = spawn_asked(commands, player, fonts);
        let hint = Hint(String::new());
        commands
            .entity(asked)
            .insert((AskedClock(player), hint, Pickable::default()));
        commands.entity(head).add_child(asked);
    }
    let piles = [
        (
            BrowseZone::Sideboard(player),
            drawn.sideboard,
            glyph::ZONES,
            Phrase::AdminSideboardOf,
        ),
        (
            BrowseZone::Library(player),
            drawn.library,
            glyph::LIBRARY,
            Phrase::AdminLibraryOf,
        ),
    ];
    for (zone, cards, mark, says) in piles {
        let has_room = drawn.cell.width >= ROOMY || matches!(zone, BrowseZone::Library(_));
        if cards > 0 && has_room {
            let words = says.fill(drawn.lang, &[&drawn.name]);
            let button = spawn_pile(commands, zone, cards, mark, words, fonts);
            commands.entity(head).add_child(button);
        }
    }
    head
}

/// The clock of a seat the game waits for, in the colour of a turn.
fn spawn_asked(commands: &mut Commands, player: PlayerId, fonts: &UiFonts) -> Entity {
    let ink = palette::ACTIVE;
    commands
        .spawn((
            Node {
                flex_shrink: 0.0,
                column_gap: px(3),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            children![
                (
                    Text::new(glyph::HOURGLASS.to_string()),
                    icon_tf(fonts, 9.0),
                    TextColor(ink),
                    Pickable::IGNORE,
                ),
                (
                    AskedClock(player),
                    Text::new(String::new()),
                    TextLayout::no_wrap(),
                    tf_bold(fonts, 11.0),
                    TextColor(ink),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id()
}

fn spawn_pile(
    commands: &mut Commands,
    zone: BrowseZone,
    cards: usize,
    mark: char,
    words: String,
    fonts: &UiFonts,
) -> Entity {
    let ground = palette::DIALOG_LIT;
    commands
        .spawn((
            MenuButton {
                action: MenuAction::OpenHidden(zone),
            },
            UiButton,
            Hint(words),
            Node {
                height: percent(100),
                min_width: px(44),
                flex_shrink: 0.0,
                column_gap: px(4),
                padding: UiRect::horizontal(px(6)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(palette::DIALOG_LINE),
            Feel::new(ground),
            children![
                (
                    Text::new(mark.to_string()),
                    icon_tf(fonts, 10.0),
                    TextColor(palette::DIALOG_SOFT),
                    Pickable::IGNORE,
                ),
                (
                    Text::new(cards.to_string()),
                    TextLayout::no_wrap(),
                    tf_bold(fonts, 11.0),
                    TextColor(palette::DIALOG_INK),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id()
}

/// Lets the clocks run. The engine says how long a seat has been asked when it
/// says anything at all, and this client counts on from there.
pub fn run_the_clocks(
    duel: Res<Duel>,
    time: Option<Res<Time<Real>>>,
    settings: Res<crate::settings::ClientSettings>,
    mut clocks: Query<(&AskedClock, Option<&mut Text>, Option<&mut Hint>)>,
) {
    let Some(administrator) = &duel.administrator else {
        return;
    };
    let lang = Lang::of(&settings.lang);
    let now = time.map_or(0.0, |time| time.elapsed_secs_f64());
    for (of, text, hint) in &mut clocks {
        let Some(asked) = administrator.asked_for(of.0, now).map(clock) else {
            continue;
        };
        if let Some(mut hint) = hint {
            let name = seat_name(lang, duel.told_statics(), of.0);
            hint.set_if_neq(Hint(Phrase::AdminAskedFor.fill(lang, &[&name, &asked])));
        }
        if let Some(mut text) = text
            && text.0 != asked
        {
            text.0 = asked;
        }
    }
}

/// Lights the card the preview is of, as a revealed one is
/// ([`revealed::light_the_hovered`]).
pub fn light_the_hovered(
    mut commands: Commands,
    duel: Res<Duel>,
    cards: Query<(Entity, &TrayCard, Has<Outline>), With<DockCard>>,
) {
    for (card, of, outlined) in &cards {
        let want = duel.hovered == Some(of.object);
        if want && !outlined {
            commands
                .entity(card)
                .try_insert(Outline::new(px(2), px(0), palette::CANDLE));
        } else if !want && outlined {
            commands.entity(card).try_remove::<Outline>();
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
