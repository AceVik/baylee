//! Text that may wrap within the room its parent gives it.

use crate::{controls::Kit, fonts::tf};
use bevy::prelude::*;

/// A non-interactive line that wraps, unlike a control's no-wrap label.
pub fn wrapping(commands: &mut Commands, kit: Kit, text: &str, size: f32, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(text),
            tf(kit.fonts, size),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ShellMetrics, TextSize, Viewport, controls, fonts::UiFonts};

    #[test]
    fn wrapping_text_keeps_its_font_colour_and_default_line_break() {
        let mut world = World::new();
        let fonts = UiFonts::default();
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1440.0, 900.0), TextSize::default()),
            language: baylee_client_core::Lang::En,
        };
        let ink = Color::srgb(0.2, 0.3, 0.4);
        let mut commands = world.commands();
        let wrapped = wrapping(&mut commands, kit, "A longer sentence", kit.m.small, ink);
        let control = controls::label(&mut commands, kit, "A longer sentence", kit.m.small, ink);
        world.flush();

        assert_eq!(world.get::<Text>(wrapped).unwrap().0, "A longer sentence");
        assert_eq!(world.get::<TextColor>(wrapped).unwrap().0, ink);
        assert_eq!(
            world.get::<TextFont>(wrapped).unwrap(),
            &tf(&fonts, kit.m.small)
        );
        assert_eq!(world.get::<Pickable>(wrapped).unwrap(), &Pickable::IGNORE);
        assert_eq!(
            world.get::<TextLayout>(wrapped).unwrap().linebreak,
            TextLayout::default().linebreak
        );
        assert_ne!(
            world.get::<TextLayout>(wrapped).unwrap().linebreak,
            world.get::<TextLayout>(control).unwrap().linebreak
        );
    }
}
