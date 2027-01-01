//! Retained text fields for the game log, its assistant and the forms of the
//! administration. The owner keeps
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
    /// What stands in the `at`th field of a surface that has several. None
    /// where it has no such field any longer.
    fn nth(&self, _at: usize) -> Option<&TextBuffer> {
        Some(self.buffer())
    }
    /// Whether the `at`th field has the caret.
    fn focused_nth(&self, _at: usize) -> bool {
        self.focused()
    }
    /// [`Self::place`] in the `at`th field.
    fn place_nth(&mut self, _at: usize, cursor: usize, anchor: Option<usize>) {
        self.place(cursor, anchor);
    }
}

/// What a veiled field shows for each character.
const VEIL: &str = "•";

#[derive(Component)]
struct Field<R> {
    owner: PhantomData<R>,
    /// Which of the surface's fields it is.
    at: usize,
    /// Its words never reach a text node.
    veiled: bool,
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

impl<R> Field<R> {
    /// Where the byte `index` of `text` stands in what is painted.
    fn painted(&self, text: &str, index: usize) -> usize {
        if self.veiled {
            text[..index].chars().count() * VEIL.len()
        } else {
            index
        }
    }

    /// The byte of `text` that is painted at `index`.
    fn meant(&self, text: &str, index: usize) -> usize {
        if self.veiled {
            text.char_indices()
                .nth(index / VEIL.len())
                .map_or(text.len(), |(at, _)| at)
        } else {
            index
        }
    }

    fn words<'a>(&self, text: &'a str) -> std::borrow::Cow<'a, str> {
        if self.veiled {
            VEIL.repeat(text.chars().count()).into()
        } else {
            text.into()
        }
    }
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
        self.navigate_nth(source, 0, event, keys)
    }

    /// [`Self::navigate`] in the `at`th field of a surface that has several.
    pub fn navigate_nth(
        &self,
        source: &mut R,
        at: usize,
        event: &bevy::input::keyboard::KeyboardInput,
        keys: &ButtonInput<KeyCode>,
    ) -> bool {
        use bevy::input::keyboard::Key;
        if !matches!(event.logical_key, Key::ArrowUp | Key::ArrowDown) {
            return false;
        }
        let Some(field) = self.fields.iter().find(|field| field.at == at) else {
            return false;
        };
        let Ok(block) = self.blocks.get(field.words) else {
            return false;
        };
        let Some(text) = source.nth(at) else {
            return false;
        };
        if text.is_empty()
            || field.veiled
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
        source.place_nth(at, next.focus().index(), Some(next.anchor().index()));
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
    view_nth::<R>(commands, font, said, Shape { wrap, ..default() }, node)
}

/// How a field among several is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shape {
    /// Which of its surface's fields it is ([`Source::nth`]).
    pub at: usize,
    /// It wraps, and may have several lines.
    pub wrap: bool,
    /// Nobody reads it over a shoulder: a dot stands for each character.
    pub veiled: bool,
}

/// [`view`] for one field of several. The words of a veiled one are not
/// given to it in `said`.
pub fn view_nth<R: Source>(
    commands: &mut Commands,
    font: TextFont,
    said: Said<'_>,
    shape: Shape,
    node: Node,
) -> Entity {
    let Shape { at, wrap, veiled } = shape;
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
                at,
                veiled,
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
        let Some(text) = source.nth(field.at) else {
            continue;
        };
        let focused = source.focused_nth(field.at);
        let now = (text.revision(), text.cursor(), text.selection(), focused);
        let caret = field.painted(text.text(), now.1);
        if field
            .drawn
            .as_ref()
            .is_some_and(|(revision, at, marked, had)| {
                (*revision, *at, marked, *had) == (now.0, caret, &now.2, focused)
            })
        {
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
            (field.hint.as_str().into(), "".into(), "".into())
        } else if focused && text.selection().is_some() {
            let parts = text.segments();
            (
                field.words(parts.head),
                field.words(parts.selected),
                field.words(parts.tail),
            )
        } else {
            (field.words(text.text()), "".into(), "".into())
        };
        let ink = if text.is_empty() {
            field.muted
        } else {
            field.ink
        };
        colour.set_if_neq(TextColor(ink));
        if root.0 != head {
            root.0 = head.into_owned();
        }
        if selection.0 != marked {
            selection.0 = marked.into_owned();
        }
        if tail.0 != rest {
            tail.0 = rest.into_owned();
        }
        field.drawn = Some((now.0, caret, now.2, focused));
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
        let at = field.at;
        let Some(text) = self.source.nth(at) else {
            return;
        };
        let (cursor, anchor) = match count {
            2 if field.veiled => (text.text().len(), Some(0)),
            2 => {
                let word = Selection::word_from_point(layout, p.x, p.y);
                (word.focus().index(), Some(word.anchor().index()))
            }
            3.. => (text.text().len(), Some(0)),
            _ => {
                let cursor = field.meant(text.text(), byte_at(block, p));
                let anchor = extend.then(|| anchor(text));
                (cursor, anchor)
            }
        };
        self.source.place_nth(at, cursor, anchor);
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
