pub use super::testing::layout_app;
use super::*;
use baylee_core::mana::ManaCost;
use baylee_core::types::{SubtypeSet, TypeSet};

fn above_card(world: &World, entity: Entity) -> Vec3 {
    let at = world.get::<Transform>(entity).expect("a place").translation;
    assert!(
        at.z > crate::table::CARD_THICKNESS,
        "text is hidden under the card's surface"
    );
    at
}

/// The shipped Regular cut, read the way the client reads it.
fn regular() -> Font {
    let path = format!(
        "{}/../baylee-client/assets/fonts/AlegreyaSans-Regular.ttf",
        env!("CARGO_MANIFEST_DIR")
    );
    Font::from_bytes(std::fs::read(path).expect("the bundled Regular"))
}

/// A handle for each face, all different, so a test can tell which one a
/// line is set in.
fn test_fonts() -> UiFonts {
    use bevy::asset::uuid_handle;
    UiFonts {
        text: uuid_handle!("b259f0c1-0000-4000-8000-000000000001"),
        medium: uuid_handle!("b259f0c1-0000-4000-8000-000000000002"),
        bold: uuid_handle!("b259f0c1-0000-4000-8000-000000000003"),
        italic: uuid_handle!("b259f0c1-0000-4000-8000-000000000004"),
        medium_italic: uuid_handle!("b259f0c1-0000-4000-8000-000000000005"),
        serif: uuid_handle!("b259f0c1-0000-4000-8000-000000000006"),
        serif_italic: uuid_handle!("b259f0c1-0000-4000-8000-000000000007"),
        icons: uuid_handle!("b259f0c1-0000-4000-8000-000000000008"),
        signs: uuid_handle!("b259f0c1-0000-4000-8000-00000000000a"),
        mana: uuid_handle!("b259f0c1-0000-4000-8000-000000000009"),
    }
}

/// A creature face with this name and type line, costing {1}{G}.
fn creature(name: &str, type_line: &str) -> CardFace {
    CardFace {
        name: name.to_owned(),
        cost: vec![ManaSymbol::Generic(1), ManaSymbol::Green],
        type_line: type_line.to_owned(),
        body: Vec::new(),
        stats: Some(Stats::PowerToughness {
            power: 2,
            toughness: 2,
            damage: 0,
        }),
        colors: ColorSet::EMPTY,
        types: TypeSet::CREATURE,
        subtypes: SubtypeSet::EMPTY,
        text_pending: false,
        credit: None,
    }
}

#[test]
fn original_portraits_get_more_room_only_when_rules_keep_their_readable_size() {
    let font = regular();
    let widths = Widths::of(Some(&font));
    let mut face = creature("Hearthstone — Common", "Artifact");
    face.cost.clear();
    face.stats = None;
    face.types = TypeSet::ARTIFACT;
    face.body = vec![TextBlock::Rules(
        "Whenever a creature you control enters, you gain 1 life.".into(),
    )];
    let ordinary = UiFace::lay(&face, Lang::En, 400.0, Detail::Full, &widths, 0);
    let before = ordinary.regions.band;
    let size = ordinary.body;
    let illustrated = ordinary.illustrated(&face, Lang::En, &widths);
    assert_eq!(illustrated.layout, Layout::Table);
    assert!(illustrated.regions.band[3] - illustrated.regions.band[1] > before[3] - before[1]);
    assert_eq!(illustrated.body, size);
    assert!(!illustrated.overflows());
    face.body = vec![TextBlock::Rules(
        "Whenever a creature you control enters, you gain 1 life. ".repeat(40),
    )];
    let ordinary = UiFace::lay(&face, Lang::En, 400.0, Detail::Full, &widths, 0);
    let before = ordinary.regions;
    let size = ordinary.body;
    let illustrated = ordinary.illustrated(&face, Lang::En, &widths);
    assert_eq!(
        illustrated.regions, before,
        "long rules never lose room to decoration"
    );
    assert_eq!(illustrated.body, size);
}

/// The widths are the shipped font's own advances, summed: read off the
/// file's `hmtx` for these strings, "Llanowar Elves" is 5.739 em, the
/// German "Llanowarelfen" 5.579, and the ellipsis a cut line ends on
/// 0.581. A character the font lacks is a full em; before the font, the
/// average answers.
#[test]
fn the_widths_are_the_shipped_font_s_own() {
    let font = regular();
    let widths = Widths::of(Some(&font));
    assert!(widths.measured());
    for (text, em) in [
        ("Llanowar Elves", 5.739),
        ("Llanowarelfen", 5.579),
        ("…", 0.581),
        ("\u{6f22}", 1.0),
    ] {
        let got = widths.width(text);
        assert!((got - em).abs() < 1e-3, "{text:?} measures {got}, not {em}");
    }
    let average = Widths::of(None);
    assert!(!average.measured());
    assert!(
        (average.width("Llanowar Elves") - textface::average_width("Llanowar Elves")).abs() < 1e-6
    );
}

/// The average is a stand-in, and on a real name it answers the
/// one-line-or-two question differently from the font — which is why a
/// face fitted by it is fitted again when the font arrives.
#[test]
fn the_average_and_the_font_can_disagree_about_a_name_s_lines() {
    use textface::fit_name;
    let font = regular();
    let widths = Widths::of(Some(&font));
    let name = "Abandoned Campground";
    let guessed = fit_name(name, textface::average_width);
    let measured = fit_name(name, |s| widths.width(s));
    assert_eq!(guessed.lines.len(), 1);
    assert_eq!(measured.lines.len(), 2, "{measured:?}");
}

/// The root of a text face's first sentence: the empty `Text2d` whose spans
/// say "Draw".
fn sentence_root(world: &World, texts: &[Entity]) -> Entity {
    texts
        .iter()
        .copied()
        .find(|&e| {
            let entity = world.entity(e);
            entity.get::<Text2d>().is_some_and(|t| t.0.is_empty())
                && entity.get::<Children>().is_some_and(|spans| {
                    spans.iter().any(|span| {
                        world
                            .entity(span)
                            .get::<TextSpan>()
                            .is_some_and(|t| t.0.contains("Draw"))
                    })
                })
        })
        .expect("the sentence's root")
}

/// What a face's text says: its `Text2d`, or for a line of spans (the cost's
/// glyphs) the spans' words.
fn words_of(world: &World, text: Entity) -> String {
    let entity = world.entity(text);
    let mut words = entity.get::<Text2d>().expect("a Text2d").0.clone();
    if words.is_empty()
        && let Some(spans) = entity.get::<Children>()
    {
        for span in spans.iter() {
            if let Some(span) = world.entity(span).get::<TextSpan>() {
                words.push_str(&span.0);
            }
        }
    }
    words
}

/// The Mana font's glyph for a one-glyph symbol, as text.
fn glyph_of(symbol: ManaSymbol) -> String {
    match baylee_client_core::manapip::pip(symbol) {
        baylee_client_core::manapip::Pip::Solid { glyph, .. } => glyph.to_string(),
        other => panic!("{other:?}"),
    }
}

/// The table's face writes the first sentence of its rules in its text
/// box (WP6): at most two lines, the second cut at a word, its symbols
/// in the Mana font, standing where the text box begins and ending
/// inside it.
#[test]
fn the_table_face_writes_its_first_sentence_in_its_text_box() {
    use bevy::ecs::world::CommandQueue;
    use bevy::sprite::Anchor;

    let font = regular();
    let widths = Widths::of(Some(&font));
    let mut face = creature("Llanowar Elves", "Creature — Elf Druid");
    face.body = vec![
        TextBlock::Rules(
            "{T}: Draw a card for each Elf you control, then discard two cards at random \
                 from your hand. Then untap it."
                .to_owned(),
        ),
        TextBlock::Reminder("Not this.".to_owned()),
    ];
    let fit = WorldFit::of(&face, &widths);
    assert_eq!(
        fit.sentence.len(),
        textface::SENTENCE_LINES,
        "{:?}",
        fit.sentence
    );
    assert!(
        fit.sentence[0].starts_with("{T}: Draw"),
        "{:?}",
        fit.sentence
    );
    let last = fit.sentence.last().expect("a line");
    assert!(last.ends_with(textface::ELLIPSIS), "cut at a word: {last}");
    assert!(
        !fit.sentence.concat().contains("untap"),
        "past the first sentence"
    );
    for line in &fit.sentence {
        assert!(
            widths.marked(line) * textface::SENTENCE_EM <= textface::line_width() + 1e-6,
            "{line} runs past the box"
        );
    }

    let mut world = World::new();
    let card = world.spawn_empty().id();
    let mut queue = CommandQueue::default();
    let mut commands = Commands::new(&mut queue, &world);
    let word = textface::face_word(
        ColorSet::from_slice(&[MagicColor::Green]),
        TypeSet::CREATURE,
        SubtypeSet::EMPTY,
        textface::Depths::table(fit.lines()),
    );
    let plate = Plate::Fight {
        power: 2,
        toughness: 2,
        damage: 0,
    };
    let texts = spawn_world(
        &mut commands,
        (card, 0.1),
        &face,
        &fit,
        word,
        plate,
        &test_fonts(),
    );
    queue.apply(&mut world);
    let root = sentence_root(&world, &texts);
    let spans: Vec<String> = world
        .entity(root)
        .get::<Children>()
        .expect("its spans")
        .iter()
        .map(|e| world.entity(e).get::<TextSpan>().expect("a span").0.clone())
        .collect();
    assert!(spans.concat().contains("Draw a card"), "{spans:?}");
    let tap = baylee_client_core::manapip::symbol("T").expect("the tap symbol");
    let baylee_client_core::manapip::Pip::Solid { glyph, .. } = tap else {
        panic!("{tap:?}")
    };
    assert_eq!(spans[0], glyph.to_string(), "the symbol in the Mana font");
    let at = world
        .entity(root)
        .get::<Transform>()
        .expect("a place")
        .translation;
    let y = (baylee_client_core::layout::CARD_HEIGHT * 0.5 - at.y) / crate::table::DOWN_THE_CARD;
    let regions = Regions::table(fit.lines());
    assert_eq!(
        *world.entity(root).get::<Anchor>().expect("an anchor"),
        Anchor::TOP_LEFT
    );
    assert!(
        (y - regions.text_box[1] - BAR_PAD).abs() < 1e-4,
        "the sentence stands at {y}, the text box at {:?}",
        regions.text_box
    );
    #[allow(clippy::cast_precision_loss)]
    let deep = fit.sentence.len() as f32 * LINE_BOX * textface::SENTENCE_EM;
    assert!(y + deep <= regions.text_box[3], "it runs out of its box");
}

/// Each line of the table's face stands inside its part of the card:
/// the name in the name bar, the cost on the art box's first line, the
/// type line in the type bar, the colour's symbol on its disc. A long
/// name takes two lines and the name bar its two-line height.
#[test]
fn the_table_face_stands_in_its_bars() {
    use bevy::ecs::world::CommandQueue;
    use bevy::sprite::Anchor;

    let font = regular();
    let widths = Widths::of(Some(&font));
    // The word is the material's: a green card's art box is light enough
    // for the dark ink under its cost, a black one's only for the light.
    for (name, lines, color, cost_ink) in [
        ("Llanowar Elves", 1, MagicColor::Green, textface::INK),
        (
            "Okina, Temple to the Grandfathers",
            2,
            MagicColor::Black,
            textface::LIGHT_INK,
        ),
    ] {
        let mut world = World::new();
        let card = world.spawn_empty().id();
        let face = creature(name, "Legendary Creature — Elf Druid Warrior");
        let mut queue = CommandQueue::default();
        let mut commands = Commands::new(&mut queue, &world);
        let fit = WorldFit::of(&face, &widths);
        let word = textface::face_word(
            ColorSet::from_slice(&[color]),
            TypeSet::CREATURE,
            SubtypeSet::EMPTY,
            textface::Depths::table(fit.lines()),
        );
        let texts = spawn_world(
            &mut commands,
            (card, 0.1),
            &face,
            &fit,
            word,
            // What the ledge shows for this 2/2.
            Plate::Fight {
                power: 2,
                toughness: 2,
                damage: 0,
            },
            &test_fonts(),
        );
        queue.apply(&mut world);
        assert_eq!(fit.lines(), lines, "{name}");
        let regions = Regions::table(lines);

        // Each text's box on the card, in card widths with y down.
        let boxes: Vec<(String, [f32; 4])> = texts
            .iter()
            .map(|&text| {
                let entity = world.entity(text);
                let words = words_of(&world, text);
                let em = match entity.get::<TextFont>().expect("a font").font_size {
                    bevy::text::FontSize::Px(px) => px / PX_PER_UNIT,
                    other => panic!("{other:?}"),
                };
                let at = above_card(&world, text);
                let anchor = entity.get::<Anchor>().expect("an anchor").as_vec();
                let rows: Vec<&str> = words.split('\n').collect();
                let w = rows.iter().map(|r| widths.width(r)).fold(0.0, f32::max) * em;
                #[allow(clippy::cast_precision_loss)]
                let h = rows.len() as f32 * LINE_BOX * em;
                // Back from the card's space to card widths from its
                // top-left, then from the anchor to the box's corner.
                let x = at.x / baylee_client_core::layout::CARD_WIDTH + 0.5;
                let y = (baylee_client_core::layout::CARD_HEIGHT * 0.5 - at.y)
                    / crate::table::DOWN_THE_CARD;
                let x0 = x - (anchor.x + 0.5) * w;
                let y0 = y - (0.5 - anchor.y) * h;
                (words, [x0, y0, x0 + w, y0 + h])
            })
            .collect();

        let within = |label: &str, part: [f32; 4]| {
            let (words, b) = boxes
                .iter()
                .find(|(words, _)| words.contains(label))
                .unwrap_or_else(|| panic!("{name}: no text holding {label:?}"));
            assert!(
                b[0] >= part[0] - 1e-4
                    && b[1] >= part[1] - 1e-4
                    && b[2] <= part[2] + 1e-4
                    && b[3] <= part[3] + 1e-4,
                "{name}: {words:?} at {b:?} leaves {part:?}"
            );
        };
        within(name.split(' ').next().expect("a word"), regions.name_bar);
        // The cost in the Mana font's glyphs (owner, beta.6), not letters.
        within(&glyph_of(ManaSymbol::Generic(1)), regions.band);
        // Whatever the type line was fitted to — here its subtypes alone.
        within(&fit.kind.lines[0], regions.type_bar);
        // The colour's symbol on its disc, in the art box (WP6).
        let Some(baylee_client_core::manapip::Pip::Solid { glyph, .. }) =
            Some(baylee_client_core::manapip::of_color(color))
        else {
            unreachable!("a colour is one glyph")
        };
        within(&glyph.to_string(), regions.band);
        // The plate says the body, so the face does not; and there are
        // no rules to give a sentence.
        assert_eq!(boxes.len(), 4, "{name}: {boxes:?}");

        // Dark on the light bars; the cost in the ink its art box lets it.
        for &text in &texts {
            let entity = world.entity(text);
            let words = &entity.get::<Text2d>().expect("a Text2d").0;
            let ink = entity.get::<TextColor>().expect("an ink").0;
            // The cost is the one line whose words are all in its spans.
            let want = if words.is_empty() && entity.get::<Children>().is_some() {
                Color::srgb_from_array(cost_ink)
            } else {
                FACE_INKS.0
            };
            assert_eq!(ink, want, "{name}: {words:?}");
        }
    }
}

/// A face laid out for the overlay and spawned into a world, with its
/// nodes by what they hold.
fn overlay_face(face: &CardFace, width: f32, detail: Detail) -> (World, UiFace, Entity) {
    use bevy::ecs::world::CommandQueue;
    let font = regular();
    let widths = Widths::of(Some(&font));
    let laid = UiFace::lay(face, Lang::En, width, detail, &widths, 0);
    let mut world = World::new();
    let card = world.spawn(Node::default()).id();
    let mut queue = CommandQueue::default();
    let mut commands = Commands::new(&mut queue, &world);
    spawn_ui(&mut commands, card, Lang::En, face, &laid, &test_fonts());
    queue.apply(&mut world);
    (world, laid, card)
}

/// Every node under `root`, depth first.
fn nodes_under(world: &World, root: Entity) -> Vec<Entity> {
    let mut all = Vec::new();
    let mut open = vec![root];
    while let Some(entity) = open.pop() {
        if let Some(children) = world.entity(entity).get::<Children>() {
            for &child in children {
                all.push(child);
                open.push(child);
            }
        }
    }
    all
}

/// Where a node's top-left stands, in card widths.
fn corner_of(node: &Node, width: f32) -> Vec2 {
    let px = |v: Val| match v {
        Val::Px(px) => px / width,
        other => panic!("{other:?}"),
    };
    Vec2::new(px(node.left), px(node.top))
}

/// The overlay's face stands where `textface` put it (#259): the name in
/// the name bar with the cost at its right end, the type line in the type
/// bar, the rules text in the text box with its scrollbar hidden, and
/// no node the pointer could take from the card around it.
#[test]
fn the_overlay_face_stands_in_its_bars() {
    let mut face = creature("Llanowar Elves", "Creature — Elf Druid");
    face.body = vec![TextBlock::Rules("{T}: Add {G}.".to_owned())];
    let width = 308.0;
    let (world, laid, card) = overlay_face(&face, width, Detail::Full);
    let inside =
        |at: Vec2, [x0, y0, x1, y1]: [f32; 4]| at.x >= x0 && at.x <= x1 && at.y >= y0 && at.y <= y1;
    let nodes = nodes_under(&world, card);
    let text_of = |words: &str| {
        nodes
            .iter()
            .copied()
            .find(|&e| world.entity(e).get::<Text>().is_some_and(|t| t.0 == words))
            .unwrap_or_else(|| panic!("no {words:?}"))
    };
    let node = |e: Entity| world.entity(e).get::<Node>().expect("a node");

    let name = corner_of(node(text_of("Llanowar Elves")), width);
    assert!(inside(name, laid.regions.name_bar), "{name}");
    let kind = corner_of(node(text_of(&laid.kind.lines[0])), width);
    assert!(inside(kind, laid.regions.type_bar), "{kind}");

    let text_box = nodes
        .iter()
        .copied()
        .find(|&e| world.entity(e).contains::<FaceTextBox>())
        .expect("a full face has a text box");
    let at = corner_of(node(text_box), width);
    assert!((at.y - laid.regions.text_box[1]).abs() < 1e-5, "{at}");
    assert!(matches!(node(text_box).overflow, o if o == Overflow::scroll_y()));

    let track = nodes
        .iter()
        .copied()
        .find(|&e| world.entity(e).contains::<FaceScrollbar>())
        .expect("a text box has its scrollbar");
    assert_eq!(
        node(track).display,
        Display::None,
        "until the text runs over"
    );

    // The cost at the name bar's right end, measured from the right.
    let pips = nodes
        .iter()
        .copied()
        .find(|&e| {
            matches!(node(e).right, Val::Px(_)) && node(e).flex_direction == FlexDirection::Row
        })
        .expect("the cost's row");
    let Val::Px(right) = node(pips).right else {
        unreachable!()
    };
    let edge = 1.0 - right / width;
    assert!(
        (edge - (laid.regions.name_bar[2] - TEXT_INSET)).abs() < 1e-5,
        "{edge}"
    );

    for e in nodes {
        assert!(
            world.entity(e).contains::<Pickable>(),
            "{:?} can take the pointer from the card",
            world.entity(e).get::<Name>()
        );
    }
}

/// A preview wears its band (the subtype words over the keyword chips,
/// read off its own keyword line), the set and rarity beside its type
/// line and its credit at the foot (WP6); and long rules show their
/// scrollbar and their `▾` from the frame they are spawned on.
#[test]
fn a_preview_wears_its_band_its_credit_and_its_scrollbar() {
    let mut face = creature("Tidecaller Adept", "Creature — Merfolk Wizard Ally");
    face.subtypes = SubtypeSet::from_slice(&[
        baylee_core::generated::subtypes::creature::MERFOLK,
        baylee_core::generated::subtypes::creature::WIZARD,
        baylee_core::generated::subtypes::creature::ALLY,
    ]);
    face.body = vec![
        TextBlock::Rules("Flying, vigilance".to_owned()),
        TextBlock::Rules("{T}: Draw a card for each Ally you control.".to_owned()),
    ];
    face.credit = Some(baylee_client_core::card_face::Credit {
        set: "zen".to_owned(),
        set_name: "Zendikar".to_owned(),
        rarity: "common".to_owned(),
        artist: "Ryan Pancoast".to_owned(),
    });
    let (world, laid, card) = overlay_face(&face, 308.0, Detail::Full);
    assert!(
        laid.vacant_band().is_none(),
        "pictures cannot cover subtype or keyword information"
    );
    let nodes = nodes_under(&world, card);
    let texts: Vec<&str> = nodes
        .iter()
        .filter_map(|&e| world.entity(e).get::<Text>().map(|t| t.0.as_str()))
        .collect();
    for want in [
        "MERFOLK · WIZARD · ALLY",
        "Flying",
        "vigilance",
        "ZEN · C",
        "Zendikar · Ryan Pancoast",
    ] {
        assert!(texts.contains(&want), "no {want:?} in {texts:?}");
    }
    assert_eq!(laid.layout, Layout::Preview);
    let shown = |marker: fn(&World, Entity) -> bool| {
        nodes
            .iter()
            .find(|&&e| marker(&world, e))
            .map(|&e| world.get::<Node>(e).expect("a node").display)
    };
    let track = |w: &World, e: Entity| w.entity(e).contains::<FaceScrollbar>();
    let more = |w: &World, e: Entity| w.entity(e).contains::<FaceMore>();
    assert_eq!(shown(track), Some(Display::None), "short rules fit");
    assert_eq!(shown(more), Some(Display::None));

    face.body = vec![TextBlock::Rules("Draw a card. ".repeat(120))];
    let (world, laid, card) = overlay_face(&face, 308.0, Detail::Full);
    assert!(laid.overflows());
    let nodes = nodes_under(&world, card);
    for (what, found) in [
        (
            "scrollbar",
            nodes
                .iter()
                .find(|&&e| world.entity(e).contains::<FaceScrollbar>()),
        ),
        (
            "caret",
            nodes
                .iter()
                .find(|&&e| world.entity(e).contains::<FaceMore>()),
        ),
    ] {
        let node = world.get::<Node>(*found.expect(what)).expect("a node");
        assert_eq!(node.display, Display::Flex, "the {what} waits for a layout");
    }
}

/// A compact face is a small card: its keyword strip and one line of
/// rules, the first sentence, cut at a word where it runs past the
/// line; never the whole text.
#[test]
fn a_small_card_reads_one_line() {
    let mut face = creature("Tidecaller Adept", "Creature — Merfolk Wizard Ally");
    face.body = vec![
        TextBlock::Rules("Flying".to_owned()),
        TextBlock::Rules(
            "{T}: Draw a card for each Ally you control, then discard a card for each \
                 creature an opponent controls. Then do it again."
                .to_owned(),
        ),
    ];
    let font = regular();
    let widths = Widths::of(Some(&font));
    let laid = UiFace::lay(&face, Lang::En, 92.0, Detail::Compact, &widths, 0);
    assert_eq!(laid.layout, Layout::Small);
    assert_eq!(laid.chips, ["Flying"]);
    // The first rules block is the keyword line, and that is the line.
    assert_eq!(laid.line.as_deref(), Some("Flying"));
    face.body.remove(0);
    let laid = UiFace::lay(&face, Lang::En, 92.0, Detail::Compact, &widths, 0);
    let line = laid.line.expect("a line");
    assert!(line.starts_with("{T}: Draw"), "{line}");
    assert!(line.ends_with(textface::ELLIPSIS), "{line}");
    assert!(!line.contains("again"), "{line}");
}

/// A compact face writes no rules text and has no box to scroll, and a
/// card whose corner shows no plate says its numbers itself.
#[test]
fn a_compact_overlay_face_has_no_text_box() {
    let face = creature("Llanowar Elves", "Creature — Elf Druid");
    let (world, laid, card) = overlay_face(&face, 92.0, Detail::Compact);
    let nodes = nodes_under(&world, card);
    assert!(laid.body.is_none());
    assert!(
        !nodes
            .iter()
            .any(|&e| world.entity(e).contains::<FaceTextBox>())
    );
    assert!(
        nodes
            .iter()
            .any(|&e| world.entity(e).get::<Text>().is_some_and(|t| t.0 == "2/2")),
        "no plate in hand, so the face says 2/2"
    );

    // A card whose corner plates the same body is not told it twice.
    let font = regular();
    let plate = Plate::Fight {
        power: 2,
        toughness: 2,
        damage: 0,
    };
    let laid = UiFace::lay(
        &face,
        Lang::En,
        92.0,
        Detail::Compact,
        &Widths::of(Some(&font)),
        plate.packed(),
    );
    assert_eq!(laid.stats, None);
}

/// The word the overlay's material is keyed by carries the depths the
/// fit chose: a name that takes two lines is a deeper name bar, drawn
/// under the lines that need it. And the rules text steps down to fit.
#[test]
fn the_overlay_s_word_is_its_own_fit() {
    use textface::{Depths, FACE_NAME_SHIFT};
    let font = regular();
    let widths = Widths::of(Some(&font));
    let lay =
        |face: &CardFace, width: f32| UiFace::lay(face, Lang::En, width, Detail::Full, &widths, 0);
    let short = lay(&creature("Elves", "Creature — Elf"), 92.0);
    let long = lay(
        &creature("Okina, Temple to the Grandfathers", "Legendary Land"),
        92.0,
    );
    assert_eq!(short.name.lines.len(), 1);
    assert_eq!(long.name.lines.len(), 2);
    let depth = |laid: &UiFace| laid.word >> FACE_NAME_SHIFT & 0xff;
    assert!(depth(&long) > depth(&short));
    assert_eq!(
        depth(&long),
        u32::from(Depths::of(long.sizes.name_bar(2), 0.0).name)
    );

    // As the rules grow, they step down inside the preview's layout,
    // then take the long one, then scroll there.
    let wordy = |n: usize| {
        let mut face = creature("Elves", "Creature — Elf");
        face.body = vec![TextBlock::Rules("Flying. ".repeat(n))];
        lay(&face, 308.0)
    };
    let stepped = (10..80).map(wordy).find(|laid| {
        let px = laid.body.expect("a full face") * 308.0;
        laid.layout == Layout::Preview && px < 19.0
    });
    let px = stepped
        .expect("a text that steps down")
        .body
        .expect("a body")
        * 308.0;
    assert!((textface::LONG_PX..19.0).contains(&px), "{px}");
    assert!(
        (10..80)
            .map(wordy)
            .any(|laid| laid.layout == Layout::Long && !laid.overflows()),
        "no text took the long layout and fitted there"
    );
    let plain = lay(&creature("Elves", "Creature — Elf"), 308.0);
    let own = plain.body.expect("a full face") * 308.0;
    assert!((own - 19.096).abs() < 1e-3, "{own}");
    assert_eq!(plain.layout, Layout::Preview);
    assert_eq!(textface::layout_of(plain.word), Layout::Preview);

    // Rules that would go under 16 px at the full band take the long
    // layout, and the word says so.
    let mut long_rules = creature("Elves", "Creature — Elf");
    long_rules.body = vec![TextBlock::Rules("Flying. ".repeat(120))];
    let long = lay(&long_rules, 308.0);
    assert_eq!(long.layout, Layout::Long);
    assert_eq!(textface::layout_of(long.word), Layout::Long);
    assert!(long.overflows(), "nine hundred and sixty characters scroll");
    // And a compact face is a small card's.
    let small = UiFace::lay(&plain_face(), Lang::En, 92.0, Detail::Compact, &widths, 0);
    assert_eq!(textface::layout_of(small.word), Layout::Small);
}

/// A creature face with no rules, for the tests that need only a face.
fn plain_face() -> CardFace {
    creature("Elves", "Creature — Elf")
}

/// The rules text is drawn in the font the fit measured it in, at the
/// size the fit chose. It was drawn through `hud::tf`, which sets a line
/// `UI_SCALE` larger than it is asked for and a weight up when small, so
/// a text fitted to its box ran a fifth over it (#259).
#[test]
fn the_rules_text_is_drawn_as_it_was_fitted() {
    use bevy::text::{FontSize, FontSource};
    let mut face = creature("Llanowar Elves", "Creature — Elf Druid");
    face.body = vec![
        TextBlock::Rules("{T}: Add {G}.".to_owned()),
        TextBlock::Reminder("It taps for mana.".to_owned()),
    ];
    let width = 308.0;
    let (world, laid, card) = overlay_face(&face, width, Detail::Full);
    let fonts = test_fonts();
    let px = laid.body.expect("a full face") * width;
    let text_box = nodes_under(&world, card)
        .into_iter()
        .find(|&e| world.entity(e).contains::<FaceTextBox>())
        .expect("a full face has a text box");
    let mut words = 0;
    for e in nodes_under(&world, text_box) {
        let Some(font) = world.entity(e).get::<TextFont>() else {
            continue;
        };
        if font.font == FontSource::Handle(fonts.mana.clone()) {
            // A mark's glyph, on its disc.
            continue;
        }
        let said = world.entity(e).get::<Text>();
        assert_eq!(
            font.font,
            FontSource::Handle(fonts.text.clone()),
            "{said:?}"
        );
        assert_eq!(font.font_size, FontSize::Px(px), "{said:?}");
        words += 1;
    }
    assert!(words >= 3, "{words} runs of words");
}

/// What became of one face's rules text in [`layout_app`].
struct Measured {
    /// The size the fit set it at, and the size it would have had.
    fitted: f32,
    own: f32,
    /// Whether the fit's model said it fits its box.
    fits: bool,
    /// How deep the model and bevy stand it, in pixels, against the room.
    model: f32,
    real: f32,
    room: f32,
    /// Whether bevy's layout showed the scrollbar.
    bar: bool,
    /// Whether the scrollbar stood there from the first frame, before
    /// bevy had laid anything out (WP6).
    first: bool,
    /// The layout the rules chose.
    layout: Layout,
}

/// The faces whose text stands more than half a pixel, and less than one, past
/// the exact room without a scrollbar, as "name at width".
///
/// `Measured::room` is the exact room; bevy lays the box out in whole pixels,
/// and the bar goes by that box, half a pixel over it still allowed. So a face
/// can lose up to half a pixel to each. Echo Mage stands 354.4 deep in an exact
/// room of 353.8. Named one by one: a face that is not here runs over for
/// another reason.
const ROUNDED: [&str; 1] = ["Echo Mage at 480"];

impl Measured {
    /// The acceptance (WP6): the text fits its box, or the box shows
    /// that it scrolls.
    ///
    /// [`ROUNDED`] is the one reading this does not hold for.
    fn fits_or_scrolls(&self) -> bool {
        self.real <= self.room + 0.5 || self.bar
    }
}

fn measure(
    app: &mut App,
    fonts: &UiFonts,
    face: (&CardFace, Lang),
    width: f32,
    plate: u32,
) -> Measured {
    measure_at(app, fonts, face, width, plate, textface::Step::DEFAULT)
}

fn measure_at(
    app: &mut App,
    fonts: &UiFonts,
    (face, lang): (&CardFace, Lang),
    width: f32,
    plate: u32,
    step: textface::Step,
) -> Measured {
    let (laid, model) = {
        let assets = app.world().resource::<Assets<Font>>();
        let widths = Widths::of(assets.get(&fonts.text)).at(step);
        let laid = UiFace::lay(face, lang, width, Detail::Full, &widths, plate);
        let em = laid.body.expect("a full face");
        let model = body_depth(&body_blocks(face, lang), em, width, &widths);
        (laid, model)
    };
    let room = body_room(&laid.regions, laid.stats, &laid.sizes);
    let card = app
        .world_mut()
        .spawn(Node {
            width: Val::Px(width),
            height: Val::Px(width * 88.0 / 63.0),
            ..default()
        })
        .id();
    let mut commands = app.world_mut().commands();
    spawn_ui(&mut commands, card, lang, face, &laid, fonts);
    app.world_mut().flush();
    let track_of = |world: &World| {
        nodes_under(world, card)
            .into_iter()
            .find(|&e| world.entity(e).contains::<FaceScrollbar>())
            .expect("a full face has a scrollbar")
    };
    let shown = |world: &World| {
        world.get::<Node>(track_of(world)).expect("a node").display == Display::Flex
    };
    let first = shown(app.world());
    app.update();
    app.update();
    let world = app.world();
    let text_box = nodes_under(world, card)
        .into_iter()
        .find(|&e| world.entity(e).contains::<FaceTextBox>())
        .expect("a full face has a text box");
    let computed = world.get::<ComputedNode>(text_box).expect("laid out");
    let pad = 2.0 * BAR_PAD * width;
    let measured = Measured {
        fitted: laid.body.expect("a full face") * width,
        own: textface::ui_em_at(textface::UI_BODY, width, step) * width,
        fits: model <= room,
        model: model * width,
        real: computed.content_size().y * computed.inverse_scale_factor() - pad,
        room: room * width,
        bar: shown(world),
        first,
        layout: laid.layout,
    };
    app.world_mut().entity_mut(card).despawn();
    measured
}

/// The first face of pool card `index`, with its English Oracle text,
/// and the plate its corner would show.
fn pool_face(index: usize) -> Option<(CardFace, u32)> {
    pool_face_in(index, None)
}

/// [`pool_face`], with `text_in` (a language, and the card's rules text
/// in it) in place of the English Oracle where it is given.
fn pool_face_in(index: usize, text_in: Option<(&str, &str)>) -> Option<(CardFace, u32)> {
    use baylee_client_core::card_face::{CardText, Characteristics};
    let def = baylee_cards::by_index(baylee_core::ids::CardIndex::new(u32::try_from(index).ok()?))?;
    let printed = def.faces.first()?;
    let oracle: &str = baylee_cards::generated_oracle::ORACLE.get(index)?.first()?;
    let chars = Characteristics {
        name: printed.name.to_owned(),
        types: printed.types,
        supertypes: printed.supertypes,
        subtypes: SubtypeSet::from_slice(printed.subtypes),
        colors: ColorSet::EMPTY,
        power: printed.power,
        toughness: printed.toughness,
        loyalty: printed.loyalty,
        damage: 0,
    };
    let (lang, oracle) = text_in.unwrap_or(("en", oracle));
    let text = CardText {
        lang: lang.to_owned(),
        name: printed.name.to_owned(),
        type_line: String::new(),
        oracle_text: oracle.to_owned(),
        mana_cost: String::new(),
        english_name: printed.name.to_owned(),
    };
    let face = CardFace::build(
        &chars,
        Some(&printed.mana_cost),
        Some(printed_types(printed)),
        Some(&text),
    );
    let kind = if printed.loyalty.is_some() {
        cardplate::KIND_LOYALTY
    } else if printed.power.is_some() {
        cardplate::KIND_FIGHT
    } else {
        cardplate::KIND_NONE
    };
    Some((face, kind << cardplate::KIND_SHIFT))
}

/// The pool's cards with rules text, hardest to model first: the most
/// marks, then the longest.
fn hardest_first() -> Vec<usize> {
    use std::cmp::Reverse;
    let oracle = baylee_cards::generated_oracle::ORACLE;
    let mut cards: Vec<usize> = (0..oracle.len())
        .filter(|&i| oracle[i].first().is_some_and(|t| !t.is_empty()))
        .collect();
    cards.sort_by_key(|&i| {
        let text = oracle[i][0];
        (Reverse(text.matches('{').count()), Reverse(text.len()))
    });
    cards
}

/// A face whose rules text the fit says fits shows no scrollbar when
/// bevy lays it out: the fit's model errs deep and never shallow. And
/// every face fits or scrolls, with the scrollbar standing from the
/// first frame wherever bevy's layout shows it (WP6). Over the forty pool
/// cards whose text is hardest to model, at four preview widths, and at
/// the default preview's 308 at the smallest and the largest step.
#[test]
fn a_face_fitted_to_its_box_fits_it_in_bevy_s_layout() {
    let (mut app, fonts) = layout_app();
    let (mut fits, mut stepped, mut scrolled) = (0, 0, 0);
    let mut rounded = Vec::new();
    let sizes = [231.0, 308.0, 384.0, 480.0]
        .map(|w| (w, textface::Step::DEFAULT))
        .into_iter()
        .chain([(308.0, textface::Step::XS), (308.0, textface::Step::XL)]);
    let sizes: Vec<_> = sizes.collect();
    for index in hardest_first().into_iter().take(40) {
        let (face, plate) = pool_face(index).expect("a pool card");
        for &(width, step) in &sizes {
            let m = measure_at(&mut app, &fonts, (&face, Lang::En), width, plate, step);
            let what = format!(
                "{} at {width}, {step:?}: fitted at {} px to {:.1} px of room, and bevy \
                     stands it {:.1} deep (the model said {:.1})",
                face.name, m.fitted, m.room, m.real, m.model
            );
            if !m.fits_or_scrolls() {
                assert!(m.real < m.room + 1.0, "{what}: runs over with no scrollbar");
                rounded.push(format!("{} at {width}", face.name));
            }
            assert!(!m.bar || m.first, "{what}: the scrollbar came a frame late");
            scrolled += usize::from(m.bar);
            if m.fits {
                fits += 1;
                stepped += usize::from(m.fitted < m.own);
                assert!(!m.bar, "{what}");
            }
        }
    }
    assert_eq!(
        rounded, ROUNDED,
        "the faces that need more than half a pixel of rounding"
    );
    assert!(
        fits >= 30 && stepped >= 10 && scrolled > 0,
        "{fits} fitted, {stepped} of them stepped down, {scrolled} scrolled"
    );
}

/// How much of the pool's rules text still runs over at the floor, by
/// bevy's layout, in English — and that every face fits or scrolls, with
/// its scrollbar from the first frame (WP6), which this asserts. Over the
/// whole pool, so not in the gate: run it by name with `--ignored
/// --nocapture`.
///
/// In another language (#289): `BAYLEE_MEASURE_TEXTS` names a file of
/// `English name<TAB>rules text` lines (a newline in the text written
/// `\\n`), `BAYLEE_MEASURE_LANG` its language (`de` unless said), and
/// only the cards the file names are measured, in its words. The
/// catalog has them (`card_faces.printed_text` of the newest printing in
/// that language); nothing here reads the database.
#[test]
#[ignore = "a measurement over the whole pool; run by name"]
fn how_much_of_the_pool_runs_over_at_the_floor() {
    let (mut app, fonts) = layout_app();
    let printed: Option<std::collections::BTreeMap<String, String>> =
        std::env::var("BAYLEE_MEASURE_TEXTS").ok().map(|path| {
            std::fs::read_to_string(path)
                .expect("the texts file")
                .lines()
                .filter_map(|line| line.split_once('\t'))
                .map(|(name, text)| (name.to_owned(), text.replace("\\n", "\n")))
                .collect()
        });
    let code = std::env::var("BAYLEE_MEASURE_LANG").unwrap_or_else(|_| "de".to_owned());
    let lang = if printed.is_some() {
        Lang::of(&code)
    } else {
        Lang::En
    };
    let cards: Vec<(CardFace, u32)> = hardest_first()
        .into_iter()
        .filter_map(|index| match &printed {
            None => pool_face(index),
            Some(texts) => {
                let (english, _) = pool_face(index)?;
                let text = texts.get(&english.name)?;
                pool_face_in(index, Some((&code, text)))
            }
        })
        .collect();
    let sizes = [231.0, 308.0, 384.0, 480.0]
        .map(|w| (w, textface::Step::DEFAULT))
        .into_iter()
        .chain([(308.0, textface::Step::XS), (308.0, textface::Step::XL)]);
    let mut broken = Vec::new();
    for (width, step) in sizes {
        let (mut over, mut own, mut long, mut worst) = (0, 0, 0, 0.0_f32);
        let (mut wrong, mut late, mut flicker) = (Vec::new(), 0, 0);
        for (face, plate) in &cards {
            let m = measure_at(&mut app, &fonts, (face, lang), width, *plate, step);
            over += usize::from(m.bar);
            long += usize::from(m.layout == Layout::Long);
            if m.fits && m.bar {
                wrong.push(format!(
                    "{} ({} px, room {:.1}, model {:.1}, bevy {:.1})",
                    face.name, m.fitted, m.room, m.model, m.real
                ));
            }
            late += usize::from(m.bar && !m.first);
            flicker += usize::from(m.first && !m.bar);
            let known = ROUNDED.contains(&format!("{} at {width}", face.name).as_str());
            if !m.fits_or_scrolls() && !known {
                broken.push(format!("{} at {width}, {step:?}", face.name));
            }
            own += usize::from((m.fitted - m.own).abs() < 1e-3 && !m.bar);
            if m.real > 0.0 {
                worst = worst.max(m.real / m.model);
            }
        }
        #[allow(clippy::cast_precision_loss)]
        let share = |n: usize| 100.0 * n as f32 / cards.len() as f32;
        println!(
            "{width} px, step {}: {} cards; {over} run over at the floor ({:.1}%); {own} \
                 fit at their own size ({:.1}%); {long} take the long layout ({:.1}%); bevy's \
                 depth against the model's at most {worst:.3}",
            step.number(),
            cards.len(),
            share(over),
            share(own),
            share(long),
        );
        println!(
            "  fitted and still running over: {} {wrong:?}; scrollbar a frame late: \
                 {late}; shown at first and gone after: {flicker}",
            wrong.len()
        );
    }
    assert!(broken.is_empty(), "runs over with no scrollbar: {broken:?}");
}

/// How much of a 308-pixel preview its rules text fills, over the twenty
/// longest rules texts of the pool (WP6): the text's depth as bevy lays
/// it out, up to its box, as a share of the card's height, beside the
/// box's own share and the size the text was set at. A measurement and
/// not a check: run it by name with `--ignored --nocapture`.
#[test]
#[ignore = "a measurement over the pool's longest texts; prints, asserts nothing"]
fn how_much_of_the_face_the_longest_texts_fill() {
    let (mut app, fonts) = layout_app();
    let oracle = baylee_cards::generated_oracle::ORACLE;
    let mut longest: Vec<usize> = (0..oracle.len())
        .filter(|&i| oracle[i].first().is_some_and(|t| !t.is_empty()))
        .collect();
    longest.sort_by_key(|&i| std::cmp::Reverse(oracle[i][0].len()));
    let width = 308.0;
    let height = width * 88.0 / 63.0;
    let (mut fill, mut room) = (0.0_f32, 0.0_f32);
    for index in longest.into_iter().take(20) {
        let (face, plate) = pool_face(index).expect("a pool card");
        let m = measure(&mut app, &fonts, (&face, Lang::En), width, plate);
        let filled = m.real.min(m.room) / height;
        fill += filled;
        room += m.room / height;
        println!(
            "{:<36} {:>4.1} px  fills {:>5.1}% of the face  box {:>5.1}%  {}",
            face.name,
            m.fitted,
            100.0 * filled,
            100.0 * m.room / height,
            if m.bar { "scrolls" } else { "fits" }
        );
    }
    println!(
        "mean: text fills {:.1}% of the face, its box is {:.1}%",
        100.0 * fill / 20.0,
        100.0 * room / 20.0
    );
}

/// The thumb stands in proportion to what is shown, never shorter than
/// its minimum, and there is none while the text fits.
#[test]
fn a_thumb_shows_the_share_and_the_place() {
    assert_eq!(thumb(100.0, 100.0, 0.0), None);
    assert_eq!(thumb(100.0, 100.4, 0.0), None, "half a pixel is a fit");
    assert_eq!(thumb(100.0, 200.0, 0.0), Some((0.0, 0.5)));
    assert_eq!(thumb(100.0, 200.0, 100.0), Some((0.5, 0.5)));
    let (top, length) = thumb(100.0, 100_000.0, 99_900.0).expect("a bar");
    assert!((length - THUMB_MIN).abs() < f32::EPSILON);
    assert!((top + length - 1.0).abs() < 1e-5, "at the end");
}

/// The system shows a scrollbar only while its box runs over, and stands
/// its thumb where the box has scrolled to.
#[test]
fn a_scrollbar_is_shown_while_its_text_runs_over() {
    let mut app = App::new();
    app.add_systems(Update, show_scrollbars);
    let text_box = app
        .world_mut()
        .spawn((
            FaceTextBox,
            ScrollPosition(Vec2::new(0.0, 100.0)),
            ComputedNode {
                size: Vec2::new(200.0, 100.0),
                content_size: Vec2::new(200.0, 200.0),
                ..default()
            },
        ))
        .id();
    let thumb = app
        .world_mut()
        .spawn((FaceScrollThumb, Node::default()))
        .id();
    let track = app
        .world_mut()
        .spawn((
            FaceScrollbar { text_box },
            Node {
                display: Display::None,
                ..default()
            },
        ))
        .add_child(thumb)
        .id();
    app.update();
    let node = |e: Entity, app: &App| {
        app.world()
            .entity(e)
            .get::<Node>()
            .cloned()
            .expect("a node")
    };
    assert_eq!(node(track, &app).display, Display::Flex);
    assert_eq!(node(thumb, &app).top, Val::Percent(50.0));
    assert_eq!(node(thumb, &app).height, Val::Percent(50.0));

    app.world_mut().entity_mut(text_box).insert(ComputedNode {
        size: Vec2::new(200.0, 100.0),
        content_size: Vec2::new(200.0, 100.0),
        ..default()
    });
    app.update();
    assert_eq!(node(track, &app).display, Display::None);
}

/// A pool card's face is the row's words on the printed card (#259): the
/// name and type line the gateway served in the player's language, the
/// colours the row names, the numbers the registry prints — and without
/// a catalog, the English Oracle rather than an empty box.
#[test]
fn a_pool_card_s_face_is_the_row_s_words_on_the_printed_card() {
    use baylee_client_core::deckbuilder::PoolCard;
    let row = PoolCard {
        index: baylee_cards::decks::by_name("Birds of Paradise")
            .expect("in the pool")
            .get(),
        name: "Paradiesvögel".to_owned(),
        english_name: "Birds of Paradise".to_owned(),
        mana_cost: "{G}".to_owned(),
        colors: "G".to_owned(),
        type_line: "Kreatur — Vogel".to_owned(),
        oracle_text: "Fliegend".to_owned(),
        ..PoolCard::default()
    };
    let face = of_pool(&row);
    assert_eq!(face.name, "Paradiesvögel");
    assert_eq!(face.type_line, "Kreatur — Vogel");
    assert_eq!(face.cost, vec![ManaSymbol::Green]);
    assert_eq!(face.colors, ColorSet::of(MagicColor::Green));
    assert_eq!(
        face.stats,
        Some(Stats::PowerToughness {
            power: 0,
            toughness: 1,
            damage: 0
        })
    );
    assert_eq!(face.body, vec![TextBlock::Rules("Fliegend".to_owned())]);

    let bare = of_pool(&PoolCard {
        oracle_text: String::new(),
        ..row
    });
    let text: Vec<_> = bare.body.iter().map(TextBlock::text).collect();
    assert_eq!(text, ["Flying", "{T}: Add one mana of any color."]);
    assert!(!bare.text_pending);
}

/// A number the ledge already shows is not written on the face again,
/// and a number it does not show is.
#[test]
fn the_face_leaves_the_body_to_the_plate() {
    let body = Stats::PowerToughness {
        power: 3,
        toughness: 3,
        damage: 0,
    };
    let fight = Plate::Fight {
        power: 3,
        toughness: 3,
        damage: 0,
    };
    assert_eq!(world_stats(Some(body), fight.kind()), None);
    assert_eq!(
        world_stats(Some(Stats::Loyalty(4)), Plate::Loyalty(4).kind()),
        None
    );
    assert_eq!(
        world_stats(Some(body), Plate::Loyalty(4).kind()),
        Some(body),
        "an animated planeswalker's body is said nowhere else"
    );
    assert_eq!(world_stats(Some(body), Plate::None.kind()), Some(body));
    assert_eq!(world_stats(None, fight.kind()), None);
    // The overlay asks with the packed word its look carries.
    assert_eq!(fight.packed() >> cardplate::KIND_SHIFT, fight.kind());
    assert_eq!(
        Plate::None.packed() >> cardplate::KIND_SHIFT,
        Plate::None.kind()
    );
}

/// A text face's cost is the Mana font's glyphs, generic and colourless
/// included (owner, beta.6): every symbol a cost can contain is a glyph span,
/// and a hybrid is its two halves.
#[test]
fn a_text_face_s_cost_is_set_in_glyphs() {
    let cost = ManaCost::parse("{2}{W}{U/B}{2/R}{G/P}{X}{S}{C}");
    let symbols: Vec<_> = cost.symbols().collect();
    let spans = cost_spans(&symbols);
    assert_eq!(
        spans.len(),
        symbols.len() + 2,
        "two hybrids, two halves each"
    );
    for (text, mark) in &spans {
        let mark = mark.unwrap_or_else(|| panic!("{text} is not a glyph"));
        assert_eq!(text, &mark.to_string());
        assert!(
            ('\u{e600}'..='\u{e9ff}').contains(&mark),
            "{mark:?} is a Mana-font codepoint"
        );
    }
}

/// A player reads the damaged toughness to decide a block, so it has to be
/// the number in front, with the printed one kept for context.
#[test]
fn a_damaged_creature_shows_what_is_left() {
    let stats = Stats::PowerToughness {
        power: 3,
        toughness: 4,
        damage: 3,
    };
    assert_eq!(stats_label(stats), "3/1 (4)");
    assert_eq!(
        stats_label(Stats::PowerToughness {
            power: 2,
            toughness: 2,
            damage: 0
        }),
        "2/2"
    );
    assert_eq!(stats_label(Stats::Loyalty(4)), "4");
}

/// Lethal damage is the one state that must be visible without reading
/// the numbers.
#[test]
fn lethal_damage_turns_the_numbers_red() {
    let lethal = Stats::PowerToughness {
        power: 1,
        toughness: 2,
        damage: 2,
    };
    assert_eq!(stats_color(lethal), FACE_INKS.1);
    assert_ne!(FACE_INKS.1, FACE_INKS.0);
    assert_eq!(
        stats_color(Stats::PowerToughness {
            power: 1,
            toughness: 2,
            damage: 1
        }),
        FACE_INKS.0
    );
}

/// The five independent reasons to draw the face. Each one alone is
/// enough, and none of them may need the others.
#[test]
fn every_reason_to_draw_the_face_stands_on_its_own() {
    use baylee_client_core::images::{ArtSize, ImageKey};
    use baylee_core::ids::PrintRef;

    let mut images = Assets::<Image>::default();
    let mut textures = crate::textures::CardTextures::new(&mut images, 1 << 20);
    let art = ImageKey::new(PrintRef::new(0), 0, ArtSize::Small);
    let quiet = FaceMode::default();
    let held = FaceMode {
        held: true,
        ..FaceMode::default()
    };
    let plain = crate::settings::ClientSettings::default();
    let latched = crate::settings::ClientSettings {
        prefer_text_view: true,
        ..crate::settings::ClientSettings::default()
    };

    // Art still in flight. This one used to read the other way — the
    // image won the moment a handle existed — and that is precisely how a
    // card came to be drawn as nothing: an unloaded texture cannot be
    // bound, so the material never prepares.
    assert!(wants_face(&quiet, &plain, &textures, Some(art)));

    textures.mark_arrived(art);
    // Art that is on the GPU: the image wins.
    assert!(!wants_face(&quiet, &plain, &textures, Some(art)));
    // The modifier, the latch, and a token with no printing at all.
    assert!(wants_face(&held, &plain, &textures, Some(art)));
    assert!(wants_face(&quiet, &latched, &textures, Some(art)));
    assert!(wants_face(&quiet, &plain, &textures, None));
    // And art that will never arrive.
    let lost = ImageKey::new(PrintRef::new(1), 0, ArtSize::Small);
    textures.mark_failed(lost, crate::textures::Failure::Load(1));
    assert!(wants_face(&quiet, &plain, &textures, Some(lost)));
}

/// A face's helper for the tests below: one card, its name translated.
fn german(english: &str, translated: &str) -> crate::cardtext::CardTexts {
    crate::cardtext::CardTexts::filed(crate::cardtext::fixture::german(english, translated, None))
}

/// An ability has no card of its own, so its name has to be looked up
/// through the permanent it came from. Nothing else in the client reaches
/// a printing that way, which is why this one is worth a test: the
/// obvious implementation answers `None` for every ability on the stack
/// and leaves the whole panel English.
#[test]
fn an_ability_is_named_through_the_permanent_it_came_from() {
    use baylee_client_core::test_support::{ViewBuilder, printed, token};

    let texts = german("Flooded Strand", "Gefluteter Strand");
    let card = crate::cardtext::fixture::card("Flooded Strand");
    let mut ability = token(30, 0, "Flooded Strand", 0, 0);
    ability.card = None;
    ability.stack_item = Some(baylee_view::StackItem::Ability {
        token: None,
        source: baylee_core::ids::ObjectId::new(7, 0),
        ability: None,
        rules: Some(baylee_view::RulesFace { card, face: 0 }),
        text: Some(baylee_view::StackText {
            face: 0,
            line: 0,
            of: 1,
        }),
    });
    let view = ViewBuilder::new(2)
        .with_battlefield(
            0,
            vec![crate::cardtext::fixture::showing(
                printed(7, 0, "Flooded Strand", 7),
                card,
            )],
        )
        .with_stack(vec![ability.clone()])
        .build();

    assert_eq!(
        name_of(&ability, &view, &texts),
        "Gefluteter Strand",
        "the ability borrows its source's printing"
    );
    // The source itself, which is the ordinary path.
    assert_eq!(
        name_of(
            view.object(baylee_core::ids::ObjectId::new(7, 0)).unwrap(),
            &view,
            &texts
        ),
        "Gefluteter Strand"
    );
}

/// The stack panel draws an ability as the *picture* of the permanent it
/// came from, and the picture carries a name. Found live: a Marsh Flats
/// ability read "Brackmarsch" in the row's title and "Marsh Flats" on the
/// thumbnail two inches to its left, because the thumbnail is built from
/// the stack object and a stack object for an ability has no `card` to
/// look text up by. The view is what closes it.
#[test]
fn the_picture_beside_an_ability_is_named_like_the_ability() {
    use baylee_client_core::test_support::{ViewBuilder, printed, token};

    let texts = german("Marsh Flats", "Brackmarsch");
    let card = crate::cardtext::fixture::card("Marsh Flats");
    let mut ability = token(30, 0, "Marsh Flats", 0, 0);
    ability.card = None;
    ability.stack_item = Some(baylee_view::StackItem::Ability {
        token: None,
        source: baylee_core::ids::ObjectId::new(7, 0),
        ability: None,
        rules: Some(baylee_view::RulesFace { card, face: 0 }),
        text: Some(baylee_view::StackText {
            face: 0,
            line: 0,
            of: 1,
        }),
    });
    let view = ViewBuilder::new(2)
        .with_battlefield(
            0,
            vec![crate::cardtext::fixture::showing(
                printed(7, 0, "Marsh Flats", 7),
                card,
            )],
        )
        .with_stack(vec![ability.clone()])
        .build();

    assert_eq!(
        of_object(&ability, Some(&view), &texts).name,
        "Brackmarsch",
        "the thumbnail borrows the source's printing, like the title above it"
    );
    // The counter-test: a caller with no view is drawing a permanent, and
    // a permanent carries its own printing.
    assert_eq!(
        of_object(
            view.object(baylee_core::ids::ObjectId::new(7, 0)).unwrap(),
            None,
            &texts
        )
        .name,
        "Brackmarsch"
    );
}

/// An ability outlives its source (CR 113.7a). There is then no printing
/// to ask, and the projected name is all there is — which is the honest
/// answer, not a bug to paper over.
#[test]
fn an_ability_whose_source_has_left_keeps_the_name_it_has() {
    use baylee_client_core::test_support::{ViewBuilder, token};

    let texts = german("Flooded Strand", "Gefluteter Strand");
    let mut ability = token(30, 0, "Flooded Strand", 0, 0);
    ability.card = None;
    ability.stack_item = Some(baylee_view::StackItem::Ability {
        token: None,
        source: baylee_core::ids::ObjectId::new(7, 0),
        ability: None,
        rules: None,
        text: None,
    });
    let view = ViewBuilder::new(2)
        .with_stack(vec![ability.clone()])
        .build();

    assert_eq!(name_of(&ability, &view, &texts), "Flooded Strand");
}

/// The table quad is tinted by colour identity, so two different decks
/// never read as the same wall of grey rectangles.
#[test]
fn the_table_face_is_tinted_by_colour_identity() {
    let red = table_color(ColorSet::from_slice(&[MagicColor::Red]));
    let blue = table_color(ColorSet::from_slice(&[MagicColor::Blue]));
    assert_ne!(red, blue);
    assert_ne!(red, PAPER);
}

/// Frames follow the printed convention: mono gets its colour, multicolour
/// gets gold, colourless gets grey.
#[test]
fn frames_follow_the_printed_convention() {
    let mono = frame_color(ColorSet::from_slice(&[MagicColor::Blue]));
    let gold = frame_color(ColorSet::from_slice(&[MagicColor::Blue, MagicColor::Red]));
    let colorless = frame_color(ColorSet::default());
    assert_ne!(mono, gold);
    assert_ne!(gold, colorless);
    assert_ne!(mono, colorless);
}

/// A card known only by who it is (a revealed card, a log link) is drawn
/// from the registry: its name, mana cost, type line and stats are the
/// printed card's, and its rules text is the card's English where no
/// translation has arrived. Guards `of_identity` returning an empty or
/// wrong face for a real card, which drew a revealed card as a blank.
#[test]
fn a_card_known_by_its_identity_is_drawn_from_the_registry() {
    let elves = crate::cardtext::fixture::card("Llanowar Elves");
    let texts = crate::cardtext::CardTexts::default();
    let face = of_identity(elves, 0, &texts).expect("the registry knows the card");

    assert_eq!(face.name, "Llanowar Elves");
    assert!(
        face.type_line.contains("Creature") && face.type_line.contains("Elf Druid"),
        "the printed type line: {:?}",
        face.type_line
    );
    assert_eq!(face.cost, vec![ManaSymbol::Green], "its printed {{G}}");
    assert_eq!(
        face.stats,
        Some(Stats::PowerToughness {
            power: 1,
            toughness: 1,
            damage: 0
        }),
        "a 1/1 with no damage"
    );
    assert!(
        face.colors.contains(MagicColor::Green),
        "the frame follows the cost's colour"
    );
    assert!(
        face.body.iter().any(|b| b.text().contains("{T}")),
        "the English rules text stands where none was served: {:?}",
        face.body
    );
}

/// Text the gateway served in the player's language wins over the English
/// of the registry, as it does for every other face the client draws.
#[test]
fn a_card_known_by_its_identity_is_named_in_the_players_language() {
    let texts = german("Llanowar Elves", "Llanowar-Elfen");
    let elves = crate::cardtext::fixture::card("Llanowar Elves");
    let face = of_identity(elves, 0, &texts).expect("the registry knows the card");
    assert_eq!(face.name, "Llanowar-Elfen");
    assert!(face.type_line.contains("Elf Druid"), "{:?}", face.type_line);
}

/// An index the registry does not know, and a face the card does not have,
/// give no face: the caller then draws the art (or nothing) instead of a
/// made-up card.
#[test]
fn an_unknown_identity_has_no_face() {
    let texts = crate::cardtext::CardTexts::default();
    let nobody = baylee_core::ids::CardIndex::new(u32::MAX - 1);
    assert!(
        baylee_cards::by_index(nobody).is_none(),
        "the probe index must not be a pool card"
    );
    assert!(of_identity(nobody, 0, &texts).is_none());
    let elves = crate::cardtext::fixture::card("Llanowar Elves");
    assert!(
        of_identity(elves, 1, &texts).is_none(),
        "a one-faced card has no second face"
    );
}

/// Vanilla tokens have no card behind them and no rules text to wait for, so
/// their face must not mark `text_pending` (which would draw "No rules text
/// available" in the rules box), while tokens with verified token ability text
/// include that text directly.
#[test]
fn vanilla_and_verified_tokens_do_not_show_pending_rules_text() {
    use baylee_client_core::test_support::token;

    let texts = crate::cardtext::CardTexts::default();
    let mut squirrel = token(91, 0, "Squirrel", 1, 1);
    squirrel.status = baylee_view::ObjectStatus::TOKEN;
    squirrel.token = Some(baylee_cards::tokens::token_id(
        &baylee_cards::generated_tokens::SQUIRREL_1_1_GREEN,
    ));

    let face = of_object(&squirrel, None, &texts);
    assert!(face.body.is_empty());
    assert!(
        !face.text_pending,
        "a vanilla token has no rules text in flight"
    );

    let mut food = token(92, 0, "Food", 0, 0);
    food.types = TypeSet::ARTIFACT;
    food.power = None;
    food.toughness = None;
    food.status = baylee_view::ObjectStatus::TOKEN;
    food.token = Some(baylee_cards::tokens::token_id(&baylee_cards::tokens::FOOD));

    let food_face = of_object(&food, None, &texts);
    assert!(!food_face.text_pending);
    assert!(
        food_face
            .body
            .iter()
            .any(|b| b.text().contains("You gain 3 life.")),
        "verified token ability text should appear on the face: {:?}",
        food_face.body
    );
}

/// A token named after a card has that card's cost (CR 111.11), and the face
/// prints it; every other token has none.
#[test]
fn only_a_token_named_after_a_card_shows_a_cost() {
    use baylee_cards_dsl::{TokenDef, mana};
    use baylee_client_core::test_support::token;
    let named = |mana_cost| TokenDef {
        name: "Ash Elk",
        mana_cost,
        ..TokenDef::DEFAULT
    };
    let printed = |cost: &str| cost_of_token(&named(ManaCost::parse(cost)), "Ash Elk").copied();
    assert_eq!(printed("{1}{G}{G}"), Some(mana!("{1}{G}{G}")));
    assert_eq!(printed("{0}"), Some(mana!("{0}")), "Zero is a cost");
    assert_eq!(cost_of_token(&TokenDef::DEFAULT, "Ash Elk"), None);
    let elk = named(ManaCost::parse("{1}{G}{G}"));
    assert_eq!(cost_of_token(&elk, "Soldier"), None, "it is a copy now");

    let texts = crate::cardtext::CardTexts::default();
    for def in baylee_cards::tokens::ALL {
        let mut object = token(94, 0, def.name, 1, 1);
        object.status = baylee_view::ObjectStatus::TOKEN;
        object.token = Some(baylee_cards::tokens::token_id(def));
        let face = of_object(&object, None, &texts);
        let cost = CardFace::from_object(&object, Some(&def.mana_cost), None, None).cost;
        assert_eq!(face.cost, cost, "{}", def.name);
        assert_eq!(
            face.cost.is_empty(),
            def.mana_cost.is_empty(),
            "{}",
            def.name
        );
    }
}

/// A registry token's text face can be read on its own: it says it is a
/// token, lists its keywords as a printed token does, gives Treasure, Clue
/// and Blood their sentences, and never claims its rules are unavailable.
#[test]
fn a_registry_tokens_face_says_what_it_is_and_what_it_does() {
    use baylee_client_core::test_support::token;
    let texts = crate::cardtext::CardTexts::default();
    let lang = texts.display_language();
    let rules = |face: &CardFace| face.rules().map(str::to_string).collect::<Vec<_>>();
    let shown = |def: &'static baylee_cards::dsl::TokenDef, types: TypeSet| {
        let mut object = token(94, 0, def.name, 1, 1);
        object.types = types;
        object.status = baylee_view::ObjectStatus::TOKEN;
        object.token = Some(baylee_cards::tokens::token_id(def));
        of_object(&object, None, &texts)
    };

    let bat = shown(
        &baylee_cards::generated_tokens::BAT_1_1_BLACK_FLYING,
        TypeSet::CREATURE,
    );
    assert!(
        bat.type_line.starts_with("Token Creature"),
        "{}",
        bat.type_line
    );
    assert_eq!(rules(&bat), ["Flying"]);
    assert!(!bat.text_pending);

    for (def, words) in [
        (
            &baylee_cards::tokens::TREASURE,
            "Add one mana of any color.",
        ),
        (
            &baylee_cards::tokens::CLUE,
            "{2}, Sacrifice this token: Draw a card.",
        ),
        (&baylee_cards::tokens::BLOOD, "Discard a card"),
    ] {
        let face = shown(def, TypeSet::ARTIFACT);
        assert!(
            face.type_line.starts_with("Token Artifact"),
            "{}",
            face.type_line
        );
        assert!(
            rules(&face).iter().any(|r| r.contains(words)),
            "{}: {:?}",
            def.name,
            face.body
        );
        assert!(!face.text_pending, "{}", def.name);
    }

    // Two abilities, one sentence: said once.
    let spirit = shown(
        &baylee_cards::tokens::SPIRIT_1_1_COLORLESS_SPIRIT_COMBAT,
        TypeSet::CREATURE,
    );
    assert_eq!(rules(&spirit).len(), 1, "{:?}", spirit.body);

    // A token whose sentence is not written down shows what is known and
    // counts the rest; it never says its rules are unavailable.
    let brisela = shown(
        &baylee_cards::tokens::BRISELA_VOICE_OF_NIGHTMARES,
        TypeSet::CREATURE,
    );
    assert!(!brisela.text_pending);
    assert_eq!(
        rules(&brisela),
        ["Flying, first strike, vigilance, lifelink"]
    );
    assert!(brisela.body.contains(&TextBlock::Reminder(
        Phrase::TokenAbilitiesUnwritten.text_count(lang, 1)
    )));

    let mite = shown(&baylee_cards::tokens::PHYREXIAN_MITE_1_1, TypeSet::CREATURE);
    assert_eq!(rules(&mite), ["This token can't block.", "Toxic 1"]);
}

#[test]
fn tower_potion_emblem_has_rules_text_without_claiming_to_be_a_permanent_token() {
    let mut potion = baylee_client_core::test_support::token(93, 0, "Tower Healing Potion", 0, 0);
    potion.status = baylee_view::ObjectStatus::from_bits(0);
    potion.types = TypeSet::EMPTY;
    potion.power = None;
    potion.toughness = None;
    potion.token = Some(baylee_cards::tokens::token_id(
        &baylee_cards::tokens::TOWER_HEALING_POTION,
    ));
    let face = of_object(&potion, None, &crate::cardtext::CardTexts::default());
    assert!(!face.text_pending);
    assert!(face.body.iter().any(|b| b.text().contains("gain 5 life")));
    assert!(!face.type_line.contains("Token"), "{}", face.type_line);
}

#[test]
fn tokens_localize_names_and_type_lines_in_german_and_emblems_read_as_emblem() {
    use baylee_client_core::test_support::{ViewBuilder, token};

    let soldier_id =
        baylee_cards::tokens::token_id(&baylee_cards::generated_tokens::SOLDIER_ARTIFACT_1_1);
    let treasure_id = baylee_cards::tokens::token_id(&baylee_cards::tokens::TREASURE);

    let mut soldier = token(240, 1, "Soldier", 1, 1);
    soldier.token = Some(soldier_id);
    soldier.types = TypeSet::ARTIFACT.union(TypeSet::CREATURE);
    soldier.subtypes =
        baylee_core::types::SubtypeSet::from_slice(&[baylee_core::generated::subtypes::by_name(
            "Soldier",
        )
        .expect("Soldier subtype")]);
    soldier.status = baylee_view::ObjectStatus::TOKEN;

    let mut treasure = token(241, 0, "Treasure", 0, 0);
    treasure.token = Some(treasure_id);
    treasure.types = TypeSet::ARTIFACT;
    treasure.power = None;
    treasure.toughness = None;
    treasure.status = baylee_view::ObjectStatus::TOKEN;

    let mut emblem = token(303, 0, "Venser, the Sojourner", 0, 0);
    emblem.token = None;
    emblem.types = TypeSet::EMPTY;
    emblem.power = None;
    emblem.toughness = None;
    emblem.status = baylee_view::ObjectStatus::from_bits(0);

    let view = ViewBuilder::new(2)
        .with_battlefield(1, vec![soldier.clone()])
        .with_battlefield(0, vec![treasure.clone()])
        .build();
    let texts = crate::cardtext::CardTexts::default();

    assert_eq!(name_in(&soldier, &view, &texts, Lang::De), "Soldat");
    assert_eq!(name_in(&soldier, &view, &texts, Lang::En), "Soldier");
    assert_eq!(name_in(&treasure, &view, &texts, Lang::De), "Schatz");
    assert_eq!(name_in(&treasure, &view, &texts, Lang::En), "Treasure");

    let emblem_face = of_object(&emblem, Some(&view), &texts);
    assert_eq!(emblem_face.type_line, "Emblem");
    assert!(!emblem_face.text_pending);
    assert_eq!(
        token_type_line("Artifact Creature — Soldier", Lang::De),
        "Spielstein Artefaktkreatur — Soldat"
    );
    assert_eq!(
        token_type_line("Artifact Creature — Soldier", Lang::En),
        "Token Artifact Creature — Soldier"
    );
}

/// Report 01a280a4: a Forest under a Mycosynth Lattice has a type line no
/// printing has, built of the engine's English words, and the German
/// preview read "Basic Artifact Land — Forest". It reads the player's
/// language now, as the printed line beside it does.
#[test]
fn a_changed_type_line_reads_the_player_s_language() {
    let texts = crate::cardtext::CardTexts::filed_for_its_language(
        crate::cardtext::fixture::german("Forest", "Wald", None),
    );
    let mut forest = crate::registry_printed(40, 0, "Forest");
    let face = &baylee_cards::by_index(forest.card.expect("printed").index)
        .expect("in the pool")
        .faces[0];
    forest.supertypes = face.supertypes;
    forest.subtypes = SubtypeSet::EMPTY;
    for subtype in face.subtypes {
        forest.subtypes.insert(*subtype);
    }
    // Its print's types: the printed line, in German as served.
    let printed = of_object(&forest, None, &texts);
    assert_ne!(printed.type_line, "Artefakt, Standardland — Wald");
    forest.types = forest.types.union(TypeSet::ARTIFACT);
    let changed = of_object(&forest, None, &texts);
    assert_eq!(changed.type_line, "Artefakt, Standardland — Wald");
}
