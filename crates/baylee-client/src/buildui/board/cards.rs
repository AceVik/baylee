use super::{
    Action, BuildMenu, BuildPress, Kit, LobbyState, Phrase, Press, Target, px_fixed, tokens,
};
use crate::buildui::{self, focus::MenuOpener, mark};
use crate::hud::glyph;
use crate::lobby::{self, HoverCard};
use baylee_client_core::deckbuilder::{
    SectionKey,
    board::{Bounds, Card, Column, Heading, Place},
    rarity_label,
};
use bevy::{picking::hover::PickingInteraction, prelude::*};

/// A print's own rounding, as a share of its width.
const CORNER: Val = Val::Percent(4.9);

pub(super) fn absolute(r: Bounds) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px_fixed(r.x),
        top: px_fixed(r.y),
        width: px_fixed(r.width),
        height: px_fixed(r.height),
        ..default()
    }
}

pub(super) fn face(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    slot: usize,
    hover: &HoverCard,
) -> (Entity, Option<Entity>) {
    let card = &state.lobby.builder().pool()[slot];
    let full = Val::Percent(100.);
    let holder = commands
        .spawn((
            Node {
                width: full,
                height: full,
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(CORNER),
                overflow: Overflow::clip(),
                padding: UiRect::all(px_fixed(4.)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL),
            Pickable::IGNORE,
        ))
        .id();
    let name = buildui::cell(commands, kit, &card.name, kit.m.small, tokens::INK, true);
    let kind = buildui::cell(
        commands,
        kit,
        &card.type_line,
        kit.m.small,
        tokens::GOLD,
        false,
    );
    commands.entity(holder).add_children(&[name, kind]);
    if let Some(cost) =
        crate::manaui::spawn_cost_or_text(commands, kit.fonts, &card.mana_cost, kit.m.small)
    {
        commands.entity(holder).add_child(cost);
    }
    if state.build.reads_text || hover.url.is_none() {
        let oracle = if card.oracle_text.is_empty() {
            usize::try_from(card.index)
                .ok()
                .and_then(|index| baylee_cards::generated_oracle::ORACLE.get(index))
                .and_then(|faces| faces.first())
                .copied()
                .unwrap_or_default()
        } else {
            &card.oracle_text
        };
        let rules = commands
            .spawn((
                Text::new(oracle),
                crate::hud::tf(kit.fonts, kit.m.small),
                TextColor(tokens::INK),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(holder).add_child(rules);
        return (holder, None);
    }
    let picture = lobby::thumbnails::spawn_sized(commands, hover, full, full, CORNER);
    commands
        .entity(picture)
        .insert(BackgroundColor(Color::NONE))
        .entry::<Node>()
        .and_modify(|mut n| {
            n.position_type = PositionType::Absolute;
            n.left = px_fixed(0.);
            n.top = px_fixed(0.);
        });
    commands.entity(holder).add_child(picture);
    (holder, Some(picture))
}

#[derive(Component)]
pub(crate) struct Picture(pub Card);

pub(super) struct Tile {
    pub id: Entity,
    pub picture: Entity,
    pub shade: Entity,
    pub count: Entity,
}

pub(super) fn spawn(commands: &mut Commands, kit: Kit, state: &LobbyState, p: Place) -> Tile {
    let c = p.card;
    let deck = state.lobby.builder();
    let entry = &deck.entries(c.zone)[c.row];
    let hover = buildui::print_hover(deck, &deck.pool()[c.slot], Some(&entry.print), kit.lang());
    let id = commands
        .spawn((
            Picture(c),
            Action::Select(c).press(),
            PickingInteraction::default(),
            lobby::carry::Row(c.slot, c.zone),
            MenuOpener(BuildMenu::Deck(c.row)),
            hover.clone(),
            Node::default(),
        ))
        .id();
    if c.leader {
        commands.entity(id).insert(Target::Leader);
    }
    let (picture, thumb) = face(commands, kit, state, c.slot, &hover);
    // On the whole card: what lies over it covers its ring as well.
    commands.entity(picture).insert((
        Outline::new(px_fixed(2.), px_fixed(0.), Color::NONE),
        UiTransform::default(),
    ));
    if let Some(thumb) = thumb {
        lobby::preview::editions::track(commands, id, thumb, c.slot, &entry.print);
    }
    let shade = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Pickable::IGNORE,
        ))
        .id();
    let count = commands
        .spawn((
            Text::default(),
            crate::hud::tf_bold(kit.fonts, kit.m.small.clamp(12., 15.)),
            TextColor(tokens::GOLD),
            BackgroundColor(tokens::PANEL),
            Node {
                position_type: PositionType::Absolute,
                display: Display::None,
                top: px_fixed(4.),
                padding: UiRect::axes(px_fixed(4.), px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(5.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(id).add_children(&[picture, shade, count]);
    Tile {
        id,
        picture,
        shade,
        count,
    }
}

pub(super) fn position(commands: &mut Commands, tile: &Tile, p: Place) {
    commands.entity(tile.id).insert(absolute(p.open()));
    // Beside the print where there is room, else on the part that shows.
    let count = if p.reach < p.rect.width {
        p.reach - 30.
    } else {
        p.rect.width + 2.
    };
    commands
        .entity(tile.count)
        .entry::<Node>()
        .and_modify(move |mut n| n.left = px_fixed(count));
    commands
        .entity(tile.picture)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.position_type = PositionType::Absolute;
            n.height = px_fixed(p.rect.height);
            n.width = px_fixed(p.rect.width);
        });
}

/// In front of every stack; a board holds at most 250 rows.
pub(super) const RAISED: i32 = 600;

pub(super) struct Controls {
    pub id: Entity,
    pub buttons: [Entity; 3],
    pub card: Option<Card>,
}

impl Controls {
    pub fn spawn(commands: &mut Commands, kit: Kit, c: Card) -> Self {
        let buttons = [
            (glyph::MINUS, Action::Less(c)),
            (glyph::PLUS, Action::More(c)),
            (mark::MORE, Action::Menu(c)),
        ]
        .map(|(icon, action)| buildui::icon_button(commands, kit, icon, false, action.press()));
        for (i, button) in (0_u8..).zip(buttons) {
            commands
                .entity(button)
                .insert(crate::shellkit::focus::Stop::item(
                    buildui::BUILDER,
                    "board-actions",
                    i + if c.zone == super::Zone::Side { 3 } else { 0 },
                ));
        }
        let id = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px_fixed(10.)),
                    ..default()
                },
                ZIndex(RAISED + 1),
                BackgroundColor(tokens::PANEL),
                Pickable::IGNORE,
            ))
            .add_children(&buttons)
            .id();
        Self {
            id,
            buttons,
            card: None,
        }
    }

    pub fn place(
        &mut self,
        commands: &mut Commands,
        place: Option<Place>,
        area: super::draw::ToolArea,
    ) {
        self.card = place.map(|p| p.card);
        let Some(p) = place else {
            commands
                .entity(self.id)
                .entry::<Node>()
                .and_modify(|mut n| n.display = Display::None);
            return;
        };
        let c = p.card;
        for (button, action) in
            self.buttons
                .into_iter()
                .zip([Action::Less(c), Action::More(c), Action::Menu(c)])
        {
            commands.entity(button).insert(action.press());
        }
        // Under the name of the card itself, which stands in front of its
        // stack, and touching the bar that raised it: the pointer gets there
        // without crossing another card.
        let wide = area.hit.mul_add(3., 16.);
        let x = (p.rect.width - wide)
            .mul_add(0.5, p.rect.x)
            .min(area.width - wide)
            .max(0.);
        let y = (p.rect.y + (p.rect.height * 0.115).min(p.exposed - 4.))
            .min(area.bottom - area.hit)
            .max(area.top);
        commands
            .entity(self.id)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.display = Display::Flex;
                n.left = px_fixed(x);
                n.top = px_fixed(y);
            });
    }
}

pub(super) fn head(
    commands: &mut Commands,
    kit: Kit,
    col: &Column,
    total: u32,
    rect: Bounds,
) -> Entity {
    let lang = kit.lang();
    let mut node = absolute(rect);
    node.align_items = AlignItems::Center;
    node.column_gap = px_fixed(4.);
    node.padding = UiRect::bottom(px_fixed(5.));
    let id = commands.spawn((node, Pickable::IGNORE)).id();
    let label = match col.heading {
        Heading::Section(SectionKey::Mana(n)) => {
            if let Some(pip) = crate::manaui::spawn_cost_or_text(
                commands,
                kit.fonts,
                &format!("{{{n}}}"),
                kit.m.text,
            ) {
                commands.entity(id).add_child(pip);
            }
            if usize::from(n) + 1 == buildui::CURVE_BUCKETS {
                "+".to_owned()
            } else {
                String::new()
            }
        }
        Heading::Section(key) => key.heading(lang),
        Heading::Leaders => Phrase::BuildCommander.text(lang).to_owned(),
        Heading::Rarity(r) => rarity_label(r, lang).to_owned(),
        Heading::Lands => Phrase::GroupLands.text(lang).to_owned(),
        Heading::Grid | Heading::Side => String::new(),
    };
    let title = buildui::cell(commands, kit, &label, kit.m.small, tokens::INK, true);
    let space = buildui::spring(commands);
    let count = buildui::words(
        commands,
        kit,
        &col.count.to_string(),
        kit.m.small,
        tokens::GOLD,
    );
    let share = f32::from(u16::try_from(col.count).unwrap_or_default())
        / f32::from(u16::try_from(total.max(1)).unwrap_or(1));
    let rule = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px_fixed(3.),
                height: px_fixed(2.),
                width: Val::Percent(100. * share),
                ..default()
            },
            BackgroundColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(id)
        .add_children(&[title, space, count, rule]);
    if col.heading == Heading::Leaders {
        commands.entity(id).insert((
            Target::Leader,
            Press::Build(BuildPress::ChooseCommander(false)),
            Pickable::default(),
            buildui::stop("commander"),
        ));
    }
    id
}
