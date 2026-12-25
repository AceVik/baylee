//! Where the book lies, and what it is read from and when.

#[allow(clippy::wildcard_imports)] // the book's own vocabulary
use super::*;

/// Decides where the book lies and reads what it says.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn follow(
    time: Res<Time<Real>>,
    home: Option<Res<super::super::home::Home>>,
    state: Option<Res<LobbyState>>,
    told: Res<Told>,
    staged: Res<StagedFacts>,
    (art, server, paintings): (
        Res<art::Art>,
        Option<Res<AssetServer>>,
        Option<Res<super::super::home::scene::Pictures>>,
    ),
    prefs: Option<Res<crate::prefs::Prefs>>,
    update: Option<Res<crate::update::UpdateNotice>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    (ui, edges): (
        Option<Res<UiScale>>,
        Option<Res<crate::hud::scale::SafeEdges>>,
    ),
    mut reading: ResMut<Reading>,
) {
    let reading = reading.bypass_change_detection();
    let state_changed = state.as_ref().is_some_and(DetectChanges::is_changed);
    let Some((state, window)) = state.as_deref().zip(windows.single().ok()) else {
        reading.mount = None;
        return;
    };
    let dense = window.scale_factor() * ui.as_deref().map_or(1.0, |ui| ui.0);
    // A visitor's book laid out by hand opens by itself, over the page.
    let laid = staged
        .0
        .as_deref()
        .filter(|facts| facts.whose == facts::Whose::Other);
    let over = told
        .over
        .as_ref()
        .map(|(person, _)| person.key.as_str())
        .or_else(|| laid.map(|facts| facts.person.key.as_str()));
    let in_home = home
        .as_deref()
        .and_then(super::super::home::Home::open_book);
    let page = || {
        let scale = ui.as_deref().map_or(1.0, |ui| ui.0);
        let safe = edges
            .as_deref()
            .map_or(Vec2::ZERO, |edges| edges.margin(window, scale));
        let space = crate::hud::scale::desktop_dimensions(window, ui.as_deref());
        Mount::filling(space, safe, dense, scale.clamp(0.05, 1.0))
    };
    let own = super::super::home::reads_the_book(state);
    let mount = match (over, in_home) {
        (Some(_), _) => super::super::home::fit_of(window, ui.as_deref())
            .filter(|_| state.covered)
            .map(|fit| Mount::spread(Kind::Over, &fit, dense))
            .or_else(|| Some(page())),
        (None, Some(fit)) => Some(Mount::spread(Kind::Home, &fit, dense)),
        // Where the home has no picture the own book is the page itself.
        (None, None) => (own && !state.covered).then(page),
    };
    let (key, over) = (over.unwrap_or_default().to_owned(), over.is_some());
    // It opens once it has its paper.
    let mount = mount.filter(|mount| {
        let drawn = mount.kind != Kind::Home
            || paintings.is_none_or(|paintings| paintings.read(View::Book));
        server.is_none_or(|server| art.ready(&server, drawn))
    });
    if mount.is_none() {
        // Behind a page that was opened out of it the book stays open where
        // it was.
        if state.book_open() {
            reading.mount = None;
        } else if reading.mount.is_some() || reading.key.is_some() {
            *reading = Reading {
                version: reading.version,
                ..Reading::default()
            };
        }
        return;
    }
    let fresh = reading.key.as_deref() != Some(key.as_str());
    if fresh {
        // Whoever comes back from another player's book finds the own one as
        // they left it.
        let own = |reading: &Reading| {
            let place = reading.place()?;
            Some((place.chapter, place.leaf, reading.pointed.clone()))
        };
        let kept = if over {
            reading.kept.take().or_else(|| own(reading))
        } else {
            None
        };
        let back = (!over && !state.book.turn).then(|| reading.kept.take());
        let (chapter, leaf, pointed) = back.flatten().unwrap_or_default();
        let start = match (over, state.book.chapter == chapter) {
            (true, _) => (Chapter::Overview, 0),
            (false, true) => (chapter, leaf),
            (false, false) => (state.book.chapter, 0),
        };
        *reading = Reading {
            version: reading.version,
            key: Some(key),
            want: Some(Want::Open),
            start,
            pointed,
            kept,
            ..Reading::default()
        };
    }
    if reading.mount.is_none() {
        reading.want = Some(Want::Open);
    }
    let lang = state.lobby.lang();
    let turned = reading.mount != mount || reading.lang != lang;
    reading.over = over;
    reading.covered = told.sheet || !over && super::super::over::covers_the_page(state);
    reading.mount = mount;
    reading.lang = lang;
    // Read when something changed that it is read from, and now and then for
    // the day and the hours it names. Nothing is read while a leaf turns.
    let now = time.elapsed_secs();
    let anew = fresh || turned || told.is_changed() || staged.is_changed();
    let changed = anew
        || state_changed
        || prefs.as_ref().is_some_and(DetectChanges::is_changed)
        || update.as_ref().is_some_and(DetectChanges::is_changed);
    if changed || now - reading.read_at > CLOCK {
        reading.old = true;
        reading.old_lists = Lists::ALL;
        reading.changed_at = now;
    }
    // Of the two long lists only the one that lies open is read at once: the
    // other when it has been quiet for a moment, or somebody turns to it.
    let quiet = fresh || now - reading.changed_at > QUIET;
    let open = reading.chapter();
    let lists = Lists {
        decks: reading.old_lists.decks && (quiet || open == Chapter::Decks),
        games: reading.old_lists.games && (quiet || open == Chapter::Games),
    };
    let due = reading.old || lists != Lists::default();
    if due && (anew || now - reading.read_at > BREATH) && reading.turner.resting() {
        reading.read_at = now;
        reading.old = false;
        reading.old_lists.decks &= !lists.decks;
        reading.old_lists.games &= !lists.games;
        let version = super::super::header::version_news(update.as_deref())
            .map(crate::update::Shown::version);
        let next = staged.0.as_deref().cloned().unwrap_or_else(|| {
            let prefs = prefs.as_deref();
            gather(state, &told, prefs, version, (lists, &reading.facts))
        });
        if next != reading.facts || fresh {
            reading.version += 1;
        }
        // What is being written in a field is no reason to write the page
        // anew, and has to be in it when that happens for another one.
        reading.facts = next;
    }
}

/// How long the book waits, in seconds: between two readings while somebody
/// writes or presses, until it looks at a list that is not open, and until it
/// looks whether another day has begun.
const BREATH: f32 = 0.04;
const QUIET: f32 = 0.4;
const CLOCK: f32 = 60.0;
