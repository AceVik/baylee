//! What only a build with a session at Baylee Central has on the account
//! page: the picture and its cutting, the display name, the public page, the
//! e-mail address, where the account is signed in, and the download.
//!
//! Each part is drawn for what Central said of it ([`Part`]): its control, a
//! button that opens the website, or that there was no answer, with *Retry*.

use baylee_account::owner::SessionKind;
use baylee_account::{Error, Own, OwnPicture, Part, PictureReason, SignedIn, UploadBlock};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::Field;
use baylee_client_core::settings_map::Row;
use bevy::prelude::*;

use super::super::View;
use super::super::rows::{Out, item, stop};
use super::{DISC, act, column, run};
use crate::account::{
    AccountPress, CropView, Page, Photo, Site, Work, ZoomSlider, cut_out, start_dragging, words,
};
use crate::lobby::{HubPress, Press, SharedPress};
use crate::shellkit::controls::{self, Live, Weight};
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::tokens;

/// Whether the head shows a display name that Central keeps for good.
pub(super) fn name_stands(view: &View) -> bool {
    let own = view.state.account.own.as_ref();
    own.and_then(|own| own.summary.told())
        .is_some_and(|summary| summary.display_name.is_some())
}

/// Choosing and removing the picture. While one is being cut its own
/// buttons stand under it instead.
pub(super) fn picture_buttons(out: &mut Out, view: &View) -> Vec<Entity> {
    let desk = &view.state.account;
    if !view.state.central_ready() || desk.photo.is_some() {
        return Vec::new();
    }
    let mine = desk.own.as_ref().map(|own| &own.picture);
    let here = desk.takes_pictures() && crate::filepick::AVAILABLE;
    let (text, weight, press) = match mine {
        // The line under the head says it for all of the page.
        None if matches!(desk.page, Page::Silent(_)) => return Vec::new(),
        Some(Part::Failed(_)) => (Phrase::ShellRetry, Weight::Secondary, AccountPress::Retry),
        // Not known yet: the button waits.
        None => (Phrase::PictureChoose, Weight::Primary, AccountPress::Choose),
        Some(_) if here => (Phrase::PictureChoose, Weight::Primary, AccountPress::Choose),
        // A Central that takes pictures on its website alone, or an upload it
        // blocked: the button leads there.
        Some(_) => (
            Phrase::PictureOnWebsite,
            Weight::Primary,
            AccountPress::Open(Site::Profile),
        ),
    };
    let mut buttons = vec![waiting_button(
        out,
        view,
        ("picture", 0),
        text,
        weight,
        press,
    )];
    if mine
        .and_then(Part::told)
        .is_some_and(|mine| mine.picture.is_some())
    {
        buttons.push(waiting_button(
            out,
            view,
            ("picture", 1),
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
    (id, at): (&'static str, usize),
    text: Phrase,
    weight: Weight,
    press: AccountPress,
) -> Entity {
    let desk = &view.state.account;
    // What was read before stands while it is read again; nothing, and what
    // got no answer, waits for it.
    let asked = matches!(desk.page, Page::Due | Page::Asked)
        && (desk.own.is_none() || press == AccountPress::Retry);
    let wait = match desk.work {
        Some(Work::Reading | Work::Turning) => Some(Phrase::PictureReading),
        Some(Work::Sending) => Some(Phrase::PictureSending),
        Some(Work::Asking) => Some(Phrase::VeilTalking),
        None => asked.then_some(Phrase::VeilTalking),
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
    let mine = desk.own.as_ref().map(|own| &own.picture);
    let own = mine.and_then(Part::told);
    if let Some(phrase) = under_way {
        sentence(out, phrase.text(lang), tokens::MUTED);
    } else if let Some((said, wrong)) = &desk.said
        && desk.about == Row::Picture
    {
        let ink = if *wrong { tokens::DANGER } else { tokens::INK };
        sentence(out, said, ink);
    } else if let Some(Part::Failed(error)) = mine {
        sentence(out, words(*error).text(lang), tokens::MUTED);
    } else if desk.photo.is_none() && desk.takes_pictures() {
        let hint = if crate::filepick::takes_drops() {
            Phrase::PictureDropHint
        } else {
            Phrase::PictureKinds
        };
        sentence(out, hint.text(lang), tokens::MUTED);
    }
    if let Some(own) = own {
        taken_down(out, own);
    }
}

/// What an administrator decided about the account's picture: the removal,
/// as long as no other picture took its place, its reason and the
/// administrator's own sentence, and until when no picture is taken.
fn taken_down(out: &mut Out, own: &OwnPicture) {
    let lang = out.lang;
    if let Some(notice) = &own.notice
        && (own.picture.is_none() || own.block.is_some())
    {
        let why = reason(notice.reason).text(lang);
        let gone = Phrase::PictureTakenDown.fill(lang, &[&moment(notice.at, lang), why]);
        sentence(out, &gone, tokens::DANGER);
        if let Some(note) = &notice.note {
            sentence(out, note, tokens::INK);
        }
    }
    match own.block {
        Some(UploadBlock::Until { until }) => {
            let until = Phrase::PictureBlockedUntil.fill(lang, &[&moment(until, lang)]);
            sentence(out, &until, tokens::DANGER);
        }
        Some(UploadBlock::UntilLifted) => {
            let lifted = Phrase::PictureBlockedLifted.text(lang);
            sentence(out, lifted, tokens::DANGER);
        }
        None => {}
    }
}

const fn reason(why: PictureReason) -> Phrase {
    match why {
        PictureReason::Sexual => Phrase::PictureSexual,
        PictureReason::Violence => Phrase::PictureViolence,
        PictureReason::Hate => Phrase::PictureHate,
        PictureReason::Harassment => Phrase::PictureHarassment,
        PictureReason::Impersonation => Phrase::PictureImpersonation,
        PictureReason::Private => Phrase::PicturePrivate,
        PictureReason::Other => Phrase::PictureOther,
    }
}

/// A moment in the player's own time.
fn moment(at: i64, lang: Lang) -> String {
    let offset = crate::lobby::invites::link::local_offset();
    baylee_client_core::social::invites::when(at, offset, lang)
}

/// How the last thing about `row` went, under it. A row that got no answer
/// says that itself.
fn said<T>(out: &mut Out, view: &View, row: Row, part: &Part<T>) {
    let desk = &view.state.account;
    let unanswered = matches!(part, Part::Failed(Error::Unavailable));
    if let Some((said, wrong)) = &desk.said
        && desk.about == row
        && !unanswered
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
    out.commands
        .entity(square)
        .insert((Pickable::default(), stop("picture-crop")));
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
        ("picture-go", 0),
        Phrase::PictureSave,
        Weight::Primary,
        AccountPress::Save,
    );
    let turn = waiting_button(
        out,
        view,
        ("picture-go", 1),
        Phrase::PictureTurn,
        Weight::Secondary,
        AccountPress::Turn,
    );
    let cancel = waiting_button(
        out,
        view,
        ("picture-go", 2),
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

/// What Baylee Central keeps: a display name for an account without one, the
/// public page, the e-mail address, where the account is signed in, the
/// download. What this Central answers on its website alone has the button
/// that opens it there.
pub(super) fn rows(out: &mut Out, view: &View) {
    let desk = &view.state.account;
    let Some(own) = &desk.own else {
        local_session(out);
        // Nothing read yet: only that it did not work is worth a line.
        if let Page::Silent(why) = desk.page {
            let line = unanswered(out, view, "email", why);
            out.commands.entity(out.column).add_child(line);
        }
        return;
    };
    name(out, view, own);
    sign_in_devices(out, view);

    let public = match &own.public_page {
        Part::Told(shown) => {
            out.toggle("public-page", *shown, act(AccountPress::PublicPage(!shown)))
        }
        Part::Website => on_website(out, "public-page", Site::Profile),
        Part::Failed(error) => unanswered(out, view, "public-page", words(*error)),
    };
    out.row(Row::PublicProfile, public);
    said(out, view, Row::PublicProfile, &own.public_page);

    match &own.email {
        Part::Told(email) => {
            let change = on_website(out, "email", Site::Profile);
            out.row(Row::AccountEmail, change);
            // All of the width for an address, which may be a long one. The
            // confirmed one stays in use until the other is confirmed.
            let mut lines = Vec::new();
            if let Some(address) = &email.address {
                lines.push(out.line(address, None, &[]));
            }
            if let Some(waiting) = &email.pending {
                let ends = email.pending_until;
                let ends =
                    ends.map(|at| Phrase::EmailCode.fill(out.lang, &[&moment(at, out.lang)]));
                let waiting = Phrase::EmailWaiting.fill(out.lang, &[waiting]);
                lines.push(out.line(&waiting, ends.as_deref(), &[]));
            }
            if lines.is_empty() {
                lines.push(out.line(Phrase::EmailNone.text(out.lang), None, &[]));
            }
            let list = beneath(out, &lines);
            out.commands.entity(out.column).add_child(list);
        }
        Part::Website => {
            let there = on_website(out, "email", Site::Profile);
            out.row(Row::AccountEmail, there);
        }
        Part::Failed(error) => {
            let line = unanswered(out, view, "email", words(*error));
            out.row(Row::AccountEmail, line);
        }
    }

    match &own.signed_in {
        Part::Told(signed_in) => {
            let lines = devices(out, view, signed_in);
            let list = beneath(out, &lines);
            out.block(Row::SignedIn, &[list]);
        }
        Part::Website => {
            let list = on_website(out, "signed-in", Site::Security);
            out.row(Row::SignedIn, list);
            local_line(out);
        }
        Part::Failed(error) => {
            let line = unanswered(out, view, "signed-in", words(*error));
            out.row(Row::SignedIn, line);
            local_line(out);
        }
    }
    said(out, view, Row::SignedIn, &own.signed_in);

    // The website's file holds the private details and the reports as well.
    let there = out.button_item(
        "export",
        1,
        Phrase::OpenOnWebsite.text(out.lang),
        Weight::Secondary,
        act(AccountPress::Open(Site::Privacy)),
    );
    // A phone has no folder an app may put it in; the website still gives it.
    let ways = if crate::buildui::transfer::can_save_files() {
        let save = waiting_button(
            out,
            view,
            ("export", 0),
            Phrase::ExportSave,
            Weight::Secondary,
            AccountPress::Export,
        );
        pair(out, &[save, there])
    } else {
        there
    };
    out.row(Row::DataExport, ways);
    said(out, view, Row::DataExport, &Part::Told(()));
}

/// The box for a display name, while the account has none: it is chosen once.
/// One that was chosen stands in the page's head.
fn name(out: &mut Out, view: &View, own: &Own) {
    let state = view.state;
    if let Part::Failed(error) = &own.summary {
        let line = unanswered(out, view, "name", words(*error));
        out.row(Row::DisplayName, line);
        return;
    }
    if state.account.chooses_name() {
        let lobby = &state.lobby;
        let look = crate::lobby::FieldLook {
            buffer: lobby.buffer(Field::OwnName),
            focused: lobby.focus() == Field::OwnName && lobby.typing_here(),
            mask: None,
            press: Press::Shared(SharedPress::Focus(Field::OwnName)),
            lead: None,
            hint: None,
            tail: None,
        };
        let field = crate::lobby::text_field_with(
            out.commands,
            out.kit.fonts,
            crate::lobby::front::faces::field_metrics(out.kit),
            "",
            &look,
            Some(crate::lobby::FieldStops {
                field: stop("name"),
                typed: Some(Field::OwnName),
                eye: None,
            }),
        );
        let width = out.kit.m.px(220.0);
        out.commands
            .entity(field)
            .entry::<Node>()
            .and_modify(move |mut node| node.width = width);
        let take = waiting_button(
            out,
            view,
            ("name-go", 0),
            Phrase::NameTake,
            Weight::Secondary,
            AccountPress::TakeName,
        );
        let both = pair(out, &[field, take]);
        out.row(Row::DisplayName, both);
    }
    said(out, view, Row::DisplayName, &own.summary);
}

/// The button of a row that the website has.
fn on_website(out: &mut Out, id: &'static str, site: Site) -> Entity {
    out.button_item(
        id,
        0,
        Phrase::OpenOnWebsite.text(out.lang),
        Weight::Secondary,
        act(AccountPress::Open(site)),
    )
}

/// Why nothing is known here, and asking again.
fn unanswered(out: &mut Out, view: &View, id: &'static str, why: Phrase) -> Entity {
    let why = out.words(why.text(out.lang), true);
    let again = waiting_button(
        out,
        view,
        (id, 0),
        Phrase::ShellRetry,
        Weight::Secondary,
        AccountPress::Retry,
    );
    pair(out, &[why, again])
}

/// Things that stand beside each other at the end of a row.
fn pair(out: &mut Out, both: &[Entity]) -> Entity {
    let both = run(out, 12.0, both);
    out.commands
        .entity(both)
        .entry::<Node>()
        .and_modify(|mut node| node.width = Val::Auto);
    both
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

fn sign_in_devices(out: &mut Out, view: &View) {
    use crate::lobby::quick::Act;
    let Some(device) = view.state.quick() else {
        return;
    };
    let Some(method) = device.method else { return };
    let lang = out.lang;
    let action = device.here.map_or(Act::Enable, |id| Act::Remove(Some(id)));
    let toggle = out.toggle("quick", device.here.is_some(), action.press());
    let explain = if device.waiting {
        Phrase::VeilTalking
    } else {
        Phrase::QuickSystem
    };
    let line = out.line(method.text(lang), None, &[toggle]);
    out.commands.entity(out.column).add_child(line);
    // Let the explanation wrap across the entire page on a phone.
    sentence(out, explain.text(lang), tokens::MUTED);
    if let Some(why) = device.notice {
        sentence(out, why.text(lang), tokens::DANGER);
    }
    if device.devices.is_empty() {
        return;
    }
    let all = out.button_item(
        "quick-all",
        0,
        Phrase::QuickRemoveAll.text(lang),
        Weight::Secondary,
        Act::Remove(None).press(),
    );
    let title = out.line(Phrase::QuickDevices.text(lang), None, &[all]);
    out.commands.entity(out.column).add_child(title);
    for (i, row) in device.devices.iter().enumerate() {
        let name = device.device_label(row, lang);
        let (when, stamp) = row
            .last_used_at
            .map_or((Phrase::QuickAdded, row.added_at), |at| {
                (Phrase::QuickUsed, at)
            });
        let mut date = when.fill(lang, &[&moment(stamp, lang)]);
        if Some(row.id) == device.here {
            date = format!("{} · {date}", Phrase::QuickHere.text(lang));
        }
        let remove = out.button_item(
            "quick-remove",
            i,
            Phrase::QuickRemove.text(lang),
            Weight::Secondary,
            Act::Remove(Some(row.id)).press(),
        );
        let line = out.line(&name, Some(&date), &[remove]);
        out.commands.entity(out.column).add_child(line);
    }
}

fn this_device(out: &mut Out, at: usize, since: Option<&str>) -> Entity {
    let end = out.button_item(
        "signed-in",
        at,
        Phrase::ShellSignOut.text(out.lang),
        Weight::Secondary,
        Press::Hub(HubPress::SignOut),
    );
    out.line(Phrase::SignedInHere.text(out.lang), since, &[end])
}

/// A gateway session can end here even without a list from Central.
pub(super) fn local_session(out: &mut Out) {
    let here = this_device(out, 0, None);
    let list = beneath(out, &[here]);
    out.block(Row::SignedIn, &[list]);
}

fn local_line(out: &mut Out) {
    let here = this_device(out, 1, None);
    let list = beneath(out, &[here]);
    out.commands.entity(out.column).add_child(list);
}

/// One line for each place the account is signed in, this one first. Every
/// button is an item of its own, in the order drawn.
fn devices(out: &mut Out, view: &View, signed_in: &SignedIn) -> Vec<Entity> {
    let lang = out.lang;
    let since = |at: i64| Phrase::SignedInSince.fill(lang, &[&moment(at, lang)]);
    let mut lines = Vec::new();
    if !signed_in.sessions.iter().any(|session| session.current) {
        lines.push(this_device(out, 0, None));
    }
    for session in &signed_in.sessions {
        let since = since(session.signed_in_at);
        if session.current {
            lines.push(this_device(out, lines.len(), Some(&since)));
            continue;
        }
        let (what, text, press) = match session.kind {
            SessionKind::Browser => (
                Phrase::SignedInWebsite,
                Phrase::ShellSignOut,
                AccountPress::EndWebsite,
            ),
            // Another client's session ends on the website alone.
            SessionKind::Native => (
                Phrase::SignedInClient,
                Phrase::OpenOnWebsite,
                AccountPress::Open(Site::Security),
            ),
        };
        let at = ("signed-in", lines.len());
        let end = waiting_button(out, view, at, text, Weight::Secondary, press);
        lines.push(out.line(what.text(lang), Some(&since), &[end]));
    }
    for play in &signed_in.plays {
        let end = waiting_button(
            out,
            view,
            ("signed-in", lines.len()),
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
    // As many as the question names: another client's is not among them.
    if view.state.account.others() > 1 {
        let end = waiting_button(
            out,
            view,
            ("signed-in", lines.len()),
            Phrase::SignOutOthers,
            Weight::Secondary,
            AccountPress::EndOthers,
        );
        lines.push(out.wrap(&[end]));
    }
    lines
}
