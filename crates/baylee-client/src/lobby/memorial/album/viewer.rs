//! Full-size photograph lightbox standardized on `shellkit` dialog surfaces.
mod geometry;
pub(in crate::lobby::memorial) use geometry::{PhotoPan, input, layout};
use geometry::{drag, restore};

use super::{ALBUM_ORDER, MemorialPress, photos, style};
use crate::lobby::{LobbyState, Press};
use crate::shellkit::{
    Frame,
    controls::{Kit, Live},
    focus::Stop,
    metrics::px_fixed,
    surfaces, tokens,
};
use baylee_client_core::i18n::Phrase;
use bevy::prelude::*;

#[derive(Component)]
pub(in crate::lobby::memorial) struct PhotoViewport;
#[derive(Component)]
pub(in crate::lobby::memorial) struct LargePhoto;

#[derive(Component)]
pub(in crate::lobby::memorial) struct ShownPhoto(usize);

pub(super) struct Viewer {
    surface: Entity,
    header: Entity,
    toolbar: Entity,
    photo: usize,
    zoom: u8,
}

impl Viewer {
    pub(super) fn follow(&mut self, c: &mut Commands, state: &LobbyState, kit: Kit) {
        if self.photo != state.memorial.photo {
            self.photo = state.memorial.photo;
            c.entity(self.header).try_despawn();
            self.header = header(c, state, kit);
            c.entity(self.surface).insert_children(0, &[self.header]);
        }
        if self.zoom != state.memorial.zoom {
            self.zoom = state.memorial.zoom;
            c.entity(self.toolbar).try_despawn();
            self.toolbar = toolbar(c, state, kit);
            c.entity(self.surface).add_child(self.toolbar);
        }
    }
}

fn photo_stage(
    c: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    assets: Option<&AssetServer>,
) -> Entity {
    let stage = c
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_height: px_fixed(0.0),
                padding: UiRect::all(px_fixed(kit.m.pad)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let viewport = c
        .spawn((
            PhotoViewport,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                min_height: px_fixed(0.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(style::PHOTO_LINER),
            BorderColor::all(style::BRASS_BORDER.with_alpha(0.55)),
        ))
        .observe(drag)
        .id();
    let path = format!("memorial/full/baylee-{}.jpg", state.memorial.photo + 1);
    let image = c
        .spawn((
            LargePhoto,
            ShownPhoto(state.memorial.photo),
            Visibility::Hidden,
            ImageNode::new(assets.map_or_else(Handle::default, |a| a.load(path))),
            Node {
                width: px_fixed(1.0),
                height: px_fixed(1.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    restore(c, image);
    c.entity(viewport).add_child(image);
    c.entity(stage).add_child(viewport);
    stage
}

pub(super) fn draw(
    c: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    assets: Option<&AssetServer>,
) -> (Entity, Viewer) {
    let phone = kit.m.frame == Frame::Phone;
    let surface = surfaces::dialog(
        c,
        kit,
        Val::Percent(94.0),
        style::BRASS_BORDER,
        Press::Memorial(MemorialPress::Nothing),
    );
    c.entity(surface)
        .insert((
            BackgroundColor(Color::NONE),
            style::dialog_gradient(),
            style::dialog_border(),
        ))
        .entry::<Node>()
        .and_modify(move |mut node| {
            if phone {
                node.width = Val::Percent(100.0);
                node.max_width = Val::Percent(100.0);
                node.height = Val::Percent(100.0);
                node.max_height = Val::Percent(100.0);
            } else {
                node.width = Val::Percent(94.0);
                node.max_width = kit.m.px(1040.0);
                node.height = Val::Vh(88.0);
                node.max_height = Val::Vh(90.0);
            }
        });
    super::super::motion::attach(c, surface);

    let header = header(c, state, kit);
    let stage = photo_stage(c, state, kit, assets);
    let toolbar = toolbar(c, state, kit);
    c.entity(surface).add_children(&[header, stage, toolbar]);

    let scrim = surfaces::scrim(
        c,
        kit,
        tokens::z::TOAST + 1,
        Press::Memorial(MemorialPress::PhotoClose),
        surface,
    );
    (
        scrim,
        Viewer {
            surface,
            header,
            toolbar,
            photo: state.memorial.photo,
            zoom: state.memorial.zoom,
        },
    )
}

fn header(c: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let lang = state.lobby.lang();
    let mut close_access = accesskit::Node::new(accesskit::Role::Button);
    close_access.set_label(Phrase::SheetClose.text(lang));
    let sub = format!(
        "Baylee · {:02} / {:02}",
        state.memorial.photo + 1,
        photos::PHOTOS.len()
    );
    surfaces::dialog_header(
        c,
        kit,
        surfaces::SheetHeader::new(Phrase::MemorialPhotos.text(lang))
            .icon_colored('\u{f03e}', style::BRASS_LIGHT)
            .subtitle_colored(&sub, style::BRASS_LIGHT)
            .close((
                Press::Memorial(MemorialPress::PhotoClose),
                Stop::new(ALBUM_ORDER.name, "photo-close"),
                bevy::a11y::AccessibilityNode(close_access),
            )),
    )
}

/// Full images are loaded on demand. Keep the current image and its fitted
/// dimensions until a replacement is ready.
#[allow(clippy::type_complexity)] // The query is the single lightbox image.
pub(in crate::lobby::memorial) fn show_photo(
    mut c: Commands,
    state: Res<LobbyState>,
    assets: Option<Res<AssetServer>>,
    mut images: Query<(Entity, &mut ImageNode, &mut ShownPhoto), With<LargePhoto>>,
    mut pending: Local<Option<(usize, Handle<Image>)>>,
) {
    let (Some(assets), Ok((entity, mut node, mut shown))) = (assets, images.single_mut()) else {
        if pending.is_some() {
            *pending = None;
        }
        return;
    };
    let photo = state.memorial.photo;
    if shown.0 == photo {
        return;
    }
    if pending.as_ref().is_none_or(|(index, _)| *index != photo) {
        *pending = Some((
            photo,
            assets.load(format!("memorial/full/baylee-{}.jpg", photo + 1)),
        ));
    }
    if pending
        .as_ref()
        .is_some_and(|(_, image)| assets.is_loaded_with_dependencies(image.id()))
        && let Some((_, image)) = pending.take()
    {
        node.image = image;
        shown.0 = photo;
        restore(&mut c, entity);
    }
}

fn toolbar(c: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let lang = state.lobby.lang();
    let toolbar = c
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(px_fixed(kit.m.pad), kit.m.px(11.0)),
                column_gap: px_fixed(kit.m.gap),
                row_gap: kit.m.px(8.0),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                flex_shrink: 0.0,
                border: UiRect::top(px_fixed(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.018, 0.036, 0.062, 0.38)),
            BorderColor::all(style::BRASS_BORDER.with_alpha(0.28)),
            Pickable::IGNORE,
        ))
        .id();
    let navigation = photos::navigation(c, state, kit, false);
    let zoom = c
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let out = style::step_button(
        c,
        kit,
        Some('\u{f068}'),
        "",
        None,
        if state.memorial.zoom > 0 {
            Live::Yes
        } else {
            Live::No(Phrase::MemorialZoomMinimum.text(lang))
        },
        false,
        false,
        Phrase::MemorialZoomOut.text(lang),
        (
            Press::Memorial(MemorialPress::ZoomOut),
            Stop::new(ALBUM_ORDER.name, "zoom-out"),
        ),
    );
    let percent = style::pill_counter(
        c,
        kit,
        &format!("{} %", 100 + u16::from(state.memorial.zoom) * 50),
    );
    let into = style::step_button(
        c,
        kit,
        Some('\u{f067}'),
        "",
        None,
        if state.memorial.zoom < 6 {
            Live::Yes
        } else {
            Live::No(Phrase::MemorialZoomMaximum.text(lang))
        },
        false,
        false,
        Phrase::MemorialZoomIn.text(lang),
        (
            Press::Memorial(MemorialPress::ZoomIn),
            Stop::new(ALBUM_ORDER.name, "zoom-in"),
        ),
    );
    let fit_word = Phrase::MemorialFit.text(lang);
    let fit = style::step_button(
        c,
        kit,
        Some('\u{f065}'),
        fit_word,
        None,
        Live::Yes,
        false,
        false,
        fit_word,
        (
            Press::Memorial(MemorialPress::Fit),
            Stop::new(ALBUM_ORDER.name, "fit"),
        ),
    );
    c.entity(zoom).add_children(&[out, percent, into, fit]);
    c.entity(toolbar).add_children(&[navigation, zoom]);
    toolbar
}
