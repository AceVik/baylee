//! Native development harness fixtures. No gateway, player or game state.
use super::Journey;
use bevy::prelude::*;

#[derive(Resource, Default, Clone, PartialEq, Eq)]
pub(crate) struct DevPreview {
    pub(crate) mode: Option<DevPreviewMode>,
    pub(super) names: Vec<String>,
    pub(super) teams: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DevPreviewMode {
    Login { milestone: u8 },
    Ranked1v1,
    Seats { count: u8, teams: [u8; 8] },
}

impl DevPreviewMode {
    pub(crate) fn parse(spec: &str) -> Option<Self> {
        if let Some([level @ b'0'..=b'3']) = spec.strip_prefix("login:").map(str::as_bytes) {
            return Some(Self::Login {
                milestone: *level - b'0',
            });
        }
        if spec == "ranked_1v1" {
            return Some(Self::Ranked1v1);
        }
        let mut teams = [0; 8];
        if let Some(ids) = spec.strip_prefix("seats:") {
            if !(2..=8).contains(&ids.len()) || !ids.bytes().all(|id| matches!(id, b'0'..=b'8')) {
                return None;
            }
            for (dst, src) in teams.iter_mut().zip(ids.bytes()) {
                *dst = src - b'0';
            }
            return Some(Self::Seats {
                count: ids.len().try_into().ok()?,
                teams,
            });
        }
        let (kind, raw) = spec.split_once('_')?;
        let count = raw.parse::<u8>().ok().filter(|n| (2..=8).contains(n))?;
        match kind {
            "ffa" | "multiplayer" => {}
            "teams" => {
                let n = usize::from(count);
                teams[..n / 2].fill(1);
                teams[n / 2..n].fill(2);
            }
            _ => return None,
        }
        Some(Self::Seats { count, teams })
    }

    pub(crate) const fn count(self) -> u8 {
        match self {
            Self::Login { .. } => 0,
            Self::Ranked1v1 => 2,
            Self::Seats { count, .. } => count,
        }
    }
}

impl DevPreview {
    pub(crate) fn apply(
        &mut self,
        journey: &mut Journey,
        spec: &str,
        names: Vec<String>,
        teams: Vec<String>,
    ) {
        if spec == "login:reveal" {
            // Drop only the fixture override. The normal renderer and
            // readiness checks take the cover through its real departure.
            if matches!(self.mode, Some(DevPreviewMode::Login { .. })) {
                *self = Self::default();
            }
        } else if spec == "clear" {
            *self = Self::default();
            journey.hold_table_preview(false);
        } else if let Some(mode) = DevPreviewMode::parse(spec) {
            if let DevPreviewMode::Login { milestone } = mode {
                *self = Self {
                    mode: Some(mode),
                    ..default()
                };
                *journey = Journey {
                    destination: super::Destination::Login,
                    milestone,
                    ..default()
                };
                return;
            }
            let bounded = |items: Vec<String>| {
                items
                    .into_iter()
                    .take(8)
                    .map(|name| {
                        name.chars()
                            .filter(|ch| !ch.is_control())
                            .take(72)
                            .collect::<String>()
                            .trim()
                            .to_owned()
                    })
                    .collect()
            };
            *self = Self {
                mode: Some(mode),
                names: bounded(names),
                teams: bounded(teams),
            };
            journey.hold_table_preview(true);
            journey.total = u32::from(mode.count());
            journey.ready = journey.total - 1;
            journey.milestone = 3;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_releases_the_fixture_without_skipping_the_flight() {
        let mut preview = DevPreview::default();
        let mut journey = Journey::default();
        preview.apply(&mut journey, "login:3", vec![], vec![]);
        preview.apply(&mut journey, "login:reveal", vec![], vec![]);
        assert!(preview.mode.is_none());
        assert_eq!(journey.destination, crate::arrival::Destination::Login);
        assert!(journey.departure.is_none());
    }

    #[test]
    fn login_preview_tracks_only_real_stages_and_clears() {
        let mut preview = DevPreview::default();
        let mut journey = Journey::default();
        for stage in 0..=3 {
            preview.apply(&mut journey, &format!("login:{stage}"), vec![], vec![]);
            assert_eq!(journey.destination, crate::arrival::Destination::Login);
            assert_eq!(journey.milestone, stage);
            assert_eq!(journey.total, 0);
            assert!(journey.departure.is_none());
        }
        for invalid in ["login:-1", "login:4", "login:", "login:01"] {
            assert!(DevPreviewMode::parse(invalid).is_none());
        }
        preview.apply(&mut journey, "clear", vec![], vec![]);
        assert!(!journey.active());
    }

    #[test]
    fn arbitrary_seating_is_bounded_and_clear_releases_the_actual_cover() {
        for invalid in [
            "seats:",
            "seats:00X",
            "seats:9",
            "seats:889",
            "seats:000000000",
            "ffa_9",
        ] {
            assert!(DevPreviewMode::parse(invalid).is_none());
        }
        for n in 3..=8 {
            for prefix in ["teams", "ffa"] {
                let spec = format!("{prefix}_{n}");
                assert_eq!(DevPreviewMode::parse(&spec).unwrap().count(), n);
            }
        }
        let mut preview = DevPreview::default();
        let mut journey = Journey::default();
        preview.apply(&mut journey, "seats:1021880", vec!["a\nb".into()], vec![]);
        assert_eq!(
            preview.mode,
            Some(DevPreviewMode::Seats {
                count: 7,
                teams: [1, 0, 2, 1, 8, 8, 0, 0]
            })
        );
        assert_eq!(preview.names, ["ab"]);
        assert!(journey.active());
        assert_eq!(journey.total, 7);
        preview.apply(&mut journey, "clear", Vec::new(), Vec::new());
        assert!(!journey.active());
        assert!(preview.mode.is_none());
    }
}
