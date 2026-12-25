use super::{Action, Book, ORDER, Origin, Page, picker, worker};
use crate::{
    hud::{UiFonts, glyph},
    lobby::{LobbyState, advent::collection},
    reward,
    shellkit::{
        InputClass, ShellMetrics,
        controls::{self, Kit, Live, Weight},
        focus::Stop,
        surfaces::{self, SheetHeader},
        tokens,
    },
};
use baylee_account::advent::{Kind, collection::Item};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;

mod gallery;
mod media;
pub(super) use media::fill;
#[derive(Component)]
pub(super) struct Scroller;

#[derive(PartialEq, Eq)]
struct Inventory {
    revision: u64,
    loaded: bool,
    failed: bool,
    preview: Option<(bool, bool)>,
}

#[derive(Default)]
pub(super) struct Paint {
    shell: Option<(reward::Dialog, ShellMetrics, Lang, Origin)>,
    inventory: Option<Inventory>,
    position: Option<Position>,
}

#[derive(PartialEq, Eq)]
struct Position {
    page: usize,
    deck: Option<uuid::Uuid>,
    filters: u64,
    kind: Option<Kind>,
}

fn line(c: &mut Commands, parent: Entity, kit: Kit, text: &str) {
    let row = c
        .spawn((
            Text::new(text),
            crate::hud::tf(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(parent).add_child(row);
}
fn button(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    label: &str,
    action: Action,
    stop: Stop,
    chosen: bool,
) {
    let weight = if chosen {
        Weight::Primary
    } else {
        Weight::Secondary
    };
    let row = controls::button(
        c,
        kit,
        label,
        weight,
        Live::Yes,
        None,
        (action, stop, crate::shellkit::focus::Current(chosen)),
    );
    c.entity(parent).add_child(row);
}
pub(super) fn stop(key: &'static str) -> Stop {
    Stop::new(ORDER.name, key)
}
pub(super) fn choice(index: usize) -> Stop {
    Stop::item(ORDER.name, "item", u8::try_from(index).unwrap_or_default())
}
fn title(kind: Kind) -> Phrase {
    match kind {
        Kind::Sleeve => Phrase::DeckAppearanceSleeve,
        Kind::Playmat => Phrase::DeckAppearanceMat,
    }
}
fn preview(c: &mut Commands, body: Entity, kit: Kit, item: &Item, book: &Book) {
    let lang = kit.lang();
    reward::show(c, body, kit, item, Some(book));
    if book.image_error(item.id).is_some() {
        button(
            c,
            body,
            kit,
            Phrase::DeckAppearanceRetry.text(lang),
            Action::RetryImage,
            stop("retry"),
            false,
        );
    }
}

fn deck_title(c: &mut Commands, body: Entity, kit: Kit, name: &str) {
    let deck =
        crate::lobby::parts::marked_line(c, kit, glyph::LIBRARY, name, kit.m.head, tokens::INK);
    c.entity(body).add_child(deck);
}

fn loading(c: &mut Commands, kit: Kit, body: Entity, foot: Entity, page: &Page, book: &Book) {
    // The local summary already supplies the title. Keep the dialog at
    // preview size until the private deck arrives with its current look.
    let title = page.reading.and_then(|id| {
        page.decks
            .iter()
            .find(|row| uuid::Uuid::parse_str(&row.id).ok() == Some(id))
    });
    let item = page
        .selected
        .and_then(|id| book.inventory().iter().find(|item| item.id == id));
    if let (Some(deck), Some(item)) = (title, item) {
        deck_title(c, body, kit, &deck.name);
        reward::show(c, body, kit, item, Some(book));
        line(c, foot, kit, Phrase::ChallengeLoading.text(kit.lang()));
    } else {
        line(c, body, kit, Phrase::ChallengeLoading.text(kit.lang()));
    }
}

fn slots(c: &mut Commands, body: Entity, kit: Kit, kind: Kind, banner: bool) {
    let tabs = controls::segmented(
        c,
        kit,
        &[
            title(Kind::Sleeve).text(kit.lang()),
            title(Kind::Playmat).text(kit.lang()),
            Phrase::ShelfBanner.text(kit.lang()),
        ],
        if banner {
            2
        } else {
            usize::from(kind == Kind::Playmat)
        },
        |i| match i {
            0 => (Action::Slot(Kind::Sleeve), stop("sleeve")),
            1 => (Action::Slot(Kind::Playmat), stop("mat")),
            _ => (Action::Banner, stop("banner")),
        },
    );
    c.entity(body).add_child(tabs);
}

fn banner_preview(c: &mut Commands, body: Entity, kit: Kit, p: &Page) {
    let Some(banner) = p.current_banner() else {
        return;
    };
    super::banner::attach(c, body, (kit.m.px(480.0), kit.m.px(7.0)), banner);
    line(
        c,
        body,
        kit,
        &format!(
            "{}  {}% · {}%",
            Phrase::ShelfPosition.text(kit.lang()),
            banner.x,
            banner.y
        ),
    );
    let row = crate::lobby::parts::row(c, kit, true);
    c.entity(body).add_child(row);
    for (index, (icon, dx, dy)) in [
        (glyph::ARROW_LEFT, -25, 0),
        (glyph::ARROW_RIGHT, 25, 0),
        ('\u{f062}', 0, -25),
        ('\u{f063}', 0, 25),
    ]
    .into_iter()
    .enumerate()
    {
        let arrow = crate::lobby::parts::icon_button(c, kit, icon, Action::Shift(dx, dy));
        crate::lobby::orders::item(c, arrow, &ORDER, "position", index);
        c.entity(row).add_child(arrow);
    }
    button(
        c,
        row,
        kit,
        Phrase::ShelfZoom.text(kit.lang()),
        Action::Zoom,
        stop("zoom"),
        banner.close,
    );
}

fn gallery_actions(c: &mut Commands, foot: Entity, kit: Kit, p: &Page, current: bool) {
    let lang = kit.lang();
    button(
        c,
        foot,
        kit,
        Phrase::DeckAppearanceDefault.text(lang),
        Action::Select(None),
        stop("default"),
        p.selected.is_none(),
    );
    let space = crate::lobby::parts::grow(c);
    c.entity(foot).add_child(space);
    if !current && p.pending.is_none() {
        button(
            c,
            foot,
            kit,
            Phrase::ShellUndo.text(lang),
            Action::Undo,
            stop("undo"),
            false,
        );
    }
}

pub(super) fn contents(c: &mut Commands, body: Entity, foot: Entity, kit: Kit, p: &Page, b: &Book) {
    let lang = kit.lang();
    let editor = p.editing();
    if !editor && p.reading.is_some() && p.pending.is_none() {
        reward::action(
            c,
            foot,
            kit,
            glyph::ARROW_LEFT,
            Phrase::Back,
            Weight::Secondary,
            (Action::Back, stop("back")),
        );
    }
    if p.problem.is_some() || b.inventory_error().is_some() {
        let why = if p.problem == Some(baylee_account::Error::Conflict) {
            Phrase::DeckAppearanceChanged
        } else {
            Phrase::DeckAppearanceFailed
        };
        line(c, body, kit, why.text(lang));
        button(
            c,
            foot,
            kit,
            Phrase::DeckAppearanceRetry.text(lang),
            Action::Retry,
            stop("retry"),
            false,
        );
        if p.problem.is_some() || !b.inventory_loaded() {
            return;
        }
    }
    if (p.pending.is_some() && p.deck.is_none()) || !b.inventory_loaded() {
        loading(c, kit, body, foot, p, b);
        return;
    }
    let Some(d) = &p.deck else {
        picker::draw(c, kit, body, foot, p);
        return;
    };
    let kind = p.kind.unwrap_or(Kind::Sleeve);
    let current =
        p.matches_banner() || (p.framing.is_none() && worker::slot(d.look, kind) == p.selected);
    if editor {
        gallery::draw(c, body, kit, p, b, d, kind);
        gallery_actions(c, foot, kit, p, current);
    } else {
        deck_title(c, body, kit, &d.name);
        if let Some(item) = p
            .selected
            .and_then(|id| b.inventory().iter().find(|r| r.id == id))
        {
            preview(c, body, kit, item, b);
        } else if p.selected.is_some() {
            line(c, body, kit, Phrase::DeckAppearanceUnavailable.text(lang));
        }
    }
    if p.pending.is_some() {
        line(c, foot, kit, Phrase::ChallengeLoading.text(lang));
    } else if current {
        // Saved says so with a green tick; the deck's look as it stands, muted.
        let said = crate::lobby::parts::glyph_line(
            c,
            kit,
            crate::hud::glyph::CHECK,
            if p.saved {
                Phrase::DeckAppearanceSaved
            } else {
                Phrase::DeckAppearanceCurrent
            }
            .text(lang),
            if p.saved { tokens::GAIN } else { tokens::MUTED },
        );
        c.entity(foot).add_child(said);
    } else if p.can_apply_banner(b)
        || (p.framing.is_none()
            && p.selected
                .is_none_or(|id| b.inventory().iter().any(|r| r.id == id && r.kind == kind)))
    {
        reward::action(
            c,
            foot,
            kit,
            glyph::CHECK,
            Phrase::DeckAppearanceApply,
            Weight::Gold,
            (Action::Apply, stop("apply")),
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    mut commands: Commands,
    page: Res<Page>,
    book: Res<Book>,
    lobby: Res<LobbyState>,
    fonts: Res<UiFonts>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui: Option<Res<UiScale>>,
    input: Option<Res<InputClass>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    mut paint: Local<Paint>,
    mut scrollers: Query<&mut ScrollPosition, With<Scroller>>,
) {
    let Some(origin) = page.origin.filter(|_| page.authorized(&book)) else {
        if let Some((dialog, ..)) = paint.shell.take() {
            commands.entity(dialog.root).try_despawn();
            *paint = Paint::default();
        }
        return;
    };
    let lang = lobby.lobby.lang();
    let (width, height) = windows.iter().next().map_or((1024., 720.), |window| {
        crate::hud::scale::desktop_dimensions(window, ui.as_deref())
    });
    let metrics = crate::lobby::header::kit_metrics(
        width,
        height,
        settings.as_deref().map_or_default(|s| s.text_size),
        input.as_deref().copied().unwrap_or_default(),
    );
    let kit = Kit {
        m: metrics,
        fonts: &fonts,
        language: lang,
    };
    let same_shell = paint.shell.is_some_and(|(_, old, old_lang, old_origin)| {
        old == metrics && old_lang == lang && old_origin == origin
    });
    let inventory = Inventory {
        revision: book.inventory_revision(),
        loaded: book.inventory_loaded(),
        failed: book.inventory_error().is_some(),
        preview: page.selected.filter(|_| page.reading.is_some()).map(|id| {
            (
                !page.editing() && book.image(id).is_some(),
                book.image_error(id).is_some(),
            )
        }),
    };
    if same_shell && !page.is_changed() && paint.inventory.as_ref() == Some(&inventory) {
        return;
    }
    let position = Position {
        page: page.list_index,
        deck: page.reading,
        filters: page.picker.revision,
        kind: page.kind,
    };
    let dialog = if same_shell && let Some((dialog, ..)) = paint.shell {
        if paint.position.as_ref() != Some(&position) {
            for mut scroll in &mut scrollers {
                scroll.0 = Vec2::ZERO;
            }
        }
        commands.entity(dialog.body).despawn_children();
        commands.entity(dialog.foot).despawn_children();
        dialog
    } else {
        if let Some((old, ..)) = paint.shell.take() {
            commands.entity(old.root).try_despawn();
        }
        let header = match origin {
            Origin::Editor(_) | Origin::Shelf(_) => {
                SheetHeader::new(Phrase::DeckAppearance.text(lang))
            }
            Origin::Reward(id, _) => {
                let mut header = SheetHeader::new(Phrase::DeckAppearanceChooseDeck.text(lang));
                if let Some(item) = book.inventory().iter().find(|r| r.id == id) {
                    header = header.subtitle_colored(collection::title(item, lang), tokens::GOLD);
                }
                header
            }
        }
        .icon_colored(glyph::LIBRARY, tokens::GOLD)
        .close((Action::Close, stop("close")));
        let dialog = reward::dialog_with_height(
            &mut commands,
            kit,
            header,
            crate::social::window::G_PANEL + 180,
            Scroller,
            page.editing().then_some(636.),
        );
        commands
            .entity(dialog.root)
            .insert(surfaces::ModalKey(0xAD7E_1225));
        paint.shell = Some((dialog, metrics, lang, origin));
        dialog
    };
    contents(&mut commands, dialog.body, dialog.foot, kit, &page, &book);
    paint.inventory = Some(inventory);
    paint.position = Some(position);
}
