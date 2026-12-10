//! The CPU's inference settings of `--inference-batch` runs: how many
//! sessions answer calls and how many threads each runs a call on.
use super::Args;
use baylee_train::netplay4::{MAX_INTRA_THREADS, MAX_SERVERS};

/// Why `args`' inference settings cannot run, if they cannot.
pub(super) fn refusal(args: &Args) -> Option<String> {
    if !(1..=MAX_SERVERS).contains(&args.inference_servers) {
        return Some(format!("--inference-servers must be 1..={MAX_SERVERS}"));
    }
    if !(1..=MAX_INTRA_THREADS).contains(&args.inference_threads) {
        return Some(format!(
            "--inference-threads must be 1..={MAX_INTRA_THREADS}"
        ));
    }
    if args.inference_batch == 0 && args.inference_servers != 1 {
        return Some(
            "--inference-servers serves the --inference-batch calls; give it a batch".into(),
        );
    }
    if args.inference_batch == 0 && args.inference_threads != 1 {
        return Some(
            "--inference-threads sets the --inference-batch sessions' threads; give it a batch"
                .into(),
        );
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser as _;

    fn refused(extra: &[&str]) -> Option<String> {
        let mut argv = vec!["eval4", "--model", "m", "--out", "o"];
        argv.extend_from_slice(extra);
        refusal(&Args::try_parse_from(argv).unwrap())
    }

    #[test]
    fn the_defaults_are_one_session_on_one_thread() {
        let args = Args::try_parse_from(["eval4", "--model", "m", "--out", "o"]).unwrap();
        assert_eq!((args.inference_servers, args.inference_threads), (1, 1));
        assert_eq!(refusal(&args), None);
    }

    #[test]
    fn servers_and_threads_are_set_from_the_command_line() {
        let args = Args::try_parse_from([
            "eval4",
            "--model",
            "m",
            "--out",
            "o",
            "--inference-batch",
            "128",
            "--inference-servers",
            "4",
            "--inference-threads",
            "2",
        ])
        .unwrap();
        assert_eq!((args.inference_servers, args.inference_threads), (4, 2));
        assert_eq!(refusal(&args), None);
    }

    #[test]
    fn counts_outside_their_range_are_refused() {
        let batch = ["--inference-batch", "8"];
        for (flag, value) in [
            ("--inference-servers", "0"),
            ("--inference-servers", "65"),
            ("--inference-threads", "0"),
            ("--inference-threads", "257"),
        ] {
            let mut argv = batch.to_vec();
            argv.extend([flag, value]);
            assert!(refused(&argv).is_some(), "{flag} {value}");
        }
        assert!(
            Args::try_parse_from([
                "eval4",
                "--model",
                "m",
                "--out",
                "o",
                "--inference-threads",
                "-1"
            ])
            .is_err()
        );
    }

    #[test]
    fn servers_and_threads_need_a_batch() {
        assert!(refused(&["--inference-servers", "2"]).is_some());
        assert!(refused(&["--inference-threads", "2"]).is_some());
    }
}
