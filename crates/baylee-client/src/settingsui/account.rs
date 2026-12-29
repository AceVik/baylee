//! The account page (`docs/client.md` §"The account page"): who the player
//! is to others, with the picture and its cutting; then what Baylee Central
//! keeps about the account, and the way to the website for the rest. What it
//! stands on is `crate::account`'s.

use baylee_client_core::i18n::Phrase;
use baylee_client_core::settings_map::{self, Row};
use bevy::prelude::*;

use super::View;
use super::rows::{Out, RowMark};
use crate::account::{AccountPress, SESSIONS, Site, drawn};
use crate::lobby::{Press, SettingsPress};
use crate::shellkit::controls::{self, Weight};
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::{avatar, tokens};

// PLATFORM(browser): a page has no session at Central; the website does all of
// this there.
#[cfg(not(target_arch = "wasm32"))]
mod central;
#[cfg(target_arch = "wasm32")]
mod central {
    use super::{Out, View};
    use bevy::prelude::Entity;

    pub(super) fn picture_buttons(_: &mut Out, _: &View) -> Vec<Entity> {
        Vec::new()
    }
    pub(super) fn picture(_: &mut Out, _: &View) {}
    pub(super) fn name_stands(_: &View) -> bool {
        false
    }
    pub(super) fn rows(_: &mut Out, _: &View) {}
}

/// The player's own disc on this page, in logical pixels.
const DISC: f32 = 96.0;

const fn act(press: AccountPress) -> Press {
    Press::Settings(SettingsPress::Account(press))
}

/// Draws the section.
pub(super) fn account(out: &mut Out, view: &View) {
    let state = view.state;
    // The account's rows answer wherever it is signed in: at the gateway or
    // at Central.
    out.signed_in |= state.central_ready();
    identity(out, view);
    if state.central_ready() {
        central::rows(out, view);
    }
    if drawn(Row::OnWebsite, state) {
        on_website(out);
    }
    if drawn(Row::DeleteAccount, state) {
        let delete = out.button(
            "delete-account",
            Phrase::DeleteAccount.text(out.lang),
            Weight::Danger,
            Press::Settings(SettingsPress::AskToDeleteAccount),
        );
        out.row(Row::DeleteAccount, delete);
    }
}

/// A run of nodes beside each other, or under each other where they do not
/// fit.
fn run(out: &mut Out, gap: f32, children: &[Entity]) -> Entity {
    let node = out
        .commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: out.kit.m.px(gap),
                row_gap: out.kit.m.px(gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    out.commands.entity(node).add_children(children);
    node
}

/// A column that takes the room beside a disc or a square.
fn column(out: &mut Out, least: f32, children: &[Entity]) -> Entity {
    let node = out
        .commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                flex_basis: out.kit.m.px(least),
                min_width: px_fixed(0.0),
                row_gap: out.kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    out.commands.entity(node).add_children(children);
    node
}

/// The page's head: the player as others see them, and the picture's own
/// controls.
fn identity(out: &mut Out, view: &View) {
    let lang = out.lang;
    let state = view.state;
    let handle = crate::lobby::header::own_handle(state).unwrap_or_default();
    let disc = avatar::disc(
        out.commands,
        out.kit.fonts,
        handle,
        DISC * out.kit.m.factor.max(1.0),
    );
    let name = controls::label(out.commands, out.kit, handle, out.kit.m.h1, tokens::INK);
    out.commands.entity(name).insert(RowMark(Row::Handle));
    let help = if central::name_stands(view) {
        Phrase::NameStands
    } else {
        settings_map::of(Row::Handle).help
    };
    let help = out.words(help.text(lang), true);
    let copy = out.button(
        "copy-handle",
        Phrase::CopyHandle.text(lang),
        Weight::Ghost,
        Press::Settings(SettingsPress::CopyHandle),
    );
    let mut buttons = central::picture_buttons(out, view);
    buttons.push(copy);
    let buttons = out.wrap(&buttons);
    let words = column(out, 260.0, &[name, help, buttons]);
    let head = run(out, 20.0, &[disc, words]);
    out.commands.entity(head).insert(RowMark(Row::Picture));
    out.commands
        .entity(head)
        .entry::<Node>()
        .and_modify(|mut node| node.padding = UiRect::vertical(px_fixed(8.0)));
    out.commands.entity(out.column).add_child(head);
    central::picture(out, view);
}

/// The website's buttons, which every build and every sign-in has.
fn on_website(out: &mut Out) {
    let lang = out.lang;
    // Without a session it stands for the picture and the address too, which
    // come first.
    let site = if SESSIONS {
        Site::Security
    } else {
        Site::Profile
    };
    let go = out.button(
        "website",
        Phrase::OpenOnWebsite.text(lang),
        Weight::Secondary,
        act(AccountPress::Open(site)),
    );
    out.row(Row::OnWebsite, go);
}

// PLATFORM(browser): a page has no session at Central.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::lobby::LobbyState;
    use crate::shellkit::focus::Stop;
    use crate::shellkit::header::testing::{bounds, layout_app};
    use crate::shellkit::{ShellMetrics, TextSize, Viewport};
    use baylee_account::{Error, Own, Part, PictureNotice, PictureReason, UploadBlock};
    use baylee_client_core::i18n::Lang;

    /// In a small window and on a phone every control and every sentence of
    /// the page is inside it, whatever Central answered.
    #[test]
    fn the_page_fits_a_small_window() {
        let (mut app, fonts) = layout_app();
        let failed = Own {
            email: Part::Failed(Error::Unavailable),
            summary: Part::Failed(Error::Busy),
            picture: Part::Failed(Error::TermsRequired),
            public_page: Part::Failed(Error::Unavailable),
            signed_in: Part::Failed(Error::Unavailable),
        };
        let mut blocked = crate::account::sample();
        let picture = blocked.picture.told_mut().expect("told");
        picture.picture = None;
        picture.block = Some(UploadBlock::UntilLifted);
        picture.notice = Some(PictureNotice {
            at: 1_798_000_000,
            reason: PictureReason::Private,
            note: Some("a-word-without-an-end".repeat(12)),
        });
        let mut long = crate::account::sample();
        long.signed_in.told_mut().expect("told").plays[0].name = "Gateway".repeat(11);
        long.email.told_mut().expect("told").pending =
            Some(format!("{}@example.org", "robin".repeat(12)));
        for (what, own) in [
            ("usual", crate::account::sample()),
            ("cutting", crate::account::sample()),
            ("blocked", blocked),
            ("long", long),
            ("failed", failed),
            ("website", Own::default()),
        ] {
            let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
            crate::lobby::central::restored_for_test(&mut state, Vec::new());
            state.central.as_mut().expect("signed in").profile_handle =
                Some("Sixteen-Letters1#7fffffff".to_owned());
            state.account.own = Some(own);
            state.account.page = crate::account::Page::Read;
            if what == "cutting" {
                crate::account::cut_a_sample(&mut state);
            }
            for lang in [Lang::En, Lang::De, Lang::Ru] {
                state.lobby.set_lang(lang);
                for (width, height, room) in [
                    (390.0, 844.0, 340.0),
                    (844.0, 390.0, 590.0),
                    (1024.0, 640.0, 640.0),
                ] {
                    let kit = controls::Kit {
                        fonts: &fonts,
                        m: ShellMetrics::of(Viewport::desktop(width, height), TextSize::M),
                        language: lang,
                    };
                    let root = page(&mut app, &state, kit, room);
                    let within = bounds(app.world(), root);
                    let mut drawn = app
                        .world_mut()
                        .query_filtered::<Entity, Or<(With<Stop>, With<Text>)>>();
                    let drawn: Vec<_> = drawn.iter(app.world()).collect();
                    assert!(drawn.len() > 12, "{what}: only {} drawn", drawn.len());
                    for entity in drawn {
                        let at = bounds(app.world(), entity);
                        assert!(
                            at.min.x >= within.min.x - 1.0 && at.max.x <= within.max.x + 1.0,
                            "{what}, {lang:?}, {width}: {:?} {:?} at {at:?} in {within:?}",
                            app.world().get::<Stop>(entity),
                            app.world().get::<Text>(entity),
                        );
                        let text = app.world().get::<Text>(entity);
                        if what == "usual" && text.is_some_and(|text| text.contains('@')) {
                            let high = at.height();
                            assert!(high < 40.0, "an address in {high} px of lines");
                        }
                        // The glyphs too, not only their box; the space a line
                        // was broken at hangs over.
                        if let (Some(node), Some(glyphs)) = (
                            app.world().get::<ComputedNode>(entity),
                            app.world().get::<bevy::text::TextLayoutInfo>(entity),
                        ) {
                            assert!(
                                glyphs.size.x <= node.size.x + 8.0,
                                "{what}, {lang:?}, {width}: {:?} is {} wide in {}",
                                app.world().get::<Text>(entity),
                                glyphs.size.x,
                                node.size.x,
                            );
                        }
                    }
                    app.world_mut().entity_mut(root).despawn();
                }
            }
        }
    }

    /// The section in a column `room` wide, laid out.
    fn page(app: &mut App, state: &LobbyState, kit: controls::Kit, room: f32) -> Entity {
        let prefs = baylee_client_core::prefs::Preferences::default();
        let view = View {
            state,
            prefs: &prefs,
            settings: None,
            graphics: baylee_client_core::graphics::Graphics::default(),
            trial: None,
            builds: super::super::builds(),
            two_samples: true,
            metrics: crate::lobby::front::faces::field_metrics(kit),
            stands_still: None,
            scroll: 0.0,
            sheet_scroll: 0.0,
            nav_scroll: 0.0,
        };
        let mut commands = app.world_mut().commands();
        let column = commands
            .spawn(Node {
                width: px_fixed(room),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        let mut out = Out {
            commands: &mut commands,
            kit,
            lang: state.lobby.lang(),
            said: settings_map::Scope::Account,
            signed_in: true,
            asked: false,
            column,
        };
        account(&mut out, &view);
        app.world_mut().flush();
        app.update();
        app.update();
        column
    }
}
