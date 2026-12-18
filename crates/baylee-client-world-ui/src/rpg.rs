use baylee_client_core::{Lang, Phrase};
use baylee_world_protocol::{
    Character,
    rpg::{Attribute, MAX_LEVEL, xp_for},
};

use crate::shell::Canvas;

pub(crate) const fn attribute_name(attribute: Attribute) -> Phrase {
    match attribute {
        Attribute::Vitality => Phrase::WorldRpgVitality,
        Attribute::Constitution => Phrase::WorldRpgConstitution,
        Attribute::Intelligence => Phrase::WorldRpgIntelligence,
        Attribute::Willpower => Phrase::WorldRpgWillpower,
        Attribute::Perception => Phrase::WorldRpgPerception,
        Attribute::Luck => Phrase::WorldRpgLuck,
        Attribute::Charisma => Phrase::WorldRpgCharisma,
        Attribute::Dexterity => Phrase::WorldRpgDexterity,
    }
}

pub(crate) fn life_tenths(lang: Lang, tenths: u8) -> String {
    let separator = match lang {
        Lang::De | Lang::Es | Lang::Fr | Lang::It | Lang::PtBr | Lang::Ru => ',',
        Lang::En | Lang::Ja | Lang::Ko | Lang::ZhHans | Lang::ZhHant => '.',
    };
    format!("{}{separator}{}", tenths / 10, tenths % 10)
}

impl Canvas<'_, '_, '_> {
    pub(crate) fn rpg_xp(&self, character: &Character) -> String {
        let current = character.rpg.xp.to_string();
        let level = character.level();
        if level == MAX_LEVEL {
            Phrase::WorldRpgMaxLevel.fill(self.lang(), &[&current])
        } else {
            let next = xp_for(level + 1).to_string();
            Phrase::WorldRpgXp.fill(self.lang(), &[&current, &next])
        }
    }
}

#[cfg(test)]
mod tests {
    use baylee_client_table::settings::ClientSettings;
    use baylee_world_protocol::Event as UpdateEvent;
    use bevy::prelude::*;

    use super::*;
    use crate::tests::{app, show, snapshot};

    #[test]
    fn hud_reports_wounds_recovery_and_xp_in_the_interface_language() {
        let mut game = app();
        game.world_mut().resource_mut::<ClientSettings>().lang = "de".into();
        let mut view = snapshot();
        view.me.rpg.xp = xp_for(3);
        view.me.rpg.life = Some(2);
        let max = view.me.max_life();
        let recovery = life_tenths(Lang::De, view.me.regen_tenths());
        show(&mut game, UpdateEvent::View(view.clone()));
        for label in [
            format!("2 / {max}"),
            format!("+{recovery} Leben pro Sieg"),
            "Stufe 3".into(),
            format!("{} / {} EP", xp_for(3), xp_for(4)),
        ] {
            let world = game.world_mut();
            assert!(
                world
                    .query::<&Text>()
                    .iter(world)
                    .any(|text| text.0 == label)
            );
        }

        view.me.rpg.xp = xp_for(MAX_LEVEL);
        view.me.rpg.life = None;
        show(&mut game, UpdateEvent::View(view));
        let world = game.world_mut();
        let label = format!("{} EP · Höchststufe", xp_for(MAX_LEVEL));
        assert!(
            world
                .query::<&Text>()
                .iter(world)
                .any(|text| text.0 == label)
        );
    }

    #[test]
    fn fractional_life_uses_tenths_and_the_local_decimal_separator() {
        assert_eq!(life_tenths(Lang::En, 5), "0.5");
        assert_eq!(life_tenths(Lang::De, 15), "1,5");
        assert_eq!(life_tenths(Lang::Ja, 20), "2.0");
    }
}
