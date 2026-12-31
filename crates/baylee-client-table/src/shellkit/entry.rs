//! Retained text fields for the game log and its assistant. The owner keeps
//! the same `TextBuffer` as login. A caret is a separate bar, never a glyph
//! inserted into the string (which would alter wrapping on every arrow key).

mod editing;
pub use editing::{Editing, insert};

use baylee_client_core::textbuf::TextBuffer;
use bevy::{prelude::*, text::ComputedTextBlock, ui::UiSystems};
use parley::{Affinity, Cursor, Selection};
use std::marker::PhantomData;

/// Half a desktop caret cycle, shared with the sign-in form.
pub const BLINK_SECS: f32 = 0.530;

/// A moved caret starts lit, a reduced-motion caret stays lit.
#[must_use]
pub fn caret_lit(since: f32, still: bool) -> bool {
    still || since % (BLINK_SECS * 2.0) < BLINK_SECS
}

/// One active editor per surface. Typing remains under the surface's
/// keyboard guard, including the frame that releases focus.
pub trait Source: Resource<Mutability = bevy::ecs::component::Mutable> {
    /// Text as stored by the owner.
    fn buffer(&self) -> &TextBuffer;
    /// Whether to paint the selection and caret.
    fn focused(&self) -> bool;
    /// Keep only the rendered field while its owner is closing.
    fn frozen(&self) -> bool {
        false
    }
    /// A pointer motion or press over the field.
    fn place(&mut self, cursor: usize, anchor: Option<usize>);
}

#[derive(Component)]
struct Field<R> {
    owner: PhantomData<R>,
    words: Entity,
    selection: Entity,
    tail: Entity,
    bar: Entity,
    hint: String,
    ink: Color,
    muted: Color,
    wrap: bool,
    offset: Vec2,
    drawn: Option<(u64, usize, Option<std::ops::Range<usize>>, bool)>,
    since: f32,
}

fn anchor(text: &TextBuffer) -> usize {
    text.selection().map_or(text.cursor(), |s| {
        if text.cursor() == s.start {
            s.end
        } else {
            s.start
        }
    })
}

/// Arrow navigation over a wrapped field uses its already shaped text.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Lines<'w, 's, R: Source> {
    fields: Query<'w, 's, &'static Field<R>>,
    blocks: Query<'w, 's, &'static ComputedTextBlock>,
}

impl<R: Source> Lines<'_, '_, R> {
    /// Up and Down (also with Shift). Leave Home, End and an unmeasured
    /// paragraph to the ordinary one-line editor.
    pub fn navigate(
        &self,
        source: &mut R,
        event: &bevy::input::keyboard::KeyboardInput,
        keys: &ButtonInput<KeyCode>,
    ) -> bool {
        use bevy::input::keyboard::Key;
        if !matches!(event.logical_key, Key::ArrowUp | Key::ArrowDown) {
            return false;
        }
        let Ok(field) = self.fields.single() else {
            return false;
        };
        let Ok(block) = self.blocks.get(field.words) else {
            return false;
        };
        let text = source.buffer();
        if text.is_empty()
            || field
                .drawn
                .as_ref()
                .is_none_or(|last| last.0 != text.revision())
        {
            return false;
        }
        let layout = block.buffer();
        let cursor = |index| Cursor::from_byte_index(layout, index, Affinity::Downstream);
        let selection = Selection::new(cursor(anchor(text)), cursor(text.cursor()));
        let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        let next = if event.logical_key == Key::ArrowUp {
            selection.previous_line(layout, shift)
        } else {
            selection.next_line(layout, shift)
        };
        source.place(next.focus().index(), Some(next.anchor().index()));
        true
    }
}

/// Register once for each kind of field on the screen.
pub fn install<R: Source>(app: &mut App) {
    app.add_systems(
        PostUpdate,
        paint::<R>
            .before(UiSystems::Prepare)
            .before(UiSystems::Content)
            .before(UiSystems::Layout)
            .before(UiSystems::Stack),
    )
    .add_systems(PostUpdate, position::<R>.after(UiSystems::PostLayout));
}

/// What a field says and in which colours.
#[derive(Clone, Copy)]
pub struct Said<'a> {
    /// What the field already holds. Its colour is right from the first
    /// frame, which a surface's fade takes it from.
    pub text: &'a str,
    /// The placeholder of an empty field.
    pub hint: &'a str,
    /// The colour of words.
    pub ink: Color,
    /// The colour of the placeholder.
    pub muted: Color,
}

impl<'a> Said<'a> {
    fn painted(self) -> (&'a str, Color) {
        if self.text.is_empty() {
            (self.hint, self.muted)
        } else {
            (self.text, self.ink)
        }
    }
}

/// Spawn a clipped viewport. The caller supplies its dimensions, chrome and
/// semantics. One line pans horizontally, wrapped paragraphs follow vertically.
pub fn view<R: Source>(
    commands: &mut Commands,
    font: TextFont,
    said: Said<'_>,
    wrap: bool,
    node: Node,
) -> Entity {
    let Said {
        hint, ink, muted, ..
    } = said;
    let (shown, colour) = said.painted();
    let height = match font.font_size {
        bevy::text::FontSize::Px(size) => size * 1.2,
        _ => 20.,
    };
    let selection = commands
        .spawn((
            TextSpan::default(),
            font.clone(),
            TextColor(ink),
            bevy::text::TextBackgroundColor(crate::hud::palette::SELECTION),
        ))
        .id();
    let tail = commands
        .spawn((TextSpan::default(), font.clone(), TextColor(ink)))
        .id();
    let words = commands
        .spawn((
            Text::new(shown),
            font,
            TextColor(colour),
            TextLayout::linebreak(if wrap {
                bevy::text::LineBreak::WordOrCharacter
            } else {
                bevy::text::LineBreak::NoWrap
            }),
            Node {
                width: if wrap { percent(100) } else { Val::Auto },
                align_self: AlignSelf::FlexStart,
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[selection, tail])
        .id();
    let bar = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: super::px_fixed(1.5),
                height: px(height),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            Field {
                owner: PhantomData::<R>,
                words,
                selection,
                tail,
                bar,
                hint: hint.into(),
                ink,
                muted,
                wrap,
                offset: Vec2::ZERO,
                drawn: None,
                since: 0.,
            },
            Node {
                overflow: Overflow::clip(),
                overflow_clip_margin: bevy::ui::OverflowClipMargin::content_box(),
                ..node
            },
            Pickable::default(),
            super::Role::Field,
        ))
        .add_children(&[words, bar])
        .observe(press::<R>)
        .observe(drag::<R>)
        .id()
}

fn paint<R: Source>(
    source: Res<R>,
    mut fields: Query<&mut Field<R>>,
    mut roots: Query<(&mut Text, &mut TextColor)>,
    mut spans: Query<&mut TextSpan>,
) {
    if source.frozen() {
        return;
    }
    for mut field in &mut fields {
        let text = source.buffer();
        let focused = source.focused();
        let now = (text.revision(), text.cursor(), text.selection(), focused);
        if field.drawn.as_ref() == Some(&now) {
            continue;
        }
        let Ok((mut root, mut colour)) = roots.get_mut(field.words) else {
            continue;
        };
        let Ok([mut selection, mut tail]) = spans.get_many_mut([field.selection, field.tail])
        else {
            continue;
        };
        // A collapsed caret changes absolutely no text or layout.
        let (head, marked, rest) = if text.is_empty() {
            (field.hint.as_str(), "", "")
        } else if focused && text.selection().is_some() {
            let parts = text.segments();
            (parts.head, parts.selected, parts.tail)
        } else {
            (text.text(), "", "")
        };
        let ink = if text.is_empty() {
            field.muted
        } else {
            field.ink
        };
        colour.set_if_neq(TextColor(ink));
        if root.0 != head {
            head.clone_into(&mut root.0);
        }
        if selection.0 != marked {
            marked.clone_into(&mut selection.0);
        }
        if tail.0 != rest {
            rest.clone_into(&mut tail.0);
        }
        field.drawn = Some(now);
        field.since = 0.;
    }
}

/// Position against Bevy's shaped text *in this frame*, in physical pixels.
/// Derive transforms from the viewport every time, never from last frame's
/// offset. This also follows an animating parent without relaying out a node.
#[allow(clippy::type_complexity, clippy::cast_possible_truncation)]
fn position<R: Source>(
    source: Res<R>,
    time: Option<Res<Time>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut fields: Query<(&mut Field<R>, &ComputedNode, &UiGlobalTransform)>,
    mut children: Query<(&ComputedNode, &mut UiGlobalTransform), Without<Field<R>>>,
    layouts: Query<&ComputedTextBlock>,
    mut bars: Query<&mut BackgroundColor>,
) {
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (mut field, viewport, origin) in &mut fields {
        let (Ok(layout), Ok([(words, mut at), (bar, mut caret)]), Ok(mut fill)) = (
            layouts.get(field.words),
            children.get_many_mut([field.words, field.bar]),
            bars.get_mut(field.bar),
        ) else {
            continue;
        };
        let layout = layout.buffer();
        if layout.is_empty() || viewport.size().min_element() <= 0. {
            continue;
        }
        // A closing dialog has already discarded its draft. Use the last
        // painted offsets so its caret travels with the outgoing surface.
        let Some((_, index, _, focused)) = field.drawn.as_ref() else {
            continue;
        };
        let cursor = Cursor::from_byte_index(layout, *index, Affinity::Downstream);
        let rect = cursor.geometry(layout, bar.size().x);
        let size = viewport.content_box().size();
        let point = Vec2::new(rect.x0 as f32, rect.y0 as f32);
        let limit = (size - bar.size()).max(Vec2::ZERO);
        // Trailing spaces can extend past the measured ink, as can the
        // last pixel of a caret on a fractionally scaled line.
        let content = words.size().max(point + bar.size());
        let offset = if *focused {
            field
                .offset
                .clamp((point - limit).max(Vec2::ZERO), point.max(Vec2::ZERO))
                .min((content - size).max(Vec2::ZERO))
        } else {
            Vec2::ZERO
        };
        // A new wrapped line must not move all preceding lines upwards.
        let inset = if field.wrap {
            0.
        } else {
            ((size.y - words.size().y) * 0.5).max(0.).round()
        };
        let top = viewport.content_box().min + Vec2::Y * inset - offset;
        at.set_if_neq(*origin * UiGlobalTransform::from_translation(top + words.size() * 0.5));
        caret.set_if_neq(
            *origin * UiGlobalTransform::from_translation(top + point + bar.size() * 0.5),
        );
        if source.frozen() {
            continue;
        }
        let lit = *focused && caret_lit(field.since, still);
        fill.set_if_neq(BackgroundColor(if lit { field.ink } else { Color::NONE }));
        let state = field.bypass_change_detection();
        state.offset = offset;
        state.since =
            (state.since + time.as_ref().map_or(0., |t| t.delta_secs())) % (2. * BLINK_SECS);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct Hit<'w, 's, R: Source> {
    fields: Query<'w, 's, &'static Field<R>>,
    words: Query<
        'w,
        's,
        (
            &'static ComputedTextBlock,
            &'static UiGlobalTransform,
            &'static ComputedNode,
        ),
    >,
    windows: Query<'w, 's, &'static Window, With<bevy::window::PrimaryWindow>>,
    source: ResMut<'w, R>,
}

/// Byte at a pointer in a laid out block, including wrapped lines and
/// variable-width glyphs. The point is relative to the start of the ink.
#[must_use]
pub fn byte_at(block: &ComputedTextBlock, point: Vec2) -> usize {
    Cursor::from_point(block.buffer(), point.x, point.y).index()
}

impl<R: Source> Hit<'_, '_, R> {
    fn place(&mut self, entity: Entity, position: Vec2, extend: bool, count: u8) {
        if self.source.frozen() {
            return;
        }
        let Ok(field) = self.fields.get(entity) else {
            return;
        };
        let Ok((block, at, node)) = self.words.get(field.words) else {
            return;
        };
        let Some(inverse) = at.try_inverse() else {
            return;
        };
        let scale = self.windows.single().map_or(1., Window::scale_factor);
        let p = inverse.transform_point2(position * scale) + node.size() * 0.5;
        let layout = block.buffer();
        let text = self.source.buffer();
        let (cursor, anchor) = match count {
            2 => {
                let word = Selection::word_from_point(layout, p.x, p.y);
                (word.focus().index(), Some(word.anchor().index()))
            }
            3.. => (text.text().len(), Some(0)),
            _ => {
                let cursor = byte_at(block, p);
                let anchor = extend.then(|| anchor(text));
                (cursor, anchor)
            }
        };
        self.source.place(cursor, anchor);
    }
}

fn press<R: Source>(
    mut event: On<PointerPress>,
    mut hit: Hit<R>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
) {
    if event.button == PointerButton::Primary {
        event.propagate(false);
        let extend = keys.is_some_and(|k| k.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]));
        hit.place(event.entity, event.pointer.position, extend, event.count);
    }
}

fn drag<R: Source>(mut event: On<PointerDrag>, mut hit: Hit<R>) {
    if event.button == PointerButton::Primary {
        event.propagate(false);
        hit.place(event.entity, event.pointer.position, true, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORDS: Said<'static> = Said {
        text: "",
        hint: "Text",
        ink: Color::WHITE,
        muted: Color::BLACK,
    };

    #[derive(Resource)]
    struct Draft(TextBuffer);
    impl Source for Draft {
        fn buffer(&self) -> &TextBuffer {
            &self.0
        }
        fn focused(&self) -> bool {
            true
        }
        fn place(&mut self, cursor: usize, anchor: Option<usize>) {
            self.0.place(cursor, anchor);
        }
    }

    #[test]
    fn shaped_cursor_selection_and_scrolling_reuse_the_same_nodes() {
        for wrap in [true, false] {
            let (mut app, fonts) = crate::face::tests::layout_app();
            let draft = "Grün und Blau. ".repeat(9);
            app.insert_resource(Draft(TextBuffer::new(&draft)));
            install::<Draft>(&mut app);
            let id = view::<Draft>(
                &mut app.world_mut().commands(),
                crate::hud::tf(&fonts, 14.),
                WORDS,
                wrap,
                Node {
                    width: px(145),
                    height: px(60),
                    ..default()
                },
            );
            app.world_mut().flush();
            app.update();
            app.update();
            let field = app.world().get::<Field<Draft>>(id).unwrap();
            let (words, selection, tail, bar) =
                (field.words, field.selection, field.tail, field.bar);
            assert!(if wrap {
                field.offset.y > 0.
            } else {
                field.offset.x > 0.
            });
            let read = |app: &App, e| app.world().get::<UiGlobalTransform>(e).unwrap().translation;
            let centre = read(&app, id);
            let cursor = read(&app, bar);
            assert!((cursor - centre).abs().cmple(Vec2::new(73., 31.)).all());
            app.world_mut().resource_mut::<Draft>().place(0, None);
            app.update();
            let start = read(&app, bar);
            assert!(if wrap {
                start.y < cursor.y
            } else {
                start.x < cursor.x
            });
            assert_eq!(app.world().get::<Text>(words).unwrap().0, draft);
            app.world_mut()
                .resource_mut::<Draft>()
                .place(0, Some("Grün".len()));
            app.update();
            assert_eq!(app.world().get::<TextSpan>(selection).unwrap().0, "Grün");
            assert_eq!(
                app.world().get::<TextSpan>(tail).unwrap().0,
                &draft["Grün".len()..]
            );
            assert_eq!(start, read(&app, bar));
        }
    }

    #[test]
    fn pointer_uses_the_shaped_word_and_drags_across_unicode() {
        use crate::test_pointer::{Drag, Press, aim};
        use bevy::picking::{
            backend::HitData,
            pointer::{Location, PointerId},
        };
        let (mut app, fonts) = crate::face::tests::layout_app();
        app.insert_resource(Draft(TextBuffer::new("Grün und Blau")));
        install::<Draft>(&mut app);
        let field = view::<Draft>(
            &mut app.world_mut().commands(),
            crate::hud::tf(&fonts, 14.),
            WORDS,
            false,
            Node {
                width: px(360),
                height: px(44),
                ..default()
            },
        );
        app.world_mut().flush();
        app.update();
        app.update();
        let bar = app.world().get::<Field<Draft>>(field).unwrap().bar;
        let cursor = |app: &App| {
            app.world()
                .get::<UiGlobalTransform>(bar)
                .unwrap()
                .translation
        };
        let end = cursor(&app);
        app.world_mut().resource_mut::<Draft>().place(0, None);
        app.update();
        let start = cursor(&app);
        let at = |position| Location {
            target: bevy::camera::NormalizedRenderTarget::TextureView(
                bevy::camera::ManualTextureViewHandle(1),
            ),
            position,
        };
        let press = |count| Press {
            button: PointerButton::Primary,
            hit: HitData::new(field, 0., None, None),
            count,
        };
        app.world_mut()
            .trigger(aim(PointerId::Mouse, at(start), press(2), field));
        assert_eq!(
            app.world().resource::<Draft>().0.segments().selected.trim(),
            "Grün"
        );
        app.world_mut()
            .trigger(aim(PointerId::Mouse, at(start), press(1), field));
        app.world_mut().trigger(aim(
            PointerId::Mouse,
            at(end),
            Drag {
                button: PointerButton::Primary,
                distance: end - start,
                delta: end - start,
            },
            field,
        ));
        assert_eq!(
            app.world().resource::<Draft>().0.segments().selected,
            "Grün und Blau"
        );
    }
}
