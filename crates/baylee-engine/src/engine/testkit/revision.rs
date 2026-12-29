//! The rules revision a test run plays. A file of its own because
//! `baylee-gamehost` includes it by path for its harness, as
//! `baylee-card-testkit` includes the whole kit.

/// The variable that names the rules revision of every test game which names
/// none itself.
const RULES_REVISION_VAR: &str = "BAYLEE_TEST_RULES_REVISION";

/// The rules revision a test game plays unless the test names one: 0, as
/// training and every older record play, or what `BAYLEE_TEST_RULES_REVISION`
/// says.
///
/// What a new table plays is gated on its revision, so a suite that only ever
/// deals revision 0 tests none of it. This is the one place the benches of the
/// engine and of the cards and the host's harness ask, and nothing that ships
/// compiles it.
///
/// # Panics
/// On a value that is no revision this build knows: a suite that quietly fell
/// back to 0 would pass for a run it never made.
#[must_use]
pub fn rules_revision() -> u16 {
    rules_revision_or(0)
}

/// The same for a test that plays `usual` where the variable says nothing.
///
/// # Panics
/// As [`rules_revision`].
#[must_use]
pub fn rules_revision_or(usual: u16) -> u16 {
    let Some(said) = std::env::var_os(RULES_REVISION_VAR).filter(|said| !said.is_empty()) else {
        return usual;
    };
    said.to_str()
        .and_then(|said| said.parse().ok())
        .filter(|revision| *revision <= baylee_core::preset::RULES_REVISION)
        .unwrap_or_else(|| {
            panic!(
                "{RULES_REVISION_VAR}={} is no rules revision (0 to {})",
                said.display(),
                baylee_core::preset::RULES_REVISION
            )
        })
}
