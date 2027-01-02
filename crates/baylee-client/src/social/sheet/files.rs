//! What the chat's files take up on this device, beside how long the history
//! is kept: a file goes with its message, or earlier where there is no room.

use super::{ChatPhrase, Lang, SheetPress, SocialHost, UiFonts, line, tokens, toned, words, zpx};
use crate::settings::ClientSettings;
use baylee_client_core::{sizewords, social::media::next_room};
use bevy::prelude::*;

/// The next limit, or the first and the second press that empties.
pub(super) fn press(
    press: &SheetPress,
    host: &mut SocialHost,
    device: Option<&mut ClientSettings>,
) {
    match press {
        SheetPress::FilesMost => {
            if let Some(device) = device {
                device.chat_files = Some(next_room(device.chat_files_mb()));
            }
            host.files.arm(false);
        }
        SheetPress::FilesEmpty if host.files.armed() => {
            host.files.empty();
            host.files.arm(false);
        }
        press => host.files.arm(*press == SheetPress::FilesEmpty),
    }
}

/// A limit without the decimals of a size that was counted.
fn round(megabytes: u32) -> String {
    match megabytes {
        1_000.. => format!("{} GB", megabytes / 1_000),
        _ => format!("{megabytes} MB"),
    }
}

/// Nothing where this device keeps none, as in a browser.
pub(super) fn rows(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    host: &SocialHost,
    most: u32,
) -> Vec<Entity> {
    let Some(size) = host.files.kept_size() else {
        return Vec::new();
    };
    let armed = host.files.armed();
    let row = line(commands);
    let name = words(
        commands,
        fonts,
        ChatPhrase::ChatFiles.fill(lang, &[&sizewords::size(lang, size)]),
        tokens::INK,
        12.5,
    );
    commands.entity(name).insert(Node {
        flex_grow: 1.0,
        ..default()
    });
    let most = toned(
        commands,
        fonts,
        &ChatPhrase::ChatFilesMost.fill(lang, &[&round(most)]),
        SheetPress::FilesMost,
        Some(tokens::ACCENT),
    );
    let empty = toned(
        commands,
        fonts,
        ChatPhrase::ChatFilesEmpty.text(lang),
        SheetPress::FilesEmpty,
        armed.then_some(tokens::DANGER),
    );
    // They stay side by side where the name takes a line of its own.
    let both = commands
        .spawn((
            Node {
                column_gap: zpx(8.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[most, empty])
        .id();
    commands.entity(row).add_children(&[name, both]);
    let mut rows = vec![row];
    if armed {
        rows.push(words(
            commands,
            fonts,
            ChatPhrase::ChatFilesConfirm.text(lang).to_string(),
            tokens::INK,
            12.0,
        ));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(host: &SocialHost, device: &ClientSettings) -> Vec<String> {
        let mut world = World::new();
        let fonts = UiFonts::default();
        let most = device.chat_files_mb();
        rows(&mut world.commands(), &fonts, Lang::En, host, most);
        world.flush();
        let mut texts = world.query::<&Text>();
        texts.iter(&world).map(|text| text.0.clone()).collect()
    }

    #[test]
    fn the_rows_say_what_the_files_take_and_may_take() {
        let mut host = SocialHost::default();
        let mut device = ClientSettings::default();
        assert!(texts(&host, &device).is_empty(), "none are kept here");
        host.files.stage_kept(312_400_000);
        let said = texts(&host, &device);
        assert!(
            said.contains(&"Chat files on this device: 312 MB".into()),
            "{said:?}"
        );
        assert!(said.contains(&"Up to 2 GB".into()), "{said:?}");
        press(&SheetPress::FilesMost, &mut host, Some(&mut device));
        assert!(texts(&host, &device).contains(&"Up to 5 GB".into()));
        // From the largest to the smallest.
        for _ in 0..2 {
            press(&SheetPress::FilesMost, &mut host, Some(&mut device));
        }
        assert_eq!(device.chat_files, Some(250));
        assert!(texts(&host, &device).contains(&"Up to 250 MB".into()));
    }

    #[test]
    fn empty_is_asked_about_once_and_forgotten_by_any_other_press() {
        let mut host = SocialHost::default();
        host.files.stage_kept(1);
        let warns = |host: &SocialHost| {
            let said = texts(host, &ClientSettings::default());
            said.contains(&ChatPhrase::ChatFilesConfirm.text(Lang::En).to_owned())
        };
        assert!(!warns(&host));
        press(&SheetPress::FilesEmpty, &mut host, None);
        assert!(host.files.armed() && warns(&host));
        press(&SheetPress::Timestamps, &mut host, None);
        assert!(!host.files.armed() && !warns(&host));
        press(&SheetPress::FilesEmpty, &mut host, None);
        press(&SheetPress::FilesEmpty, &mut host, None);
        assert!(!host.files.armed());
    }
}
