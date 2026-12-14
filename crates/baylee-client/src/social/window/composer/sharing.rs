//! A second, explicit send button sits beside the attachment and destination.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::social::Attachment;

pub(super) fn sync(
    mounted: &mut Option<(u64, Entity)>,
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    lang: Lang,
    machine: &Social,
    ui: &ChatUi,
) {
    let key = ui.share.as_ref().map(|share| {
        key_of(&(
            share.position(),
            share.destination(),
            share.current().map(|b| &b.text),
        ))
    });
    if key == mounted.map(|(k, _)| k) {
        return;
    }
    if let Some((_, old)) = mounted.take() {
        commands.entity(old).despawn();
    }
    let (Some(key), Some(share)) = (key, &ui.share) else {
        return;
    };
    // Resolve the concrete destination. A sticky chip (or /r) alone is
    // not a sufficient confirmation before sharing a private deck.
    let target = match share.destination() {
        Conv::Global => ChatPhrase::TabGlobal.text(lang).to_owned(),
        Conv::Team { .. } => ChatPhrase::TabTeam.text(lang).to_owned(),
        Conv::Table { .. } => ChatPhrase::TabTable.text(lang).to_owned(),
        Conv::Group { id } => machine.contacts().group(id).map_or_else(
            || ChatPhrase::TabGroup.text(lang).to_owned(),
            |g| g.name.clone(),
        ),
        conv @ Conv::Dm { .. } => conv.partner(&machine.me().tag).map_or_else(
            || ChatPhrase::TabPrivate.text(lang).to_owned(),
            |tag| machine.person(tag).handle,
        ),
    };
    let inks = LOBBY_INKS;
    let colour = rows::channel_ink(share.destination(), &inks);
    let root = frame(commands, colour);
    let row = commands
        .spawn((
            Node {
                column_gap: zpx(6.),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(row);
    let (position, count) = share.position();
    let label = if count > 0 {
        format!("{target}  ·  {position}/{count}")
    } else {
        target
    };
    let title = commands
        .spawn((
            Text::new(label),
            tf_bold(fonts, z(12.)),
            TextColor(colour),
            Node {
                flex_grow: 1.,
                min_width: zpx(0.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_child(title);
    controls(commands, fonts, row, count, inks);
    let caption = share.current().map_or_else(
        || ChatPhrase::ShareHint.text(lang).to_owned(),
        |body| {
            if matches!(body.attachment, Some(Attachment::Deck { .. })) {
                format!("{} · {}", body.text, ChatPhrase::DeckContents.text(lang))
            } else {
                body.text.clone()
            }
        },
    );
    let text = commands
        .spawn((
            Text::new(caption),
            tf(fonts, z(12.)),
            TextColor(inks.ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(text);
    commands.entity(parent).insert_child(0, root);
    *mounted = Some((key, root));
}

fn frame(commands: &mut Commands, colour: Color) -> Entity {
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: zpx(5.),
                flex_shrink: 0.,
                padding: UiRect::all(zpx(8.)),
                margin: UiRect::all(zpx(4.)),
                border_radius: BorderRadius::all(zpx(9.)),
                ..default()
            },
            BackgroundColor(colour.with_alpha(0.09)),
        ))
        .id()
}

fn controls(commands: &mut Commands, fonts: &UiFonts, row: Entity, count: usize, inks: Inks) {
    let button = |commands: &mut Commands, icon: char, action: ChatPress, tint: Color| {
        let bg = tint.with_alpha(0.11);
        let size = zpx(if cfg!(any(target_os = "android", target_os = "ios")) {
            42.
        } else {
            30.
        });
        let id = commands
            .spawn((
                UiButton,
                action,
                Node {
                    width: size,
                    height: size,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(zpx(7.)),
                    flex_shrink: 0.,
                    ..default()
                },
                BackgroundColor(bg),
                Feel::tinting_to(bg, tint.with_alpha(0.23)),
                children![(
                    Text::new(icon.to_string()),
                    icon_tf(fonts, z(12.)),
                    TextColor(tint),
                    Pickable::IGNORE
                )],
            ))
            .id();
        commands.entity(row).add_child(id);
    };
    if count > 1 {
        button(
            commands,
            glyph::ARROW_LEFT,
            ChatPress::ShareNext(false),
            inks.soft,
        );
        button(
            commands,
            glyph::ARROW_RIGHT,
            ChatPress::ShareNext(true),
            inks.soft,
        );
    }
    if count > 0 {
        button(commands, glyph::SEND, ChatPress::ShareConfirm, inks.accent);
    }
    button(commands, glyph::CLOSE, ChatPress::Share, inks.soft);
}
