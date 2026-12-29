use super::footer::spawn_footer;
use super::rows::zone_label;
use super::*;
use baylee_client_core::prose::bracketed;
use baylee_client_core::test_support::{ViewBuilder, printed};
use baylee_core::ids::PlayerId;

fn statics() -> GameStatic {
    GameStatic {
        decision_secs: None,
        reconnect_secs: None,
        table_seed: 0,
        view_version: baylee_view::VIEW_VERSION,
        game_id: "g".into(),
        your_seat: PlayerId::new(0),
        seats: vec![baylee_view::SeatIdentity {
            player: PlayerId::new(1),
            display_name: "House AI".into(),
            is_ai: true,
            away: false,
            team: None,
            guest: false,
        }],
        prints: vec![],
    }
}

/// The sheet a player has never moved is at least one whole row wide.
///
/// `Placement::DEFAULT_W` is a number in the renderer-free half, where it
/// can be tested but where a row's columns do not exist; the arithmetic
/// that produced it lives here. This is the seam between them, so a column
/// widened on one side cannot silently leave the other with a name that
/// no longer has its measure.
///
/// A **floor** and not an equality, and this doc said "exactly" until the
/// two numbers were read side by side: a row is 702 and the sheet opens at
/// 1020, because the slack past a row goes to the columns that flex and more
/// of it is more name. What the seam has to stop is the sheet opening
/// *narrower* than the row it holds, which is a name column with nothing left
/// in it — and that is exactly what a floor says.
#[test]
fn the_default_width_is_one_whole_row() {
    let off = Placement::DEFAULT_W - TRAY_PANEL_W;
    assert!(
        off >= 0.0,
        "a row is {TRAY_PANEL_W}, the sheet opens at {} ({off} out)",
        Placement::DEFAULT_W
    );
}

/// And it opens showing half of a ninth row.
///
/// The same seam one axis over, and the half is the whole point: a list
/// cut off at a row boundary looks like a list that ends there.
#[test]
fn the_default_height_shows_half_a_row() {
    let want = TRAY_CHROME_H + TRAY_ROWS * TRAY_ROW_H;
    let off = (Placement::DEFAULT_H - want).abs();
    assert!(
        off <= 1.0,
        "{TRAY_ROWS} rows is {want}, the sheet opens at {} ({off} out)",
        Placement::DEFAULT_H
    );
    // Genuinely half: the list is cut through a row rather than between
    // two, which is what says there is more below.
    let spare = (Placement::DEFAULT_H - TRAY_CHROME_H) % TRAY_ROW_H;
    assert!(
        spare > TRAY_ROW_H * 0.25 && spare < TRAY_ROW_H * 0.75,
        "the bottom row is cut at {spare} of {TRAY_ROW_H}, which reads as a whole one"
    );
}

/// The smallest sheet still has a row in it worth reading.
///
/// Both floors are one row's arithmetic: the width is the fixed columns
/// plus ten characters of name, and the height is the chrome plus two
/// whole rows. A sheet dragged smaller than either is a sheet with no
/// list left in it.
#[test]
fn the_floor_is_a_row_that_can_still_be_read() {
    let fixed = TRAY_PANEL_W - TRAY_NAME_W - TRAY_TYPE_W;
    let ten = 10.0 * TRAY_CH * TRAY_NAME_SIZE;
    assert!(
        (Placement::MIN_W - (fixed + ten)).abs() <= 1.0,
        "ten characters of name is {}, the floor is {}",
        fixed + ten,
        Placement::MIN_W
    );
    let two = TRAY_CHROME_H + 2.0 * TRAY_ROW_H;
    assert!(
        (Placement::MIN_H - two).abs() <= 1.0,
        "two rows is {two}, the floor is {}",
        Placement::MIN_H
    );
}

/// The band never claims more room than the window has.
#[test]
fn the_band_is_what_is_left_above_the_hand() {
    // A window the size the dev harness reports.
    let tall = 1052.0 - EDGE - HAND_ZONE_H;
    assert!(tall > Placement::MIN_H, "the fixture is not exercising it");
    // A window too short for a sheet still gets one: `MIN_H` wins, and a
    // sheet clamped to nothing would be a sheet that is not there.
    let cramped = (200.0f32 - EDGE - HAND_ZONE_H).max(Placement::MIN_H);
    assert!((cramped - Placement::MIN_H).abs() < f32::EPSILON);
}

/// The two bands that reach the panel's corners are cut with the panel's
/// own curve, one pixel in.
///
/// `Overflow::clip()` clips rectangularly in `bevy_ui`, so this is not
/// something the panel can do for its children: a square child paints
/// over the rounded corner it sits in *and* over the arc of the border,
/// which is what the owner saw on 14.09.2026 — a square corner with two
/// straight lines stopping short of each other. The number is derived
/// from [`super::SHEET_R`] rather than typed, so that the two curves
/// cannot drift apart; this is the assertion that the derivation is the
/// concentric one and not merely equal.
#[test]
fn the_head_is_cut_concentrically_with_the_panel() {
    // One pixel of border between the two curves, which is what
    // `spawn_tray`'s panel carries and what `spawn_footer` sits inside.
    assert!(
        (TRAY_HEAD_R - (TRAY_RADIUS - 1.0)).abs() < f32::EPSILON,
        "the head's radius is {TRAY_HEAD_R} inside a {TRAY_RADIUS} panel with \
         a 1 px border, so the two curves are not concentric"
    );
    let source = SOURCE;
    for band in [
        "border_radius: BorderRadius::top(px(TRAY_HEAD_R))",
        "border_radius: BorderRadius::bottom(px(TRAY_HEAD_R))",
    ] {
        assert!(
            source.contains(band),
            "the band spelled `{band}` no longer carries the panel's curve"
        );
    }
}

/// No view asks for a picture bigger than the one the client has.
///
/// The whole cost of the two larger views is here, and it is a cost that
/// has to stay at zero: every row already fetches its art at
/// [`ArtSize::Small`], so drawing it larger costs no texture at all —
/// until a size crosses what that image holds, at which point the honest
/// fix is the next size up and a hundred-card library at
/// [`ArtSize::Normal`] is 133 MB against a 96 MB budget on a phone.
///
/// The bound is stated in *physical* pixels and against the window's own
/// scale, because that is the comparison that means anything: a 73-wide
/// picture at scale 2 is 146 across, which is exactly what Scryfall
/// serves. The cap is allowed to reach past 1:1, and by how much is the
/// number this test pins.
///
/// [`ArtSize::Small`]: baylee_client_core::images::ArtSize::Small
/// [`ArtSize::Normal`]: baylee_client_core::images::ArtSize::Normal
#[test]
fn the_larger_views_stay_inside_the_one_size_the_art_has() {
    use baylee_client_core::images::ArtSize;
    let (art_w, _) = ArtSize::Small.dimensions();
    #[allow(clippy::cast_precision_loss)]
    let art_w = art_w as f32;
    // This machine, and every retina screen: two device pixels to one
    // logical one.
    let scale = 2.0;

    assert!(
        (TRAY_BIG_THUMB_W * scale - art_w).abs() < 0.5,
        "the large list draws {TRAY_BIG_THUMB_W} logical px, which is {} device px against \
         the {art_w} the image has — it is meant to be exactly 1:1",
        TRAY_BIG_THUMB_W * scale
    );
    assert!(
        TRAY_TILE_MAX * scale / art_w < 1.4,
        "a grid tile may grow to {TRAY_TILE_MAX} px, which upscales the art {:.2}× — past \
         about 1.4 the softening is what a player sees, and the answer is not a bigger \
         ArtSize",
        TRAY_TILE_MAX * scale / art_w
    );
    const {
        assert!(
            TRAY_TILE_MAX >= TRAY_BIG_THUMB_W,
            "a tile cannot be capped below the size it starts at"
        );
        // And the detailed row, which is the one that was measured first
        // and must stay under both.
        assert!(TRAY_THUMB_W < TRAY_BIG_THUMB_W);
    }
}

/// The grid fills the sheet at every width the sheet can be dragged to.
///
/// Three measures, all of them the sheet's own: its floor, the width it
/// opens at, and a maximised sheet on this screen. A column count of one
/// at the floor would be a grid that is a list with the words taken out.
///
/// What it packs is the **tile**, chrome and all, exactly as
/// [`spawn_grid`] does — which is the half that was wrong once. Sharing
/// the measure out among pictures and then drawing each of them eight
/// pixels wider puts every full row over its measure by a tile, and
/// `bevy_ui` answers that by wrapping the last one onto a line of its
/// own. Nothing about a zone holding two cards can show it.
#[test]
fn the_grid_fills_the_sheet_at_its_floor_and_at_its_default() {
    use baylee_client_core::browser::Placement;
    let at = |sheet: f32| {
        let (across, tile, air) = grid_across(
            sheet - 2.0 * TRAY_SIDE,
            TRAY_BIG_THUMB_W + TRAY_TILE_CHROME,
            TRAY_TILE_MAX + TRAY_TILE_CHROME,
            TRAY_TILE_GAP,
        );
        #[allow(clippy::cast_precision_loss)]
        let used = across as f32 * tile + (across - 1) as f32 * air;
        (across, tile - TRAY_TILE_CHROME, used)
    };

    let (floor, _, used) = at(Placement::MIN_W);
    assert!(
        floor >= 3,
        "the sheet at its floor shows {floor} tiles across, which is not a grid"
    );
    assert!(used <= Placement::MIN_W - 2.0 * TRAY_SIDE + 0.01);

    let (default, _, used) = at(Placement::DEFAULT_W);
    assert!(
        default > floor,
        "the sheet at {} shows no more tiles than at its floor",
        Placement::DEFAULT_W
    );
    assert!(used <= Placement::DEFAULT_W - 2.0 * TRAY_SIDE + 0.01);

    // A maximised sheet on this machine's window.
    let (wide, _, used) = at(1728.0);
    assert!(wide > default);
    assert!(used <= 1728.0 - 2.0 * TRAY_SIDE + 0.01);

    // The row always *fills* its measure, at every width in between —
    // there is no ragged right edge and no width at which the grid pays
    // for its own gaps twice. Swept rather than sampled, because the two
    // places this can go wrong are the fencepost (n tiles, n-1 gaps) and
    // the step where a column is gained, and both are one pixel wide.
    let mut capped = 0u32;
    for w in (Placement::MIN_W as u16)..=2000 {
        let sheet = f32::from(w);
        let measure = sheet - 2.0 * TRAY_SIDE;
        let (across, art, used) = at(sheet);
        assert!(
            (TRAY_BIG_THUMB_W..=TRAY_TILE_MAX).contains(&art),
            "a sheet of {sheet} draws a {art}-wide picture"
        );
        assert!(used <= measure + 0.01, "{across} tiles overflow {measure}");
        assert!(
            used >= measure - 0.01,
            "a sheet of {sheet} leaves {} px of its row empty, which is a grid paying for \
             a gap it does not have",
            measure - used
        );
        capped += u32::from(art >= TRAY_TILE_MAX);
    }
    // The cap does bite, and it bites in one narrow window: a row of
    // three shares out at most one 81-plus-gap between them, so three
    // columns can reach 100 and four never can — above about a 386-pixel
    // sheet the picture's own floor is what decides every width. That is
    // worth a count rather than a bound, because both halves are
    // load-bearing. A zero here means the cap is unreachable and the
    // slack-into-the-gaps rule is dead code on this panel; a number in
    // the hundreds means the pictures are pinned at 100 and the grid is
    // paying for its width in air instead of in cards.
    assert!(
        (1..=32).contains(&capped),
        "the cap binds at {capped} of the sheet's widths, which is not the narrow window \
         these three numbers describe"
    );
}

/// A tab says how many cards are in it, and says it in the one register
/// the dialog greys.
///
/// Two claims in one, because they are one decision: the count is drawn
/// as an aside rather than as part of the name, and [`dialog_text`]
/// decides that by finding a bracket. A count appended with a separator
/// would read at full ink weight and make every tab look twice as long.
#[test]
fn a_zone_tab_carries_its_count_as_an_aside() {
    let view = ViewBuilder::new(2)
        .with_graveyard(0, vec![printed(1, 0, "Llanowar Elves", 1)])
        .with_graveyard(1, vec![printed(2, 1, "Ponder", 2)])
        .build();
    let mine = zone_label(
        Lang::En,
        BrowseZone::Graveyard(PlayerId::new(0)),
        &view,
        &statics(),
        &Browser::new(),
        None,
    );
    assert_eq!(mine, "Graveyard (1)", "my own pile does not say whose");

    let runs: Vec<_> = bracketed(&mine).collect();
    assert_eq!(
        runs,
        vec![("Graveyard ", false), ("(1)", true)],
        "the count is not in the aside register the dialog greys"
    );

    let theirs = zone_label(
        Lang::En,
        BrowseZone::Graveyard(PlayerId::new(1)),
        &view,
        &statics(),
        &Browser::new(),
        None,
    );
    assert_eq!(
        theirs, "Graveyard · House AI (1)",
        "somebody else's pile says whose, and still counts"
    );
}

/// Builds one footer and reports `(confirm is a control, cancel is drawn)`.
fn choice_footer_controls(it: &baylee_client_core::Interaction) -> (bool, bool) {
    let mut app = App::new();
    let fonts = UiFonts {
        text: Handle::default(),
        medium: Handle::default(),
        bold: Handle::default(),
        italic: Handle::default(),
        medium_italic: Handle::default(),
        serif: Handle::default(),
        serif_italic: Handle::default(),
        icons: Handle::default(),
        mana: Handle::default(),
        signs: Handle::default(),
    };
    let mut queue = bevy::ecs::world::CommandQueue::default();
    let foot = {
        let mut commands = Commands::new(&mut queue, app.world());
        spawn_footer(
            &mut commands,
            &fonts,
            Lang::En,
            Some(it),
            &baylee_client_core::test_support::ViewBuilder::new(2).build(),
            &SaidKeys::default(),
        )
        .expect("a question has one")
    };
    queue.apply(app.world_mut());
    let kids: Vec<_> = app
        .world()
        .entity(foot)
        .get::<Children>()
        .expect("a footer has buttons")
        .iter()
        .collect();
    let lit = kids
        .iter()
        .any(|e| app.world().entity(*e).contains::<PromptButton>());
    let out = kids
        .iter()
        .any(|e| app.world().entity(*e).contains::<TrayNone>());
    (lit, out)
}

/// The footer is exactly what the question allows, and nothing more.
///
/// Three claims, one per state, and they are the whole of §6's footer.
/// **Confirm is a control only when the answer is complete** — an unlit
/// one carries no `Button` at all, for the reason a pinned zone tab
/// carries none: a thing that lights under the pointer and then refuses
/// the click is worse than one that never invited it. And **Cancel is
/// drawn only when the minimum is zero**, because there is no cancel on
/// the wire: it is `Interaction::confirm` sending an empty answer, so a
/// question that will not take one has no way out to offer.
#[test]
fn the_footer_offers_only_what_the_question_allows() {
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_engine::choice::{ChoicePrompt, Pending};

    fn face_down(options: Vec<ObjectId>) -> baylee_client_core::Interaction {
        baylee_client_core::Interaction::new(
            Pending::ChooseCards {
                player: PlayerId::new(0),
                options,
                min: 0,
                max: 1,
                prompt: ChoicePrompt::CastFaceDown {
                    x: 2,
                    paid: [0, 2, 0, 0, 0, 0],
                    fixed_cost: baylee_core::mana::ManaCost::default(),
                },
                total: None,
            },
            PlayerId::new(0),
        )
    }

    fn asked(min: u8, picks: &[u32]) -> baylee_client_core::Interaction {
        let mut it = baylee_client_core::Interaction::new(
            Pending::ChooseCards {
                player: PlayerId::new(0),
                options: (1..4).map(|n| ObjectId::new(n, 0)).collect(),
                min,
                max: 3,
                prompt: ChoicePrompt::SearchLibrary,
                total: None,
            },
            PlayerId::new(0),
        );
        for id in picks {
            it.toggle(ObjectId::new(*id, 0));
        }
        it
    }

    assert_eq!(
        choice_footer_controls(&asked(1, &[])),
        (false, false),
        "an incomplete answer offered a Confirm, or a way out that does \
         not exist"
    );
    assert_eq!(
        choice_footer_controls(&asked(1, &[1])),
        (true, false),
        "a complete answer could not be sent"
    );
    assert_eq!(
        choice_footer_controls(&asked(0, &[])),
        (false, true),
        "taking none has its own button, and Confirm waits for a card"
    );
    assert_eq!(
        choice_footer_controls(&asked(0, &[1])),
        (true, true),
        "a card taken, or none after all"
    );
    let mut mask = face_down(vec![ObjectId::new(1, 0)]);
    assert_eq!(
        choice_footer_controls(&mask),
        (false, true),
        "one explicit decline without a selected card"
    );
    mask.toggle(ObjectId::new(1, 0));
    assert_eq!(
        choice_footer_controls(&mask),
        (true, true),
        "cast selected card or explicitly decline"
    );
    let empty_mask = face_down(vec![]);
    assert_eq!(
        choice_footer_controls(&empty_mask),
        (true, false),
        "nothing it could cast is acknowledged with one button"
    );
    let inspect = baylee_client_core::Interaction::new(
        Pending::ChooseCards {
            player: PlayerId::new(0),
            options: vec![ObjectId::new(1, 0)],
            min: 0,
            max: 0,
            prompt: ChoicePrompt::LookAtHand,
            total: None,
        },
        PlayerId::new(0),
    );
    assert_eq!(
        choice_footer_controls(&inspect),
        (true, false),
        "inspection has one acknowledgement, no duplicate cancel"
    );
}

/// W2's whole claim, written as an order: the veil goes over what answers
/// nothing and under everything that does.
///
/// One assertion rather than five literals in four files, because that is
/// the failure it guards. A `ZIndex` is local to a parent's children, so
/// these five mean something only *against each other* — a veil written
/// as a 3 beside a prompt slip that had never been given a number at all
/// is a dim drawn over the sentence stating the question.
///
/// In `const` blocks, so the order is checked when the crate is *built*
/// and not when its tests are run. It is still a named test because the
/// rule wants somewhere to be written down in words, and because a
/// constant that silently stopped being compared would be no rule at all.
#[test]
fn the_veil_lies_over_the_table_and_under_the_question() {
    const {
        assert!(
            Z_STACK < Z_VEIL && Z_HAND < Z_VEIL,
            "the stack and the hand answer nothing here and go dark with the table"
        );
        assert!(
            Z_VEIL < Z_LEDGE,
            "the ledge carries the question, and a dimmed question is one a player is told not to answer"
        );
        assert!(
            Z_LEDGE < Z_SHEET,
            "the dialog is what the question is about"
        );
        assert!(
            Z_SHEET < Z_PREVIEW,
            "a card held up to the light is held over whatever raised it"
        );
    }
}

/// The fade rises to exactly the veil's own alpha and falls back to
/// nothing — and it survives the rebuild that every tick of a checkbox
/// causes, which is the whole reason the number is not on the node.
#[test]
fn the_veil_rises_while_the_question_stands_and_falls_when_it_is_answered() {
    use baylee_client_core::test_support::{ViewBuilder, printed};
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_engine::choice::{ChoicePrompt, Pending};
    use std::time::Duration;

    fn tick(app: &mut App) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();
    }
    fn alpha(app: &mut App) -> f32 {
        let mut found = app
            .world_mut()
            .query_filtered::<&BackgroundColor, With<TableVeil>>();
        found.iter(app.world()).next().expect("a veil").0.alpha()
    }
    fn raise(app: &mut App) {
        let mut queue = bevy::ecs::world::CommandQueue::default();
        {
            let mut commands = Commands::new(&mut queue, app.world());
            spawn_veil(&mut commands);
        }
        queue.apply(app.world_mut());
    }

    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<Veil>()
        .init_resource::<crate::Duel>()
        .add_systems(Update, dim_the_table);
    raise(&mut app);
    assert!(alpha(&mut app).abs() < 1e-6, "it is spawned clear");

    // A search, through the same door the client uses: cards shown, every
    // answer among them.
    let view = ViewBuilder::new(2)
        .with_looking_at((10..13).map(|s| printed(s, 0, "Forest", 1)).collect())
        .build();
    let search = baylee_client_core::Interaction::new(
        Pending::ChooseCards {
            player: PlayerId::new(0),
            options: (10..13).map(|n| ObjectId::new(n, 0)).collect(),
            min: 1,
            max: 1,
            prompt: ChoicePrompt::SearchLibrary,
            total: None,
        },
        PlayerId::new(0),
    );
    app.world_mut()
        .resource_mut::<crate::Duel>()
        .browser
        .follow(&view, Some(&search));
    for _ in 0..3 {
        tick(&mut app);
    }
    let rising = alpha(&mut app);
    assert!(
        rising > 0.0 && rising < palette::TABLE_VEIL.alpha(),
        "three frames in it should be on its way and not there yet: {rising}"
    );

    // A tick of a checkbox rebuilds the whole overlay, veil included.
    let standing: Vec<_> = {
        let mut found = app.world_mut().query_filtered::<Entity, With<TableVeil>>();
        found.iter(app.world()).collect()
    };
    for entity in standing {
        app.world_mut().entity_mut(entity).despawn();
    }
    raise(&mut app);
    tick(&mut app);
    assert!(
        alpha(&mut app) > rising,
        "the rebuilt veil started again from nothing — the fade is on the \
         node instead of in `Veil`"
    );

    for _ in 0..60 {
        tick(&mut app);
    }
    assert!(
        (alpha(&mut app) - palette::TABLE_VEIL.alpha()).abs() < 1e-4,
        "it settles at the veil's own alpha, not a hair under it"
    );

    // Answered. The number falls whether or not a node is left to paint.
    app.world_mut().resource_mut::<crate::Duel>().browser = Browser::new();
    for _ in 0..60 {
        tick(&mut app);
    }
    assert!(
        alpha(&mut app).abs() < 1e-6,
        "and is clear again for the next one"
    );
}

/// Every rule about the dialog's source is read off [`SOURCE`], so a file
/// missing there is one no such rule holds in.
#[test]
fn the_source_is_every_file_of_the_dialog() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/hud/tray");
    let mut read = 0;
    for entry in std::fs::read_dir(folder).expect("the dialog's folder") {
        let path = entry.expect("an entry of it").path();
        if path.extension().is_none_or(|kind| kind != "rs") || path.ends_with("tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a source file");
        assert!(
            SOURCE.contains(&text),
            "{} is not in SOURCE",
            path.display()
        );
        read += 1;
    }
    assert!(read > 10, "only {read} files read");
}

/// Nothing on the dialog is drawn in the teal the redesign retires.
///
/// `palette::ACCENT` is what "this is asking you something" used to be
/// said in, and §1 gives that job to candle at two energies. The check is
/// on the source because what is being held is a rule about the whole
/// file, not about one node — and it is the counterpart of
/// `the_sheet_writes_no_letters_in_brass`, which holds the same kind of
/// rule over the two parchment surfaces.
#[test]
fn the_dialog_says_nothing_in_teal() {
    // Assembled rather than written out, or the needle is in the
    // haystack and this test fails on its own source line.
    let teal = format!("palette::{}", "ACCENT");
    for line in SOURCE.lines() {
        let code = line.split("//").next().unwrap_or(line);
        assert!(
            !code.contains(&teal),
            "the accent is the teal §1 retires: {line}"
        );
    }
}

/// A row is lit by the predicate the table lights the same card by, in the
/// hand's two colours (#242).
///
/// Two halves because they are two joins: [`pile_reach`] is what the sheet's
/// rebuild gate compares and what its rows read, and [`light_thumb`] is the
/// colour each answer becomes. A sheet that drew every row indigo passes the
/// first and fails the second; one that asked a different question than the
/// felt fails the first.
#[test]
fn a_row_is_lit_by_the_offer_the_table_draws() {
    use crate::flashback_reach_tests::{BURIED, buried, table};

    assert_eq!(
        pile_reach(&table(1, vec![buried(0, "Opt", Some("{U}"))])),
        vec![(BURIED, crate::Reach::Taps)],
        "Opt with Snapcaster's flashback on it, and one land to pay"
    );
    assert!(
        pile_reach(&table(1, vec![buried(0, "Opt", None)])).is_empty(),
        "and without it, a card nobody offers"
    );

    let mut world = World::new();
    let offered = world.spawn_empty().id();
    let taps = world.spawn_empty().id();
    let dark = world.spawn_empty().id();
    let dialled = world.spawn_empty().id();
    let mut queue = bevy::ecs::world::CommandQueue::default();
    {
        let mut commands = Commands::new(&mut queue, &world);
        light_thumb(&mut commands, dialled, Some(crate::Reach::AtThisX));
        light_thumb(&mut commands, offered, Some(crate::Reach::Offered));
        light_thumb(&mut commands, taps, Some(crate::Reach::Taps));
        light_thumb(&mut commands, dark, None);
    }
    queue.apply(&mut world);
    let tint = |entity: Entity| {
        world
            .get::<BoxShadow>(entity)
            .map(|shadow| shadow.0[0].color.with_alpha(1.0))
    };
    assert_eq!(tint(offered), Some(palette::ACTIVE), "the engine's gold");
    assert_eq!(tint(taps), Some(palette::REACHABLE), "this client's indigo");
    assert_eq!(tint(dark), None);
    assert_eq!(
        tint(dialled),
        Some(palette::CANDLE),
        "a question's own colour: a target at the X on the dial"
    );
}

/// Postmortem Lunge's X is dialled over the graveyard it reaches into, and
/// the sheet's rows light what the number would take ([`crate::xpreview`]).
#[test]
fn a_row_is_lit_when_the_x_on_the_dial_would_take_it() {
    let (duel, small, large) = crate::xpreview::tests::lunge(1);
    assert_eq!(pile_reach(&duel), vec![(small, crate::Reach::AtThisX)]);
    let (duel, ..) = crate::xpreview::tests::lunge(4);
    assert_eq!(pile_reach(&duel), vec![(large, crate::Reach::AtThisX)]);
}

#[test]
fn target_context_wraps_and_keeps_mana_symbols_in_the_mana_font() {
    let mut app = App::new();
    let mut assets = Assets::<Font>::default();
    let mana = assets.add(Font::from_bytes(
        include_bytes!("../../../../baylee-client/assets/fonts/mana.ttf").to_vec(),
    ));
    let fonts = UiFonts {
        text: Handle::default(),
        medium: Handle::default(),
        bold: Handle::default(),
        italic: Handle::default(),
        medium_italic: Handle::default(),
        serif: Handle::default(),
        serif_italic: Handle::default(),
        icons: Handle::default(),
        mana: mana.clone(),
        signs: Handle::default(),
    };
    let line = target_context_line(
        &mut app.world_mut().commands(),
        &fonts,
        "Eine sehr lange Zielerklärung: Bezahle {1}{R} und {T}, um die Fähigkeit zu aktivieren.",
    );
    app.world_mut().flush();
    let node = app.world().get::<Node>(line).unwrap();
    assert_eq!(node.width, percent(100));
    assert_eq!(node.flex_wrap, bevy::ui::FlexWrap::Wrap);
    let mut texts = app.world_mut().query::<(&Text, &TextFont, &TextLayout)>();
    let mut marks = 0;
    for (text, font, layout) in texts.iter(app.world()) {
        assert!(!text.0.contains('{'));
        if font.font == bevy::text::FontSource::Handle(mana.clone()) {
            marks += 1;
        } else {
            assert_ne!(layout.linebreak, bevy::text::LineBreak::NoWrap);
        }
    }
    assert_eq!(marks, 3);
}

/// A copy's "choose new targets" question, `index` of `of`, with one graveyard
/// card on offer.
fn a_retarget_question() -> baylee_client_core::Interaction {
    use baylee_core::ids::{DamageSourceRef, ObjectId};
    use baylee_engine::choice::{Pending, TargetPrompt};
    let source = DamageSourceRef {
        object: ObjectId::new(7, 0),
        version: 1,
    };
    baylee_client_core::Interaction::new(
        Pending::ChooseTargets {
            player: PlayerId::new(0),
            options: vec![source.object],
            player_options: vec![],
            min: 0,
            max: 1,
            reason: TargetPrompt::Retarget {
                current: baylee_view::TargetRef::Object(source),
                index: 0,
                of: 1,
            },
        },
        PlayerId::new(0),
    )
}

#[test]
fn asking_for_stack_targets_keeps_short_and_long_lists_centred() {
    use baylee_client_core::Interaction;
    use baylee_engine::choice::{Pending, TargetPrompt};

    let player = PlayerId::new(0);
    for (count, compact) in [(1, true), (5, false)] {
        let view = ViewBuilder::new(2)
            .with_stack((1..=count).map(|id| printed(id, 0, "Spell", 1)).collect())
            .build();
        let question = Interaction::new(
            Pending::ChooseTargets {
                player,
                options: view.stack.iter().map(|spell| spell.id).collect(),
                player_options: vec![],
                min: 1,
                max: 1,
                reason: TargetPrompt::Targets,
            },
            player,
        );
        let mut browser = Browser::new();
        browser.follow(&view, Some(&question));
        assert!(browser.answers_here(Some(&question)));
        assert_eq!(browser.compact_targets(&view, Some(&question)), compact);
        for width in [1280.0, 1728.0] {
            let band = band_in(Vec2::new(width, 960.0));
            let stack_clear = super::super::stack::STACK_PANEL_W + 24.0;
            for clearance in [0.0, stack_clear] {
                let (place, _) = tray_placement(
                    None,
                    &browser,
                    Some(&question),
                    &view,
                    band,
                    (clearance, None),
                    None,
                );
                assert!((place.left + place.width / 2.0 - width / 2.0).abs() < 0.01);
                assert!(place.left + place.width <= width - clearance + 0.01);
            }
        }
    }
}

/// Reports 01a266f2 and 01a2667b, after the stack panel became free (0.4.1):
/// a question's sheet stands at the window's centre wherever the panel is;
/// one it would lie over it steps aside from by the least that clears it,
/// and only where neither side has the room does it stay centred over it.
#[test]
#[allow(clippy::too_many_lines)] // one sheet and a panel in every place
fn a_question_s_sheet_steps_aside_from_a_stack_panel_put_anywhere() {
    use baylee_client_core::Interaction;
    use baylee_engine::choice::{Pending, TargetPrompt};

    let player = PlayerId::new(0);
    let view = ViewBuilder::new(2)
        .with_stack((1..=5).map(|id| printed(id, 0, "Spell", 1)).collect())
        .build();
    let question = Interaction::new(
        Pending::ChooseTargets {
            player,
            options: view.stack.iter().map(|spell| spell.id).collect(),
            player_options: vec![],
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        player,
    );
    let mut browser = Browser::new();
    browser.follow(&view, Some(&question));
    assert!(browser.for_choice());
    let width = 1728.0;
    let band = band_in(Vec2::new(width, 960.0));
    let panel_w = super::super::stack::STACK_PANEL_W;
    let at = |left: f32| Some(Rect::new(left, 0.0, left + panel_w, 400.0));
    let place = |panel| {
        tray_placement(
            None,
            &browser,
            Some(&question),
            &view,
            band,
            (0.0, panel),
            None,
        )
        .0
    };
    let centred = place(None);
    let centre = |p: Placement| p.left + p.width / 2.0;
    assert!((centre(centred) - width / 2.0).abs() < 0.01);
    let clear_of = |p: Placement, panel: Option<Rect>| {
        let panel = panel.unwrap();
        p.left + p.width <= panel.min.x || p.left >= panel.max.x
    };

    // At the window's left edge on a wide window, clear of the sheet:
    // nothing moves.
    let wide = 2560.0;
    let wide_band = band_in(Vec2::new(wide, 960.0));
    let on_wide = |panel| {
        tray_placement(
            None,
            &browser,
            Some(&question),
            &view,
            wide_band,
            (0.0, panel),
            None,
        )
        .0
    };
    assert_eq!(on_wide(at(12.0)), on_wide(None));
    // There on this window its last pixels lie under the sheet, which steps
    // right just past it.
    let left_edge = at(12.0);
    let stepped = place(left_edge);
    assert!(clear_of(stepped, left_edge));
    assert!((stepped.left - (12.0 + panel_w + ASIDE_GAP)).abs() < 0.01);
    // Over the sheet's right half: the sheet steps left, as little as it
    // must, and keeps its size.
    let wide_centred = on_wide(None);
    let right_half = at(wide / 2.0 + 100.0);
    let stepped = on_wide(right_half);
    assert!(clear_of(stepped, right_half));
    assert!(stepped.left < wide_centred.left);
    assert_eq!(
        (stepped.width, stepped.top, stepped.height),
        (wide_centred.width, wide_centred.top, wide_centred.height)
    );
    assert!((stepped.left + stepped.width - (wide / 2.0 + 100.0 - ASIDE_GAP)).abs() < 0.01);
    // Over its left half: it steps right.
    let left_half = at(wide / 2.0 - 100.0 - panel_w);
    let stepped = on_wide(left_half);
    assert!(clear_of(stepped, left_half) && stepped.left > wide_centred.left);
    // Below the sheet's foot it covers nothing.
    let low = Some(Rect::new(
        width / 2.0,
        centred.top + centred.height + 1.0,
        width / 2.0 + panel_w,
        band.1,
    ));
    assert_eq!(place(low), centred);
    // In the window's middle, with no room on either side, it stays centred.
    let narrow_band = band_in(Vec2::new(1280.0, 960.0));
    let narrow = tray_placement(
        None,
        &browser,
        Some(&question),
        &view,
        narrow_band,
        (
            0.0,
            Some(Rect::new(
                640.0 - panel_w / 2.0,
                0.0,
                640.0 + panel_w / 2.0,
                400.0,
            )),
        ),
        None,
    )
    .0;
    assert!((centre(narrow) - 640.0).abs() < 0.01);
    // A sheet the player opened by hand keeps where they put it.
    let mut by_hand = Browser::new();
    by_hand.open_at(BrowseZone::Graveyard(player));
    let stored = Placement {
        left: width / 2.0,
        top: 40.0,
        width: 600.0,
        height: 500.0,
    };
    let (kept, _) = tray_placement(
        None,
        &by_hand,
        None,
        &view,
        band,
        (0.0, right_half),
        Some(stored),
    );
    assert_eq!(kept.left, stored.left);
}

/// Report 03: the lit Confirm under a retarget's rows carries the question's
/// own identity, so `matches_decision_id` lets its press through. Before the
/// fix the footer built it with `decision_id: None`, which never matches the
/// `Some(DecisionId::Retarget { .. })` of a versioned question: the button
/// lit, was pressed, and was dropped as stale.
#[test]
fn a_retarget_footers_confirm_carries_the_questions_own_identity() {
    let it = a_retarget_question();
    assert!(
        it.decision_id().is_some(),
        "a retarget is a versioned question, which is what made None wrong"
    );
    assert!(
        it.can_confirm(),
        "a copy may keep its targets: the button is lit"
    );
    let mut app = App::new();
    let fonts = UiFonts {
        text: Handle::default(),
        medium: Handle::default(),
        bold: Handle::default(),
        italic: Handle::default(),
        medium_italic: Handle::default(),
        serif: Handle::default(),
        serif_italic: Handle::default(),
        icons: Handle::default(),
        mana: Handle::default(),
        signs: Handle::default(),
    };
    let mut queue = bevy::ecs::world::CommandQueue::default();
    {
        let mut commands = Commands::new(&mut queue, app.world());
        spawn_footer(
            &mut commands,
            &fonts,
            Lang::En,
            Some(&it),
            &baylee_client_core::test_support::ViewBuilder::new(2).build(),
            &SaidKeys::default(),
        )
        .expect("a question has a footer");
    }
    queue.apply(app.world_mut());
    let mut buttons = app.world_mut().query::<&PromptButton>();
    let confirms: Vec<_> = buttons
        .iter(app.world())
        .filter(|b| b.action == PromptAction::Confirm)
        .collect();
    assert_eq!(confirms.len(), 1, "one lit Confirm");
    assert_eq!(confirms[0].decision_id, it.decision_id());
    assert!(
        confirms[0].matches_decision_id(it.decision_id()),
        "the press is for this very question, and goes through"
    );

    // The trap, pinned: a Confirm that carries no identity is dropped as
    // stale by the same question.
    let stale = PromptButton {
        decision_id: None,
        action: PromptAction::Confirm,
    };
    assert!(!stale.matches_decision_id(it.decision_id()));
}

/// Tabs and grid group headings share this label, including its choice count.
#[test]
fn search_zone_labels_count_eligible_cards_but_manual_labels_count_the_inspection() {
    use baylee_engine::choice::{ChoicePrompt, Pending};

    let view = ViewBuilder::new(2)
        .with_looking_at(
            (10..17)
                .map(|id| printed(id, 0, "Inspected card", 1))
                .collect(),
        )
        .build();
    let statics = statics();
    for count in [3, 1, 0] {
        let it = baylee_client_core::Interaction::new(
            Pending::ChooseCards {
                player: view.seat,
                options: view
                    .looking_at
                    .iter()
                    .take(count)
                    .map(|card| card.id)
                    .collect(),
                min: 0,
                max: 1,
                prompt: ChoicePrompt::SearchLibrary,
                total: None,
            },
            view.seat,
        );
        let mut browser = Browser::new();
        browser.follow(&view, Some(&it));
        assert_eq!(
            zone_label(
                Lang::En,
                BrowseZone::Looking,
                &view,
                &statics,
                &browser,
                Some(&it)
            ),
            format!("Shown ({count})")
        );
        let mut manual = Browser::new();
        manual.open_at(BrowseZone::Looking);
        assert_eq!(
            zone_label(
                Lang::En,
                BrowseZone::Looking,
                &view,
                &statics,
                &manual,
                Some(&it)
            ),
            "Shown (7)"
        );
    }
}

/// Cards The Holodeck lets the seat play at priority are not "shown".
#[test]
fn cards_offered_from_outside_the_game_have_a_tab_of_that_name() {
    use baylee_engine::choice::{LegalActions, Pending};

    let view = ViewBuilder::new(2)
        .with_looking_at(vec![printed(10, 0, "Grizzly Bears", 1)])
        .build();
    let it = baylee_client_core::Interaction::new(
        Pending::Priority {
            player: view.seat,
            legal: Box::new(LegalActions::default()),
        },
        view.seat,
    );
    let mut browser = Browser::new();
    browser.open_at(BrowseZone::Looking);
    for (lang, says) in [
        (Lang::En, "Outside the game (1)"),
        (Lang::De, "Außerhalb der Partie (1)"),
    ] {
        assert_eq!(
            zone_label(
                lang,
                BrowseZone::Looking,
                &view,
                &statics(),
                &browser,
                Some(&it)
            ),
            says
        );
    }
}

fn spawn_test_tray(app: &mut App, view: &PlayerView, syntax_open: bool) -> Entity {
    let place = Placement::centred(band_in(Vec2::new(1280.0, 720.0)));
    spawn_test_sheet(app, view, syntax_open, place, None)
}

/// The same, with the sheet of the triggers the duel is asked to order where
/// it is told how that stands.
pub(super) fn spawn_test_sheet(
    app: &mut App,
    view: &PlayerView,
    syntax_open: bool,
    place: Placement,
    stand: Option<triggers::Stand>,
) -> Entity {
    bevy::tasks::IoTaskPool::get_or_init(Default::default);
    if app.world().get_resource::<Assets<Image>>().is_none() {
        app.init_asset::<Image>();
    }
    let fonts = UiFonts::default();
    let asset_server = app.world().resource::<AssetServer>().clone();
    let mut images = Assets::<Image>::default();
    let mut textures = CardTextures::new(&mut images, 1024 * 1024);
    let faces_texts = crate::cardtext::CardTexts::default();
    let faces_mode = crate::face::FaceMode::default();
    let faces_settings = crate::settings::ClientSettings::default();
    let widths = crate::face::Widths::of(None);
    let faces = crate::hud::FaceCtx {
        view: Some(view),
        texts: &faces_texts,
        mode: &faces_mode,
        settings: &faces_settings,
        widths,
    };
    let mut queue = bevy::ecs::world::CommandQueue::default();
    let built = {
        let duel_ref = app.world().resource::<crate::Duel>();
        let mut commands = Commands::new(&mut queue, app.world());
        spawn::spawn_tray(
            &mut commands,
            Lang::En,
            &duel_ref.browser,
            view,
            duel_ref.interaction.as_ref(),
            duel_ref.statics.as_ref().unwrap(),
            &mut textures,
            &asset_server,
            &fonts,
            &faces,
            None,
            place,
            false,
            (
                ViewMode::Detailed,
                syntax_open,
                (super::super::TOP_CLEAR, super::super::HAND_ZONE_H),
            ),
            0.0,
            &[],
            None,
            None,
            duel_ref.trigger_sheet.as_ref().zip(stand),
            &SaidKeys::default(),
        )
    };
    queue.apply(app.world_mut());
    built
}

#[test]
fn question_circle_glyph_and_tray_split_buttons_match_height() {
    assert_eq!(glyph::QUESTION_CIRCLE, '\u{f059}');
    let awesome = swash::FontRef::from_index(
        include_bytes!("../../../../baylee-client/assets/fonts/fa-solid-900.ttf"),
        0,
    )
    .expect("shipped Font Awesome face");
    assert_ne!(
        awesome.charmap().map(glyph::QUESTION_CIRCLE),
        0,
        "QUESTION_CIRCLE must exist in fa-solid-900.ttf"
    );

    let view = ViewBuilder::new(2)
        .with_graveyard(0, vec![printed(10, 0, "Lightning Bolt", 1)])
        .build();
    let mut app = App::new();
    app.add_plugins(AssetPlugin::default());
    let mut duel = crate::Duel {
        statics: Some(statics()),
        view: Some(view.clone()),
        ..Default::default()
    };
    duel.browser
        .open_at(BrowseZone::Graveyard(PlayerId::new(0)));
    app.insert_resource(duel);
    let _root = spawn_test_tray(&mut app, &view, false);

    let view_nodes: Vec<(ViewMode, Node)> = app
        .world_mut()
        .query::<(&TrayView, &Node)>()
        .iter(app.world())
        .map(|(v, n)| (v.mode, n.clone()))
        .collect();
    assert_eq!(view_nodes.len(), 3);
    for (mode, node) in &view_nodes {
        assert_eq!(node.height, percent(100), "{mode:?} must fill TRAY_CTRL_H");
        assert_eq!(node.width, px(TRAY_CTRL_H));
    }
}

#[test]
fn tray_syntax_help_inserts_example_without_stealing_typing() {
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::backend::HitData;
    use bevy::picking::pointer::{Location, PointerButton, PointerId};
    use bevy::window::WindowRef;

    let view = ViewBuilder::new(2)
        .with_graveyard(0, vec![printed(10, 0, "Lightning Bolt", 1)])
        .build();
    let mut app = App::new();
    app.add_plugins(AssetPlugin::default());
    let mut duel = crate::Duel {
        statics: Some(statics()),
        view: Some(view.clone()),
        ..Default::default()
    };
    duel.browser
        .open_at(BrowseZone::Graveyard(PlayerId::new(0)));
    duel.browser.start_typing();
    app.insert_resource(duel);

    let root = spawn_test_tray(&mut app, &view, false);
    let help = app
        .world_mut()
        .query_filtered::<Entity, With<TraySyntaxHelp>>()
        .single(app.world())
        .expect("TraySyntaxHelp `?` button exists in filter bar");
    let click = |app: &mut App, entity: Entity| {
        let ev = crate::test_pointer::aim(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::Window(
                    WindowRef::Primary
                        .normalize(Some(Entity::PLACEHOLDER))
                        .unwrap(),
                ),
                position: Vec2::ZERO,
            },
            crate::test_pointer::Click {
                button: PointerButton::Primary,
                hit: HitData::new(entity, 0.0, None, None),
                duration: std::time::Duration::ZERO,
                count: 1,
            },
            entity,
        );
        app.world_mut().trigger(ev);
        app.world_mut().flush();
    };
    click(&mut app, help);
    assert!(
        app.world()
            .get_resource::<TraySyntax>()
            .is_some_and(|s| s.open),
        "clicking `?` opens TraySyntax"
    );
    assert!(
        app.world().resource::<crate::Duel>().browser.is_typing(),
        "`?` click must not steal typing state"
    );

    app.world_mut().entity_mut(root).despawn();
    let _rebuilt = spawn_test_tray(&mut app, &view, true);
    let example_row = app
        .world_mut()
        .query_filtered::<(Entity, &Children), With<UiButton>>()
        .iter(app.world())
        .find_map(|(entity, kids)| {
            kids.iter().find_map(|k| {
                app.world()
                    .get::<Text>(k)
                    .filter(|t| t.0 == "t:creature")
                    .map(|_| entity)
            })
        })
        .expect("syntax help sheet lists `t:creature`");
    click(&mut app, example_row);
    assert_eq!(
        app.world().resource::<crate::Duel>().browser.filter(),
        "t:creature"
    );
    assert!(
        app.world()
            .get_resource::<TraySyntax>()
            .is_some_and(|s| !s.open),
        "choosing an example closes TraySyntax"
    );
}

#[test]
fn veil_and_tray_reveal_stay_quiet_at_rest() {
    use std::time::Duration;

    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<Veil>()
        .insert_resource(TrayReveal {
            t: 1.0,
            closing: false,
            to_tray: false,
        })
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::Duel>()
        .add_systems(Update, (dim_the_table, reveal_tray));

    let veil = app
        .world_mut()
        .spawn((TableVeil, BackgroundColor(Color::NONE)))
        .id();
    let frame = app
        .world_mut()
        .spawn((TrayPanel, Node::default(), UiTransform::default()))
        .id();

    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(16));
    app.update();
    let tick = app.world().read_change_tick();
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(16));
    app.update();
    let now = app.world().read_change_tick();

    let w = app.world();
    let changed = w
        .resource_ref::<Veil>()
        .last_changed()
        .is_newer_than(tick, now)
        || w.resource_ref::<TrayReveal>()
            .last_changed()
            .is_newer_than(tick, now)
        || w.entity(veil)
            .get_ref::<BackgroundColor>()
            .unwrap()
            .last_changed()
            .is_newer_than(tick, now)
        || w.entity(frame)
            .get_ref::<UiTransform>()
            .unwrap()
            .last_changed()
            .is_newer_than(tick, now);
    assert!(
        !changed,
        "at rest neither `Veil`, `TrayReveal`, nor their UI nodes may be marked changed"
    );
}

#[test]
fn footer_buttons_share_width_symmetrically_and_hover_hint_explains_unready_confirm() {
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_engine::choice::{ChoicePrompt, Pending};

    let build = |min: u8| {
        let it = baylee_client_core::Interaction::new(
            Pending::ChooseCards {
                player: PlayerId::new(0),
                options: vec![ObjectId::new(1, 0), ObjectId::new(2, 0)],
                min,
                max: 2,
                prompt: ChoicePrompt::SearchLibrary,
                total: None,
            },
            PlayerId::new(0),
        );
        let mut app = App::new();
        let fonts = UiFonts::default();
        let view = ViewBuilder::new(2).build();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let foot = {
            let mut commands = Commands::new(&mut queue, app.world());
            spawn_footer(
                &mut commands,
                &fonts,
                Lang::En,
                Some(&it),
                &view,
                &SaidKeys::default(),
            )
            .unwrap()
        };
        queue.apply(app.world_mut());
        (app, foot)
    };

    let (app, foot) = build(0);
    assert_eq!(app.world().get::<Node>(foot).unwrap().width, percent(100));
    let kids: Vec<Entity> = app.world().get::<Children>(foot).unwrap().iter().collect();
    assert_eq!(kids.len(), 2, "[Confirm | None] row");
    for kid in kids {
        let node = app.world().get::<Node>(kid).unwrap();
        assert!((node.flex_grow - 1.0).abs() < f32::EPSILON);
        assert_eq!(node.flex_basis, px(0));
    }

    let (app, unready_foot) = build(1);
    let kids: Vec<Entity> = app
        .world()
        .get::<Children>(unready_foot)
        .unwrap()
        .iter()
        .collect();
    assert_eq!(kids.len(), 1);
    let confirm = kids[0];
    assert!(app.world().get::<PromptButton>(confirm).is_none());
    assert!(app.world().get::<UiButton>(confirm).is_none());
    let hint = app
        .world()
        .get::<crate::hud::Hint>(confirm)
        .expect("disabled Confirm carries a hover Hint");
    assert!(!hint.0.is_empty());
}

/// Where the answer has to reach a sum, a button held back says how much is
/// missing, not "Confirm"; once the sum is reached it is Confirm again.
#[test]
fn a_confirm_held_back_for_a_sum_says_what_is_missing() {
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_engine::choice::{CardTotal, ChoicePrompt, Measure, Pending};

    let mut it = baylee_client_core::Interaction::new(
        Pending::ChooseCards {
            player: PlayerId::new(0),
            options: vec![ObjectId::new(1, 0), ObjectId::new(2, 0)],
            min: 1,
            max: 2,
            prompt: ChoicePrompt::CollectEvidence { mana_value: 6 },
            total: Some(CardTotal {
                of: Measure::ManaValue,
                weights: vec![4, 2],
                at_least: Some(6),
                at_most: None,
            }),
        },
        PlayerId::new(0),
    );
    let said = |it: &baylee_client_core::Interaction| -> String {
        let mut app = App::new();
        let view = ViewBuilder::new(2).build();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        {
            let mut commands = Commands::new(&mut queue, app.world());
            let fonts = UiFonts::default();
            spawn_footer(
                &mut commands,
                &fonts,
                Lang::En,
                Some(it),
                &view,
                &SaidKeys::default(),
            )
            .expect("a question has a footer");
        }
        queue.apply(app.world_mut());
        let world = app.world_mut();
        world
            .query::<&TextSpan>()
            .iter(world)
            .map(|span| span.0.as_str())
            .collect()
    };
    assert_eq!(said(&it), "6 more needed");
    it.toggle(ObjectId::new(1, 0));
    assert_eq!(said(&it), "2 more needed");
    it.toggle(ObjectId::new(2, 0));
    assert_eq!(said(&it), "Confirm");
}

/// Report 01a23111: after submitting a trigger-ordering choice while an
/// opponent holds priority over the stack, the choice-opened Zone Browser must
/// close. While the question stands, the open stack leaves its centre fixed.
/// The stack's ability rows show their source artwork when inspected.
#[test]
fn trigger_order_dialog_stays_centred_and_closes_after_the_answer() {
    use baylee_core::ids::{CardIndex, ObjectId, PlayerId, PrintRef};
    use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt, Pending};
    use baylee_view::{CardIdentity, OrderedTrigger, RulesFace, StackItem};

    let mut source = baylee_client_core::test_support::printed(10, 0, "Wartime Protestors", 1);
    source.card = Some(CardIdentity {
        index: CardIndex::new(500),
        print: PrintRef::new(1),
        face: 0,
    });
    let mut ability = baylee_client_core::test_support::token(20, 0, "Wartime Protestors", 0, 0);
    ability.token = None;
    ability.stack_item = Some(StackItem::Ability {
        source: ObjectId::new(10, 0),
        ability: None,
        text: None,
        rules: Some(RulesFace {
            card: CardIndex::new(500),
            face: 0,
        }),
        token: None,
    });

    let mut view_ordering = ViewBuilder::new(2)
        .with_battlefield(0, vec![source.clone()])
        .build();
    let trigger_handle = ObjectId::queued_trigger(0);
    view_ordering.trigger_order = vec![OrderedTrigger {
        handle: trigger_handle,
        name: "Wartime Protestors".to_string(),
        twin: 0,
        about_object: None,
        about_name: Some("Ally".to_string()),
        about_player: None,
        amount: None,
        asks_targets: false,
        modal: false,
        item: ability.stack_item.unwrap(),
    }];

    let mut duel = crate::Duel::default();
    let mut s = statics();
    s.prints = vec![
        None,
        Some(baylee_view::PrintEntry {
            scryfall_id: "11111111-2222-3333-4444-555555555555".into(),
            lang: "EN".into(),
            finish: baylee_view::Finish::Normal,
        }),
    ];
    duel.statics = Some(s);
    duel.receive_view(view_ordering.clone());
    duel.receive_choice(Pending::Arrange {
        player: PlayerId::new(0),
        cards: vec![trigger_handle],
        piles: vec![ArrangePile::all_of(ArrangePlace::Stack, 1)],
        prompt: ArrangePrompt::TriggerOrder,
    });
    assert!(duel.browser.for_choice());
    assert_eq!(duel.browser.locked(), Some(BrowseZone::Stack));
    let band = band_in(Vec2::new(1280.0, 960.0));
    let stack_clear = super::super::stack::STACK_PANEL_W + 24.0;
    let (place, _) = tray_placement(
        None,
        &duel.browser,
        duel.interaction.as_ref(),
        &view_ordering,
        band,
        (stack_clear, None),
        None,
    );
    assert!((place.left + place.width / 2.0 - band.0 / 2.0).abs() < 0.01);
    assert!(place.left + place.width <= band.0 - stack_clear + 0.01);

    // Player submitted the answer (interaction cleared); opponent holds priority
    // while triggers sit on the stack. `receive_view` must close `ForChoice`.
    duel.interaction = None;
    let mut view_opponent_priority = ViewBuilder::new(2)
        .with_battlefield(0, vec![source])
        .with_stack(vec![ability])
        .build();
    view_opponent_priority.awaiting = Some(PlayerId::new(1));
    duel.receive_view(view_opponent_priority.clone());
    assert!(
        !duel.browser.is_open(),
        "Stack Zone Browser must not stay stranded after trigger ordering"
    );
    assert!(!duel.browser.for_choice());
    assert_eq!(duel.browser.locked(), None);

    // Manually inspecting the Stack tab renders card artwork on ability rows.
    duel.browser.open_at(BrowseZone::Stack);
    let mut app = App::new();
    app.add_plugins(AssetPlugin::default());
    app.insert_resource(duel);
    let _panel = spawn_test_tray(&mut app, &view_opponent_priority, false);
    let images = app
        .world_mut()
        .query::<&ImageNode>()
        .iter(app.world())
        .count();
    assert!(
        images > 0,
        "stack ability row in Zone Browser should spawn an artwork ImageNode, not a blank grey box"
    );
}

/// QA 06.12.2026, #4: in a library search `Space` took Sol Ring back where
/// the player meant to confirm it. The key map has `Space` tick the focused
/// row and `Enter` send (`docs/keyboard-map.md`); the footer now says so, in
/// the player's own keys.
#[test]
fn the_footer_names_the_key_that_ticks_and_the_key_that_sends() {
    use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt, Pending};
    let prefs = crate::prefs::Prefs::default();
    assert_eq!(
        keys_hint(&prefs, Lang::En).as_deref(),
        Some("Space ticks a row · Enter confirms")
    );
    let mut app = App::new();
    let fonts = UiFonts {
        text: Handle::default(),
        medium: Handle::default(),
        bold: Handle::default(),
        italic: Handle::default(),
        medium_italic: Handle::default(),
        serif: Handle::default(),
        serif_italic: Handle::default(),
        icons: Handle::default(),
        mana: Handle::default(),
        signs: Handle::default(),
    };
    let it = baylee_client_core::Interaction::new(
        baylee_engine::choice::Pending::ChooseCards {
            player: PlayerId::new(0),
            options: vec![baylee_core::ids::ObjectId::new(5, 0)],
            min: 0,
            max: 1,
            prompt: baylee_engine::choice::ChoicePrompt::SearchLibrary,
            total: None,
        },
        PlayerId::new(0),
    );
    let mut queue = bevy::ecs::world::CommandQueue::default();
    {
        let mut commands = Commands::new(&mut queue, app.world());
        spawn_footer(
            &mut commands,
            &fonts,
            Lang::En,
            Some(&it),
            &ViewBuilder::new(2).build(),
            &SaidKeys {
                hint: keys_hint(&prefs, Lang::En),
                none: None,
                none_asked: false,
            },
        )
        .expect("a question has a footer");
    }
    queue.apply(app.world_mut());
    // The line's words are its spans (`dialog_line`), one per bracketed run.
    let world = app.world_mut();
    let line = world
        .query_filtered::<Entity, With<super::footer::FooterKeys>>()
        .single(world)
        .expect("the footer says its keys");
    let said: String = world.get::<Children>(line).map_or_default(|kids| {
        kids.iter()
            .filter_map(|kid| world.get::<TextSpan>(kid))
            .map(|span| span.0.as_str())
            .collect()
    });
    assert_eq!(said, "Space ticks a row · Enter confirms");

    // An ordering's `Space` takes a card up rather than ticking it, so its
    // footer does not say so.
    let ordering = baylee_client_core::Interaction::new(
        Pending::Arrange {
            player: PlayerId::new(0),
            cards: vec![
                baylee_core::ids::ObjectId::new(5, 0),
                baylee_core::ids::ObjectId::new(6, 0),
            ],
            piles: vec![ArrangePile::all_of(ArrangePlace::Stack, 2)],
            prompt: ArrangePrompt::Order,
        },
        PlayerId::new(0),
    );
    assert!(ordering.is_ordering());
    let mut queue = bevy::ecs::world::CommandQueue::default();
    {
        let mut commands = Commands::new(&mut queue, app.world());
        spawn_footer(
            &mut commands,
            &fonts,
            Lang::En,
            Some(&ordering),
            &ViewBuilder::new(2).build(),
            &SaidKeys {
                hint: keys_hint(&prefs, Lang::En),
                none: None,
                none_asked: false,
            },
        )
        .expect("an ordering has a footer");
    }
    queue.apply(app.world_mut());
    let lines = app
        .world_mut()
        .query_filtered::<(), With<super::footer::FooterKeys>>()
        .iter(app.world())
        .count();
    assert_eq!(lines, 1, "only the library search's footer names the keys");
}

/// Only the name gives way on a row, and in a sheet 503 wide the type line
/// beside it left it nothing: a library was searched without one name to
/// read. Laid out with the shipped fonts, the name keeps the room of ten
/// characters at every width a sheet can have, and the type line stays on the
/// row, beside the name or under it.
#[test]
#[allow(clippy::too_many_lines)]
fn a_row_keeps_its_name_at_every_width() {
    use baylee_core::ids::ObjectId;
    const NAME: &str = "Sea Gate Loremaster";
    bevy::tasks::IoTaskPool::get_or_init(Default::default);
    let zone = BrowseZone::Graveyard(PlayerId::new(0));
    let view = ViewBuilder::new(2)
        .with_graveyard(0, vec![printed(10, 0, NAME, 1)])
        .build();
    let row = BrowseRow {
        id: ObjectId::new(10, 0),
        name: NAME.to_string(),
        art: None,
        zone,
        standing: baylee_client_core::browser::RowStanding::default(),
        place: None,
        pile: None,
        mana_value: 5,
        types: baylee_core::types::TypeSet::EMPTY,
        token: false,
        time: None,
        symbols: None,
        often: None,
        secret: None,
    };
    let texts = crate::cardtext::CardTexts::default();
    let mode = crate::face::FaceMode::default();
    let settings = crate::settings::ClientSettings::default();
    let faces = crate::hud::FaceCtx {
        view: Some(&view),
        texts: &texts,
        mode: &mode,
        settings: &settings,
        widths: crate::face::Widths::of(None),
    };
    let browser = Browser::default();
    let table = statics();
    for (width, beside) in [
        (Placement::MIN_W, false),
        (420.0, false),
        (503.0, false),
        (600.0, false),
        (720.0, true),
        (Placement::DEFAULT_W, true),
    ] {
        let (mut app, fonts) = crate::face::tests::layout_app();
        let assets = app.world().resource::<AssetServer>().clone();
        let mut textures = {
            let mut images = app.world_mut().resource_mut::<Assets<Image>>();
            CardTextures::new(&mut images, 1 << 20)
        };
        app.world_mut().spawn(Window {
            resolution: bevy::window::WindowResolution::new(1280, 720)
                .with_scale_factor_override(1.0),
            ..default()
        });
        app.world_mut().spawn(Camera2d);
        let list = app
            .world_mut()
            .spawn(Node {
                width: px(width),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        super::rows::spawn_rows(
            &mut app.world_mut().commands(),
            list,
            Lang::De,
            std::slice::from_ref(&row),
            ViewMode::Detailed,
            GridCtx {
                browser: &browser,
                interaction: None,
                view: &view,
                statics: &table,
                fonts: &fonts,
                measure: width - 2.0 * TRAY_SIDE,
                headed: false,
                often: None,
                lit: &[],
            },
            &faces,
            &mut textures,
            &assets,
            &mut None,
        );
        app.world_mut().flush();
        for _ in 0..3 {
            app.update();
        }

        // What of each line can be seen: the box that clips it.
        // Its words are in the spans below it.
        let mut lines = app
            .world_mut()
            .query_filtered::<(Option<&Children>, &ChildOf), With<Text>>();
        let seen: Vec<(String, Rect)> = lines
            .iter(app.world())
            .map(|(runs, boxed)| {
                let words = runs
                    .into_iter()
                    .flatten()
                    .filter_map(|run| app.world().get::<TextSpan>(*run))
                    .map(|run| run.0.as_str())
                    .collect::<String>();
                let at = boxed.parent();
                let node = app.world().get::<ComputedNode>(at).unwrap();
                let middle = app
                    .world()
                    .get::<bevy::ui::UiGlobalTransform>(at)
                    .unwrap()
                    .translation;
                (words, Rect::from_center_size(middle, node.size()))
            })
            .collect();
        let name = seen
            .iter()
            .find(|(text, _)| text == NAME)
            .map_or_else(|| panic!("{width}: no name in {seen:?}"), |(_, r)| *r);
        assert!(
            name.width() >= 10.0 * TRAY_CH * TRAY_NAME_SIZE,
            "{width}: {} px of name",
            name.width()
        );
        let kind = seen
            .iter()
            .find(|(text, _)| text.contains("Creature") || text.contains("Kreatur"))
            .map_or_else(|| panic!("{width}: no type line in {seen:?}"), |(_, r)| *r);
        assert_eq!(kind.min.x > name.max.x, beside, "{width}: {seen:?}");
        assert_eq!(kind.min.y >= name.max.y, !beside, "{width}: {seen:?}");
        let row = app.world().get::<Children>(list).unwrap()[0];
        let slot = app.world().get::<ComputedNode>(row).unwrap();
        assert!(
            (slot.size().y - TRAY_ROW_H).abs() <= 1.0,
            "{width}: the row is {} high",
            slot.size().y
        );
        assert!(kind.height() + name.height() <= TRAY_ROW_H || beside);
    }
}

/// Up to three cards of mana value 2, 4 and 1 as evidence for at least 4
/// (CR 701.59a), `picks` of them ticked.
fn evidence(picks: &[u32]) -> baylee_client_core::Interaction {
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_engine::choice::{CardTotal, ChoicePrompt, Measure, Pending};
    let mut it = baylee_client_core::Interaction::new(
        Pending::ChooseCards {
            player: PlayerId::new(0),
            options: (1..4).map(|n| ObjectId::new(n, 0)).collect(),
            min: 0,
            max: 3,
            prompt: ChoicePrompt::Generic,
            total: Some(CardTotal {
                of: Measure::ManaValue,
                weights: vec![2, 4, 1],
                at_least: Some(4),
                at_most: None,
            }),
        },
        PlayerId::new(0),
    );
    for id in picks {
        it.toggle(ObjectId::new(*id, 0));
    }
    it
}

/// Evidence has to add up, so taking none is no way out of it.
#[test]
fn evidence_is_not_declined_from_the_footer() {
    for (picks, ready) in [(&[][..], false), (&[1], false), (&[2], true)] {
        assert_eq!(choice_footer_controls(&evidence(picks)), (ready, false));
    }
}

/// The button that takes none names its key, and while the filter box holds
/// the caret, where that key is a letter, the one that leaves the box first.
#[test]
fn the_none_button_names_its_key() {
    let prefs = crate::prefs::Prefs::default();
    assert_eq!(none_keys(&prefs, false, false).as_deref(), Some("N"));
    assert_eq!(none_keys(&prefs, false, true).as_deref(), Some("N"));
    assert_eq!(none_keys(&prefs, true, false).as_deref(), Some("Enter, N"));
    // There `Enter` sends the card.
    assert_eq!(none_keys(&prefs, true, true), None);

    let search = baylee_client_core::Interaction::new(
        baylee_engine::choice::Pending::ChooseCards {
            player: PlayerId::new(0),
            options: vec![baylee_core::ids::ObjectId::new(5, 0)],
            min: 0,
            max: 1,
            prompt: baylee_engine::choice::ChoicePrompt::SearchLibrary,
            total: None,
        },
        PlayerId::new(0),
    );
    let said = |it, typing| none_button(it, none_keys(&prefs, typing, false));
    let named = search.nothing_answer().expect("a search may find nothing");
    let named = named.text(Lang::En);
    assert_eq!(said(&search, false), Some(format!("{named} · N")));
    assert_eq!(said(&search, true), Some(format!("{named} · Enter, N")));
    assert_eq!(said(&evidence(&[]), true), None);
}

/// What the footer's button that takes none says, if it has one.
fn none_button(it: &baylee_client_core::Interaction, none: Option<String>) -> Option<String> {
    let mut app = App::new();
    let mut queue = bevy::ecs::world::CommandQueue::default();
    {
        let mut commands = Commands::new(&mut queue, app.world());
        spawn_footer(
            &mut commands,
            &UiFonts::default(),
            Lang::En,
            Some(it),
            &ViewBuilder::new(2).build(),
            &SaidKeys {
                hint: None,
                none,
                none_asked: false,
            },
        )
        .expect("a question has a footer");
    }
    queue.apply(app.world_mut());
    let world = app.world_mut();
    let button = world
        .query_filtered::<Entity, With<TrayNone>>()
        .single(world)
        .ok()?;
    let mut said = String::new();
    let mut next = vec![button];
    while let Some(entity) = next.pop() {
        if let Some(text) = world.get::<Text>(entity) {
            said.push_str(&text.0);
        }
        if let Some(span) = world.get::<TextSpan>(entity) {
            said.push_str(&span.0);
        }
        if let Some(kids) = world.get::<Children>(entity) {
            next.extend(kids.iter().rev());
        }
    }
    Some(said)
}
