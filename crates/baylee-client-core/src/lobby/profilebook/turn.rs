//! Turning pages: what flies, what is written, and what a new wish does to
//! both.
//!
//! The book's places (a chapter's leaves in a row) are numbers here. A turn
//! goes from one to another; the ink of the old place fades, leaves of blank
//! paper fly, and the new place's ink comes with the last of them.

/// How a turn is shown.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    /// Leaves turning about the spine.
    Leaf,
    /// One page slides off another: small windows.
    Slide,
    /// The ink alone, for whoever asked for less motion.
    Fade,
}

/// One leaf's time, alone and among several.
const ALONE: f32 = 0.42;
const AMONG: f32 = 0.30;
/// The most leaves that fly for one turn, however far it goes.
const MOST: usize = 5;
/// The old ink's fading, and how long before the last leaf lies the new ink
/// begins.
const FADE: f32 = 0.06;
const EARLY: f32 = 0.12;
/// A line of new ink, and how much later each next line begins.
pub const INK_LINE: f32 = 0.14;
/// See [`INK_LINE`].
pub const INK_STEP: f32 = 0.012;
/// So many lines at most come one after another.
const LINES: f32 = 30.0;
/// A page's slide, and each half of a fade.
const SLIDE: f32 = 0.24;
const HALF: f32 = 0.12;

/// What the pages' ink does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ink {
    /// It stands.
    Dry,
    /// The old place's, this much of it left.
    Going(f32),
    /// None: the pages are blank.
    Blank,
    /// The new place's, this many seconds since its first line began.
    Coming(f32),
}

/// One leaf in the air.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Turning {
    /// How far it is, 0 on its right side to 1 on its left; eased.
    pub over: f32,
}

/// What to draw now.
#[derive(Clone, PartialEq, Debug)]
pub struct Look {
    /// The place whose ink is on the pages (or has just left them).
    pub shows: usize,
    /// How its ink stands.
    pub ink: Ink,
    /// The leaves in the air, the first to start first.
    pub leaves: Vec<Turning>,
    /// A slide: the place that moves, the one that lies still, and how far
    /// off the moving one is, 0 lying to 1 gone.
    pub slide: Option<(usize, usize, f32)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Flying {
    /// Seconds into its own turn, from its start; below zero it waits.
    at: f32,
    /// Whether it goes on, or back to where it came from.
    on: bool,
}

#[derive(Clone, PartialEq, Debug)]
struct Turn {
    from: usize,
    to: usize,
    style: Style,
    leaves: Vec<Flying>,
    each: f32,
    clock: f32,
    /// What is left of the old ink as the turn begins.
    ink: f32,
    cut: bool,
}

/// The book's turning. At rest it holds one number.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Turner {
    at: usize,
    turn: Option<Turn>,
    wish: Option<(usize, Style)>,
    /// Seconds of the new ink, once the leaves lie.
    wet: Option<f32>,
}

impl Turner {
    /// A book lying open at a place.
    #[must_use]
    pub fn open(at: usize) -> Self {
        Self {
            at,
            ..Self::default()
        }
    }

    /// The place the book is at, or on its way to.
    #[must_use]
    pub fn goal(&self) -> usize {
        self.wish
            .map(|(to, _)| to)
            .or(self.turn.as_ref().map(|turn| turn.to))
            .unwrap_or(self.at)
    }

    /// Whether anything moves.
    #[must_use]
    pub const fn resting(&self) -> bool {
        self.turn.is_none() && self.wet.is_none()
    }

    /// Opens at a place at once: the first opening, or a book whose places
    /// changed under it.
    pub fn lay(&mut self, at: usize) {
        *self = Self::open(at);
    }

    /// Asks for a place. True where a turn begins now, which is when the
    /// paper sounds.
    pub fn go(&mut self, to: usize, style: Style) -> bool {
        if to == self.goal() {
            return false;
        }
        let Some(turn) = &mut self.turn else {
            let ink = self
                .wet
                .take()
                .map_or(1.0, |wet| (wet / INK_LINE).clamp(0.0, 1.0));
            self.begin(to, style, ink);
            return true;
        };
        self.wish = Some((to, style));
        if turn.style == Style::Leaf && !turn.cut {
            turn.cut = true;
            turn.leaves.retain(|leaf| leaf.at > 0.0);
            for leaf in &mut turn.leaves {
                leaf.on = leaf.at / turn.each > 0.5;
            }
        }
        false
    }

    fn begin(&mut self, to: usize, style: Style, ink: f32) {
        let far = self.at.abs_diff(to).clamp(1, MOST);
        let each = if far == 1 { ALONE } else { AMONG };
        #[allow(clippy::cast_precision_loss)] // at most five
        let apart = if far == 1 {
            0.0
        } else {
            (0.28 / (far - 1) as f32).min(0.07)
        };
        #[allow(clippy::cast_precision_loss)]
        let leaves = if style == Style::Leaf {
            (0..far)
                .map(|n| Flying {
                    at: -apart * n as f32,
                    on: true,
                })
                .collect()
        } else {
            Vec::new()
        };
        self.turn = Some(Turn {
            from: self.at,
            to,
            style,
            leaves,
            each,
            clock: 0.0,
            ink,
            cut: false,
        });
    }

    /// Lets time pass. True where a remembered wish begins its own turn, and
    /// the paper sounds again.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let seconds = seconds.max(0.0);
        if let Some(wet) = &mut self.wet {
            *wet += seconds;
            if *wet > INK_LINE + INK_STEP * LINES {
                self.wet = None;
            }
        }
        let over = self.turn.take_if(|turn| {
            turn.clock += seconds;
            for leaf in &mut turn.leaves {
                leaf.at += if leaf.on { seconds } else { -seconds };
            }
            match turn.style {
                Style::Slide => turn.clock >= SLIDE,
                Style::Fade => turn.clock >= HALF,
                Style::Leaf if turn.cut => {
                    let each = turn.each;
                    turn.leaves.iter().all(|leaf| {
                        if leaf.on {
                            leaf.at >= each
                        } else {
                            leaf.at <= 0.0
                        }
                    })
                }
                // The new ink comes a little before the last leaf lies.
                Style::Leaf => turn.leaves.iter().all(|leaf| leaf.at >= turn.each),
            }
        });
        let Some(turn) = over else {
            return false;
        };
        self.at = turn.landed();
        match self.wish.take() {
            Some((to, style)) if to != self.at => {
                self.begin(to, style, 0.0);
                true
            }
            _ => {
                self.wet = match turn.style {
                    Style::Leaf if !turn.cut => Some(EARLY),
                    Style::Slide => None,
                    _ => Some(0.0),
                };
                false
            }
        }
    }

    /// What to draw.
    #[must_use]
    pub fn look(&self) -> Look {
        let rest = |ink| Look {
            shows: self.at,
            ink,
            leaves: Vec::new(),
            slide: None,
        };
        let Some(turn) = &self.turn else {
            return rest(self.wet.map_or(Ink::Dry, Ink::Coming));
        };
        let going = |over: f32| {
            let left = turn.ink * (1.0 - turn.clock / over);
            if left > 0.0 {
                Ink::Going(left)
            } else {
                Ink::Blank
            }
        };
        match turn.style {
            Style::Fade => rest(going(HALF)),
            Style::Slide => {
                let part = eased((turn.clock / SLIDE).clamp(0.0, 1.0));
                let slide = if turn.to > turn.from {
                    (turn.from, turn.to, part)
                } else {
                    (turn.to, turn.from, 1.0 - part)
                };
                Look {
                    slide: Some(slide),
                    ..rest(Ink::Dry)
                }
            }
            Style::Leaf => {
                let length = turn
                    .leaves
                    .last()
                    .map_or(0.0, |last| turn.clock - last.at + turn.each);
                let early = turn.clock - (length - EARLY);
                let coming = !turn.cut && early > 0.0;
                Look {
                    shows: if coming { turn.to } else { turn.from },
                    ink: if coming {
                        Ink::Coming(early)
                    } else {
                        going(FADE)
                    },
                    leaves: turn
                        .leaves
                        .iter()
                        .filter(|leaf| leaf.at > 0.0 && leaf.at < turn.each)
                        .map(|leaf| {
                            let part = eased(leaf.at / turn.each);
                            Turning {
                                over: if turn.to > turn.from {
                                    part
                                } else {
                                    1.0 - part
                                },
                            }
                        })
                        .collect(),
                    slide: None,
                }
            }
        }
    }
}

impl Turn {
    /// Where it ends: the goal, or as far as the leaves that finish go.
    fn landed(&self) -> usize {
        if !self.cut {
            return self.to;
        }
        let gone = self.leaves.iter().filter(|leaf| leaf.on).count();
        let far = self.from.abs_diff(self.to);
        let whole = far.clamp(1, MOST);
        let steps = far * gone / whole;
        if self.to > self.from {
            self.from + steps
        } else {
            self.from - steps
        }
    }
}

/// Ease in and out, cubic.
fn eased(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (2.0 - 2.0 * t).powi(3) / 2.0
    }
}
