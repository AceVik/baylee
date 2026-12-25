//! The holidays in the lobby: the tree and its lights, the countdown to the
//! new year, the fireworks and the wish.
//!
//! What is there at which moment is `client_core::season`'s to say. Here it
//! meets the client: [`clock`] reads the wall, [`Holidays`] carries what is on
//! the screen, [`tree`] hangs the tree into every drawing of the tavern,
//! [`snow`] lets it snow, [`sky`] lights the fireworks, [`words`] counts down and [`wish`] says the wish.

mod clock;
#[cfg(feature = "dev-control")]
pub(crate) mod dev;
mod sky;
pub(super) mod snow;
pub(super) mod tree;
mod wish;
mod words;

use self::clock::Clock;
use crate::lobby::destination::LobbyShown;
use crate::lobby::home::{Heat, Home};
use crate::lobby::scenery::{self, Scenery};
use crate::quality::{self, InUse, Lively};
use crate::settings::ClientSettings;
use crate::vista::FrontScene;
use baylee_client_core::season::greeting::Greeting;
use baylee_client_core::season::show::Show;
use baylee_client_core::season::{Civil, Countdown, Counting, Look, Season, Shown};
use baylee_client_kit::motion::ReduceMotion;
use bevy::prelude::*;

/// How far the top line reaches down in a window without the painted home.
const TOP: f32 = 48.0;

/// The season as it stands on the screen.
#[derive(Resource)]
pub(crate) struct Holidays {
    pub(crate) season: Season,
    shown: Shown,
    counting: Counting,
    greeting: Greeting,
    /// Which looks have their pictures.
    ready: [bool; Look::ALL.len()],
    /// Whether the countdown has its frame. Until then nothing of it hangs, and
    /// it does not come before that.
    frame: bool,
    /// Whether somebody sees the tavern.
    seen: bool,
    /// Whether nothing of it may move ([`calm`]).
    still: bool,
}

impl Holidays {
    /// As a client finds it that starts at this moment.
    fn starting(now: Civil, greeted: Option<i32>) -> Self {
        let season = Season::at(now);
        Self {
            season,
            shown: Shown::default(),
            counting: Counting::default(),
            greeting: Greeting::new(season.day, greeted),
            ready: [true, false, false],
            frame: false,
            seen: false,
            still: false,
        }
    }

    /// Moves on to this moment. `seen` is whether somebody sees the tavern,
    /// `still` whether nothing may move, and `framed` whether the window has
    /// room for the year beside the wish.
    fn follow(&mut self, now: Civil, seconds: f32, seen: bool, still: bool, framed: bool) {
        self.season = Season::at(now);
        (self.seen, self.still) = (seen, still);
        let ready = self.ready[self.season.look.index()];
        self.greeting.follow(&self.season, seconds, seen);
        if seen {
            self.shown.follow(self.season.look, seconds, ready);
            let year = framed && self.show().is_some_and(|(show, at)| show.year(at));
            if self.frame {
                self.counting.follow(&self.season, seconds, still, year);
            }
            return;
        }
        // Nobody saw what was there before.
        if ready {
            self.shown = Shown::at(&self.season);
        }
        if self.frame {
            self.counting = Counting::at(&self.season);
        }
    }

    /// The show that runs, and the second it is at.
    fn show(&self) -> Option<(Show, f32)> {
        self.greeting.show()
    }

    /// Whether something of it is under way that wants every frame. Where
    /// nothing may move no fireworks are drawn, and the wish only fades in and
    /// out: a show then asks for no more frames than the menu has anyway.
    fn lively(&self) -> bool {
        let turns = self.ready[self.season.look.index()] && !self.shown.settled(self.season.look);
        let last = matches!(self.season.countdown(), Some(Countdown::Seconds(_)));
        let show = self.show().is_some() && !self.still;
        self.seen && (turns || last || self.counting.moves() || show)
    }

    /// Which piece opens a playlist today, counted on past its end.
    pub(crate) fn opening(&self) -> u8 {
        u8::try_from(self.season.day.rem_euclid(8)).unwrap_or(0)
    }
}

/// Whether nothing of the season may move: the player asked for less motion,
/// or for less work.
fn calm(reduce: Option<&ReduceMotion>, in_use: Option<&InUse>) -> bool {
    quality::ambient_still(ReduceMotion::on(reduce), in_use)
}

/// Where the fireworks and the countdown lie: in the room, over its painting
/// and under every page, or over the clear view while that is up.
fn layer(scenery: Option<&Scenery>) -> GlobalZIndex {
    if scenery.is_some_and(Scenery::active) {
        GlobalZIndex(scenery::OVER_ALL.0 + 1)
    } else {
        crate::lobby::home::scene::OVER_THE_PAINTING
    }
}

/// The order in that layer: 0 for the countdown's frame, less for what is
/// behind it. While the painting somebody comes back from goes from over the
/// home, both are before it: they are in either room, and stay where they are.
fn within(heat: Option<&Heat>, order: i32) -> ZIndex {
    let passes = heat.is_some_and(|heat| heat.over_the_home().is_some());
    ZIndex(order + if passes { 2 } else { 0 })
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Clock>().add_systems(PreUpdate, tell);
    #[cfg(feature = "dev-control")]
    app.add_systems(Startup, dev::from_the_environment);
    if app.world().contains_resource::<AssetServer>()
        && app.get_sub_app(bevy::render::RenderApp).is_some()
    {
        tree::install(app);
        snow::install(app);
        sky::install(app);
        words::install(app);
        wish::install(app);
    }
}

/// Reads the clock and brings the season to it.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn tell(
    mut commands: Commands,
    time: Res<Time>,
    mut clock: ResMut<Clock>,
    holidays: Option<ResMut<Holidays>>,
    settings: Option<ResMut<ClientSettings>>,
    lobby: Option<Res<State<LobbyShown>>>,
    front: Option<Res<FrontScene>>,
    reduce: Option<Res<ReduceMotion>>,
    in_use: Option<Res<InUse>>,
    lively: Option<ResMut<Lively>>,
    scenery: Option<ResMut<Scenery>>,
    home: Option<Res<Home>>,
) {
    let Some(now) = clock.now(time.elapsed_secs_f64()) else {
        return;
    };
    let Some(mut holidays) = holidays else {
        let greeted = settings.and_then(|settings| settings.new_year_greeted);
        commands.insert_resource(Holidays::starting(now, greeted));
        return;
    };
    let seen = lobby.is_some() && front.is_none_or(|front| !front.shown && !front.entering);
    let still = calm(reduce.as_deref(), in_use.as_deref());
    let framed = home.is_some_and(|home| home.fit.is_some());
    holidays.follow(now, time.delta_secs(), seen, still, framed);
    if let Some(mut lively) = lively {
        lively.set_if_neq(Lively(holidays.lively()));
    }
    let crowded = holidays.show().is_some() || holidays.counting.here() > 0.0;
    if let Some(mut scenery) = scenery
        && scenery.crowded != crowded
    {
        scenery.crowded = crowded;
    }
    if let Some(mut settings) = settings
        && !clock.pretended()
        && holidays.greeting.greeted() != settings.new_year_greeted
    {
        settings.new_year_greeted = holidays.greeting.greeted();
        settings.save();
    }
}

#[cfg(test)]
mod tests;
