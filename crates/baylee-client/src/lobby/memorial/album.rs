//! The album's persistent modal and the pieces updated while it is open.
mod chrome;
mod pages;
mod photos;
mod style;
mod viewer;
use super::{ALBUM_ORDER, CloudArt, MemorialPress};
use crate::DuelPhase;
use crate::hud::UiFonts;
use crate::lobby::{List, LobbyState, Press, Screen, Scrolled, header};
use crate::shellkit::controls::Kit;
use crate::shellkit::{Frame, InputClass, ShellMetrics, surfaces, tokens};
use baylee_client_core::i18n::Lang;
use bevy::prelude::*;
pub(super) use pages::reading_keys;
pub(super) use viewer::{PhotoPan, input as viewer_input, layout as viewer_layout, show_photo};

struct Book {
    surface: Entity,
    chapters: Entity,
    page: pages::Page,
    footer: Entity,
    chapter: usize,
}

enum Contents {
    Book(Book),
    Viewer(viewer::Viewer),
}

#[derive(Clone, Copy, PartialEq)]
struct Key {
    metrics: ShellMetrics,
    lang: Lang,
    viewing: bool,
    cloud: bool,
    assets: bool,
}

#[derive(Default)]
pub(super) struct Album {
    open: Option<(Key, Entity, Contents)>,
    photo: usize,
}

/// The scrim and its focus and scroll targets outlive lobby redraws. Chapter
/// and photo changes touch only the pieces that display their contents.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // Bevy supplies modal geometry and its locally cached assets.
pub(super) fn sync(
    mut c: Commands,
    state: Res<LobbyState>,
    phase: Res<State<DuelPhase>>,
    fonts: Option<Res<UiFonts>>,
    windows: Query<&Window>,
    (ui, input, settings): (
        Option<Res<UiScale>>,
        Res<InputClass>,
        Option<Res<crate::settings::ClientSettings>>,
    ),
    (assets, art): (Option<Res<AssetServer>>, Option<Res<CloudArt>>),
    mut scrolled: ResMut<Scrolled>,
    mut counts: Query<&mut Text, With<photos::Count>>,
    mut album: Local<Album>,
) {
    let open = *phase.get() == DuelPhase::Closed
        && state.memorial.open
        && !state.settings_open()
        && !state.terms.up()
        && matches!(state.lobby.screen(), Screen::SignIn { .. } | Screen::Table);
    let Some(fonts) = fonts.as_deref().filter(|_| open) else {
        if let Some((_, root, _)) = album.open.take() {
            c.entity(root).try_despawn();
        }
        return;
    };
    let (width, height) = windows.iter().next().map_or((1280.0, 800.0), |window| {
        crate::hud::scale::desktop_dimensions(window, ui.as_deref())
    });
    let step = settings
        .as_ref()
        .map_or_else(Default::default, |s| s.text_size);
    let m = header::kit_metrics(width, height, step, *input);
    let lang = state.lobby.lang();
    let kit = Kit {
        fonts,
        m,
        german: lang == Lang::De,
    };
    let key = Key {
        metrics: m,
        lang,
        viewing: state.memorial.viewing,
        cloud: art.is_some(),
        assets: assets.is_some(),
    };
    if let Some((old_key, _, contents)) = album.open.as_mut()
        && *old_key == key
    {
        match contents {
            Contents::Book(book) => book.follow(&mut c, &state, kit, &mut scrolled),
            Contents::Viewer(viewer) => viewer.follow(&mut c, &state, kit),
        }
        let photo = state.memorial.photo;
        if album.photo != photo {
            album.photo = photo;
            let words = photos::count_text(photo);
            for mut count in &mut counts {
                if count.0 != words {
                    count.0.clone_from(&words);
                }
            }
        }
        return;
    }
    if let Some((_, root, _)) = album.open.take() {
        c.entity(root).try_despawn();
    }
    let (root, contents) = if state.memorial.viewing {
        let (root, viewer) = viewer::draw(&mut c, &state, kit, assets.as_deref());
        (root, Contents::Viewer(viewer))
    } else {
        let (root, book) = draw(
            &mut c,
            &state,
            kit,
            assets.as_deref(),
            art.as_deref(),
            &scrolled,
        );
        (root, Contents::Book(book))
    };
    album.photo = state.memorial.photo;
    album.open = Some((key, root, contents));
}

impl Book {
    fn follow(&mut self, c: &mut Commands, state: &LobbyState, kit: Kit, scrolled: &mut Scrolled) {
        if self.chapter == state.memorial.chapter {
            return;
        }
        self.chapter = state.memorial.chapter;
        scrolled.set(List::Memorial, 0.0);
        for entity in [self.chapters, self.page.story, self.footer] {
            c.entity(entity).try_despawn();
        }
        self.chapters = chrome::chapters(c, state, kit);
        self.page.story = pages::story_card(c, state, kit);
        self.footer = chrome::footer(c, state, kit);
        pages::describe(c, self.page.reading, state);
        c.entity(self.page.reading)
            .insert(ScrollPosition::default())
            .add_child(self.page.story);
        c.entity(self.surface)
            .insert_children(1, &[self.chapters])
            .add_child(self.footer);
    }
}

fn draw(
    c: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    assets: Option<&AssetServer>,
    art: Option<&CloudArt>,
    scrolled: &Scrolled,
) -> (Entity, Book) {
    let phone = kit.m.frame == Frame::Phone;
    let alongside = matches!(kit.m.frame, Frame::Wide | Frame::Vast);
    let surface = surfaces::dialog(
        c,
        kit,
        Val::Percent(92.0),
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
                node.width = Val::Percent(92.0);
                node.max_width = kit.m.px(if alongside { 1100.0 } else { 820.0 });
                node.height = Val::Vh(86.0);
                node.max_height = kit.m.px(780.0);
            }
        });
    super::motion::attach(c, surface);

    let header = chrome::header(c, state, kit, art);
    let chapters = chrome::chapters(c, state, kit);
    let gallery = photos::showcase(c, state, kit, assets, alongside);
    let page = pages::draw(c, state, kit, scrolled, (!alongside).then_some(gallery));
    let body = if alongside {
        c.spawn((
            Node {
                min_height: Val::Px(0.0),
                flex_grow: 1.0,
                column_gap: kit.m.px(8.0),
                padding: UiRect::right(kit.m.px(24.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[page.band, gallery])
        .id()
    } else {
        page.band
    };
    let footer = chrome::footer(c, state, kit);
    c.entity(surface)
        .add_children(&[header, chapters, body, footer]);

    let scrim = surfaces::scrim(
        c,
        kit,
        tokens::z::TOAST + 1,
        Press::Memorial(MemorialPress::Close),
        surface,
    );
    (
        scrim,
        Book {
            surface,
            chapters,
            page,
            footer,
            chapter: state.memorial.chapter,
        },
    )
}
