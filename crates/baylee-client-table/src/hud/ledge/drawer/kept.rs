//! What the drawer reads off the duel, kept while none of it changes.
//!
//! [`reading`] works out every row, picture and combat forecast of the open
//! question. It ran on every frame a question stood, only for the result to
//! be compared with the one drawn and thrown away. It reads the duel, the
//! card texts and the language and nothing else, so it runs again when one of
//! them changed. What moves without them (the window, the strip beside the
//! drawer, a key rebound) is laid over a copy by [`sync_drawer`].

use super::*;

/// The last reading. A resource and not the system's `Local`, so that a test
/// can see that an unchanged frame does not write it.
#[derive(Resource, Default)]
pub struct DrawerReading {
    /// The language it was read in; `None` before the first and after
    /// [`forget`].
    lang: Option<Lang>,
    said: DrawerRevision,
    cache: ForecastCache,
}

/// The drawer's reading as things stand, worked out only where it can have
/// changed.
pub(super) fn read(
    kept: &mut ResMut<DrawerReading>,
    duel: &Res<Duel>,
    texts: &Res<crate::cardtext::CardTexts>,
    lang: Lang,
) -> DrawerRevision {
    if kept.lang != Some(lang) || duel.is_changed() || texts.is_changed() {
        let kept = &mut **kept;
        kept.said = reading(duel, lang, texts, &mut kept.cache);
        kept.lang = Some(lang);
    }
    kept.said.clone()
}

/// A frame that does not read misses what changed on it: the next one reads.
pub(super) fn forget(kept: &mut ResMut<DrawerReading>) {
    if kept.lang.is_some() {
        kept.lang = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::Interaction;
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_core::ids::PlayerId;

    /// How often the drawer was read, told by the resource being written.
    #[derive(Resource, Default)]
    struct Reads(u32);

    /// A table with a creature type to choose, the drawer's reading asked
    /// for on every frame there is a root to fill.
    fn table() -> App {
        let me = PlayerId::new(0);
        let mut duel = Duel {
            interaction: Some(Interaction::new(
                Pending::ChooseSubtype {
                    player: me,
                    options: vec![
                        baylee_core::generated::subtypes::creature::ELF,
                        baylee_core::generated::subtypes::creature::GOBLIN,
                    ],
                },
                me,
            )),
            ..Duel::default()
        };
        duel.receive_view(ViewBuilder::new(2).build());
        let mut app = App::new();
        app.insert_resource(duel)
            .insert_resource(Lately(Lang::En, true))
            .init_resource::<crate::cardtext::CardTexts>()
            .init_resource::<DrawerReading>()
            .init_resource::<Reads>()
            .add_systems(Update, (ask, count).chain());
        app
    }

    /// The language spoken, and whether the drawer has its root.
    #[derive(Resource)]
    struct Lately(Lang, bool);

    fn ask(
        mut kept: ResMut<DrawerReading>,
        duel: Res<Duel>,
        texts: Res<crate::cardtext::CardTexts>,
        lately: Res<Lately>,
    ) {
        if lately.1 {
            read(&mut kept, &duel, &texts, lately.0);
        } else {
            forget(&mut kept);
        }
    }

    fn count(kept: Res<DrawerReading>, mut reads: ResMut<Reads>) {
        if kept.is_changed() && kept.lang.is_some() {
            reads.0 += 1;
        }
    }

    fn reads(app: &mut App) -> u32 {
        app.update();
        app.world().resource::<Reads>().0
    }

    /// Red while the drawer was read on every frame: a question standing
    /// still is read once, and again for each thing it is read from.
    #[test]
    fn an_unchanged_frame_reads_nothing() {
        let mut app = table();
        assert_eq!(reads(&mut app), 1, "a new question is read");
        let said = &app.world().resource::<DrawerReading>().said;
        assert_eq!(said.filter.as_deref(), Some(""), "the type is asked for");
        assert_eq!(reads(&mut app), 1);
        assert_eq!(reads(&mut app), 1, "nothing changed: nothing is read");

        app.world_mut().resource_mut::<Duel>().subtype_filter = "gob".into();
        assert_eq!(reads(&mut app), 2, "a letter typed");
        assert_eq!(
            app.world()
                .resource::<DrawerReading>()
                .said
                .filter
                .as_deref(),
            Some("gob")
        );
        app.world_mut()
            .resource_mut::<crate::cardtext::CardTexts>()
            .set_changed();
        assert_eq!(reads(&mut app), 3, "a card's text arrived");
        app.world_mut().resource_mut::<Lately>().0 = Lang::De;
        assert_eq!(reads(&mut app), 4, "another language");
        assert_eq!(reads(&mut app), 4);
    }

    /// What changed while the drawer had no root to fill is not lost.
    #[test]
    fn a_change_on_a_frame_without_the_drawer_is_read_afterwards() {
        let mut app = table();
        reads(&mut app);
        app.world_mut().resource_mut::<Lately>().1 = false;
        app.world_mut().resource_mut::<Duel>().subtype_filter = "elf".into();
        assert_eq!(reads(&mut app), 1);
        app.world_mut().resource_mut::<Lately>().1 = true;
        assert_eq!(reads(&mut app), 2);
        assert_eq!(
            app.world()
                .resource::<DrawerReading>()
                .said
                .filter
                .as_deref(),
            Some("elf")
        );
    }
}
