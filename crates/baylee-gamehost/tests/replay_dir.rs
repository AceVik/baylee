//! Replays every record in the directory `BAYLEE_REPLAY_DIR` names with
//! `record::replay_exact`, every engine hash compared after every input;
//! without the variable, nothing.
//!
//! docs/cards/cards.md §"A fix that changes how a card plays": before a
//! change that could move old games lands, real records of the affected
//! cards replay on the new build, and every one must reproduce. Live
//! records hold players' display names: they stay in a scratch directory
//! outside the repository and are never committed, and this test prints
//! only file names, input counts and the replay's own error.
use baylee_core::preset::LoopPolicy;
use baylee_engine::engine::{DetectLoops, NoLoopDetection};
use baylee_gamehost::record::{ReplayError, loop_policy, replay_exact_with_detection};

/// The inputs a record replays exactly, with the loop detection its own
/// table played under, as `convert4` replays it.
fn replayed_inputs(record: &[u8]) -> Result<u64, ReplayError> {
    match loop_policy(record)? {
        LoopPolicy::Off => replay_exact_with_detection::<NoLoopDetection>(record).map(|r| r.inputs),
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => {
            replay_exact_with_detection::<DetectLoops>(record).map(|r| r.inputs)
        }
    }
}

#[test]
fn every_record_in_the_named_directory_replays_exactly() {
    let Some(dir) = std::env::var_os("BAYLEE_REPLAY_DIR") else {
        return;
    };
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.to_string_lossy()))
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "jsonl"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no `.jsonl` record in the directory");
    let mut diverged = Vec::new();
    for file in &files {
        let name = file
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let record = std::fs::read(file).unwrap_or_else(|e| panic!("{name}: {e}"));
        match replayed_inputs(&record) {
            Ok(inputs) => eprintln!("{name}: {inputs} inputs replay exactly"),
            Err(error) => {
                eprintln!("{name}: {error:?}");
                diverged.push(name);
            }
        }
    }
    eprintln!(
        "{} of {} records replay exactly",
        files.len() - diverged.len(),
        files.len()
    );
    assert!(diverged.is_empty(), "these did not: {diverged:?}");
}
