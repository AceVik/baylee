//! `chat`: the client's own chat, several clients at once, against a real
//! Central and a real gateway (`docs/dev/e2e.md` §"Chat between real
//! clients"). No window opens.
#[allow(clippy::wildcard_imports)]
use super::*;

/// The gateway's side of the run: it holds the servers up and registers the
/// accounts the clients ask for.
const SERVERS: &str = "e2e_central::chat_servers::";
/// The client's side: its tests, each with clients in processes of their own.
const CLIENTS: &str = "social::live::";
/// The most the clients' tests may take together.
const CLIENTS_LIMIT: Duration = Duration::from_mins(40);
/// The most the servers may take to stand.
const SERVERS_LIMIT: Duration = Duration::from_mins(4);

/// What of the check runs, and against what.
pub struct Chat<'a> {
    /// Only tests whose names contain this.
    pub filter: Option<&'a str>,
    /// An older client's test program, for the tests that pair it with this
    /// build's.
    pub old_client: Option<&'a Path>,
    /// Hold the servers up and run nothing: the tests are started by hand.
    pub servers_only: bool,
}

/// Runs the clients' tests against servers of their own, or holds those up.
pub fn chat(what: &Chat) -> Result<i32> {
    let options = cargo_options(None)?;
    let old_client = what.old_client.map(fs::canonicalize).transpose()?;
    build_tests(&options, &GATEWAY_E2E, None)?;
    if !what.servers_only {
        build_tests(&options, &["-p", "baylee-client", "--lib"], None)?;
    }
    let run_dir = PathBuf::from("target").join(format!("central-chat-{}", crate::secret::hex(5)?));
    fs::create_dir_all(&run_dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(&run_dir, fs::Permissions::from_mode(0o700))?;
    }
    let run_dir = fs::canonicalize(&run_dir)?;
    let ready = run_dir.join("servers.json");
    let roles = [
        crate::secret::hex(32)?,
        crate::secret::hex(32)?,
        crate::secret::hex(32)?,
    ];
    let password = crate::secret::hex(16)?;
    with_postgres("baylee-central-chat", "1g", 536_870_912, false, |pg| {
        let mut sql = super::roles(&roles[0], &roles[1], &roles[2]);
        sql.push_str(&databases(&["central_chat_test"]));
        pg.sql(&sql)?;
        let mut servers = Owned::spawn(
            test_command(&options, &GATEWAY_E2E)
                .args(["--", SERVERS, "--ignored", "--test-threads=1"])
                .env("CENTRAL_TEST_FIXTURE", "isolated-v1")
                .env("CENTRAL_TEST_PORT", pg.port().to_string())
                .env("CENTRAL_TEST_MIGRATOR_PASSWORD", &roles[0])
                .env("CENTRAL_TEST_RUNTIME_PASSWORD", &roles[1])
                .env("CENTRAL_TEST_LEGACY_PASSWORD", &roles[2])
                .env("DATABASE_URL", pg.admin_url())
                .env("BAYLEE_CHAT_SERVERS_PASSWORD", &password)
                .env("BAYLEE_CHAT_SERVERS_READY", &ready),
        )?;
        let deadline = Instant::now() + SERVERS_LIMIT;
        while !ready.exists() && !servers.exited() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(250));
        }
        let ran = if !ready.exists() {
            Err(anyhow::anyhow!("the servers did not stand"))
        } else if what.servers_only {
            // Only this machine's owner reads the file: the run's directory
            // is private, and the accounts are synthetic.
            fs::write(run_dir.join("password"), &password)?;
            println!(
                "The servers stand; stop them with\n  touch {}",
                ready.with_extension("stop").display()
            );
            while !servers.exited() {
                std::thread::sleep(Duration::from_millis(250));
            }
            Ok(())
        } else {
            clients(what, old_client.as_deref(), &options, &ready, &password)
        };
        let _ = fs::write(ready.with_extension("stop"), "stop");
        let done = servers.wait(Duration::from_mins(1), None)?;
        if ran.is_err() || !done.status.success() {
            println!("{}\n{}", done.stdout, done.stderr);
        }
        ran?;
        ensure!(done.status.success(), "the servers did not end cleanly");
        Ok(())
    })
}

/// The clients' tests against the servers `ready` names.
fn clients(
    what: &Chat,
    old_client: Option<&Path>,
    options: &[String],
    ready: &Path,
    password: &str,
) -> Result<()> {
    let filter = format!("{CLIENTS}{}", what.filter.unwrap_or_default());
    let mut tests = test_command(
        options,
        &[
            "-p",
            "baylee-client",
            "--lib",
            "--",
            &filter,
            "--ignored",
            "--test-threads=1",
        ],
    );
    tests
        .env("BAYLEE_CHAT_SERVERS_READY", ready)
        .env("BAYLEE_CHAT_SERVERS_PASSWORD", password);
    if let Some(old) = old_client {
        tests.env("BAYLEE_CHAT_OLD_CLIENT", old);
    }
    let done = Owned::spawn(&mut tests)?.wait(CLIENTS_LIMIT, None)?;
    println!("{}", done.stdout);
    if !done.status.success() {
        println!("{}", done.stderr);
        bail!("chat between real clients failed");
    }
    ensure!(
        done.stdout.lines().any(|line| {
            line.starts_with("test result: ok. ") && !line.starts_with("test result: ok. 0 passed")
        }),
        "no test of chat between real clients ran"
    );
    Ok(())
}
