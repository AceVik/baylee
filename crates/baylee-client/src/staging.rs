//! The mark of a staging client: "STAGING", on the sign-in page and in the lobby's
//! header, for as long as either stands. A player on staging has other accounts, other
//! decks and other opponents than on live, and the two look alike otherwise
//! (`docs/central-login.md` §"Staging").

use crate::shellkit::controls::Kit;
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::tokens;
use baylee_client_core::deployment::{self, Deployment};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;

/// The mark. The row it stands in is rebuilt with its screen, so nothing keeps it.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StagingMark;

pub(crate) const VERSION: &str = match option_env!("BAYLEE_STAGING_VERSION") {
    Some(version) => version,
    None => baylee_build::VERSION,
};

/// The mark for a header's row of tools; none on live.
pub(crate) fn mark(commands: &mut Commands, kit: Kit, lang: Lang) -> Option<Entity> {
    (deployment::current() == Deployment::Staging).then(|| draw(commands, kit, lang))
}

/// A word in a frame. It is no button: nothing about it can be pressed away.
fn draw(commands: &mut Commands, kit: Kit, lang: Lang) -> Entity {
    let word = if cfg!(feature = "dev-control") {
        Phrase::StagingHarness
    } else {
        Phrase::StagingMark
    }
    .text(lang);
    let mut spoken = accesskit::Node::new(accesskit::Role::Label);
    spoken.set_label(word);
    commands
        .spawn((
            StagingMark,
            bevy::a11y::AccessibilityNode(spoken),
            Node {
                flex_shrink: 0.0,
                align_self: AlignSelf::Center,
                padding: UiRect::axes(kit.m.px(8.0), px_fixed(2.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            // Opaque: on the sign-in page it stands before a bright sky.
            BackgroundColor(tokens::OPAQUE.mix(&tokens::DANGER, 0.3)),
            BorderColor::all(tokens::DANGER),
            Pickable::IGNORE,
            children![(
                Text::new(word),
                // As the test version's beside it: the sign-in page measures its row
                // for a finger.
                crate::hud::tf_bold(kit.fonts, kit.m.small.min(14.0)),
                TextColor(tokens::INK),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            )],
        ))
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::UiFonts;
    use bevy::ecs::world::CommandQueue;

    /// It says the same word in every language, and a live client has none.
    #[test]
    fn a_staging_client_says_so_and_a_live_one_has_no_mark() {
        for lang in Lang::ALL {
            let mut world = World::new();
            world.init_resource::<UiFonts>();
            let fonts = world.remove_resource::<UiFonts>().unwrap();
            let kit = Kit {
                fonts: &fonts,
                m: crate::update::overlay_metrics(None, None, None, None),
                language: lang,
            };
            let mut queue = CommandQueue::default();
            let mut commands = Commands::new(&mut queue, &world);
            assert!(mark(&mut commands, kit, lang).is_none());
            let drawn = draw(&mut commands, kit, lang);
            queue.apply(&mut world);
            let mut said = world.query::<&Text>();
            let words: Vec<&str> = said.iter(&world).map(|text| text.0.as_str()).collect();
            let expected = if cfg!(feature = "dev-control") {
                "STAGING · dev-control"
            } else {
                "STAGING"
            };
            assert_eq!(words, [expected], "{lang:?}");
            assert!(world.get::<StagingMark>(drawn).is_some());
        }
    }
}
