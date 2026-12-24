//! `baylee-mcp-codex ask`: one question outside a game, answered by the
//! client with no server and no tool at all: a change of a deck, a name.

use super::{Client, Config, argv, play::Stopped, session, signals};
use serde::Deserialize;
use std::{
    io::{BufRead, Read as _, Write as _},
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime},
};

/// The longest question, and the longest answer read.
const MAX: u64 = 256 * 1024;
/// How long the client may take.
const PATIENCE: Duration = Duration::from_mins(8);

/// The question on stdin, one line.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Question {
    /// The instructions, in the place of the client's own.
    system: String,
    text: String,
}

/// Answers the question on `input`.
pub(crate) fn run(config_path: &Path, input: &mut impl BufRead) -> Result<String, Stopped> {
    let config = Config::load(config_path)?;
    let mut line = Vec::new();
    std::io::Read::take(&mut *input, MAX + 1).read_until(b'\n', &mut line)?;
    if u64::try_from(line.len()).unwrap_or(u64::MAX) > MAX {
        return Err(anyhow::anyhow!("The question is too long.").into());
    }
    let question: Question = serde_json::from_slice(&line)
        .map_err(|_| anyhow::anyhow!("The question is not the expected JSON."))?;
    answer(&config, &question, PATIENCE)
}

fn answer(config: &Config, question: &Question, patience: Duration) -> Result<String, Stopped> {
    session::private_dir(&config.state_dir)?;
    let dir = config
        .state_dir
        .join(format!("ask-{}", super::stamp::compact(SystemTime::now())));
    std::fs::create_dir(&dir)?;
    let said = within(config, question, &dir, patience);
    let _ = std::fs::remove_dir_all(&dir);
    said
}

fn within(
    config: &Config,
    question: &Question,
    dir: &Path,
    patience: Duration,
) -> Result<String, Stopped> {
    let (work, instructions, servers, answer) = (
        dir.join("work"),
        dir.join("instructions.md"),
        dir.join("mcp.json"),
        dir.join("answer"),
    );
    session::private_dir(&work)?;
    session::write_private(&instructions, question.system.as_bytes())?;
    session::write_private(&servers, argv::claude_servers(None).to_string().as_bytes())?;
    let files = argv::Files {
        work: &work,
        instructions: &instructions,
        servers: &servers,
    };
    let argv = argv::ask(config, &files, &answer);
    let mut command = Command::new(&argv[0]);
    command
        .args(&argv[1..])
        .env_clear()
        .envs(session::environment(config))
        .current_dir(&work)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    if let Some(file) = session::token_file(config) {
        command.env(session::TOKEN_VAR, session::token(&file)?.as_str());
    }
    let mut child = command
        .spawn()
        .map_err(|error| anyhow::anyhow!("Could not start the client: {error}"))?;
    if let Some(mut input) = child.stdin.take() {
        let _ = input.write_all(question.text.as_bytes());
    }
    let output = child
        .stdout
        .take()
        .ok_or_else(|| anyhow::anyhow!("The client has no output."))?;
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = output.take(MAX).read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    });
    let until = Instant::now() + patience;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= until {
            let _ = child.kill();
            let _ = child.wait();
            return Err(anyhow::anyhow!("The client gave no answer in time.").into());
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let printed = reader
        .join()
        .map_err(|_| anyhow::anyhow!("The client's output was not read."))?;
    let name = config.client.name();
    if let Some(signals::Signal::Stop { cause, until }) =
        printed.lines().find_map(|line| signals::hear(name, line))
    {
        return Err(Stopped::for_all(cause, until));
    }
    if !status.success() {
        return Err(anyhow::anyhow!("The client ended with {status}.").into());
    }
    let answer = match config.client {
        Client::Codex { .. } => std::fs::read_to_string(&answer)
            .map_err(|_| anyhow::anyhow!("The client wrote no answer.")),
        Client::Claude { .. } => serde_json::from_str::<serde_json::Value>(&printed)
            .ok()
            .and_then(|result| result["result"].as_str().map(str::to_owned))
            .ok_or_else(|| anyhow::anyhow!("The client printed no answer.")),
    }?;
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp_codex::config::sample;
    use std::os::unix::fs::PermissionsExt as _;

    fn program(dir: &Path, body: &str) -> std::path::PathBuf {
        let path = dir.join("client");
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        path
    }

    fn dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("bmc-{name}-{}", std::process::id()));
        session::private_dir(&dir).unwrap();
        dir
    }

    fn question() -> Question {
        Question {
            system: "Answer in JSON.".into(),
            text: "Which card?".into(),
        }
    }

    #[test]
    fn codex_answers_in_its_file() {
        let state = dir("ask-codex");
        let mut config = sample(&state);
        // Its answer is what it was asked, so both ways are seen.
        let body = "while [ $# -gt 0 ]; do [ \"$1\" = --output-last-message ] && out=\"$2\"; shift; done\ncat > \"$out\"";
        config.client = Client::Codex {
            program: program(&state, body),
            home: state.clone(),
        };
        let said = answer(&config, &question(), Duration::from_secs(20)).unwrap();
        assert_eq!(said, "Which card?");
        // Nothing of the question stays.
        assert_eq!(std::fs::read_dir(&state).unwrap().count(), 1);
        std::fs::remove_dir_all(state).unwrap();
    }

    #[test]
    fn claude_answers_in_its_result_and_signs_in_by_its_file() {
        let state = dir("ask-claude");
        std::fs::write(state.join("token"), "sign-in\n").unwrap();
        let mut config = sample(&state);
        let body = "cat > /dev/null\necho \"{\\\"type\\\":\\\"result\\\",\\\"is_error\\\":false,\\\"result\\\":\\\"$CLAUDE_CODE_OAUTH_TOKEN\\\"}\"";
        config.client = Client::Claude {
            program: program(&state, body),
            home: state.clone(),
            token: Some(state.join("token")),
        };
        let said = answer(&config, &question(), Duration::from_secs(20)).unwrap();
        assert_eq!(said, "sign-in");
        let body = "cat > /dev/null\necho '{\"type\":\"result\",\"is_error\":true,\"result\":\"usage limit reached\"}'";
        if let Client::Claude { program: at, .. } = &mut config.client {
            *at = program(&state, body);
        }
        let why = answer(&config, &question(), Duration::from_secs(20)).unwrap_err();
        assert!(why.to_string().contains("quota"), "{why}");
        std::fs::remove_dir_all(state).unwrap();
    }
}
