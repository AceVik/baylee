//! Three numbered steps. The active request stays reachable in the fixed
//! footer while long paths and translated instructions scroll in the body.
use super::super::{Kit, Live, Weight, action, controls, parts, tokens};
use super::{Format, LobbyState, Phrase, Press, Sheet, Snippet, current, launch, prompt};
use crate::lobby::{self, GameSummary, List, Scrollable, Scrolled, SharedPress, orders, room};
use crate::shellkit::surfaces;
use bevy::prelude::*;

pub(in crate::lobby::room) fn draw(
    c: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    scroll: &Scrolled,
    game: &GameSummary,
    sheet: &Sheet,
) {
    let lang = kit.lang();
    let seat = sheet.seat;
    let (phase, pairing) = current(state, game, seat);
    let title = format!(
        "{}   ·   P{}",
        Phrase::McpSetupTitle.text(lang),
        u16::from(seat) + 1
    );
    let mut body = Vec::new();
    let mut footer = Vec::new();
    if let Some(pair) = &pairing {
        let registration = step(c, kit, "01", Phrase::McpSetupConnect, tokens::ACCENT);
        connection(c, registration, kit, sheet, &pair.id);
        let brief = step(c, kit, "02", Phrase::McpSetupBrief, tokens::GOLD);
        let hint = paragraph(c, kit, Phrase::McpSetupChat.text(lang));
        c.entity(brief.panel).add_child(hint);
        let text = prompt(lang, seat);
        snippet(c, brief, kit, sheet, &text, Snippet::Prompt);
        let verify = step(c, kit, "03", Phrase::McpSetupVerify, tokens::GAIN);
        let note = if phase == Phrase::Ready {
            Phrase::McpSetupDone
        } else if phase == Phrase::RoomMcpDisconnected {
            Phrase::McpSetupRetry
        } else if pair.approved {
            Phrase::McpSetupApproved
        } else {
            Phrase::McpSetupWait
        };
        let hint = paragraph(c, kit, note.text(lang));
        c.entity(verify.panel).add_child(hint);
        body.extend([registration.panel, brief.panel, verify.panel]);
        if let Some(request) = pair.pending_request {
            let label = Phrase::RoomMcpApprove.fill(lang, &[&request.to_string()]);
            let button = controls::button(
                c,
                kit,
                &label,
                Weight::Primary,
                Live::Yes,
                None,
                action(Press::Approve(seat, request)),
            );
            orders::item(c, button, &orders::CHAIR, "controls", HOSTS.len() + 2);
            footer.push(button);
        } else {
            footer.push(parts::badge_with(
                c,
                kit,
                if phase == Phrase::Ready {
                    '\u{f00c}'
                } else {
                    '\u{f0c1}'
                },
                phase.text(lang),
                if phase == Phrase::Ready {
                    tokens::GAIN
                } else {
                    tokens::ACCENT
                },
            ));
        }
    } else {
        body.push(paragraph(c, kit, phase.text(lang)));
    }
    let subtitle = format!("baylee-p{}   ·   MCP  /  stdio", u16::from(seat) + 1);
    let header = surfaces::SheetHeader::new(&title)
        .icon('\u{f0c1}')
        .subtitle(&subtitle)
        .close(action(Press::Close));
    // Filled clips overflow at the content column's actual laid-out height.
    // Otherwise Bevy counts the min-content height of long paths and prompts
    // as scrollable space below step 03.
    let surface = surfaces::sheet_box_filled(
        c,
        lobby::form::table_sheet(kit),
        surfaces::SheetWidth::Large,
        header,
        &body,
        &footer,
        (
            Scrollable(List::ChairSheet),
            ScrollPosition(Vec2::new(0., scroll.get(List::ChairSheet))),
        ),
        654.,
    );
    let scrim = surfaces::sheet(c, surface);
    c.entity(scrim)
        .insert(lobby::Press::Room(room::RoomPress::CloseDetail));
    c.entity(surface)
        .insert(lobby::Press::Shared(SharedPress::PickerNothing));
    c.entity(root).add_child(scrim);
}

fn paragraph(c: &mut Commands, kit: Kit, text: &str) -> Entity {
    let line = parts::line(c, kit, text, kit.m.small, tokens::INK);
    c.entity(line).insert((
        TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
        Node {
            width: percent(100.),
            min_width: px(0.),
            flex_shrink: 0.,
            ..default()
        },
    ));
    line
}

#[derive(Clone, Copy)]
struct Step {
    panel: Entity,
    heading: Entity,
}

fn step(c: &mut Commands, kit: Kit, number: &str, title: Phrase, color: Color) -> Step {
    let panel = room::section(c, kit, color);
    c.entity(panel).entry::<Node>().and_modify(move |mut n| {
        n.padding = UiRect::axes(px(14), px(8));
        n.row_gap = px(6);
    });
    let heading = parts::row(c, kit, true);
    let badge = parts::badge(c, kit, number, color);
    let label = parts::line(c, kit, title.text(kit.lang()), kit.m.text, color);
    // Let long titles use the space up to the button. Only move the
    // button to another line when the title would be squeezed too far.
    c.entity(label).insert((
        crate::hud::tf_bold(kit.fonts, kit.m.text),
        TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
        Node {
            flex_grow: 1.,
            flex_basis: kit.m.px(140.),
            min_width: px(0),
            ..default()
        },
    ));
    c.entity(heading).add_children(&[badge, label]);
    c.entity(panel).add_child(heading);
    Step { panel, heading }
}

const HOSTS: [(Format, &str); 6] = [
    (Format::Codex, "Codex"),
    (Format::Claude, "Claude Code"),
    (Format::Agy, "agy"),
    (Format::Gemini, "Gemini CLI"),
    (Format::Json, "JSON"),
    (Format::Stdio, "stdio"),
];

fn connection(c: &mut Commands, step: Step, kit: Kit, sheet: &Sheet, id: &str) {
    let switch = parts::row(c, kit, true);
    for (i, (choice, label)) in HOSTS.into_iter().enumerate() {
        let selected = choice == sheet.format;
        let button = controls::button(
            c,
            kit,
            label,
            if selected {
                Weight::Primary
            } else {
                Weight::Secondary
            },
            Live::Yes,
            None,
            action(Press::Choose(choice)),
        );
        orders::item(c, button, &orders::CHAIR, "controls", i);
        c.entity(switch).add_child(button);
    }
    let hint = match sheet.format {
        Format::Codex | Format::Claude | Format::Agy | Format::Gemini => {
            if cfg!(windows) {
                Phrase::McpSetupPowerShell
            } else {
                Phrase::McpSetupShell
            }
        }
        Format::Json => Phrase::McpSetupJson,
        Format::Stdio => Phrase::McpSetupStdio,
    };
    let explanation = paragraph(c, kit, hint.text(kit.lang()));
    c.entity(step.panel).add_children(&[switch, explanation]);
    if let Some(line) = launch::render(sheet.format, sheet.seat, id) {
        snippet(c, step, kit, sheet, &line, Snippet::Command);
    } else {
        let problem = paragraph(c, kit, Phrase::McpSetupNoPath.text(kit.lang()));
        c.entity(step.panel).add_child(problem);
    }
}

fn snippet(c: &mut Commands, step: Step, kit: Kit, sheet: &Sheet, text: &str, kind: Snippet) {
    let (press, label, index) = match kind {
        Snippet::Command => (Press::CopySelected, Phrase::CopyToClipboard, HOSTS.len()),
        Snippet::Prompt => (
            Press::CopyPrompt(sheet.seat),
            Phrase::McpSetupCopyPrompt,
            HOSTS.len() + 1,
        ),
    };
    let line = paragraph(c, kit, text);
    let block = c
        .spawn((
            Node {
                width: percent(100.),
                flex_shrink: 0.,
                min_width: px(0.),
                padding: UiRect::axes(kit.m.px(10.), kit.m.px(7.)),
                border_radius: BorderRadius::all(kit.m.px(7.)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.005, 0.015, 0.029, 0.72)),
            Pickable::IGNORE,
        ))
        .add_child(line)
        .id();
    c.entity(step.panel).add_child(block);
    let success = sheet.receipt == Some((kind, true));
    let (icon, label) = if success {
        ('\u{f00c}', Phrase::UpdateCopied)
    } else {
        ('\u{f0c5}', label)
    };
    let button = controls::button_with_icon(
        c,
        kit,
        icon,
        label.text(kit.lang()),
        Weight::Secondary,
        Live::Yes,
        None,
        action(press),
    );
    orders::item(c, button, &orders::CHAIR, "controls", index);
    c.entity(button).entry::<Node>().and_modify(|mut node| {
        node.margin.left = Val::Auto;
    });
    c.entity(step.heading).add_child(button);
    if sheet.receipt == Some((kind, false)) {
        let error = paragraph(c, kit, Phrase::ReportCopyFailed.text(kit.lang()));
        c.entity(error).insert(TextColor(tokens::DANGER));
        c.entity(step.panel).add_child(error);
    }
}
