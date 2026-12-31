//! Public game facts only. Keep the numbers separate from their settings.
use super::{
    Duel, Lang, Phrase, PlayerId, SeatPlate, TableTeams, UiFonts, face, glyph, palette, seatbar,
    table_icon_tf, tf_bold,
};
use baylee_client_core::{manapip::Pip, seatplate::Detail};
use baylee_view::PlayerView;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Icon(char),
    Mana(Pip),
}

#[derive(PartialEq, Eq)]
struct Item(Mark, String);

impl Item {
    fn new(mark: char, words: impl ToString) -> Self {
        Self(Mark::Icon(mark), words.to_string())
    }
}

#[derive(Default, PartialEq, Eq)]
pub(super) struct Lines(Vec<Vec<Item>>);

fn affiliation(
    duel: &Duel,
    player: PlayerId,
    lang: Lang,
    teams: Option<&TableTeams>,
    life: i32,
) -> Option<String> {
    use baylee_core::preset::Role;
    let view = duel.view.as_ref()?;
    if let Some(t) = view.archenemy() {
        return Some(seatbar::role_label(t, player).text(lang).into());
    }
    if let Some(table) = view.table {
        if table.roles.is_some() {
            return table.role(player).map(|role| {
                match role {
                    Role::Baron => Phrase::RoleBaron,
                    Role::Peasant => Phrase::RolePeasant,
                    Role::Traitor => Phrase::RoleTraitor,
                }
                .text(lang)
                .into()
            });
        }
        if table.emperor.is_some() {
            return Some(
                (if baylee_view::EmperorTable::emperor(player) == player {
                    Phrase::RoleEmperor
                } else {
                    Phrase::RoleGeneral
                })
                .text(lang)
                .into(),
            );
        }
        // A room label is never evidence that a hidden team has been revealed.
        if let Some(division) = table.division {
            return division
                .team(player)
                .map(|id| Phrase::SeatSide.fill(lang, &[&id.to_string()]));
        }
    }
    let game = duel.display_statics()?;
    let number = game.seats.iter().find(|s| s.player == player)?.team?;
    let numbered = Phrase::SeatSide.fill(lang, &[&number.to_string()]);
    let mut text = teams
        .filter(|_| duel.replay.is_none())
        .and_then(|labels| labels.label(&game.game_id, number, &numbered))
        .map_or(numbered, |pair| pair.0);
    if view.two_headed_giant() {
        text.push_str(" · ");
        text.push_str(&Phrase::TeamLife.fill(lang, &[&life.to_string()]));
        if game
            .seats
            .iter()
            .find(|s| s.team == Some(number))
            .is_some_and(|s| s.player == player)
        {
            text.push_str(" · ");
            text.push_str(Phrase::GiantCaptain.text(lang));
        }
    }
    Some(text)
}

fn damage(view: &PlayerView, player: PlayerId) -> Vec<Item> {
    let Some(seat) = view.seats.iter().find(|s| s.player == player) else {
        return vec![];
    };
    seat.commander_damage
        .iter()
        .filter(|hit| hit.amount > 0)
        .map(|hit| {
            let source = view
                .seats
                .iter()
                .flat_map(|s| &s.commanders)
                .find(|c| c.object == hit.source);
            let text = source.map_or_else(
                || hit.amount.to_string(),
                |c| {
                    let short = c.name.split([',', ' ']).next().unwrap_or_default();
                    format!(
                        "{} · {}",
                        short.chars().take(12).collect::<String>(),
                        hit.amount
                    )
                },
            );
            Item::new(glyph::COMMANDER_DAMAGE, text)
        })
        .collect()
}

impl Lines {
    pub(super) fn read(
        duel: &Duel,
        plate: &SeatPlate,
        teams: Option<&TableTeams>,
        lang: Lang,
        turn: bool,
        waiting: bool,
    ) -> Self {
        let player = plate.player;
        let mut counts = vec![Item::new(glyph::HEART, plate.life)];
        for &fact in &plate.details {
            if matches!(fact, Detail::Commander(_)) {
                continue;
            }
            if let Some(mark) = seatbar::attached::detail_glyph(fact) {
                counts.push(Item::new(mark, fact.number()));
                if matches!(
                    fact,
                    Detail::Hand {
                        unlimited: true,
                        ..
                    }
                ) {
                    counts.push(Item::new(glyph::INFINITY, ""));
                }
            }
        }
        let extra = counts.len().saturating_sub(5) + plate.pool.len();
        if let Some((time, _)) = duel.seat_clocks.label(player) {
            counts.push(Item::new(glyph::CLOCK, time.as_str()));
        }
        let mut state = Vec::new();
        if let Some(team) = affiliation(duel, player, lang, teams, plate.life) {
            state.push(Item::new(glyph::SHIELD, team));
        }
        for (shown, mark, phrase) in [
            (plate.monarch, glyph::CROWN, Phrase::PlateMonarch),
            (plate.initiative, glyph::COMPASS, Phrase::PlateInitiative),
            (plate.lost, glyph::SKULL, Phrase::PlateLost),
            (
                seatbar::role_of(duel, player) == baylee_client_core::board::SeatRole::Away,
                glyph::PERSON,
                Phrase::ManageAway,
            ),
        ] {
            if shown {
                state.push(Item::new(mark, phrase.text(lang)));
            }
        }
        state.extend(plate.pool.iter().map(|m| {
            Item(
                Mark::Mana(m.pip),
                format!("{}{}", if m.restricted { "*" } else { "" }, m.count),
            )
        }));
        let mut hits = duel
            .view
            .as_ref()
            .map_or_else(Vec::new, |view| damage(view, player));
        let split = !hits.is_empty() || extra >= 5;
        let mut rows = vec![];
        if split {
            let tail = counts.split_off(counts.len().min(5));
            hits.splice(0..0, tail);
            hits.append(&mut state);
        } else {
            counts.append(&mut state);
        }
        if turn || waiting {
            counts.push(Item::new(
                if turn { glyph::PLAY } else { glyph::HOURGLASS },
                "",
            ));
        }
        rows.push(counts);
        if !hits.is_empty() {
            rows.push(hits);
        }
        Self(rows)
    }
    fn same_marks(&self, next: &Self) -> bool {
        self.0.len() == next.0.len()
            && self
                .0
                .iter()
                .zip(&next.0)
                .all(|(a, b)| a.iter().map(|i| i.0).eq(b.iter().map(|i| i.0)))
    }
}

#[derive(Component)]
pub(crate) struct Foot {
    lines: Lines,
    numbers: Vec<Entity>,
}

impl Foot {
    pub(super) fn spawn(
        commands: &mut Commands,
        parent: Entity,
        fonts: &UiFonts,
        lines: Lines,
        scale: f32,
    ) {
        let root = commands
            .spawn((
                Node {
                    width: percent(100),
                    min_height: px(55. * scale),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::top(px(7. * scale)),
                    border: UiRect::top(px(1.)),
                    row_gap: px(2. * scale),
                    ..default()
                },
                BorderColor::all(face::MUTED.with_alpha(0.28)),
                Pickable::IGNORE,
                ChildOf(parent),
            ))
            .id();
        let numbers = draw(commands, root, fonts, &lines, scale);
        commands.entity(root).insert(Self { lines, numbers });
    }

    pub(super) fn write(
        &mut self,
        commands: &mut Commands,
        root: Entity,
        fonts: &UiFonts,
        next: Lines,
        scale: f32,
        texts: &mut Query<&mut Text>,
    ) {
        if self.lines == next {
            return;
        }
        if self.lines.same_marks(&next) {
            for (&e, item) in self.numbers.iter().zip(next.0.iter().flatten()) {
                if let Ok(mut text) = texts.get_mut(e)
                    && text.0 != item.1
                {
                    item.1.clone_into(&mut text.0);
                }
            }
        } else {
            commands.entity(root).despawn_children();
            self.numbers = draw(commands, root, fonts, &next, scale);
        }
        self.lines = next;
    }
}

fn draw(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    lines: &Lines,
    scale: f32,
) -> Vec<Entity> {
    let mut numbers = Vec::new();
    for (index, line) in lines.0.iter().enumerate() {
        let row = commands
            .spawn((
                Node {
                    width: px(if index == 0 { 248. } else { 460. } * scale),
                    height: px(if index == 0 { 28. } else { 18. } * scale),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(root),
            ))
            .id();
        let size = if index == 0 && line.len() < 7 {
            11.5
        } else {
            10.
        };
        for Item(mark, words) in line {
            let cell = commands
                .spawn((
                    Node {
                        column_gap: px(2. * scale),
                        align_items: AlignItems::Center,
                        max_width: percent(100),
                        ..default()
                    },
                    Pickable::IGNORE,
                    ChildOf(row),
                ))
                .id();
            match mark {
                Mark::Icon(c) => {
                    let ink = if *c == glyph::HEART {
                        Color::srgb(1., 0.48, 0.49)
                    } else if index == 0 {
                        face::MUTED
                    } else {
                        palette::CANDLE
                    };
                    commands.spawn((
                        Text::new(c.to_string()),
                        table_icon_tf(fonts, *c, size * scale),
                        TextColor(ink),
                        Pickable::IGNORE,
                        ChildOf(cell),
                    ));
                }
                Mark::Mana(pip) => {
                    let e = crate::manaui::spawn_pip(commands, fonts, *pip, 15. * scale);
                    commands.entity(cell).add_child(e);
                }
            }
            numbers.push(
                commands
                    .spawn((
                        Text::new(words.clone()),
                        TextLayout::no_wrap(),
                        tf_bold(fonts, size * scale),
                        TextColor(palette::DIALOG_INK),
                        Pickable::IGNORE,
                        ChildOf(cell),
                    ))
                    .id(),
            );
        }
    }
    numbers
}
