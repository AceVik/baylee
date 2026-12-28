//! A PostgreSQL and a Central of this run's own, on free loopback ports, with
//! two made-up accounts. Both are gone when it ends.
use anyhow::{Context as _, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    io::Write as _,
    net::{TcpListener, TcpStream},
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

const PG: &str = "/opt/homebrew/opt/postgresql@18/bin";
pub const GATEWAY: &str = "http://127.0.0.1:9";
pub const WEBSITE: &str = "http://127.0.0.1:28799";
pub const NAMES: [&str; 2] = ["spike_first", "spike_second"];

pub struct Local {
    pub port: u16,
    pub password: String,
    /// The website's listener, and the page origin it answers.
    pub browser: u16,
    children: Vec<Child>,
    _dir: tempfile::TempDir,
}

fn free() -> Result<u16> {
    Ok(TcpListener::bind("127.0.0.1:0")?.local_addr()?.port())
}

fn made_up() -> Result<String> {
    Ok(central_api::Token::generate()
        .map_err(|_| anyhow::anyhow!("no randomness"))?
        .hex()
        .to_string())
}

fn wait(port: u16) -> Result<()> {
    let until = Instant::now() + Duration::from_secs(60);
    while TcpStream::connect(("127.0.0.1", port)).is_err() {
        ensure!(Instant::now() < until, "nothing listens on {port}");
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

impl Local {
    pub fn start(service: &Path, runtime: &tokio::runtime::Runtime) -> Result<Self> {
        let dir = tempfile::tempdir()?;
        let data = dir.path().join("pg");
        let made = Command::new(format!("{PG}/initdb"))
            .args([
                "-U",
                "postgres",
                "--auth=trust",
                "--no-locale",
                "-E",
                "UTF8",
                "-N",
                "-D",
            ])
            .arg(&data)
            .stdout(Stdio::null())
            .status()?;
        ensure!(made.success(), "initdb failed");
        let (database, port, browser) = (free()?, free()?, free()?);
        let mut local = Self {
            port,
            browser,
            password: made_up()?[..24].to_owned(),
            children: Vec::new(),
            _dir: dir,
        };
        local.children.push(
            Command::new(format!("{PG}/postgres"))
                .arg("-D")
                .arg(&data)
                .args([
                    "-p",
                    &database.to_string(),
                    "-c",
                    "listen_addresses=127.0.0.1",
                    "-c",
                    "unix_socket_directories=",
                    "-c",
                    "fsync=off",
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?,
        );
        wait(database)?;
        let [migrator, runtime_pw, legacy, issuer] =
            [made_up()?, made_up()?, made_up()?, made_up()?];
        let mut sql = String::new();
        for (role, word) in [
            ("central_migrator", &migrator),
            ("central_runtime", &runtime_pw),
            ("central_legacy", &legacy),
        ] {
            sql += &format!(
                "CREATE ROLE {role} LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD '{word}';\n"
            );
        }
        sql += "CREATE DATABASE central_dev OWNER central_migrator;\n\\connect central_dev\nREVOKE CREATE, TEMP ON DATABASE central_dev FROM PUBLIC;\nREVOKE CREATE ON SCHEMA public FROM PUBLIC;\n";
        let mut psql = Command::new(format!("{PG}/psql"))
            .args([
                "-X",
                "-q",
                "-v",
                "ON_ERROR_STOP=1",
                "-h",
                "127.0.0.1",
                "-U",
                "postgres",
                "-p",
                &database.to_string(),
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()?;
        // The server may still be starting when its port opens; psql then says so and the run ends.
        psql.stdin
            .take()
            .context("no stdin")?
            .write_all(sql.as_bytes())?;
        ensure!(psql.wait()?.success(), "the database was not made");
        let endpoint = format!("http://127.0.0.1:{port}");
        let accounts: Vec<Value> = NAMES.iter()
            .map(|name| json!({"username": name, "display_name": name.replace('_', ""), "password": local.password}))
            .collect();
        let input = serde_json::from_value(json!({
            "postgres_port": database, "database": "central_dev",
            "migrator_password": migrator, "runtime_password": runtime_pw, "legacy_password": legacy,
            "endpoint": endpoint, "gateway": GATEWAY, "tower": "http://127.0.0.1:10", "issuer": issuer,
            "accounts": accounts,
        }))?;
        let keys = serde_json::to_value(runtime.block_on(super::central::run(input))?)?;
        let settings = json!({
            "endpoint": endpoint, "gateway": GATEWAY, "tower_origin": "http://127.0.0.1:10",
            "database_port": database, "database_user": "central_runtime",
            "database_name": "central_dev", "database_password": runtime_pw,
            "opaque_setup": keys["opaque_setup"], "bridge": keys["bridge"],
            "token_keys": {"active": keys["token_seed"], "published": []},
            "browser": {"listen": format!("127.0.0.1:{browser}"), "origin": WEBSITE},
            "legacy": {"database_user": "central_legacy", "database_password": legacy},
        });
        let mut central = Command::new(service)
            .arg("--dev-accounts-stdin")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()?;
        central
            .stdin
            .take()
            .context("no stdin")?
            .write_all(settings.to_string().as_bytes())?;
        local.children.push(central);
        wait(port)?;
        if let Some(ended) = local.children[1].try_wait()? {
            bail!("Central ended: {ended}");
        }
        Ok(local)
    }

    pub fn website(&self) -> super::website::Website {
        let issuer = baylee_account::Endpoint::development(&self.endpoint())
            .expect("loopback")
            .issuer();
        super::website::Website::new(self.browser, WEBSITE.into(), issuer)
    }

    pub fn endpoint(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
}

impl Drop for Local {
    fn drop(&mut self) {
        for child in self.children.iter_mut().rev() {
            // SIGTERM lets PostgreSQL take its workers with it.
            let _ = Command::new("kill").arg(child.id().to_string()).status();
            for _ in 0..50 {
                if !matches!(child.try_wait(), Ok(None)) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
