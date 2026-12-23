//! A gateway agent is selectable by its entire row. Show limitations inline
//! for touch as well as in the disabled control's focus/hover tooltip.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::hud::glyph;
use crate::lobby::{orders, parts};
use baylee_client_core::lobby::hosted::OfferRow;

pub(super) fn hosted_sheet(
    c: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    index: usize,
    chair: u32,
) {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let offer = lobby.hosted_offer(parts::local_offset());
    let mut body = Vec::new();
    let intro = if !lobby.hosted_listed() {
        if lobby.busy() {
            Phrase::HostedAsking
        } else {
            Phrase::HostedCheckFailed
        }
        .text(lang)
        .to_owned()
    } else if offer.is_empty() {
        Phrase::HostedNone.text(lang).to_owned()
    } else {
        for (at, row) in offer.iter().enumerate() {
            let action = RoomPress::HostedOrder(index, chair, at);
            let button = agent(c, kit, row, action, lobby.busy());
            orders::item(c, button, &orders::CHAIR, "controls", at);
            body.push(button);
        }
        let count = offer.iter().filter(|row| row.available).count();
        format!(
            "{}  ·  {count} / {}",
            Phrase::HostedReady.text(lang),
            offer.len()
        )
    };
    if !body.is_empty() {
        body.insert(
            0,
            parts::line(
                c,
                kit,
                Phrase::HostedIntro.text(lang),
                kit.m.text,
                tokens::MUTED,
            ),
        );
    }
    let refresh = controls::button_with_icon(
        c,
        kit,
        glyph::REFRESH,
        Phrase::DiscoveryRefreshShort.text(lang),
        Weight::Secondary,
        if lobby.busy() {
            Live::No(Phrase::VeilTalking.text(lang))
        } else {
            Live::Yes
        },
        None,
        Press::Room(RoomPress::HostedRefresh),
    );
    orders::stop(c, refresh, &orders::CHAIR, "recheck");
    let cancel = controls::button(
        c,
        kit,
        Phrase::SheetCancel.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        Press::Room(RoomPress::CloseChair),
    );
    orders::stop(c, cancel, &orders::CHAIR, "cancel");
    let title = Phrase::HostedTitle.fill(lang, &[&(chair + 1).to_string()]);
    let header = surfaces::SheetHeader::new(&title)
        .icon('\u{f544}')
        .subtitle(&intro)
        .close(Press::Room(RoomPress::CloseChair));
    let surface = surfaces::sheet_box_headed_listed(
        c,
        kit,
        surfaces::SheetWidth::Medium,
        header,
        &body,
        &[refresh, cancel],
        (),
    );
    let scrim = surfaces::sheet(c, surface);
    c.entity(scrim).insert(Press::Room(RoomPress::CloseChair));
    c.entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    c.entity(root).add_child(scrim);
}

fn agent(c: &mut Commands, kit: Kit, row: &OfferRow, action: RoomPress, busy: bool) -> Entity {
    let off = row
        .why
        .as_deref()
        .or_else(|| busy.then(|| Phrase::VeilTalking.text(kit.lang())));
    let (ink, accent, ground) = if off.is_some() {
        (
            tokens::DISABLED,
            tokens::DISABLED,
            tokens::CONTROL.with_alpha(0.42),
        )
    } else {
        (tokens::INK, tokens::ACCENT, tokens::CONTROL)
    };
    let face = c
        .spawn((
            Role::Button,
            Node {
                width: percent(100),
                min_width: px(0),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.),
                padding: UiRect::axes(kit.m.px(14.), kit.m.px(10.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(kit.m.px(12.)),
                ..default()
            },
            BorderColor::all(accent.with_alpha(0.36)),
            BackgroundColor(ground),
        ))
        .id();
    let details = c
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                flex_basis: px(0),
                min_width: px(0),
                row_gap: kit.m.px(3.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = parts::line(c, kit, &row.words, kit.m.text, ink);
    c.entity(details).add_child(title);
    let meta = [row.kind.as_deref(), row.model_caption.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
    for words in [Some(meta.as_str()), off]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
    {
        let line = parts::line(c, kit, words, kit.m.small, tokens::MUTED);
        c.entity(details).add_child(line);
    }
    let mark = if off.is_some() {
        glyph::LOCK
    } else {
        glyph::ARROW_RIGHT
    };
    let icon = c
        .spawn((
            Text::new(mark.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(accent),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(face).add_children(&[details, icon]);
    if let Some(reason) = off {
        let hit = controls::hit(
            c,
            kit,
            face,
            (Press::Room(RoomPress::HostedNothing), controls::Disabled),
        );
        controls::attach_tooltip(c, hit, kit, reason);
        hit
    } else {
        controls::attach_live_feel(c, kit.look(), face, ground, Weight::Secondary);
        controls::hit(c, kit, face, Press::Room(action))
    }
}
