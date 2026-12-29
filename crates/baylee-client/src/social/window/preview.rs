//! Card links at the table: only identities this seat knows, drawn as art
//! when it has arrived and as an honest constructed text face otherwise.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;
use crate::adventure_marks::AdventureCardLink;
use crate::cardmat::{CardUiMaterial, UiCardMaterials};
use baylee_client_core::images::{ArtSize, ImageKey};
use baylee_view::CardIdentity;

/// Adventure sends bracketed names only. Resolve the name locally before
/// enabling the same hover, pin and modified click as ordinary chat.
pub(super) fn adventure_links(
    mut commands: Commands,
    spans: Query<(Entity, &TextSpan), Added<AdventureCardLink>>,
) {
    for (entity, span) in &spans {
        let Some(index) = span
            .0
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .and_then(baylee_cards::decks::by_name)
            .filter(|&id| baylee_cards::by_index(id).is_some())
        else {
            continue;
        };
        commands.entity(entity).try_insert((
            rows::ChatCardLink {
                card: index.get(),
                face: 0,
                print: None,
            },
            Pickable::default(),
            TextColor(crate::shellkit::tokens::ACCENT),
        ));
    }
}

/// The chat link hovered now, independently of the game log's own links.
#[derive(Resource, Default)]
pub(crate) struct ChatHover(Option<Request>);

/// A tap/click pins the card on screen, even after a touch pointer lifts.
/// Only a live span may hold a preview. No card identity survives the row.
#[derive(Resource, Default)]
pub(crate) struct Pinned(pub(crate) Option<(Entity, Vec2)>);

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Request {
    span: Entity,
    identity: CardIdentity,
    at: Vec2,
}

/// Everything that makes the retained preview redraw: link, available art,
/// text generation, canvas, and the two render-resource readiness flags.
type ShownKey = (Option<Request>, Option<ImageKey>, u64, Vec2, bool, bool);

/// The root of the chat's own preview.
#[derive(Component)]
pub(crate) struct ChatPreview;

/// The identity a visible hand card, `looking_at` row or public object proves.
pub(super) fn in_view(
    view: &baylee_view::PlayerView,
    link: &rows::ChatCardLink,
) -> Option<CardIdentity> {
    let matches = |card: &CardIdentity| card.index.get() == link.card;
    view.hand
        .iter()
        .chain(
            view.shared_hands
                .iter()
                .chain(view.controlled_hands.iter())
                .flat_map(|hand| hand.cards.iter()),
        )
        .map(|card| card.card)
        .find(matches)
        .or_else(|| {
            view.looking_at
                .iter()
                .filter_map(|object| object.card)
                .find(matches)
        })
        .or_else(|| {
            view.battlefield
                .iter()
                .chain(view.stack.iter())
                .chain(view.graveyards.iter().flatten())
                .chain(view.exile.iter().flatten())
                .chain(view.command.iter().flatten())
                .chain(view.library_tops.iter())
                .filter_map(|object| object.card)
                .find(matches)
        })
        .map(|identity| CardIdentity {
            face: link.face,
            ..identity
        })
}

/// The identity a log line already showed, with that line's printing.
pub(super) fn in_log(
    lines: &[baylee_client_core::gamelog::LogLine],
    link: &rows::ChatCardLink,
) -> Option<CardIdentity> {
    lines
        .iter()
        .flat_map(|line| line.names.iter())
        .filter_map(|name| name.card)
        .find(|card| card.index.get() == link.card)
        .map(|identity| CardIdentity {
            face: link.face,
            ..identity
        })
}

/// Resolves a chat link through information already given to this seat, or its
/// compiled registry entry when the table has not shown a printing of it yet.
fn identity(
    duel: &Duel,
    texts: Option<&crate::cardtext::CardTexts>,
    lang: Lang,
    link: &rows::ChatCardLink,
) -> Option<CardIdentity> {
    let index = baylee_core::ids::CardIndex::new(link.card);
    baylee_cards::by_index(index)?
        .faces
        .get(usize::from(link.face))?;
    let current = duel.view.as_ref().and_then(|view| in_view(view, link));
    let logged = current.is_none().then(|| {
        let lookup = logpanel::LogTexts(texts);
        let wording = logpanel::wording(duel, lang, &lookup);
        in_log(&duel.log.lines(&wording), link)
    });
    let identity = current.or(logged.flatten()).unwrap_or(CardIdentity {
        index,
        print: baylee_core::ids::PrintRef::new(u16::MAX),
        face: link.face,
    });
    Some(with_requested_print(duel.statics.as_ref(), link, identity))
}

/// Applies the link's print only when this seat's print table already knows it.
pub(super) fn with_requested_print(
    statics: Option<&baylee_view::GameStatic>,
    link: &rows::ChatCardLink,
    identity: CardIdentity,
) -> CardIdentity {
    let Some(requested) = link.print.as_ref() else {
        return identity;
    };
    let print = statics.and_then(|statics| {
        statics
            .prints
            .iter()
            .enumerate()
            .find_map(|(index, entry)| {
                let entry = entry.as_ref()?;
                let index = u16::try_from(index).ok()?;
                (entry.scryfall_id == requested.scryfall_id
                    && entry.lang.eq_ignore_ascii_case(&requested.lang))
                .then(|| baylee_core::ids::PrintRef::new(index))
            })
    });
    print.map_or(identity, |print| CardIdentity { print, ..identity })
}

/// The picture that can be drawn now, or `None` for the constructed face.
pub(super) fn stopgap(
    textures: &crate::textures::CardTextures,
    identity: CardIdentity,
    prefer_text: bool,
) -> Option<ImageKey> {
    if prefer_text || identity.print.get() == u16::MAX {
        return None;
    }
    let normal = ImageKey::of(identity, ArtSize::Normal);
    if textures.has_arrived(normal) {
        return Some(normal);
    }
    let small = ImageKey::of(identity, ArtSize::Small);
    textures.has_arrived(small).then_some(small)
}

/// Follows a card link without inventing an identity from its candidate list.
#[allow(clippy::too_many_arguments)]
pub(super) fn hover(
    mut overs: MessageReader<bevy::picking::events::PointerOver>,
    mut outs: MessageReader<bevy::picking::events::PointerOut>,
    links: Query<&rows::ChatCardLink>,
    adventure: Query<(), (With<AdventureCardLink>, With<rows::ChatCardLink>)>,
    duel: Option<Res<Duel>>,
    texts: Option<Res<crate::cardtext::CardTexts>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    mut hovered: ResMut<ChatHover>,
    pin: Option<Res<Pinned>>,
    ui: Option<Res<ChatUi>>,
    mut last_pin: Local<Option<Entity>>,
) {
    let Some(duel) = duel.filter(|_| ui.is_none_or(|ui| ui.at_table) || !adventure.is_empty())
    else {
        overs.clear();
        outs.clear();
        hovered.0 = None;
        return;
    };
    let lang = settings.as_deref().map_or(Lang::En, |s| Lang::of(&s.lang));
    if let Some((entity, at)) = pin.and_then(|p| p.0)
        && let Ok(link) = links.get(entity)
    {
        if *last_pin != Some(entity) {
            *last_pin = Some(entity);
            hovered.0 = identity(&duel, texts.as_deref(), lang, link).map(|identity| Request {
                span: entity,
                identity,
                at,
            });
        }
        overs.clear();
        outs.clear();
        return;
    }
    if last_pin.take().is_some() {
        hovered.0 = None;
    }
    for over in overs.read() {
        if over.pointer.id.is_touch() {
            continue;
        }
        let Ok(link) = links.get(over.entity) else {
            continue;
        };
        hovered.0 = identity(&duel, texts.as_deref(), lang, link).map(|identity| Request {
            span: over.entity,
            identity,
            at: over.pointer.position,
        });
    }
    for out in outs.read() {
        if hovered
            .0
            .as_ref()
            .is_some_and(|hover| hover.span == out.entity)
        {
            hovered.0 = None;
        }
    }
    if hovered
        .0
        .as_ref()
        .is_some_and(|hover| !links.contains(hover.span))
    {
        hovered.0 = None;
    }
}

/// Where a card of `width` stands beside the pointer without leaving the window.
fn preview_rect(at: Vec2, canvas: Vec2, width: f32) -> Rect {
    let height = width / baylee_client_core::layout::CARD_ASPECT;
    let left = if at.x + width + 32.0 <= canvas.x {
        at.x + 20.0
    } else {
        at.x - width - 20.0
    }
    .clamp(8.0, (canvas.x - width - 8.0).max(8.0));
    let top = (at.y - height / 2.0).clamp(8.0, (canvas.y - height - 8.0).max(8.0));
    Rect::new(left, top, left + width, top + height)
}

/// Draws the current chat preview, rebuilding only on a new link, face or canvas.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one preview, with its render resources
pub(super) fn sync(
    mut commands: Commands,
    hovered: Res<ChatHover>,
    duel: Option<Res<Duel>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    texts: Option<Res<crate::cardtext::CardTexts>>,
    fonts: Res<UiFonts>,
    font_assets: Option<Res<Assets<Font>>>,
    windows: Query<&Window>,
    scale: Option<Res<UiScale>>,
    mut textures: Option<ResMut<crate::textures::CardTextures>>,
    assets: Option<Res<AssetServer>>,
    ui_materials: Option<ResMut<UiCardMaterials>>,
    material_assets: Option<ResMut<Assets<CardUiMaterial>>>,
    roots: Query<Entity, With<ChatPreview>>,
    mut shown: Local<Option<ShownKey>>,
    world_camera: Query<Entity, With<crate::adventure_marks::WorldCamera>>,
) {
    let canvas = windows.iter().next().map_or(Vec2::new(1280.0, 720.0), |w| {
        crate::hud::scale::space(w, scale.as_deref())
    });
    let prefer_text = settings.as_deref().is_some_and(|s| s.prefer_text_view);
    let art = hovered.0.as_ref().and_then(|hover| {
        textures
            .as_deref()
            .and_then(|textures| stopgap(textures, hover.identity, prefer_text))
    });
    let generation = texts
        .as_deref()
        .map_or(0, crate::cardtext::CardTexts::generation);
    let materials_ready = ui_materials.is_some() && material_assets.is_some();
    let print_ready = assets.is_some() && duel.as_deref().is_some_and(|d| d.statics.is_some());
    let key = (
        hovered.0.clone(),
        art,
        generation,
        canvas,
        materials_ready,
        print_ready,
    );
    if shown.as_ref() == Some(&key) {
        return;
    }
    *shown = Some(key);
    for root in &roots {
        commands.entity(root).try_despawn();
    }
    let (Some(request), Some(duel)) = (hovered.0.as_ref(), duel) else {
        return;
    };
    let (Some(mut cache), Some(mut store)) = (ui_materials, material_assets) else {
        return;
    };
    let mut cards = crate::cardmat::UiCards {
        cache: &mut cache,
        assets: &mut store,
    };
    let picture = art.and_then(|key| {
        Some((
            key,
            textures
                .as_deref_mut()?
                .get(key, duel.statics.as_ref()?, assets.as_deref()?),
        ))
    });
    let face = if picture.is_none() {
        texts.as_deref().and_then(|texts| {
            crate::face::of_identity(request.identity.index, request.identity.face, texts)
        })
    } else {
        None
    };
    if picture.is_none() && face.is_none() {
        return;
    }
    let preview_scale = settings.as_deref().map_or(1.0, |s| s.preview_scale);
    let width = (260.0 * preview_scale)
        .clamp(140.0, 360.0)
        .min((canvas.x - 16.0).max(80.0));
    let at = request.at / scale.as_deref().map_or(1.0, |scale| scale.0);
    let rect = preview_rect(at, canvas, width);
    let root = commands
        .spawn((
            ChatPreview,
            Node {
                position_type: PositionType::Absolute,
                left: zpx(rect.min.x),
                top: zpx(rect.min.y),
                width: zpx(width),
                height: zpx(width / baylee_client_core::layout::CARD_ASPECT),
                border_radius: BorderRadius::all(zpx(12.0)),
                ..default()
            },
            crate::shellkit::surfaces::elevation_popover(),
            Pickable::IGNORE,
        ))
        .id();
    if let Ok(camera) = world_camera.single() {
        commands
            .entity(root)
            .insert((UiTargetCamera(camera), GlobalZIndex(230)));
    } else {
        commands.entity(root).insert(stacked(55));
    }
    if let Some((key, image)) = picture {
        let finish = duel.statics.as_ref().map_or(
            baylee_client_core::images::FinishTreatment::Plain,
            |statics| crate::cardmat::finish_of(statics, Some(key)),
        );
        let cache_key = format!("chat-preview:{key:?}");
        let material = cards.preview(&cache_key, finish, image);
        let node = commands
            .spawn((
                MaterialNode(material),
                Node {
                    width: zpx(width),
                    height: zpx(width / baylee_client_core::layout::CARD_ASPECT),
                    border_radius: BorderRadius::all(zpx(12.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(node);
    } else if let Some(face) = face {
        let lang = settings.as_deref().map_or(Lang::En, |s| Lang::of(&s.lang));
        let widths =
            crate::face::Widths::of(font_assets.as_deref().and_then(|a| a.get(&fonts.text)));
        crate::face::spawn_ui_card(
            &mut commands,
            &mut cards,
            root,
            lang,
            &face,
            &fonts,
            &widths,
            baylee_client_core::images::FinishTreatment::Plain,
            width,
        );
    }
}

/// Builds the Scryfall URL for a [`rows::ChatCardLink`].
#[cfg(not(target_arch = "wasm32"))]
fn scryfall_url(link: &rows::ChatCardLink) -> Option<String> {
    if let Some(print) = link.print.as_ref()
        && !print.scryfall_id.trim().is_empty()
        && print
            .scryfall_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Some(format!(
            "https://api.scryfall.com/cards/{}?format=redirect",
            print.scryfall_id.trim()
        ));
    }
    let def = baylee_cards::by_index(baylee_core::ids::CardIndex::new(link.card))?;
    let name = def
        .faces
        .get(usize::from(link.face))
        .map_or(def.name(), |f| f.name);
    let encoded: String = url::form_urlencoded::byte_serialize(name.as_bytes()).collect();
    Some(format!(
        "https://api.scryfall.com/cards/named?exact={encoded}&format=redirect"
    ))
}

/// Underlines a `[Card]` text span with a subtle external-link cue while
/// holding a modifier key (`Cmd` / `Ctrl` / `Alt`), and opens its Scryfall
/// page in the browser on modifier-click.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn scryfall_links(
    mut overs: MessageReader<bevy::picking::events::PointerOver>,
    mut outs: MessageReader<bevy::picking::events::PointerOut>,
    mut clicks: MessageReader<bevy::picking::events::PointerClick>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut spans: Query<(Entity, &rows::ChatCardLink, &mut TextSpan, &mut TextColor)>,
    mut hovered_span: Local<Option<Entity>>,
    mut decorated: Local<Option<(Entity, String, Color)>>,
    mut pin: ResMut<Pinned>,
    help: Option<Res<crate::ui_button::TouchHelp>>,
) {
    if pin.0.is_some_and(|(span, _)| !spans.contains(span))
        || keys
            .as_deref()
            .is_some_and(|k| k.just_pressed(KeyCode::Escape))
    {
        pin.0 = None;
    }
    for over in overs.read() {
        if spans.contains(over.entity) {
            *hovered_span = Some(over.entity);
        }
    }
    for out in outs.read() {
        if *hovered_span == Some(out.entity) {
            *hovered_span = None;
        }
    }
    if hovered_span.is_some_and(|e| !spans.contains(e)) {
        *hovered_span = None;
    }
    let modifier = keys.as_deref().is_some_and(|k| {
        k.any_pressed([
            KeyCode::SuperLeft,
            KeyCode::SuperRight,
            KeyCode::ControlLeft,
            KeyCode::ControlRight,
            KeyCode::AltLeft,
            KeyCode::AltRight,
        ])
    });
    let want = hovered_span.filter(|_| modifier);
    if let Some((old_entity, orig_text, orig_col)) = decorated.take() {
        if want == Some(old_entity) {
            *decorated = Some((old_entity, orig_text, orig_col));
        } else if let Ok((_, _, mut span, mut col)) = spans.get_mut(old_entity) {
            span.0 = orig_text;
            col.0 = orig_col;
        }
    }
    if let Some(target) = want
        && decorated.is_none()
        && let Ok((_, _, mut span, mut col)) = spans.get_mut(target)
    {
        let orig_text = span.0.clone();
        let orig_col = col.0;
        let underlined: String = orig_text
            .chars()
            .flat_map(|ch| {
                if ch == '[' || ch == ']' {
                    vec![ch]
                } else {
                    vec![ch, '\u{0332}']
                }
            })
            .collect();
        span.0 = if let Some(inner) = underlined.strip_suffix(']') {
            format!("{inner} \u{2197}]")
        } else {
            format!("{underlined} \u{2197}")
        };
        col.0 = Color::srgb(1.0, 0.92, 0.55);
        *decorated = Some((target, orig_text, orig_col));
    }
    for click in clicks.read() {
        if click.button != bevy::picking::pointer::PointerButton::Primary {
            continue;
        }
        if super::super::menu::held(click, help.as_deref()) {
            pin.0 = None;
            continue;
        }
        if !modifier || click.pointer.id.is_touch() {
            pin.0 = (spans.contains(click.entity) && pin.0.is_none_or(|(e, _)| e != click.entity))
                .then_some((click.entity, click.pointer.position));
            continue;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Ok((_, link, _, _)) = spans.get(click.entity)
            && let Some(url) = scryfall_url(link)
            && let Err(err) = webbrowser::open(&url)
        {
            warn!("could not open Scryfall {url}: {err}");
        }
        #[cfg(target_arch = "wasm32")]
        let _ = &spans;
    }
}

#[cfg(test)]
mod tests;
