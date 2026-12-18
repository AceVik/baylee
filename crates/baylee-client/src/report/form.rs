//! The report sheet, drawn over whatever screen is up, and its keys (window
//! B, `windows-b6/DESIGN.md` §B.3).
//!
//! One tree under [`DeskRoot`], rebuilt whenever what it shows changes (a
//! keystroke, an answer, the suggestions); a tick or a kind is redrawn in
//! place ([`retick`]). Its compact sticky footer moves across those rebuilds
//! and is patched by [`sync_footer`]. The tree is the kit's: a medium sheet
//! (`shellkit::surfaces::sheet_box_with_footer`) with the kind as a segmented
//! control, the text field, one small line under it, the route, the
//! Attachments disclosure and that footer. Its focus order is [`REPORT`] (and
//! [`REPORT_CONFIRM`] on the confirmation page).
//!
//! The one kit sheet sized by the lobby's fixed step rather than the text
//! step (Q-B5): it stands over the table too, whose own interface follows no
//! text step, so its metrics are `ShellMetrics` at [`TextSize::L`] (the
//! step the lobby's `Metrics::of` values are) whatever the setting says.
//!
//! The scrim keeps `GlobalZIndex(1000)` over everything, the table's end
//! screen and the corner button included; a press on the form is a
//! [`DeskPress`] answered by `keys::pressed`, an observer on every entity, so
//! neither the lobby's click handler nor the table's ever sees one.

use std::hash::{Hash, Hasher};

use baylee_client_core::bugreport::refs::{CardRef, RefZone};
use baylee_client_core::bugreport::{
    Category, CrashConsent, Kind, MAX_TEXT_CHARS, Part, RecordConsent, Route, Status, Suggestion,
};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::app::Inherited;
use bevy::prelude::*;
use bevy::ui::{ComputedUiRenderTargetInfo, ComputedUiTargetCamera, FocusPolicy};

use super::ReportDesk;
use super::field::{chip_row, text_box};
use crate::hud::{UiFonts, icon_tf, tf, tf_bold};
use crate::lobby::LobbyState;
use crate::settings::ClientSettings;
use crate::shellkit::controls::{self, Disabled, Kit, Live, Tooltip, Weight};
use crate::shellkit::focus::{Current, Stop, TabOrder};
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::surfaces::{self, SheetFooter, SheetWidth};
use crate::shellkit::tokens::{self, RADIUS_CONTROL, RADIUS_PILL};
use crate::shellkit::{Frame, InputClass, Platform, Role, ShellMetrics, TextSize, Viewport};

mod delivery;
mod footer;
pub(super) use delivery::background_notice;
use footer::form_foot;
#[cfg(test)]
pub(crate) use footer::send_keys;
pub(super) use footer::{lock_while_sending, sync_footer};

/// The sheet's focus order (`KEYBOARD.md` §7.11, "Report sheet"): the kind,
/// the text (focused first: the form's one purpose), the disclosure and its
/// rows while open, the footer. `copy` is drawn only where a report can go
/// nowhere.
pub(crate) const REPORT: TabOrder = TabOrder {
    name: "report",
    stops: &[
        "copy-id",
        "kind",
        "text",
        "ai-review",
        "attachments",
        "system",
        "game",
        "log",
        "settings",
        "screenshot",
        "crashes",
        "record",
        "never",
        "what-is-sent",
        "copy",
        "close",
        "send",
    ],
    modal: true,
};

/// The confirmation page's order: Back, then Send now.
pub(crate) const REPORT_CONFIRM: TabOrder = TabOrder {
    name: "report-confirm",
    stops: &["back", "send-now"],
    modal: true,
};

/// The form's root, over everything.
#[derive(Component)]
pub(crate) struct DeskRoot;

/// The sheet's scrolling body. It scrolls itself, and the kit's wheel leaves
/// it alone.
#[derive(Component)]
#[require(baylee_client_kit::scroll::ScrollsItself)]
pub(crate) struct DeskScroll;

/// The report's own sticky footer, never another sheet's.
#[derive(Component)]
pub(crate) struct DeskFoot;

/// The retained Send button and the disabled reason it currently shows.
#[derive(Component)]
pub(super) struct SendButton {
    reason: Option<String>,
}

/// The retained Send button's mutable parts.
#[derive(Component)]
pub(super) struct SendFace;
#[derive(Component)]
pub(super) struct SendWords;
#[derive(Component)]
pub(super) struct SendMark;
#[derive(Component)]
pub(crate) struct SendSpinner;

/// The retained disclosure's mutable parts.
#[derive(Component)]
pub(super) struct PreviewWords;
#[derive(Component)]
pub(super) struct PreviewMark;

/// Named sections of the report sheet reported under `/state.report`.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ReportAnchor {
    /// The sheet.
    Form,
    /// The Attachments disclosure.
    Attachments,
    /// The local game's record row.
    RecordRow,
    /// The line saying where the report goes.
    Route,
    /// Delivery in progress, a receipt or a refusal.
    Delivery,
}

impl ReportAnchor {
    /// The `/state.report` id for it.
    #[cfg(any(test, all(feature = "dev-control", not(target_arch = "wasm32"))))]
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Form => "report_form",
            Self::Attachments => "report_attachments",
            Self::RecordRow => "report_record_row",
            Self::Route => "report_route",
            Self::Delivery => "report_delivery",
        }
    }
}

/// What a control on the form does.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) enum DeskPress {
    Review(u64),
    RemoveReview,
    /// Pick a kind.
    Kind(Kind),
    /// Tick or clear a box.
    Toggle(Category),
    /// Tick or clear automatic crash reports.
    Crashes,
    /// Open or close the preview.
    Preview,
    /// Open or close the attachments.
    Attachments,
    /// Send.
    Send,
    /// Close the form.
    Close,
    /// The crash question: yes.
    CrashSend,
    /// The crash question: no.
    CrashNever,
    /// Tick or clear the local game's record, for this report.
    Record,
    /// Never offer the record, or offer it again.
    RecordNever,
    /// The confirmation: send.
    ConfirmSend,
    /// The confirmation: back to the form.
    ConfirmBack,
    /// Take the suggestion in this row.
    Take(usize),
    /// Copy the text and what it would carry, where nothing can be sent.
    CopyText,
    /// Copy only a confirmed report's receipt number.
    CopyId,
}

impl DeskPress {
    /// Whether this press changes the report and is therefore locked in flight.
    pub(super) const fn locked_while_sending(self) -> bool {
        matches!(
            self,
            Self::Kind(_)
                | Self::Review(_)
                | Self::RemoveReview
                | Self::Toggle(_)
                | Self::Crashes
                | Self::Send
                | Self::Record
                | Self::RecordNever
                | Self::ConfirmSend
                | Self::ConfirmBack
                | Self::Take(_)
        )
    }
}

/// What the preview names the device id by before this device has one:
/// it is made the moment a direct report is first sent.
const DEVICE_TO_BE_MADE: &str = "(made for the first direct report)";

/// The most of the preview drawn at once, in characters. The whole body is
/// what is sent; a view of a busy board runs to hundreds of kilobytes, and a
/// text node that size costs a frame to lay out on every keystroke.
const PREVIEW_CHARS: usize = 20_000;

/// The [`REPORT`] stop of a box.
const fn category_stop(category: Category) -> &'static str {
    match category {
        Category::System => "system",
        Category::Game => "game",
        Category::Log => "log",
        Category::Settings => "settings",
        Category::Screenshot => "screenshot",
    }
}

/// The kit the sheet is drawn with: the window's size class at the fixed
/// step (Q-B5).
///
/// `ui` is the UI scale the sheet is drawn under (the table's, `hud::scale`),
/// taken back out of the big-screen step.
pub(crate) fn kit_for(
    fonts: &UiFonts,
    window: Vec2,
    input: InputClass,
    lang: Lang,
    ui: f32,
) -> Kit<'_> {
    Kit {
        fonts,
        m: ShellMetrics::under(
            Viewport {
                width: window.x,
                height: window.y,
                platform: Platform::current(),
                input,
            },
            TextSize::L,
            ui,
        ),
        language: lang,
    }
}

/// The count beside the Attachments disclosure.
#[derive(Component)]
pub(crate) struct AttachedCount;

/// How many attachments are ticked of those this report has, as said.
fn attached_words(desk: &ReportDesk, settings: &ClientSettings, lang: Lang) -> String {
    let (ticked, there) = attached(desk, settings);
    Phrase::ReportAttachmentsCount.fill(lang, &[&ticked.to_string(), &there.to_string()])
}

/// How many attachments are ticked of those this report has.
fn attached(desk: &ReportDesk, settings: &ClientSettings) -> (usize, usize) {
    let there: Vec<Category> = Category::ALL
        .into_iter()
        .filter(|c| desk.gathered.has(*c))
        .collect();
    let ticked = there
        .iter()
        .filter(|c| settings.reports.allows(**c))
        .count();
    (ticked, there.len())
}

/// Everything the tree shows, folded into one number.
fn signature(
    desk: &ReportDesk,
    settings: &ClientSettings,
    route: &Route,
    window: Vec2,
    input: InputClass,
    ui: f32,
) -> u64 {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    desk.form.send_record.hash(&mut hash);
    desk.review.hash(&mut hash);
    desk.form
        .finding(&desk.gathered, &settings.reports)
        .hash(&mut hash);
    desk.form.confirming.hash(&mut hash);
    desk.bug_request().hash(&mut hash);
    desk.gathered.local_record.is_some().hash(&mut hash);
    format!("{route:?}{:?}", settings.report_device).hash(&mut hash);
    desk.open.hash(&mut hash);
    desk.asking.hash(&mut hash);
    desk.shooting.hash(&mut hash);
    desk.preparing(&settings.reports).hash(&mut hash);
    desk.gathered.screenshot.is_some().hash(&mut hash);
    for category in Category::ALL {
        desk.gathered.has(category).hash(&mut hash);
    }
    // The kind and the ticks are redrawn in place by [`retick`] (§10 #9 of
    // the shell design) — except under an open preview, whose text they
    // change. The record's consent decides whether its box is drawn at all.
    if desk.form.preview {
        format!("{:?}{:?}", desk.form.kind, settings.reports).hash(&mut hash);
    }
    format!("{:?}", settings.reports.record).hash(&mut hash);
    desk.form.text.text().hash(&mut hash);
    desk.form.text.cursor().hash(&mut hash);
    desk.form.text.selection().hash(&mut hash);
    format!("{:?}", desk.form.status).hash(&mut hash);
    desk.form.preview.hash(&mut hash);
    // The suggestions: which reference is being typed, what it offers (the
    // pool arrives on the first `#`), and the row the keys are on.
    desk.form.dismissed.hash(&mut hash);
    desk.form.chosen.hash(&mut hash);
    desk.gathered.refs.cards.len().hash(&mut hash);
    desk.form.picked.len().hash(&mut hash);
    desk.copied.hash(&mut hash);
    // The disclosure (its count is redrawn in place by [`retick`]).
    settings.report_attachments_closed.hash(&mut hash);
    settings.lang.hash(&mut hash);
    (window.x as u32, window.y as u32).hash(&mut hash);
    ui.to_bits().hash(&mut hash);
    (input == InputClass::Touch).hash(&mut hash);
    hash.finish()
}

/// Only what requires a new footer rather than patching the retained one.
fn footer_signature(
    settings: &ClientSettings,
    route: &Route,
    window: Vec2,
    input: InputClass,
    ui: f32,
) -> u64 {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    format!("{route:?}").hash(&mut hash);
    settings.lang.hash(&mut hash);
    (window.x as u32, window.y as u32).hash(&mut hash);
    ui.to_bits().hash(&mut hash);
    (input == InputClass::Touch).hash(&mut hash);
    hash.finish()
}

/// Rebuilds the body when anything it shows has changed, retaining the footer.
#[allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::too_many_lines
)] // the form and its retained UI target
pub(super) fn draw(
    mut commands: Commands,
    mut desk: ResMut<ReportDesk>,
    settings: Res<ClientSettings>,
    lobby: Option<Res<LobbyState>>,
    fonts: Option<Res<UiFonts>>,
    input: Option<Res<InputClass>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui: Option<Res<UiScale>>,
    roots: Query<Entity, With<DeskRoot>>,
    foots: Query<
        (
            Entity,
            Option<&Inherited<ComputedUiTargetCamera>>,
            Option<&Inherited<ComputedUiRenderTargetInfo>>,
        ),
        With<DeskFoot>,
    >,
    column: Query<(Entity, &ScrollPosition), With<DeskScroll>>,
    bars: Query<
        (&bevy::ui_widgets::Scrollbar, &Node),
        With<crate::lobby::scrollbars::OnlyWhenNeeded>,
    >,
    mut last: Local<Option<u64>>,
    mut last_foot: Local<Option<u64>>,
) {
    if super::shot::awaiting_frame(&mut commands, &mut desk) {
        return;
    }
    let Some(fonts) = fonts else {
        return;
    };
    // Closed, asking nothing and with nothing left up to take down: the
    // frame has no work here. This runs every frame of every screen, and
    // the route and the signature below allocate, so most frames stop here.
    if !(desk.open || desk.asking) && roots.is_empty() {
        *last = None;
        *last_foot = None;
        return;
    }
    let route = super::route(lobby.as_deref(), &settings);
    if desk.open {
        desk.bypass_change_detection()
            .refresh_attribution(super::attribution::session(lobby.as_deref()));
    }
    let window = windows.single().map_or(Vec2::new(1280.0, 800.0), |w| {
        Vec2::new(w.width(), w.height())
    });
    let input = input.as_deref().copied().unwrap_or(InputClass::Pointer);
    let ui_scale = ui.as_deref().map_or(1.0, |ui| ui.0);
    let now = signature(&desk, &settings, &route, window, input, ui_scale);
    if *last == Some(now) && (roots.iter().next().is_some() || !(desk.open || desk.asking)) {
        return;
    }
    *last = Some(now);
    if desk.drawn_form
        && let Ok((list, scrolled)) = column.single()
    {
        desk.panel_scroll = scrolled.y;
        desk.panel_bar = bars
            .iter()
            .any(|(bar, node)| bar.target == list && node.display != Display::None);
    }
    if std::mem::take(&mut desk.reveal_outcome) {
        desk.panel_scroll = 0.0;
    }
    let foot_now = footer_signature(&settings, &route, window, input, ui_scale);
    let keep_foot =
        desk.drawn_form && desk.open && !desk.form.confirming && *last_foot == Some(foot_now);
    let retained = keep_foot.then(|| {
        foots.iter().next().map(|(entity, camera, target)| {
            crate::shellkit::retain::Kept::of(entity, camera, target)
        })
    });
    let retained = retained.flatten();
    if retained.is_some() {
        for (entity, ..) in &foots {
            commands.entity(entity).try_remove::<ChildOf>();
        }
    }
    for root in &roots {
        commands.entity(root).try_despawn();
    }
    desk.redraws += 1;
    desk.drawn_form = desk.open && !desk.form.confirming;
    *last_foot = desk.drawn_form.then_some(foot_now);
    let lang = Lang::of(&settings.lang);
    let kit = kit_for(&fonts, window, input, lang, ui_scale);
    let surface = if desk.asking && !desk.open {
        Some(crash_question(&mut commands, kit, lang))
    } else if desk.open && desk.form.confirming {
        desk.review_drawn();
        Some(confirmation(
            &mut commands,
            &desk,
            &settings,
            &route,
            kit,
            lang,
        ))
    } else if desk.open {
        Some(form(
            &mut commands,
            &desk,
            &settings,
            &route,
            kit,
            lang,
            retained.is_some(),
        ))
    } else {
        None
    };
    if let Some(surface) = surface {
        scrim(&mut commands, kit, surface);
        // Only now that the sheet stands under its scrim: attached before,
        // the footer lost the camera it is drawn by for the frame, so the
        // buttons under the text blinked out at every keystroke (feedback
        // of 28.10.2026; `Kept::attach`).
        if let Some(kept) = &retained {
            kept.attach(&mut commands, surface);
        }
    }
}

/// The shade over everything, and the sheet on it: centred, or on a phone
/// the whole screen between the side insets and above the gesture inset.
fn scrim(commands: &mut Commands, kit: Kit, surface: Entity) -> Entity {
    let phone = kit.m.frame == Frame::Phone;
    let padding = if phone {
        UiRect {
            left: px_fixed(48.0),
            right: px_fixed(48.0),
            top: px_fixed(0.0),
            bottom: px_fixed(22.0),
        }
    } else {
        surfaces::modal_insets(kit)
    };
    let shade = commands
        .spawn((
            DeskRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: if phone {
                    AlignItems::Stretch
                } else {
                    AlignItems::Center
                },
                justify_content: JustifyContent::Center,
                padding,
                ..default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.8)),
            FocusPolicy::Block,
            GlobalZIndex(1000),
        ))
        .id();
    commands.entity(surface).insert((
        ReportAnchor::Form,
        BackgroundColor(Color::srgb(0.030, 0.051, 0.078)),
        BorderColor::all(tokens::ACCENT.with_alpha(0.48)),
    ));
    commands.entity(shade).add_child(surface);
    shade
}

/// A line of text that wraps.
fn words(
    commands: &mut Commands,
    font: TextFont,
    text: impl Into<String>,
    colour: Color,
) -> Entity {
    commands
        .spawn((
            Text::new(text),
            font,
            TextColor(colour),
            Pickable::IGNORE,
            Node {
                flex_shrink: 0.0,
                ..default()
            },
        ))
        .id()
}

/// Redraws the kind and the boxes in place when one is pressed.
///
/// [`signature`] leaves the kind and the ticks out while the preview is
/// closed, so a toggle costs the one control it changed rather than the
/// whole form (§10 #9 of the shell design). After [`draw`], so a rebuild
/// this frame is already right and this writes nothing.
#[allow(clippy::type_complexity)] // Bevy queries: the controls and their inks
pub(super) fn retick(
    desk: Res<ReportDesk>,
    settings: Res<ClientSettings>,
    mut controls: Query<(&DeskPress, &Children, Option<&mut Current>)>,
    mut grounds: Query<(
        &mut BackgroundColor,
        Option<&mut BorderColor>,
        Option<&mut crate::ambience::Feel>,
        Option<&mut crate::ambience::FeelBorder>,
        Option<&Children>,
    )>,
    mut marks: Query<(&mut Text, &mut TextColor), Without<AttachedCount>>,
    mut counts: Query<&mut Text, With<AttachedCount>>,
) {
    if !desk.open {
        return;
    }
    let said = attached_words(&desk, &settings, Lang::of(&settings.lang));
    for mut count in &mut counts {
        if count.0 != said {
            count.0.clone_from(&said);
        }
    }
    for (press, children, current) in &mut controls {
        let Some(&first) = children.first() else {
            continue;
        };
        match *press {
            // A segment: the face first, its words inside it; and which of
            // them holds the kind's place for the walker.
            DeskPress::Kind(kind) => {
                let on = desk.form.kind == kind;
                if let Some(mut current) = current
                    && current.0 != on
                {
                    current.0 = on;
                }
                let Ok((mut ground, border, feel, feel_border, inner)) = grounds.get_mut(first)
                else {
                    continue;
                };
                let (want_ground, want_rim, want_feel, want_fb) =
                    crate::shellkit::controls::segment_style(on);
                if ground.0 != want_ground {
                    ground.0 = want_ground;
                }
                if let Some(mut border) = border {
                    let want = BorderColor::all(want_rim);
                    if *border != want {
                        *border = want;
                    }
                }
                if let Some(mut feel) = feel
                    && (feel.base != want_feel.base || feel.hot != want_feel.hot)
                {
                    feel.base = want_feel.base;
                    feel.hot = want_feel.hot;
                }
                if let Some(mut fb) = feel_border
                    && (fb.rest != want_fb.rest
                        || fb.hot != want_fb.hot
                        || fb.press != want_fb.press)
                {
                    *fb = want_fb;
                }
                if let Some(&label) = inner.and_then(|c| c.first())
                    && let Ok((_, mut ink)) = marks.get_mut(label)
                {
                    let want = if on { tokens::INK } else { tokens::MUTED };
                    if ink.0 != want {
                        ink.0 = want;
                    }
                }
            }
            DeskPress::Toggle(_) | DeskPress::Crashes => {
                let lit = match *press {
                    DeskPress::Toggle(category) => settings.reports.allows(category),
                    _ => settings.reports.crashes == CrashConsent::Send,
                };
                // A box's first child is its mark.
                if let Ok((mut glyph, mut ink)) = marks.get_mut(first) {
                    let (want, colour) = tick_mark(lit);
                    if glyph.0.chars().ne(std::iter::once(want)) {
                        glyph.0 = want.to_string();
                    }
                    if ink.0 != colour {
                        ink.0 = colour;
                    }
                }
            }
            _ => {}
        }
    }
}

/// The glyph and ink of a box's mark, ticked or not.
fn tick_mark(ticked: bool) -> (char, Color) {
    if ticked {
        ('\u{f14a}', tokens::ACCENT)
    } else {
        ('\u{f0c8}', tokens::MUTED.with_alpha(0.5))
    }
}

/// A consent box: a row whose first child is its mark, then its label over
/// its hint, the whole row the target.
#[allow(clippy::too_many_arguments)] // a row's parts
fn checkbox(
    commands: &mut Commands,
    kit: Kit,
    label: &str,
    hint: Option<&str>,
    press: DeskPress,
    stop: &'static str,
    ticked: bool,
) -> Entity {
    let row = commands
        .spawn((
            Role::Hit,
            Node {
                min_height: px_fixed(kit.m.hit),
                width: percent(100),
                column_gap: px_fixed(kit.m.gap),
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                padding: UiRect::axes(kit.m.px(8.0), kit.m.px(5.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.35)),
            crate::ambience::Feel::tinting_to(
                tokens::CONTROL.with_alpha(0.35),
                tokens::ACCENT.with_alpha(0.14),
            ),
            press,
            Stop::new(REPORT.name, stop),
        ))
        .id();
    let (glyph, ink) = tick_mark(ticked);
    let mark = commands
        .spawn((
            Text::new(glyph.to_string()),
            icon_tf(kit.fonts, kit.m.text),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                row_gap: kit.m.px(2.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name = words(commands, tf(kit.fonts, kit.m.text), label, tokens::INK);
    commands.entity(column).add_child(name);
    if let Some(hint) = hint {
        let hint = words(commands, tf(kit.fonts, kit.m.small), hint, tokens::MUTED);
        commands.entity(column).add_child(hint);
    }
    commands.entity(row).add_children(&[mark, column]);
    row
}

/// The label a suggestion carries after its name: where the card is (and
/// whose, for a hand, the battlefield and a graveyard), or outside a game
/// its type line.
pub(super) fn meta_of(card: &CardRef, desk: &ReportDesk, lang: Lang) -> String {
    let Some(zone) = card.zone else {
        // The pool's type line is English; the player reads it in the
        // language the rest of the sheet is in.
        return card.kind.as_deref().map_or_else(String::new, |line| {
            baylee_client_core::deckbuilder::translated_type_line(line, lang)
        });
    };
    let (phrase, whose) = match zone {
        RefZone::Hand => (Phrase::ReportRefHand, true),
        RefZone::Battlefield => (Phrase::ReportRefBattlefield, true),
        RefZone::Stack => (Phrase::ReportRefStack, false),
        RefZone::Graveyard => (Phrase::ReportRefGraveyard, true),
        RefZone::Exile => (Phrase::ReportRefExile, false),
        RefZone::Command => (Phrase::ReportRefCommand, false),
        RefZone::Shown => (Phrase::ReportRefShown, false),
        RefZone::LibraryTop => (Phrase::ReportRefLibraryTop, false),
        RefZone::Logged => (Phrase::ReportRefLogged, false),
    };
    let zone = phrase.text(lang);
    let owner = card.owner.filter(|_| whose).map(|owner| {
        if desk.me == Some(owner) {
            Phrase::ReportRefYours.text(lang).to_string()
        } else {
            desk.seat_names
                .get(&owner.get())
                .cloned()
                .unwrap_or_else(|| format!("{}", owner.get() + 1))
        }
    });
    match owner {
        Some(owner) => format!("{zone} \u{b7} {owner}"),
        None => zone.to_string(),
    }
}

/// A suggestion's name and second column.
pub(super) fn suggestion_words(
    desk: &ReportDesk,
    suggestion: Suggestion,
    lang: Lang,
) -> (String, String) {
    match suggestion {
        Suggestion::Card(i) => {
            let card = &desk.gathered.refs.cards[i];
            (card.name.clone(), meta_of(card, desk, lang))
        }
        Suggestion::Player(i) => (desk.gathered.refs.players[i].name.clone(), String::new()),
    }
}

/// The form itself, in its sheet.
fn form(
    commands: &mut Commands,
    desk: &ReportDesk,
    settings: &ClientSettings,
    route: &Route,
    kit: Kit,
    lang: Lang,
    retained: bool,
) -> Entity {
    let mut body = delivery::banners(commands, desk, kit);
    let phone = kit.m.frame == Frame::Phone;
    if !phone {
        body.push(delivery::section(
            commands,
            kit,
            crate::hud::glyph::TAG,
            Phrase::ReportTopic,
        ));
    }
    let selected = Kind::OFFERED
        .iter()
        .position(|k| *k == desk.form.kind)
        .unwrap_or(0);
    let labels: Vec<&str> = Kind::OFFERED
        .iter()
        .map(|k| k.phrase().text(lang))
        .collect();
    body.push(controls::segmented(commands, kit, &labels, selected, |i| {
        (
            DeskPress::Kind(Kind::OFFERED[i]),
            Stop::item(REPORT.name, "kind", u8::try_from(i).unwrap_or(0)),
            Current(i == selected),
        )
    }));
    if !phone {
        body.push(delivery::section(
            commands,
            kit,
            crate::hud::glyph::QUOTE,
            Phrase::ReportDescription,
        ));
    }
    let suggestions = desk.form.suggestions(&desk.gathered.refs);
    body.push(text_box(commands, desk, kit, lang, suggestions.as_ref()));
    if kit.m.touch()
        && let Some(list) = &suggestions
    {
        body.push(chip_row(commands, desk, kit, lang, list));
    }
    body.push(report_meta(commands, kit, lang, desk, route));
    assistant_review(commands, kit, lang, desk, settings, &mut body);
    if desk.bug_request().is_some() {
        body.push(delivery::included(
            commands,
            kit,
            Phrase::ReportAccountBug.text(lang),
            tokens::ACCENT,
        ));
    }
    if desk.form.preview {
        body.push(preview_pane(commands, desk, settings, route, kit, lang));
    }
    body.push(attachments(commands, desk, settings, kit, lang));
    let footer = if retained {
        Vec::default()
    } else {
        form_foot(commands, desk, route, kit, lang)
    };
    let footer = SheetFooter::compact(&footer);
    let footer = if retained { footer.retained() } else { footer };
    surfaces::sheet_box_with_footer(
        commands,
        kit,
        SheetWidth::Medium,
        surfaces::SheetHeader::new(Phrase::ReportButton.text(lang)).icon(crate::hud::glyph::BUG),
        &body,
        footer,
        (
            DeskScroll,
            Role::Scroll,
            ScrollPosition(Vec2::new(0.0, desk.panel_scroll)),
            crate::lobby::scrollbars::BarWasUp(desk.panel_bar),
        ),
        DeskFoot,
    )
}

fn assistant_review(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    desk: &ReportDesk,
    settings: &ClientSettings,
    body: &mut Vec<Entity>,
) {
    let finding = desk.form.finding(&desk.gathered, &settings.reports);
    let (label, action) = if let Some(answer) = finding {
        let (heading, tint) = if answer.possible_misunderstanding {
            (Phrase::ReportAiWarning, tokens::DANGER)
        } else {
            (Phrase::ReportAiAttached, tokens::ACCENT)
        };
        body.push(delivery::included(commands, kit, heading.text(lang), tint));
        let text = words(
            commands,
            tf(kit.fonts, kit.m.text),
            answer.explanation.clone(),
            tokens::INK,
        );
        commands
            .entity(text)
            .insert(crate::log_assistant::PrivateText);
        delivery::wrap(commands, text);
        body.push(text);
        (Phrase::ReportAiRemove, DeskPress::RemoveReview)
    } else if desk.review.pending() {
        body.push(delivery::included(
            commands,
            kit,
            Phrase::ReportAiPending.text(lang),
            tokens::ACCENT,
        ));
        return;
    } else {
        if desk.review.failed {
            body.push(delivery::included(
                commands,
                kit,
                Phrase::ReportAiFailed.text(lang),
                tokens::MUTED,
            ));
        }
        let Some(via) = &desk.review.via else { return };
        let notice = if desk.review.with_log {
            Phrase::ReportAiConsent
        } else {
            Phrase::ReportAiDraftConsent
        }
        .fill(lang, &[via]);
        body.push(delivery::included(commands, kit, &notice, tokens::MUTED));
        (Phrase::ReportAiAsk, DeskPress::Review(desk.review.revision))
    };
    body.push(controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::ASSIST,
        label.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        (action, Stop::new(REPORT.name, "ai-review")),
    ));
}

fn report_meta(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    desk: &ReportDesk,
    route: &Route,
) -> Entity {
    let small = Phrase::ReportSmallLine.fill(
        lang,
        &[&desk.form.chars().to_string(), &MAX_TEXT_CHARS.to_string()],
    );
    let counter = words(
        commands,
        tf(kit.fonts, kit.m.small),
        small,
        if desk.form.over_limit() {
            tokens::DANGER
        } else {
            tokens::MUTED
        },
    );
    let (said, ink) = match route {
        Route::Gateway(at) if at.trim().is_empty() => {
            (Phrase::RowGateway.text(lang).to_owned(), tokens::MUTED)
        }
        Route::Gateway(at) => (
            Phrase::ReportGoesGateway.fill(lang, &[&service_of(at)]),
            tokens::MUTED,
        ),
        Route::Direct(url) => (
            Phrase::ReportGoesDirect.fill(lang, &[&service_of(url)]),
            tokens::MUTED,
        ),
        Route::Nowhere => (
            Phrase::ReportNeedsSession.text(lang).to_string(),
            tokens::DANGER,
        ),
    };
    let route_line = words(commands, tf(kit.fonts, kit.m.small), said, ink);
    commands.entity(route_line).insert(ReportAnchor::Route);
    let meta = commands
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(12.),
                row_gap: kit.m.px(4.),
                flex_shrink: 0.,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[counter, route_line])
        .id();
    for line in [counter, route_line] {
        commands
            .entity(line)
            .entry::<Node>()
            .and_modify(|mut n| n.max_width = percent(100));
    }
    meta
}

/// The Attachments disclosure (remembered per device): its head counts
/// what rides of what this report has, and its rows stand only while open.
fn attachments(
    commands: &mut Commands,
    desk: &ReportDesk,
    settings: &ClientSettings,
    kit: Kit,
    lang: Lang,
) -> Entity {
    let open = !settings.report_attachments_closed;
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(4.0),
                flex_shrink: 0.0,
                padding: UiRect::all(kit.m.px(8.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::PANEL.with_alpha(0.9)),
            BorderColor::all(tokens::BORDER.with_alpha(0.55)),
            Pickable::IGNORE,
            ReportAnchor::Attachments,
        ))
        .id();
    let head = commands
        .spawn((
            Role::Row,
            Node {
                min_height: px_fixed(kit.m.hit),
                column_gap: kit.m.px(8.0),
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            DeskPress::Attachments,
            Stop::new(REPORT.name, "attachments"),
        ))
        .id();
    let chevron = commands
        .spawn((
            Text::new(if open { "\u{f078}" } else { "\u{f054}" }),
            icon_tf(kit.fonts, kit.m.small * 0.8),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    let name = controls::label(
        commands,
        kit,
        Phrase::ReportAttachments.text(lang),
        kit.m.text,
        tokens::INK,
    );
    let count = controls::label(
        commands,
        kit,
        &attached_words(desk, settings, lang),
        kit.m.small,
        tokens::ACCENT,
    );
    commands.entity(count).insert(AttachedCount);
    let badge = commands
        .spawn((
            Node {
                padding: UiRect::axes(kit.m.px(9.), kit.m.px(3.)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(tokens::ACCENT.with_alpha(0.13)),
            Pickable::IGNORE,
        ))
        .add_child(count)
        .id();
    let space = commands
        .spawn((
            Node {
                flex_grow: 1.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(head)
        .add_children(&[chevron, name, space, badge]);
    commands.entity(column).add_child(head);
    if desk.preparing(&settings.reports) {
        let progress = delivery::preparing(commands, kit);
        commands.entity(column).add_child(progress);
    }
    if open {
        let rows = consent_rows(commands, desk, settings, kit, lang);
        commands.entity(column).add_children(&rows);
    }
    column
}

/// The disclosure's rows: each kind with its size or why there is none,
/// automatic crash reports, and the local game's record.
fn consent_rows(
    commands: &mut Commands,
    desk: &ReportDesk,
    settings: &ClientSettings,
    kit: Kit,
    lang: Lang,
) -> Vec<Entity> {
    let mut rows = Vec::new();
    for category in Category::ALL {
        let there = desk.gathered.has(category);
        let mut label = category.phrase().text(lang).to_string();
        if category == Category::Screenshot
            && let Some(shot) = &desk.gathered.screenshot
        {
            label.push_str("  \u{b7}  ");
            label.push_str(&Phrase::ReportShotSize.fill(
                lang,
                &[
                    &shot.width.to_string(),
                    &shot.height.to_string(),
                    &shot.kilobytes().to_string(),
                ],
            ));
        }
        let coming = category == Category::Screenshot && desk.shooting;
        let detail = if there || coming {
            category.hint_where(super::shot::TAKES_PICTURES)
        } else {
            category.nothing_where(super::shot::TAKES_PICTURES)
        };
        let row = checkbox(
            commands,
            kit,
            &label,
            Some(detail.text(lang)),
            DeskPress::Toggle(category),
            category_stop(category),
            settings.reports.allows(category),
        );
        rows.push(row);
    }
    rows.push(checkbox(
        commands,
        kit,
        Phrase::ReportCrashesBox.text(lang),
        None,
        DeskPress::Crashes,
        "crashes",
        settings.reports.crashes == CrashConsent::Send,
    ));
    rows.extend(record_boxes(commands, desk, settings, kit, lang));
    rows
}

/// Exactly what is sent, as the preview shows it: what always goes, in a
/// sentence, then the body itself.
fn preview_pane(
    commands: &mut Commands,
    desk: &ReportDesk,
    settings: &ClientSettings,
    route: &Route,
    kit: Kit,
    lang: Lang,
) -> Entity {
    let device = settings
        .report_device
        .as_deref()
        .unwrap_or(DEVICE_TO_BE_MADE);
    let full = desk
        .form
        .preview_text(&desk.gathered, &settings.reports, desk.via(route, device));
    let total = full.chars().count();
    let mut shown: String = full.chars().take(PREVIEW_CHARS).collect();
    if total > PREVIEW_CHARS {
        shown.push_str("\n\u{2026} (+");
        shown.push_str(&(total - PREVIEW_CHARS).to_string());
        shown.push(')');
    }
    let pane = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(8.0),
                padding: UiRect::all(px_fixed(kit.m.gap)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.45)),
            Pickable::IGNORE,
        ))
        .id();
    let always = words(
        commands,
        tf(kit.fonts, kit.m.small),
        if desk.gathered.game_id.is_some() {
            Phrase::ReportAlways.text(lang)
        } else {
            Phrase::ReportAlwaysLocal.text(lang)
        },
        tokens::MUTED,
    );
    let title = delivery::section(
        commands,
        kit,
        crate::hud::glyph::EYE,
        Phrase::ReportWhatIsSent,
    );
    let text = words(commands, tf(kit.fonts, kit.m.small), shown, tokens::INK);
    delivery::wrap(commands, text);
    commands.entity(pane).add_children(&[title, always, text]);
    pane
}

/// A direct route's service, as the form names it: its address without
/// the path every service takes reports at.
fn service_of(url: &str) -> String {
    url.strip_suffix(baylee_client_core::bugreport::DIRECT_PATH)
        .unwrap_or(url)
        .to_string()
}

/// The local game's record: its box, ticked for this report alone, the
/// sentence saying what it shows, and the standing "never". With "never"
/// set, only that box, ticked, to take it back; without a record to offer,
/// nothing.
fn record_boxes(
    commands: &mut Commands,
    desk: &ReportDesk,
    settings: &ClientSettings,
    kit: Kit,
    lang: Lang,
) -> Vec<Entity> {
    let never = settings.reports.record == RecordConsent::Never;
    if never {
        return vec![checkbox(
            commands,
            kit,
            Phrase::ReportRecordNever.text(lang),
            None,
            DeskPress::RecordNever,
            "never",
            true,
        )];
    }
    let Some(record) = desk
        .gathered
        .local_record
        .as_ref()
        .filter(|_| desk.gathered.offers_record(&settings.reports))
    else {
        return Vec::new();
    };
    let tick = checkbox(
        commands,
        kit,
        Phrase::ReportRecordBox.text(lang),
        Some(&Phrase::ReportRecordHint.fill(lang, &[&record.kilobytes().to_string()])),
        DeskPress::Record,
        "record",
        desk.form.send_record,
    );
    commands.entity(tick).insert(ReportAnchor::RecordRow);
    let never = checkbox(
        commands,
        kit,
        Phrase::ReportRecordNever.text(lang),
        None,
        DeskPress::RecordNever,
        "never",
        false,
    );
    vec![tick, never]
}

/// The lines a confirmation, or a copy as text, lists: every part the
/// report carries.
pub(super) fn part_lines(
    desk: &ReportDesk,
    settings: &ClientSettings,
    route: &Route,
    lang: Lang,
) -> Vec<(String, Color)> {
    let device = settings.report_device.as_deref().unwrap_or_default();
    desk.form
        .parts(&desk.gathered, &settings.reports, desk.via(route, device))
        .into_iter()
        .map(|part| match part {
            Part::Assistant => (
                Phrase::ReportAiAttached.text(lang).to_owned(),
                tokens::ACCENT,
            ),
            Part::Text(chars) => (
                Phrase::ReportConfirmText.fill(lang, &[&chars.to_string()]),
                tokens::INK,
            ),
            Part::Refs { cards, players } => {
                let mut said = Vec::new();
                if cards > 0 {
                    said.push(Phrase::ReportConfirmCardRefs.fill_count(lang, cards, &[]));
                }
                if players > 0 {
                    said.push(Phrase::ReportConfirmPlayerNames.fill_count(lang, players, &[]));
                }
                (said.join(" \u{b7} "), tokens::INK)
            }
            Part::Category(category) => (
                Phrase::ReportConfirmPart.fill(lang, &[category.phrase().text(lang)]),
                tokens::INK,
            ),
            Part::Record { kilobytes, .. } => (
                Phrase::ReportConfirmRecord.fill(lang, &[&kilobytes.to_string()]),
                tokens::DANGER,
            ),
            Part::Device => (
                Phrase::ReportConfirmDevice.text(lang).to_string(),
                tokens::MUTED,
            ),
        })
        .collect()
}

/// The page before a report goes straight to the service or carries a
/// game's record, in the same sheet: where it goes, and every part it
/// carries, one line each.
fn confirmation(
    commands: &mut Commands,
    desk: &ReportDesk,
    settings: &ClientSettings,
    route: &Route,
    kit: Kit,
    lang: Lang,
) -> Entity {
    let to = match route {
        Route::Gateway(gateway) => gateway.clone(),
        Route::Direct(url) => service_of(url),
        Route::Nowhere => String::new(),
    };
    let destination = words(
        commands,
        tf_bold(kit.fonts, kit.m.text),
        Phrase::ReportConfirmTo.fill(lang, &[&to]),
        tokens::INK,
    );
    delivery::wrap(commands, destination);
    let mut lines = vec![destination];
    if desk.bug_request().is_some() {
        lines.push(delivery::included(
            commands,
            kit,
            Phrase::ReportAccountBug.text(lang),
            tokens::ACCENT,
        ));
    }
    lines.push(delivery::summary(commands, kit, desk));
    for (said, colour) in part_lines(desk, settings, route, lang) {
        lines.push(delivery::included(commands, kit, &said, colour));
    }
    let back = controls::button(
        commands,
        kit,
        Phrase::ReportConfirmBack.text(lang),
        Weight::Secondary,
        Live::Yes,
        Some("Esc"),
        (
            DeskPress::ConfirmBack,
            Stop::new(REPORT_CONFIRM.name, "back"),
        ),
    );
    let send = controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::SEND,
        Phrase::ReportConfirmSend.text(lang),
        Weight::Primary,
        if desk.form.can_send(route.sends()) {
            Live::Yes
        } else {
            Live::No(Phrase::ReportNeedsSession.text(lang))
        },
        Some("Enter"),
        (
            DeskPress::ConfirmSend,
            Stop::new(REPORT_CONFIRM.name, "send-now"),
        ),
    );
    surfaces::sheet_box_headed(
        commands,
        kit,
        SheetWidth::Medium,
        surfaces::SheetHeader::new(Phrase::ReportConfirmTitle.text(lang))
            .icon(crate::hud::glyph::EYE),
        &lines,
        &[back, send],
        (DeskScroll, Role::Scroll),
    )
}

/// The one-time question after a crash.
fn crash_question(commands: &mut Commands, kit: Kit, lang: Lang) -> Entity {
    let body = surfaces::prose(commands, kit, Phrase::CrashAskBody.text(lang), false);
    let never = controls::button(
        commands,
        kit,
        Phrase::CrashAskNever.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        DeskPress::CrashNever,
    );
    let send = controls::button(
        commands,
        kit,
        Phrase::CrashAskSend.text(lang),
        Weight::Primary,
        Live::Yes,
        None,
        DeskPress::CrashSend,
    );
    surfaces::sheet_box(
        commands,
        kit,
        SheetWidth::Small,
        Phrase::CrashAskTitle.text(lang),
        &[body],
        &[never, send],
    )
}

#[cfg(test)]
mod send_cap_tests {
    #[test]
    fn a_rules_warning_is_visible_and_leaves_send_available() {
        use super::*;
        use baylee_client_core::bugreport::{LogRow, SeatLog};
        let mut desk = ReportDesk::default();
        desk.gathered.log = Some(SeatLog {
            seat: 0,
            roster: vec![],
            lines: vec![LogRow {
                turn: 1,
                at: 0,
                text: "You conceded.".into(),
            }],
        });
        desk.form.paste("Das Spiel endete.");
        let finding = "Du hast aufgegeben.";
        assert!(desk.form.attach_review(finding, true));
        let fonts = UiFonts::default();
        let kit = kit_for(
            &fonts,
            Vec2::new(768., 540.),
            InputClass::Pointer,
            Lang::De,
            1.,
        );
        let mut world = World::new();
        form(
            &mut world.commands(),
            &desk,
            &ClientSettings::default(),
            &Route::Gateway(baylee_client_core::lobby::gateway_list::PINNED.into()),
            kit,
            Lang::De,
            false,
        );
        world.flush();
        for expected in [Phrase::ReportAiWarning.text(Lang::De), finding] {
            assert!(
                world
                    .query::<&Text>()
                    .iter(&world)
                    .any(|line| line.0 == expected)
            );
        }
        for action in [DeskPress::RemoveReview, DeskPress::Send] {
            assert!(
                world
                    .query_filtered::<&DeskPress, Without<Disabled>>()
                    .iter(&world)
                    .any(|press| std::mem::discriminant(press) == std::mem::discriminant(&action))
            );
        }
    }

    #[test]
    fn account_bug_notice_is_on_the_draft_and_review_but_never_on_a_guest_report() {
        use super::*;
        let fonts = UiFonts::default();
        let settings = ClientSettings::default();
        let kit = kit_for(
            &fonts,
            Vec2::new(768., 540.),
            InputClass::Pointer,
            Lang::De,
            1.,
        );
        let route = Route::Gateway(baylee_client_core::lobby::gateway_list::PINNED.into());
        let notice = Phrase::ReportAccountBug.text(Lang::De);
        for (epoch, kind, expected) in [
            (Some((2, 3)), Kind::Bug, 1),
            (Some((2, 3)), Kind::Feedback, 0),
            (None, Kind::Bug, 0),
        ] {
            let mut desk = ReportDesk::default();
            desk.refresh_attribution(epoch);
            desk.form.kind = kind;
            desk.form.paste("Die Karte fehlt.");
            for review in [false, true] {
                let mut world = World::new();
                if review {
                    confirmation(
                        &mut world.commands(),
                        &desk,
                        &settings,
                        &route,
                        kit,
                        Lang::De,
                    );
                } else {
                    form(
                        &mut world.commands(),
                        &desk,
                        &settings,
                        &route,
                        kit,
                        Lang::De,
                        false,
                    );
                }
                world.flush();
                let count = world
                    .query::<&Text>()
                    .iter(&world)
                    .filter(|text| text.0 == notice)
                    .count();
                assert_eq!(count, expected, "{kind:?} review={review}");
            }
        }
    }

    /// The report's Send cap is in the face its label is set in, on macOS and
    /// elsewhere: it was "⌘↵", neither of which Alegreya Sans has, and stood as
    /// an empty cap beside the word (feedback of 28.10.2026).
    #[test]
    fn the_report_send_cap_can_be_drawn() {
        for file in ["AlegreyaSans-Regular.ttf", "AlegreyaSans-Medium.ttf"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets/fonts")
                .join(file);
            let bytes = std::fs::read(&path).expect("a shipped cut");
            let face = swash::FontRef::from_index(&bytes, 0).expect("a face");
            for mac in [true, false] {
                let shown = super::send_keys(mac);
                for ch in shown.chars() {
                    assert!(
                        face.charmap().map(ch) > 0,
                        "Send's cap is drawn as {shown:?}; {file} has no {ch:?}"
                    );
                }
            }
        }
    }
}
