//! A closer look belongs to the page. A changed destination cannot inherit
//! the confirmation of another one.

use super::{Action, Page, stops};
use crate::lobby::LobbyState;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::Stop;
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use crate::shellkit::{ShellMetrics, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::desk::prose::Address;
use baylee_client_kit::fonts::{tf, tf_bold};
use bevy::prelude::*;
use bevy::text::LineBreak;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Preview {
    Link(Address),
    Picture(Handle<Image>, UVec2),
}

pub(super) fn answer(page: &mut Page, action: &Action, state: Option<&LobbyState>) {
    match action {
        Action::Dismiss => page.preview = None,
        Action::Zoom(closer) if matches!(page.preview, Some(Preview::Picture(..))) => {
            page.zoom = if *closer {
                (page.zoom + 1).min(14)
            } else {
                page.zoom.saturating_sub(1)
            };
        }
        Action::Visit(address)
            if page.preview.as_ref() == Some(&Preview::Link(address.clone())) =>
        {
            page.preview = None;
            if !page.right_ended()
                && let Some(state) = state
            {
                super::super::source::open_address(address.url(), state);
            }
        }
        _ => {}
    }
}

#[derive(Component)]
pub(super) struct Root(Preview, ShellMetrics, Lang);

pub(super) fn draw(commands: &mut Commands, kit: Kit, page: &Page, roots: &Query<(Entity, &Root)>) {
    let want = page
        .preview
        .as_ref()
        .filter(|_| page.is_open() && !page.right_ended());
    for (entity, root) in roots {
        if want == Some(&root.0) && root.1 == kit.m && root.2 == kit.lang() {
            return;
        }
        commands.entity(entity).try_despawn();
    }
    let Some(want) = want else { return };
    let root = match want {
        Preview::Link(address) => confirm(commands, kit, address),
        Preview::Picture(image, size) => super::picture::large(commands, kit, image, *size),
    };
    commands
        .entity(root)
        .insert(Root(want.clone(), kit.m, kit.lang()));
}

fn confirm(commands: &mut Commands, kit: Kit, address: &Address) -> Entity {
    let words = |s: &str, font, colour| {
        (
            Text::new(s),
            font,
            TextColor(colour),
            TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
            Node {
                width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        )
    };
    let host = commands
        .spawn(words(
            address.host(),
            tf_bold(kit.fonts, kit.m.text),
            kit.look().accent,
        ))
        .id();
    let url = commands
        .spawn(words(
            address.url(),
            tf(kit.fonts, kit.m.text),
            kit.look().ink,
        ))
        .id();
    let cancel = controls::button(
        commands,
        kit,
        Phrase::ChallengeCancel.text(kit.lang()),
        Weight::Secondary,
        Live::Yes,
        None,
        (Action::Dismiss, Stop::new(stops::QUESTION.name, "cancel")),
    );
    let open = controls::button(
        commands,
        kit,
        Phrase::ManageVisitGo.text(kit.lang()),
        Weight::Primary,
        Live::Yes,
        None,
        (
            Action::Visit(address.clone()),
            Stop::new(stops::QUESTION.name, "go"),
        ),
    );
    let header =
        SheetHeader::new(Phrase::ManageVisitTitle.text(kit.lang())).close((Action::Dismiss, ()));
    let surface = surfaces::sheet_box_headed(
        commands,
        kit,
        SheetWidth::Medium,
        header,
        &[host, url],
        &[cancel, open],
        Action::Nothing,
    );
    surfaces::scrim(
        commands,
        kit,
        tokens::z::SHEET + 2,
        Action::Dismiss,
        surface,
    )
}
