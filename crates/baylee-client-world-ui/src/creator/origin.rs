//! The selected portrait, story and gameplay preview share one ancestry.
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, controls, feel::Feel, fonts::tf_bold, glyph, px_fixed, tokens};
use baylee_world_protocol::{
    People,
    rpg::{Attribute, Attributes, attributes, max_life},
};
use bevy::prelude::*;

use crate::{
    hud::growth::effects,
    input::{Action, choice},
    projection::ancestry,
    rpg::attribute_name,
    shell::Canvas,
};

fn lore(people: People) -> Option<(Phrase, Phrase)> {
    use People::{Catfolk, Dwarf, Elf, Foxfolk, Human, Riverfolk, Stoneborn, Vampire};
    Some(match people {
        Human => (Phrase::OriginHuman, Phrase::StoryHuman),
        Elf => (Phrase::OriginElf, Phrase::StoryElf),
        Dwarf => (Phrase::OriginDwarf, Phrase::StoryDwarf),
        Catfolk => (Phrase::OriginCatfolk, Phrase::StoryCatfolk),
        Foxfolk => (Phrase::OriginFoxfolk, Phrase::StoryFoxfolk),
        Riverfolk => (Phrase::OriginRiverfolk, Phrase::StoryRiverfolk),
        Vampire => (Phrase::OriginVampire, Phrase::StoryVampire),
        // A historical roster may still contain this NPC-only people.
        Stoneborn => return None,
    })
}

impl Canvas<'_, '_, '_> {
    pub(super) fn origin_story(&mut self, body: Entity, people: People) {
        let Some((home, story)) = lore(people) else {
            return;
        };
        let row = self.row(body, 8.);
        self.icon(row, glyph::COMPASS, self.kit.m.small, tokens::GOLD);
        let place = self.column(row, 0.);
        self.bold(place, self.tr(home), tokens::GOLD);
        self.badge(row, self.tr(Phrase::OriginHomeland), tokens::MUTED);
        if self.short_shelves() {
            self.note(body, self.tr(story), tokens::INK);
        } else {
            self.body(body, self.tr(story));
        }
    }

    pub(super) fn starting_traits(&mut self, body: Entity, people: People) {
        let stats = attributes(people, 1, [0; Attribute::ALL.len()]);
        self.ancestry_summary(body, stats);
        self.ancestry_attributes(body, stats);
        if People::PLAYABLE.contains(&people) {
            let row = self.row(body, 7.);
            self.icon(row, glyph::DIAMOND, self.kit.m.small, tokens::GOLD);
            self.badge(row, self.tr(Phrase::GrowthPassive), tokens::GOLD);
            let benefit = effects(people.tradition_effects(), self.lang());
            let note = self.column(row, 0.);
            self.note(note, &benefit, tokens::INK);
        }
    }

    fn ancestry_summary(&mut self, body: Entity, stats: Attributes) {
        let row = self.row(body, 8.);
        self.icon(row, glyph::HEART, self.kit.m.small, tokens::GAIN);
        let vitality = stats[Attribute::Vitality.index()];
        let life = max_life(vitality, 1, 0, 0);
        self.badge(
            row,
            &format!("{}  {life}", self.tr(Phrase::GrowthMaximum)),
            tokens::GAIN,
        );
        self.badge(
            row,
            &format!("{}  {vitality}", self.tr(Phrase::WorldRpgVitality)),
            tokens::INK,
        );
    }

    fn ancestry_attributes(&mut self, body: Entity, values: Attributes) {
        let average = values.iter().map(|&v| usize::from(v)).sum::<usize>() / values.len();
        let hint = Phrase::WorldRpgAttributeAverage.fill(self.lang(), &[&average.to_string()]);
        self.section(body, self.tr(Phrase::WorldRpgAttributes), &hint);
        let rows = self.row(body, 20.);
        for column in Attribute::ALL.chunks(4) {
            let stats = self.column(rows, if self.short_shelves() { 1. } else { 4. });
            self.cmd
                .entity(stats)
                .entry::<Node>()
                .and_modify(|mut node| node.flex_basis = px_fixed(0.));
            for &attribute in column {
                let row = self.row(stats, 5.);
                let label = self.column(row, 0.);
                self.note(label, self.tr(attribute_name(attribute)), tokens::INK);
                let value = values[attribute.index()];
                let ink = match usize::from(value).cmp(&average) {
                    std::cmp::Ordering::Less => tokens::MUTED,
                    std::cmp::Ordering::Equal => tokens::INK,
                    std::cmp::Ordering::Greater => tokens::GAIN,
                };
                self.badge(row, &value.to_string(), ink);
            }
        }
    }

    pub(super) fn ancestries(&mut self, parent: Entity, current: People) {
        let m = self.kit.m;
        let compact = self.short_shelves();
        if !compact {
            self.section(parent, self.tr(Phrase::WorldPeople), "");
        }
        let mut row = self.row(parent, 6.);
        for (index, people) in (0u8..).zip(People::PLAYABLE) {
            if index == 4 {
                // Three portraits centred under four, keeping equal card widths.
                row = self.row(parent, 6.);
                self.cmd.entity(row).entry::<Node>().and_modify(|mut node| {
                    node.padding = UiRect::horizontal(Val::Percent(12.5));
                });
            }
            let selected = people == current;
            let (base, edge, ink) = if selected {
                (tokens::GOLD.with_alpha(0.14), tokens::GOLD, tokens::GOLD)
            } else {
                (
                    tokens::CONTROL.with_alpha(0.40),
                    tokens::BORDER,
                    tokens::INK,
                )
            };
            let face = self
                .cmd
                .spawn((
                    Role::Segment,
                    Feel::rising_to(base, Color::srgb(0.24, 0.21, 0.18)),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        width: Val::Percent(100.),
                        row_gap: m.px(if compact { 1. } else { 3. }),
                        padding: UiRect::vertical(m.px(if compact { 2. } else { 5. })),
                        border_radius: BorderRadius::all(m.px(14.)),
                        border: UiRect::all(px_fixed(1.)),
                        ..default()
                    },
                    BackgroundColor(base),
                    BorderColor::all(edge),
                ))
                .id();
            self.portrait(face, people, if compact { 38. } else { 62. });
            self.cmd.spawn((
                Text::new(self.tr(ancestry(people))),
                tf_bold(
                    self.kit.fonts,
                    if index < 4 && self.tr(ancestry(people)).chars().count() > 8 {
                        m.small * 0.87
                    } else {
                        m.small
                    },
                ),
                TextColor(ink),
                TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
                Pickable::IGNORE,
                ChildOf(face),
            ));
            if selected {
                let mark = self.node(
                    face,
                    Node {
                        position_type: PositionType::Absolute,
                        top: m.px(3.),
                        right: m.px(3.),
                        width: m.px(18.),
                        height: m.px(18.),
                        border_radius: BorderRadius::MAX,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                );
                self.cmd.entity(mark).insert(BackgroundColor(tokens::GOLD));
                self.icon(mark, glyph::CHECK, m.small * 0.9, tokens::INK_ON_LIGHT);
            }
            let action = choice("people", index, selected, Action::People(people));
            let label = self.tr(ancestry(people));
            let wrapper = controls::hit(self.cmd, self.kit, face, action);
            self.cmd
                .entity(wrapper)
                .insert((ChildOf(row), AccessibleLabel::new(label)))
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.flex_basis = px_fixed(0.);
                    node.flex_grow = 1.;
                });
        }
    }
}
