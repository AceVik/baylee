//! Sessions owned by one player. Both inference and offline preparation
//! must use the same graph for a depth, including the default session.
use super::{ModelIdentity, Session, abi, identity, load_session};
use std::collections::{BTreeMap, btree_map::Entry};
use std::path::Path;

pub(super) fn session<'a>(
    sessions: &'a mut BTreeMap<u8, Session>,
    directory: &Path,
    model: &ModelIdentity,
    encoder: u32,
    depth: u8,
) -> anyhow::Result<&'a mut Session> {
    match sessions.entry(depth) {
        Entry::Occupied(loaded) => Ok(loaded.into_mut()),
        Entry::Vacant(slot) => {
            let path = directory.join(format!("model.k{depth}.onnx"));
            identity::verify_depth_graph(&path, depth, model)?;
            let session = load_session(&path)?;
            abi::validate(&session, encoder)?;
            identity::verify_depth_graph(&path, depth, model)?;
            Ok(slot.insert(session))
        }
    }
}

#[cfg(any(feature = "live-seat", feature = "deck-lab"))]
impl super::NetPlayer4 {
    /// Open the observation and decision graphs before a fixed-depth duel.
    /// Do not run any rows or initialize either seat.
    ///
    /// # Errors
    /// Requires dedicated sessions, a fixed decision depth and both valid graphs.
    pub fn prepare_duel_graphs(&mut self) -> anyhow::Result<()> {
        let super::Backend::Owned(sessions) = &mut self.backend else {
            anyhow::bail!("expected dedicated duel sessions");
        };
        anyhow::ensure!(
            self.adaptive.is_none() && self.thinking_steps > 0,
            "expected fixed duel depth"
        );
        for depth in [0, self.model_identity.depth_graph(self.thinking_steps)] {
            session(
                sessions,
                &self.model_dir,
                &self.model_identity,
                self.encoder_version,
                depth,
            )?;
        }
        Ok(())
    }
}

#[cfg(all(test, any(feature = "live-seat", feature = "deck-lab")))]
mod tests {
    use super::super::{Backend, NetPlayer4, depth_graph};

    #[test]
    fn observation_and_rounded_depths_use_the_runtime_mapping() {
        assert_eq!(
            [0, 1, 2, 3, 4, 5, 6, 7, 8].map(depth_graph),
            [0, 1, 2, 4, 4, 8, 8, 8, 8]
        );
    }

    #[test]
    fn missing_observation_fails_before_play_or_session_insertion() {
        let mut player = NetPlayer4::without_graphs(11, 8);
        let error = player.prepare_duel_graphs().unwrap_err().to_string();
        assert!(
            error.contains("depth 0 expects") && error.contains("model.k0.onnx"),
            "{error}"
        );
        assert!(matches!(&player.backend, Backend::Owned(sessions) if sessions.is_empty()));
        assert!(player.knowledge.is_empty() && player.h_states.is_empty());
        player.set_no_thinking().unwrap();
        assert!(
            player
                .prepare_duel_graphs()
                .unwrap_err()
                .to_string()
                .contains("fixed duel depth")
        );
    }
}
