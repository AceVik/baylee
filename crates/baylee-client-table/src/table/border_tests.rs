//! The keyword border's arithmetic (commit 5f6fda25f): which keywords make
//! which layers, what the table and the preview are told about them, how
//! far a wider border reaches and when it stands, and the order the shader
//! lays the layers in.

use super::flying_tests::creature;
use super::*;
use crate::cardmat::tests::wgsl_const;
use crate::shellmat::{
    self, Footprint, MAX_LAYERS, RIM_DROP, RIM_RISE, RING_INNER, RING_LAYER, ShellKind, ShellLook,
    ShellParams, Shells, Ward,
};
use crate::shellui::{PREVIEW_QUAD, ShellUiParams};
use baylee_client_core::board::CardGroup;

/// `shell_common.wesl`, as the shader modules read it.
const COMMON: &str = include_str!("../shaders/shell_common.wesl");

/// Whether two lengths are the same to a hair.
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

/// A creature wearing exactly `badges`.
fn wearing(badges: &[KeywordBadge]) -> CardGroup {
    creature(1, badges.to_vec())
}

/// Shroud swallows hexproof: a permanent with both wears one layer, and
/// every other combination keeps all its bits.
#[test]
fn shroud_swallows_hexproof_and_nothing_else() {
    let (i, d, h, s) = (
        Ward::INDESTRUCTIBLE,
        Ward::DEFENDER,
        Ward::HEXPROOF,
        Ward::SHROUD,
    );
    assert_eq!(Ward::of(h | s), Ward(s), "hexproof and shroud are shroud");
    assert_eq!(Ward::of(h | s).layers(), 1);
    assert_eq!(Ward::of(i | d | h | s), Ward(i | d | s), "all four");
    assert_eq!(Ward::of(i | d | h | s).layers(), 3);
    for bits in [
        0,
        i,
        d,
        h,
        s,
        i | d,
        i | h,
        d | h,
        i | d | h,
        i | s,
        d | s,
        i | d | s,
    ] {
        assert_eq!(Ward::of(bits), Ward(bits), "{bits:#06b} is kept as it is");
    }
}

/// A border has as many layers as keywords it says, and is empty only when
/// it says none.
#[test]
fn a_ward_has_a_layer_for_each_keyword_and_is_empty_only_without() {
    assert_eq!(Ward::NONE.layers(), 0);
    assert!(Ward::NONE.is_empty());
    assert!(Ward::default().is_empty());
    for (bits, layers) in [
        (Ward::INDESTRUCTIBLE, 1),
        (Ward::DEFENDER | Ward::SHROUD, 2),
        (Ward::INDESTRUCTIBLE | Ward::DEFENDER | Ward::HEXPROOF, 3),
        (0b1111, 4),
    ] {
        assert_eq!(Ward(bits).layers(), layers, "{bits:#06b}");
        assert!(!Ward(bits).is_empty(), "{bits:#06b}");
    }
}

/// The six keyword bits are the six values the shader names, one bit each
/// and all different.
#[test]
fn the_six_keywords_are_six_distinct_bits() {
    let all = [
        Ward::INDESTRUCTIBLE,
        Ward::DEFENDER,
        Ward::HEXPROOF,
        Ward::SHROUD,
        Ward::PROTECTION,
        Ward::TARGET_TAX,
    ];
    assert_eq!(all, [1, 2, 4, 8, 16, 32]);
    let bits = all.iter().fold(0, |acc, bit| acc | bit);
    assert_eq!(bits, 0b11_1111);
    assert_eq!(Ward::of(bits).layers(), MAX_LAYERS);
}

/// `Shells::of` reads each of the four keyword badges into its bit, ignores
/// the badges that are no keyword of a border, and applies the shroud rule.
#[test]
fn shells_read_the_keyword_badges_into_the_ward() {
    for (badge, bit) in [
        (KeywordBadge::Indestructible, Ward::INDESTRUCTIBLE),
        (KeywordBadge::Defender, Ward::DEFENDER),
        (KeywordBadge::Hexproof, Ward::HEXPROOF),
        (KeywordBadge::Shroud, Ward::SHROUD),
    ] {
        assert_eq!(Shells::of(&wearing(&[badge])).ward, Ward(bit), "{badge:?}");
    }
    assert_eq!(Shells::of(&wearing(&[])).ward, Ward::NONE, "no badge");
    assert_eq!(
        Shells::of(&wearing(&[KeywordBadge::Flying])).ward,
        Ward::NONE,
        "flying makes no border"
    );
    let both = Shells::of(&wearing(&[KeywordBadge::Hexproof, KeywordBadge::Shroud]));
    assert_eq!(both.ward, Ward(Ward::SHROUD), "shroud swallows hexproof");
    let all = Shells::of(&wearing(&[
        KeywordBadge::Shroud,
        KeywordBadge::Hexproof,
        KeywordBadge::Defender,
        KeywordBadge::Indestructible,
    ]));
    assert_eq!(all.ward.layers(), 3, "the order of the badges is no matter");
}

/// Summoning sickness is the wave and nothing else of a group's shells.
#[test]
fn summoning_sickness_is_the_wave() {
    let mut group = wearing(&[]);
    assert!(!Shells::of(&group).wave);
    group.summoning_sick = true;
    let shells = Shells::of(&group);
    assert!(shells.wave);
    assert!(shells.ward.is_empty(), "a wave says no keyword");
}

/// Only a border reaches past the card's edge: a wave alone reaches
/// nothing, a ward of any size does.
#[test]
fn only_a_border_reaches_off_the_card() {
    assert!(!Shells::default().reach_off_the_card());
    let wave = Shells {
        ward: Ward::NONE,
        wave: true,
    };
    assert!(!wave.reach_off_the_card(), "a wave alone");
    for ward in [Ward(Ward::SHROUD), Ward(0b1111)] {
        for wave in [false, true] {
            assert!(Shells { ward, wave }.reach_off_the_card(), "{ward:?}");
        }
    }
}

/// The preview paints the wave first and the border over it, and each only
/// when there is one.
#[test]
fn the_preview_stands_the_wave_then_the_border() {
    let ward = Ward(Ward::DEFENDER);
    assert_eq!(Shells::default().standing(), []);
    assert_eq!(
        Shells { ward, wave: true }.standing(),
        [ShellLook::wave(), ShellLook::border(ward)]
    );
    assert_eq!(
        Shells { ward, wave: false }.standing(),
        [ShellLook::border(ward)]
    );
    assert_eq!(
        Shells {
            ward: Ward::NONE,
            wave: true
        }
        .standing(),
        [ShellLook::wave()]
    );
}

/// The border widens by 0.03 per layer until it reaches the preview limit.
#[test]
fn a_border_is_three_hundredths_wider_for_each_layer() {
    assert!(near(shellmat::border_margin(1), 0.05));
    assert!(near(shellmat::border_margin(2), 0.08));
    assert!(near(shellmat::border_margin(3), 0.11));
    assert!(near(shellmat::border_margin(4), 0.14));
    assert!(near(shellmat::border_margin(5), 0.14));
    assert!(near(shellmat::border_margin(0), shellmat::border_margin(1)));
    assert!(near(
        shellmat::border_margin(MAX_LAYERS + 5),
        shellmat::border_margin(MAX_LAYERS)
    ));
}

/// A standing border's two edges are its top at the card's edge, a rim's
/// rise over the face, and its foot one margin out and a rim's drop down.
#[test]
fn a_border_runs_from_its_rim_to_the_felt() {
    for layers in 1..=MAX_LAYERS {
        let [top, foot] = shellmat::border_edges(layers);
        assert_eq!(top, (0.0, RIM_RISE), "{layers} layers");
        assert!(near(foot.0, shellmat::border_margin(layers)), "{layers}");
        assert!(near(foot.1, -RIM_DROP), "{layers}");
    }
}

/// The ring a border lies down to starts at the ring's inner distance and
/// grows by a ring layer for each layer, flat on the felt.
#[test]
fn a_ring_grows_a_ring_layer_for_each_layer() {
    for layers in 1..=MAX_LAYERS {
        #[expect(clippy::cast_precision_loss)] // five at most
        let n = layers as f32;
        let [(inner, flat_in), (outer, flat_out)] = shellmat::ring_edges(layers);
        assert!(near(inner, RING_INNER), "{layers}");
        assert!(near(outer, RING_INNER + RING_LAYER * n), "{layers}");
        assert!(flat_in.abs() < f32::EPSILON && flat_out.abs() < f32::EPSILON);
    }
}

/// The table's uniform: the look's kind, keywords and layers, a ring's band
/// from the ring's edges and a border's or a wave's from nothing to the
/// border's margin.
#[test]
fn the_table_is_told_the_look_and_its_band() {
    let ward = Ward(Ward::INDESTRUCTIBLE | Ward::SHROUD);
    let motion = 0.5;

    let ring = ShellParams::new(ShellLook::ring(ward), motion);
    let [(inner, _), (outer, _)] = shellmat::ring_edges(2);
    assert_eq!(ring.kind, ShellKind::Ring as u32);
    assert_eq!((ring.ward, ring.layers), (ward.0, 2));
    assert!(
        near(ring.inner, inner) && near(ring.outer, outer),
        "{ring:?}"
    );
    assert!(near(ring.motion, motion));

    let border = ShellParams::new(ShellLook::border(ward), motion);
    assert_eq!(border.kind, ShellKind::Border as u32);
    assert_eq!((border.ward, border.layers), (ward.0, 2));
    assert!(border.inner.abs() < f32::EPSILON, "{border:?}");
    assert!(near(border.outer, shellmat::border_margin(2)), "{border:?}");

    let wave = ShellParams::new(ShellLook::wave(), motion);
    assert_eq!(wave.kind, ShellKind::Wave as u32);
    assert_eq!((wave.ward, wave.layers), (0, 0));
    assert!(wave.inner.abs() < f32::EPSILON, "{wave:?}");
    assert!(near(wave.outer, shellmat::border_margin(0)), "{wave:?}");
}

/// The preview is told what the table is: the same keywords and layers, the
/// border's margin, and the quad of the preview.
#[test]
fn the_preview_is_told_the_same_border() {
    let ward = Ward(Ward::DEFENDER | Ward::HEXPROOF | Ward::SHROUD);
    let on = ShellUiParams::new(ShellLook::border(ward), 1.0);
    assert_eq!(on.kind, ShellKind::Border as u32);
    assert_eq!((on.ward, on.layers), (ward.0, ward.layers()));
    assert!(near(on.margin, shellmat::border_margin(ward.layers())));
    assert_eq!(on.quad.to_array(), PREVIEW_QUAD);
    assert!(near(on.motion, 1.0));

    let wave = ShellUiParams::new(ShellLook::wave(), 0.0);
    assert_eq!(wave.kind, ShellKind::Wave as u32);
    assert_eq!((wave.ward, wave.layers), (0, 0));
    assert!(near(wave.margin, shellmat::border_margin(0)));
    assert_eq!(wave.quad.to_array(), PREVIEW_QUAD);
}

/// A wider border never stands where a narrower one does not: over a sweep
/// of a neighbour sliding away along the row, three layers standing means
/// one layer stands, and somewhere the two part, one standing and three not.
#[test]
fn a_wider_border_never_stands_where_a_narrower_one_does_not() {
    let slot = *TableLayout::new(&[PlayerId::new(0)], 16.0 / 9.0, None)
        .slot(PlayerId::new(0))
        .expect("a one-seat table seats its one player");
    let eye = Vec3::new(0.0, 20.0, 8.0);
    let me = Footprint::of(&card_transform(&slot, Vec2::ZERO, false, 0.004));
    let mut parted = 0;
    let mut stood = 0;
    for step in 0..=40 {
        #[expect(clippy::cast_precision_loss)] // forty at most
        let x = 1.0 + step as f32 * 0.005;
        for lift in [0.0, 0.004] {
            for headroom in [0.0, shellmat::STAND_AGAIN] {
                let beside =
                    || Footprint::of(&card_transform(&slot, Vec2::new(x, 0.0), false, lift));
                let narrow = shellmat::border_stands(1, &me, [beside()], eye, headroom);
                let wide = shellmat::border_stands(3, &me, [beside()], eye, headroom);
                assert!(
                    !wide || narrow,
                    "three layers stand and one does not: x {x}, lift {lift}, headroom {headroom}"
                );
                stood += usize::from(wide);
                parted += usize::from(narrow && !wide);
            }
        }
    }
    assert!(
        stood > 0,
        "three layers never stood: the sweep is too tight"
    );
    assert!(
        parted > 0,
        "no offset parts one layer from three: the sweep tests nothing"
    );
}

/// The shader lays the layers inside out over the six keyword bits, in
/// increasing order of value: the loop runs over six bits, and the six
/// `WARD_*` constants are declared with values that increase.
#[test]
fn the_shader_lays_the_layers_in_the_order_of_the_bits() {
    let open = COMMON.find("fn ward_style(").expect("the layer lookup");
    let body = &COMMON[open..open + COMMON[open..].find("\n}").expect("it closes")];
    assert!(
        body.contains("bit < 6u"),
        "the loop covers six bits: {body}"
    );
    assert!(
        body.contains("1u << bit"),
        "each bit is its own style: {body}"
    );

    let names = [
        "WARD_INDESTRUCTIBLE",
        "WARD_DEFENDER",
        "WARD_HEXPROOF",
        "WARD_SHROUD",
        "WARD_PROTECTION",
        "WARD_TAX",
    ];
    let mut last_at = 0;
    let mut last_value = 0.0;
    for name in names {
        let at = COMMON
            .find(&format!("const {name}:"))
            .unwrap_or_else(|| panic!("no `{name}` in the shader"));
        let value = wgsl_const(COMMON, name);
        assert!(at > last_at, "{name} is declared out of order");
        assert!(value > last_value, "{name} does not increase");
        last_at = at;
        last_value = value;
    }
    assert!(
        (last_value - 32.0).abs() < f32::EPSILON,
        "six bits make the highest 32"
    );
}

/// Two colours of one protection never meet: a stone's colour has gone by
/// the edge of its cell, and nothing else of the chain knows which colour
/// the cell is. The ground behind the stones used to take it over the whole
/// cell, so every second stone stood on a coloured block with hard edges.
#[test]
fn a_stone_s_colour_has_gone_where_the_next_stone_s_begins() {
    let whole = wgsl_const(COMMON, "GEM_WHOLE");
    let gone = wgsl_const(COMMON, "GEM_GONE");
    assert!(
        0.0 < whole && whole < gone && gone <= 0.5,
        "whole to {whole} and gone by {gone}, where a cell ends at 0.5"
    );
    assert!(COMMON.contains("return 1.0 - smoothstep(GEM_WHOLE, GEM_GONE, along);"));

    let layer = &COMMON[COMMON.find("fn ward_layer(").expect("the layers")..];
    let open = layer
        .find("if style == WARD_PROTECTION {")
        .expect("its arm");
    let close = layer.find("if style == WARD_TAX {").expect("the next arm");
    let arm = &layer[open..close];
    assert!(arm.contains("let along = abs(fract(x) - 0.5);"));
    assert!(
        arm.contains("let gem = mix(SILVER, ward_gem(palette, u32(floor(x))), gem_reach(along));"),
        "the stone's colour does not fade into the silver"
    );
    for raw in ["palette", "floor(x)"] {
        assert_eq!(
            arm.matches(raw).count(),
            1,
            "`{raw}` tells the cells apart outside the colour that fades"
        );
    }
    let alpha = arm
        .rsplit("return vec4<f32>(colour,")
        .next()
        .expect("the result");
    assert!(
        !alpha.contains("gem"),
        "how much of the chain there is depends on the stone's colour"
    );
}

/// On the ring an equipped creature wears the stones run longer, and round
/// the preview they keep their cut, however many layers share the band.
#[test]
fn the_stones_run_longer_on_the_ring_and_not_round_the_preview() {
    // A table card and a preview, in pixels across (`docs/client.md`).
    let (on_the_table, held_up) = (94.0, 300.0);
    let near = wgsl_const(COMMON, "GEM_NEAR");
    let far = wgsl_const(COMMON, "GEM_FAR");
    assert!(near < far);
    let ring = 1.0 / (RING_LAYER * on_the_table);
    assert!(ring > far, "a pixel of the ring is {ring} of its band");
    for layers in 1..=MAX_LAYERS {
        #[expect(clippy::cast_precision_loss)] // five at most
        let band = shellmat::border_margin(layers) / layers as f32;
        let pixel = 1.0 / (band * held_up);
        assert!(
            pixel < near,
            "{layers} layers: a pixel is {pixel} of a band"
        );
    }
    assert!(COMMON.contains("let far = smoothstep(GEM_NEAR, GEM_FAR, aa);"));
}

#[test]
fn equipped_creature_and_preview_share_one_multicolour_layer_then_let_it_go() {
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_core::color::Color;
    let mut body = crate::registry_printed(1, 0, "Tolarian Terror");
    body.keywords = baylee_cards_dsl::KeywordSet::HEXPROOF.bits();
    let id = body.id;
    let mut sword = crate::registry_printed(2, 0, "Sword of Fire and Ice");
    sword.attached_to = Some(id);
    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, [body, sword])
        .build();
    let mut duel = Duel::default();
    let mut read = |view| {
        duel.receive_view(view);
        crate::rebuild_board(&mut duel);
        let placed = placements(&duel);
        let table = placed
            .iter()
            .find(|p| p.object == id)
            .expect("creature")
            .ward;
        let group = duel
            .board
            .as_ref()
            .and_then(|b| b.group(id))
            .expect("preview");
        let preview = duel.protections.shells(group).ward;
        assert_eq!(table, preview);
        table
    };
    let worn = read(view.clone());
    assert_eq!(worn.layers(), 3);
    assert_eq!(
        worn,
        Ward(
            Ward::HEXPROOF
                | Ward::TARGET_TAX
                | Ward::protection(Color::Blue.bit() | Color::Red.bit()).0
        )
    );
    view.battlefield[1].attached_to = None;
    assert_eq!(read(view), Ward(Ward::HEXPROOF | Ward::TARGET_TAX));
}
