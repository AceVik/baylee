//! The solo chair and each side's starting life.
#[allow(clippy::wildcard_imports)]
use super::*;
use client_core::lobby::play::ArchenemyControl as Field;

pub(super) fn rows(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    draft: &TableDraft,
    columns: bool,
    group: &mut Vec<Entity>,
) {
    let settings = draft.archenemy();
    let switch = |on| {
        if on {
            Phrase::SwitchOn.text(lang)
        } else {
            Phrase::SwitchOff.text(lang)
        }
    };
    let widest = [switch(true), switch(false), "999"]
        .into_iter()
        .max_by_key(|s| s.chars().count())
        .unwrap_or("999");
    let mut row = |field, name: Phrase, value: &str, stop: &'static str| {
        let control = controls::stepper_room(
            commands,
            kit,
            value,
            widest,
            Press::Play(PlayPress::Archenemy(field, false)),
            Press::Play(PlayPress::Archenemy(field, true)),
        );
        orders::items_of(commands, control, &orders::CREATE, stop);
        let caption = form::caption(commands, kit, name.text(lang));
        if columns {
            commands
                .entity(control)
                .entry::<Node>()
                .and_modify(|mut n| n.flex_shrink = 0.);
            group.push(
                commands
                    .spawn((
                        Node {
                            width: percent(100),
                            align_items: AlignItems::Center,
                            column_gap: kit.m.px(12.),
                            flex_shrink: 0.,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .add_children(&[caption, control])
                    .id(),
            );
        } else {
            group.push(form::row_with(commands, kit, &[caption], &[control]));
        }
    };
    row(
        Field::Toggle,
        Phrase::Archenemy,
        switch(settings.is_some()),
        "archenemy",
    );
    if let Some(s) = settings {
        let base = draft.template.life();
        row(
            Field::Seat,
            Phrase::ArchenemySeat,
            &(s.boss + 1).to_string(),
            "archenemy-seat",
        );
        row(
            Field::BossLife,
            Phrase::ArchenemyLife,
            &s.boss_life.unwrap_or(base * 2).to_string(),
            "archenemy-life",
        );
        row(
            Field::AllyLife,
            Phrase::AllyLife,
            &s.ally_life.unwrap_or(base).to_string(),
            "ally-life",
        );
        row(
            Field::SameDeck,
            Phrase::ArchenemySameDeck,
            switch(draft.modes.same_deck),
            "archenemy-shared",
        );
        if draft.template != Template::FiveLand {
            row(
                Field::FiveLands,
                Phrase::ModeFiveLands,
                switch(draft.modes.five_lands),
                "archenemy-lands",
            );
        }
        row(
            Field::Planes,
            Phrase::ModePlanechase,
            switch(draft.modes.planechase.is_some()),
            "archenemy-planes",
        );
        group.push(form::status(
            commands,
            kit,
            Tone::Plain,
            Phrase::ArchenemyRules.text(lang),
        ));
    }
}
