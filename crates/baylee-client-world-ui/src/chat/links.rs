//! Links travel as ordinary bracketed names. Neither user-supplied prices
//! nor executable actions are encoded in chat. Older clients see plain text.
use crate::{
    hud::inventory::Preview,
    projection::{item_name, rarity_color},
};
use baylee_client_core::Lang;
use baylee_client_kit::{
    controls::Kit,
    fonts::{tf, tf_bold},
    tokens,
};
use baylee_world_protocol::Item;
use bevy::prelude::*;
use std::{collections::HashMap, sync::OnceLock};

/// The desktop host resolves this candidate against its public card registry.
/// Unknown names stay plain, inert text.
#[derive(Component)]
pub struct AdventureCardLink;

pub(crate) fn item(value: Item, lang: Lang) -> String {
    card(item_name(value).text(lang))
}

pub(crate) fn card(name: &str) -> String {
    format!("[{name}]")
}

fn resolve(name: &str) -> Option<Item> {
    static ITEMS: OnceLock<HashMap<&'static str, Option<Item>>> = OnceLock::new();
    ITEMS
        .get_or_init(|| {
            let mut names = HashMap::new();
            for value in Item::ALL.into_iter().filter(|v| v.card().is_none()) {
                for lang in Lang::ALL {
                    let key = item_name(value).text(lang);
                    names
                        .entry(key)
                        .and_modify(|previous| {
                            if *previous != Some(value) {
                                *previous = None;
                            }
                        })
                        .or_insert(Some(value));
                }
            }
            names
        })
        .get(name)
        .copied()
        .flatten()
}

/// Match the ordinary chat's eight-link budget. Each remaining run of
/// text is emitted once, including malformed brackets and Unicode.
fn spans(text: &str) -> impl Iterator<Item = (bool, &str)> {
    let mut rest = text;
    let mut count = 0;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let (linked, end) = match rest.find('[').filter(|_| count < 8) {
            Some(0) => match rest.find(']') {
                Some(i) => {
                    count += 1;
                    (i > 1 && i <= 181 && !rest[1..i].contains('['), i + 1)
                }
                None => (false, rest.len()),
            },
            Some(i) => (false, i),
            None => (false, rest.len()),
        };
        let (run, remaining) = rest.split_at(end);
        rest = remaining;
        Some((linked, run))
    })
}

pub(super) fn message(commands: &mut Commands, kit: Kit, layout: impl Bundle, text: &str) {
    let font = tf(kit.fonts, kit.m.small);
    if !text.contains('[') {
        commands.spawn((Text::new(text), font, TextColor(tokens::INK), layout));
        return;
    }
    let root = commands
        .spawn((
            Text::default(),
            font.clone(),
            TextColor(tokens::INK),
            layout,
        ))
        .id();
    commands.entity(root).insert(Pickable {
        should_block_lower: false,
        is_hoverable: true,
    });
    for (linked, run) in spans(text) {
        if linked && let Some(value) = resolve(&run[1..run.len() - 1]) {
            commands.spawn((
                TextSpan::new(item(value, kit.lang())),
                tf_bold(kit.fonts, kit.m.small),
                TextColor(rarity_color(value.rarity())),
                Pickable::default(),
                Preview::Trade(value),
                ChildOf(root),
            ));
        } else {
            let mut span = commands.spawn((
                TextSpan::new(run),
                font.clone(),
                TextColor(tokens::INK),
                Pickable::IGNORE,
                ChildOf(root),
            ));
            if linked {
                span.insert(AdventureCardLink);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localized_items_resolve_across_clients() {
        for value in Item::ALL.into_iter().filter(|v| v.card().is_none()) {
            for lang in [Lang::De, Lang::En] {
                assert_eq!(resolve(item_name(value).text(lang)), Some(value));
            }
        }
        for name in baylee_world_protocol::decks::expedition::CARDS {
            assert_eq!(resolve(name), None, "item name shadows card {name}");
        }
        assert_eq!(resolve("https://example.invalid"), None);
    }

    #[test]
    fn incoming_message_localizes_gear_and_keeps_card_identity() {
        use crate::tests::{layout::layout, show, snapshot};
        use baylee_world_protocol::{ChatChannel, ChatMessage, Event};
        let mut game = layout(UVec2::new(1280, 720));
        let view = snapshot();
        let author = view.actors[0].id;
        show(&mut game, Event::View(view));
        show(
            &mut game,
            Event::Chat(ChatMessage {
                channel: ChatChannel::Zone,
                author,
                name: "Rae".into(),
                tag: "00a1".into(),
                text: format!("{} + [Forest]", item(Item::Band, Lang::En)),
            }),
        );
        game.update();
        let world = game.world_mut();
        let (span, preview) = world
            .query::<(&TextSpan, &Preview)>()
            .single(world)
            .unwrap();
        assert_eq!(span.0, item(Item::Band, Lang::De));
        assert_eq!(*preview, Preview::Trade(Item::Band));
        assert_eq!(
            world
                .query_filtered::<&TextSpan, With<AdventureCardLink>>()
                .single(world)
                .unwrap()
                .0,
            "[Forest]"
        );
    }

    #[test]
    fn link_budget_never_loses_text() {
        let body = format!("風 [Tauring] + {}! [[broken] [", card("Forest").repeat(11));
        assert_eq!(spans(&body).map(|(_, s)| s).collect::<String>(), body);
        assert_eq!(spans(&body).filter(|(link, _)| *link).count(), 8);
        assert_eq!(spans("[] [[x] [").filter(|(link, _)| *link).count(), 0);
    }
}
