//! Native skin for the shared glass, headings, scroll panes and controls.
use super::{Canvas, SheetScroll, frame};
use baylee_client_core::{Lang, Phrase};
use baylee_client_kit::{
    Role,
    controls::{self, Live, Weight},
    fonts::{icon_tf, tf, tf_bold},
    glass::{self, Density},
    px_fixed,
    scroll::WheelScrolls,
    surfaces, tokens,
};
use bevy::prelude::*;
impl Canvas<'_, '_, '_> {
    pub(crate) fn lang(&self) -> Lang {
        self.kit.lang()
    }
    pub(crate) fn tr(&self, phrase: Phrase) -> &'static str {
        phrase.text(self.lang())
    }

    pub(crate) fn node(&mut self, parent: Entity, node: Node) -> Entity {
        self.cmd
            .spawn((node, Pickable::IGNORE, ChildOf(parent)))
            .id()
    }
    pub(crate) fn row(&mut self, parent: Entity, gap: f32) -> Entity {
        self.node(
            parent,
            Node {
                flex_shrink: 0.,
                column_gap: self.kit.m.px(gap),
                align_items: AlignItems::Center,
                ..default()
            },
        )
    }
    pub(crate) fn column(&mut self, parent: Entity, gap: f32) -> Entity {
        self.node(
            parent,
            Node {
                min_width: px_fixed(0.),
                flex_grow: 1.,
                flex_direction: FlexDirection::Column,
                row_gap: self.kit.m.px(gap),
                ..default()
            },
        )
    }
    pub(crate) fn spacer(&mut self, parent: Entity) {
        self.node(
            parent,
            Node {
                flex_grow: 1.,
                ..default()
            },
        );
    }
    pub(crate) fn rule(&mut self, parent: Entity) {
        self.cmd.spawn((
            Node {
                height: px_fixed(1.),
                flex_shrink: 0.,
                ..default()
            },
            frame::hairline(),
            Pickable::IGNORE,
            ChildOf(parent),
        ));
    }
    pub(crate) fn glass(&mut self, parent: Entity, node: Node) -> Entity {
        self.cmd
            .spawn((
                Node {
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                    ..node
                },
                Role::Panel,
                glass::pane(Density::Reading),
                Pickable::default(),
                ChildOf(parent),
            ))
            .id()
    }
    pub(crate) fn dock(&mut self, parent: Entity, place: Node) -> Entity {
        let m = self.kit.m;
        self.glass(
            parent,
            Node {
                position_type: PositionType::Absolute,
                align_items: AlignItems::Center,
                padding: UiRect::axes(m.px(8.), m.px(4.)),
                column_gap: m.px(6.),
                ..place
            },
        )
    }
    /// Outer margin and width. The creator keeps its name field clear of this sheet.
    pub(crate) fn sheet_extent(&self, left: bool) -> (f32, f32) {
        let m = self.kit.m;
        let edge = (self.size.x * 0.036).min(m.scaled(64.));
        let width = m
            .scaled(if left { 462. } else { 534. })
            .max(m.hit * 6. + m.scaled(152.))
            .min(self.size.x * 0.48);
        (edge, width)
    }

    /// One vertically scrolling story or editor, with its dismiss/submit
    /// control pinned outside the scroll viewport.
    pub(crate) fn sheet(&mut self, left: bool) -> Entity {
        let m = self.kit.m;
        let (edge, width) = self.sheet_extent(left);
        let edge = px_fixed(edge);
        let gap = if left {
            m.scaled(20.)
        } else {
            m.hit + m.scaled(36.)
        };
        let pane = self.glass(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                left: if left { edge } else { Val::Auto },
                right: if left { Val::Auto } else { edge },
                width: px_fixed(width),
                max_height: px_fixed((self.size.y - 2. * gap).max(m.hit * 3.)),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(10.),
                padding: UiRect::all(px_fixed(m.pad)),
                ..default()
            },
        );
        self.engrave(pane);
        pane
    }
    pub(crate) fn scroller(&mut self, parent: Entity) -> Entity {
        let m = self.kit.m;
        let view = self
            .cmd
            .spawn((
                SheetScroll,
                Role::Scroll,
                WheelScrolls,
                self.scroll.clone(),
                Node {
                    min_height: px_fixed(0.),
                    overflow: Overflow::scroll_y(),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                ChildOf(parent),
                Pickable::default(),
            ))
            .id();
        self.node(
            view,
            Node {
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(m.px(5.)),
                row_gap: m.px(8.),
                ..default()
            },
        )
    }
    fn text(&mut self, parent: Entity, value: &str, font: TextFont, ink: Color) {
        self.cmd.spawn((
            Text::new(value),
            font,
            TextColor(ink),
            Node {
                min_width: px_fixed(0.),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ));
    }
    pub(crate) fn body(&mut self, parent: Entity, value: &str) {
        let line = surfaces::prose(self.cmd, self.kit, value, false);
        self.cmd.entity(line).insert(Node {
            min_width: px_fixed(0.),
            ..default()
        });
        self.cmd.entity(parent).add_child(line);
    }
    pub(crate) fn bold(&mut self, parent: Entity, value: &str, ink: Color) {
        self.text(parent, value, tf_bold(self.kit.fonts, self.kit.m.text), ink);
    }
    pub(crate) fn note(&mut self, parent: Entity, value: &str, ink: Color) {
        self.text(parent, value, tf(self.kit.fonts, self.kit.m.small), ink);
    }
    /// Keep a compact statistic or label together. Give variable-length
    /// prose in the same row a flexible column so it uses the remaining width.
    pub(crate) fn badge(&mut self, parent: Entity, value: &str, ink: Color) {
        let label = controls::label(self.cmd, self.kit, value, self.kit.m.small, ink);
        self.cmd.entity(parent).add_child(label);
    }
    pub(crate) fn title(&mut self, parent: Entity, value: &str) {
        let title = surfaces::heading(self.cmd, self.kit, value);
        self.cmd.entity(title).insert(Node {
            min_width: px_fixed(0.),
            ..default()
        });
        self.cmd.entity(parent).add_child(title);
    }
    pub(crate) fn icon(&mut self, parent: Entity, icon: char, size: f32, ink: Color) {
        self.cmd.spawn((
            Text::new(icon.to_string()),
            icon_tf(self.kit.fonts, size),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
            ChildOf(parent),
        ));
    }
    pub(crate) fn headline(&mut self, parent: Entity, icon: char, text: &str) {
        let header = surfaces::dialog_header(
            self.cmd,
            self.kit,
            surfaces::SheetHeader::new(text).icon(icon),
        );
        // Adventure sheets already inset their content and place their rules.
        self.cmd
            .entity(header)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.padding = UiRect::all(px_fixed(0.));
                node.border = UiRect::all(px_fixed(0.));
            });
        self.cmd.entity(parent).add_child(header);
    }

    pub(crate) fn section(&mut self, parent: Entity, text: &str, count: &str) {
        let row = self.row(parent, 10.);
        // The labels are short, fixed translations. Text in a flex row
        // otherwise measures as its longest word even with space to spare.
        self.cmd.spawn((
            Text::new(text),
            tf_bold(self.kit.fonts, self.kit.m.text),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(row),
        ));
        self.cmd.spawn((
            Node {
                height: px_fixed(1.),
                flex_basis: px_fixed(0.),
                flex_grow: 1.,
                ..default()
            },
            frame::hairline(),
            Pickable::IGNORE,
            ChildOf(row),
        ));
        if !count.is_empty() {
            self.badge(row, count, tokens::MUTED);
        }
    }
    pub(crate) fn compact(&mut self, parent: Entity, icon: char, label: &str, action: impl Bundle) {
        let entity = controls::button_compact_squared(
            self.cmd,
            self.kit,
            Some(icon),
            label,
            Weight::Secondary,
            Live::Yes,
            action,
        );
        self.cmd.entity(parent).add_child(entity);
    }
    pub(crate) fn submit(&mut self, parent: Entity, text: &str, action: impl Bundle) {
        let entity = controls::wide_button(
            self.cmd,
            self.kit,
            text,
            Weight::Primary,
            Live::Yes,
            None,
            action,
        );
        self.cmd.entity(parent).add_child(entity);
    }
}
