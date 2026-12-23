//! What only a build with a session at Baylee Central has on the account
//! page: the picture and its cutting, the public page, the e-mail address,
//! where the account is signed in, and the download.

use baylee_account::SignedIn;
use baylee_account::owner::SessionKind;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::settings_map::Row;
use bevy::prelude::*;

use super::super::View;
use super::super::rows::{Out, item, stop};
use super::{DISC, act, column, run};
use crate::account::{
    AccountPress, CropView, Page, Photo, Site, Work, ZoomSlider, cut_out, start_dragging,
};
use crate::shellkit::controls::{self, Live, Weight};
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::tokens;

/// Choosing and removing the picture. While one is being cut its own
/// buttons stand under it instead.
pub(super) fn picture_buttons(out: &mut Out, view: &View) -> Vec<Entity> {
    let desk = &view.state.account;
    if !view.state.central_ready() || desk.photo.is_some() {
        return Vec::new();
    }
    let mut buttons = Vec::new();
    // A Central that takes pictures on its website alone, or an upload it
    // blocked: the button leads there.
    let here = desk.takes_pictures() && crate::filepick::AVAILABLE;
    let (text, press) = if here || desk.own.is_none() {
        (Phrase::PictureChoose, AccountPress::Choose)
    } else {
        (Phrase::PictureOnWebsite, AccountPress::Open(Site::Profile))
    };
    buttons.push(waiting_button(
        out,
        view,
        "picture",
        0,
        text,
        Weight::Primary,
        press,
    ));
    let worn = desk
        .own
        .as_ref()
        .and_then(|own| own.picture.as_ref())
        .is_some_and(|own| own.picture.is_some());
    if worn {
        buttons.push(waiting_button(
            out,
            view,
            "picture",
            1,
            Phrase::PictureRemove,
            Weight::Secondary,
            AccountPress::Remove,
        ));
    }
    buttons
}

/// A button that waits while something is under way.
fn waiting_button(
    out: &mut Out,
    view: &View,
    id: &'static str,
    at: usize,
    text: Phrase,
    weight: Weight,
    press: AccountPress,
) -> Entity {
    let desk = &view.state.account;
    let wait = match desk.work {
        Some(Work::Reading | Work::Turning) => Some(Phrase::PictureReading),
        Some(Work::Sending) => Some(Phrase::PictureSending),
        Some(Work::Asking) => Some(Phrase::VeilTalking),
        None if desk.own.is_none() && desk.page != Page::Silent => Some(Phrase::VeilTalking),
        None => None,
    };
    let live = wait.map_or(Live::Yes, |why| Live::No(why.text(out.lang)));
    controls::button(
        out.commands,
        out.kit,
        text.text(out.lang),
        weight,
        live,
        None,
        (act(press), item(id, at)),
    )
}

/// The picture being cut, and what there is to say about the picture.
pub(super) fn picture(out: &mut Out, view: &View) {
    let lang = out.lang;
    let desk = &view.state.account;
    if !view.state.central_ready() {
        return;
    }
    if desk.photo.is_some() {
        cutting(out, view);
    }
    let under_way = match desk.work {
        Some(Work::Reading) => Some(Phrase::PictureReading),
        Some(Work::Sending) => Some(Phrase::PictureSending),
        _ => None,
    };
    let own = desk.own.as_ref().and_then(|own| own.picture.as_ref());
    let (words, ink) = if let Some(phrase) = under_way {
        (phrase.text(lang).to_owned(), tokens::MUTED)
    } else if let Some((said, wrong)) = &desk.said
        && desk.about == Row::Picture
    {
        let ink = if *wrong { tokens::DANGER } else { tokens::INK };
        (said.clone(), ink)
    } else if own.is_some_and(|own| own.block.is_some()) {
        (Phrase::PictureBlocked.text(lang).to_owned(), tokens::DANGER)
    } else if own.is_some_and(|own| own.picture.is_none() && own.notice.is_some()) {
        (
            Phrase::PictureTakenDown.text(lang).to_owned(),
            tokens::DANGER,
        )
    } else if desk.photo.is_none() && desk.takes_pictures() {
        (Phrase::PictureDropHint.text(lang).to_owned(), tokens::MUTED)
    } else {
        return;
    };
    sentence(out, &words, ink);
}

/// How the last thing about `row` went, under it.
fn said(out: &mut Out, view: &View, row: Row) {
    let desk = &view.state.account;
    if let Some((said, wrong)) = &desk.said
        && desk.about == row
    {
        let ink = if *wrong { tokens::DANGER } else { tokens::INK };
        sentence(out, said, ink);
    }
}

fn sentence(out: &mut Out, words: &str, ink: Color) {
    let line = controls::label(out.commands, out.kit, words, out.kit.m.small, ink);
    out.commands
        .entity(line)
        .insert(TextLayout::new(Justify::Left, LineBreak::WordOrCharacter));
    out.commands.entity(out.column).add_child(line);
}

/// One view of the square being cut, `size` across.
fn cut_view(out: &mut Out, photo: &Photo, size: f32, round: bool) -> Entity {
    let radius = if round {
        size / 2.0
    } else {
        tokens::RADIUS_CONTROL
    };
    out.commands
        .spawn((
            CropView,
            ImageNode::new(photo.image.clone()).with_rect(cut_out(&photo.crop)),
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(Val::Px(radius)),
                ..default()
            },
            // What is clear in the picture stands on the disc's own ground.
            BackgroundColor(tokens::CONTROL),
            Pickable::IGNORE,
        ))
        .id()
}

/// The square with the picture under it, and how others will see it.
fn cutting(out: &mut Out, view: &View) {
    let lang = out.lang;
    let Some(photo) = &view.state.account.photo else {
        return;
    };
    let factor = out.kit.m.factor.max(1.0);
    let square = cut_view(out, photo, 264.0 * factor, false);
    out.commands.entity(square).insert(Pickable::default());
    start_dragging(out.commands, square);
    let heading = out.words(Phrase::PictureAsOthers.text(lang), true);
    let large = cut_view(out, photo, DISC * factor, true);
    let small = cut_view(out, photo, 40.0 * factor, true);
    let handle = crate::lobby::header::own_handle(view.state).unwrap_or_default();
    let name = controls::label(out.commands, out.kit, handle, out.kit.m.text, tokens::INK);
    let others = run(out, 16.0, &[large, small, name]);
    let zoom_label = out.words(Phrase::PictureZoom.text(lang), true);
    let zoom = controls::slider_with_readout(
        out.commands,
        out.kit,
        ZoomSlider::value(photo.crop.zoom()),
        (ZoomSlider, stop("picture-zoom")),
        |v| format!("{:.1}\u{d7}", ZoomSlider::zoom(v)),
    );
    let drag = out.words(Phrase::PictureDragHint.text(lang), true);
    let save = waiting_button(
        out,
        view,
        "picture-go",
        0,
        Phrase::PictureSave,
        Weight::Primary,
        AccountPress::Save,
    );
    let turn = waiting_button(
        out,
        view,
        "picture-go",
        1,
        Phrase::PictureTurn,
        Weight::Secondary,
        AccountPress::Turn,
    );
    let cancel = waiting_button(
        out,
        view,
        "picture-go",
        2,
        Phrase::ActCancel,
        Weight::Secondary,
        AccountPress::Cancel,
    );
    let buttons = out.wrap(&[save, turn, cancel]);
    let side = column(
        out,
        260.0,
        &[heading, others, zoom_label, zoom, drag, buttons],
    );
    let widest = out.kit.m.px(440.0);
    out.commands
        .entity(side)
        .entry::<Node>()
        .and_modify(move |mut node| node.max_width = widest);
    let both = run(out, 24.0, &[square, side]);
    out.commands.entity(out.column).add_child(both);
}

/// What Baylee Central keeps: the public page, the e-mail address, where the
/// account is signed in, the download. What this Central only answers on its
/// website has the button that opens it there.
pub(super) fn rows(out: &mut Out, view: &View) {
    let lang = out.lang;
    let desk = &view.state.account;
    let Some(own) = &desk.own else {
        // Nothing read yet: only that it did not work is worth a line.
        if desk.page == Page::Silent {
            let said = out.words(Phrase::AccountSilent.text(lang), true);
            let again = out.button_item(
                "email",
                0,
                Phrase::ShellRetry.text(lang),
                Weight::Secondary,
                act(AccountPress::Retry),
            );
            let line = run(out, 12.0, &[said, again]);
            out.commands.entity(out.column).add_child(line);
        }
        return;
    };
    let see = |out: &mut Out, id: &'static str, at: usize, site: Site| {
        out.button_item(
            id,
            at,
            Phrase::OpenOnWebsite.text(lang),
            Weight::Secondary,
            act(AccountPress::Open(site)),
        )
    };
    let public = if let Some(shown) = own.public_page {
        out.toggle("public-page", shown, act(AccountPress::PublicPage(!shown)))
    } else {
        see(out, "public-page", 0, Site::Profile)
    };
    out.row(Row::PublicProfile, public);
    said(out, view, Row::PublicProfile);

    if let Some(email) = &own.email {
        let now = match (&email.address, &email.pending) {
            (_, Some(waiting)) => Phrase::EmailWaiting.fill(lang, &[waiting]),
            (Some(address), None) => address.clone(),
            (None, None) => Phrase::EmailNone.text(lang).to_owned(),
        };
        let now = out.words(&now, email.address.is_none());
        let change = see(out, "email", 0, Site::Profile);
        let both = run(out, 12.0, &[now, change]);
        out.commands
            .entity(both)
            .entry::<Node>()
            .and_modify(|mut node| node.width = Val::Auto);
        out.row(Row::AccountEmail, both);
    } else {
        let change = see(out, "email", 0, Site::Profile);
        out.row(Row::AccountEmail, change);
    }

    if let Some(signed_in) = &own.signed_in {
        let lines = devices(out, view, signed_in);
        let list = beneath(out, &lines);
        out.block(Row::SignedIn, &[list]);
    } else {
        let list = see(out, "signed-in", 0, Site::Security);
        out.row(Row::SignedIn, list);
    }
    said(out, view, Row::SignedIn);

    let save = waiting_button(
        out,
        view,
        "export",
        0,
        Phrase::ExportSave,
        Weight::Secondary,
        AccountPress::Export,
    );
    out.row(Row::DataExport, save);
    said(out, view, Row::DataExport);
}

/// Lines that belong to the row over them, set in from it.
fn beneath(out: &mut Out, lines: &[Entity]) -> Entity {
    let list = out
        .commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                width: Val::Percent(100.0),
                row_gap: out.kit.m.px(6.0),
                padding: UiRect::left(out.kit.m.px(16.0)),
                border: UiRect::left(px_fixed(1.0)),
                ..default()
            },
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    out.commands.entity(list).add_children(lines);
    list
}

/// One line for each place the account is signed in, this one first.
fn devices(out: &mut Out, view: &View, signed_in: &SignedIn) -> Vec<Entity> {
    let lang = out.lang;
    let offset = crate::lobby::invites::link::local_offset();
    let since = |at: i64| {
        let when = baylee_client_core::social::invites::when(at, offset, lang);
        Phrase::SignedInSince.fill(lang, &[&when])
    };
    let mut lines = Vec::new();
    for session in &signed_in.sessions {
        let line = match session.kind {
            SessionKind::Native => out.line(
                Phrase::SignedInHere.text(lang),
                Some(&since(session.signed_in_at)),
                &[],
            ),
            SessionKind::Browser => {
                let end = waiting_button(
                    out,
                    view,
                    "signed-in",
                    0,
                    Phrase::ShellSignOut,
                    Weight::Secondary,
                    AccountPress::EndWebsite,
                );
                out.line(
                    Phrase::SignedInWebsite.text(lang),
                    Some(&since(session.signed_in_at)),
                    &[end],
                )
            }
        };
        lines.push(line);
    }
    for (i, play) in signed_in.plays.iter().enumerate() {
        let end = waiting_button(
            out,
            view,
            "signed-in",
            i + 1,
            Phrase::ShellSignOut,
            Weight::Secondary,
            AccountPress::EndBrowser(play.id),
        );
        lines.push(out.line(
            &Phrase::SignedInBrowser.fill(lang, &[&play.name]),
            Some(&since(play.started_at)),
            &[end],
        ));
    }
    lines
}
