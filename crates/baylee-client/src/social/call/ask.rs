//! What the player asks of a call, on its way to the glue. The first time
//! their own device would answer or ring directly, they are told that this shows
//! the other side a network address, and choose: so, or always through the
//! server. Until then the press waits here and nothing has left the device.
use super::{Placed, Press, Sheet};
use crate::settings::ClientSettings;
use bevy::{ecs::system::SystemParam, input_focus::InputFocusVisible, prelude::*};

/// Hands presses on, or holds one back for the question.
#[derive(SystemParam)]
pub(crate) struct Asks<'w> {
    out: MessageWriter<'w, Press>,
    pub(super) placed: ResMut<'w, Placed>,
    pub(super) settings: Option<ResMut<'w, ClientSettings>>,
    prefs: Option<ResMut<'w, crate::prefs::Prefs>>,
    keyed: Option<Res<'w, InputFocusVisible>>,
}

/// The two answers.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
pub(super) enum Way {
    Direct,
    Relayed,
}

/// Whether a press is the first that could show an address.
fn shows_an_address(press: &Press, direct: bool, relayed: bool) -> bool {
    matches!(press, Press::Ring { .. } | Press::Take { .. }) && !direct && !relayed
}

impl Asks<'_> {
    pub(crate) fn ask(&mut self, press: Press) {
        let direct = self.settings.as_ref().is_some_and(|s| s.calls.direct);
        let relayed = self
            .prefs
            .as_ref()
            .is_some_and(|p| p.all().chat.calls_relayed);
        if !shows_an_address(&press, direct, relayed) {
            self.out.write(press);
            return;
        }
        let placed = self.placed.bypass_change_detection();
        placed.held = Some(press);
        placed.sheet = Some(Sheet::Address);
        // Who came by keyboard answers by keyboard.
        placed.walking |= self.keyed.as_ref().is_some_and(|keyed| keyed.0);
    }

    /// The player has chosen the way, and the press goes on.
    pub(super) fn choose(&mut self, way: Way) {
        match way {
            Way::Direct => {
                if let Some(settings) = &mut self.settings {
                    settings.calls.direct = true;
                    settings.save();
                }
            }
            Way::Relayed => {
                if let Some(prefs) = &mut self.prefs {
                    prefs.edit().chat.calls_relayed = true;
                }
            }
        }
        let placed = self.placed.bypass_change_detection();
        placed.sheet = None;
        if let Some(press) = placed.held.take() {
            self.out.write(press);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn nothing_leaves_the_device_before_the_way_is_chosen() {
        let mut app = App::new();
        app.add_message::<Press>()
            .init_resource::<Placed>()
            .init_resource::<ClientSettings>()
            .insert_resource(crate::prefs::Prefs::default());
        let ring = Press::Ring {
            tag: "1000".into(),
            film: false,
        };
        let ask = |app: &mut App, press: Press| {
            app.world_mut()
                .run_system_once_with(|press: In<Press>, mut asks: Asks| asks.ask(press.0), press)
                .unwrap();
        };
        let sent = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Messages<Press>>()
                .drain()
                .collect::<Vec<_>>()
        };
        // Refusing a call shows nobody anything.
        ask(&mut app, Press::Decline);
        assert_eq!(sent(&mut app), [Press::Decline]);
        ask(&mut app, ring.clone());
        assert_eq!(sent(&mut app), []);
        assert_eq!(app.world().resource::<Placed>().sheet, Some(Sheet::Address));
        app.world_mut()
            .run_system_once(|mut asks: Asks| asks.choose(Way::Relayed))
            .unwrap();
        assert_eq!(sent(&mut app), vec![ring.clone()]);
        let prefs = app.world().resource::<crate::prefs::Prefs>();
        assert!(prefs.all().chat.calls_relayed);
        // It is asked once.
        ask(&mut app, ring.clone());
        assert_eq!(sent(&mut app), [ring]);
    }
}
