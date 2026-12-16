//! The engine server's installed variants. They are built from their own
//! profiles of the commit before the immutable deployment stage
//! (`build.rs`), or come so built in the release's server package.

pub(super) const BINARIES: [&str; 3] = [
    baylee_pgo::EngineArtifact::Standard.binary(),
    baylee_pgo::EngineArtifact::StandardLoops.binary(),
    baylee_pgo::EngineArtifact::Tower.binary(),
];
