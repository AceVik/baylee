//! Signing in as an account a `.env` file names, as the client's
//! `--auto-login-env` does (`BAYLEE_AUTO_LOGIN_USERNAME`,
//! `BAYLEE_AUTO_LOGIN_PASSWORD`, or `USERNAME` and `PASSWORD`): at the live
//! Central, then admitted at the job's gateway. The password and every
//! bearer stay in memory; the file is read here and nowhere else, so an
//! operator never copies it to the machine the pilots run on.

use crate::session::Session;
use anyhow::{Context as _, Result, anyhow};
use baylee_account::{Account, Endpoint};
use std::collections::BTreeMap;
use std::path::Path;
use zeroize::Zeroizing;

/// The account, signed in at Central, and the gateway it is admitted at.
pub struct Signer {
    account: Account,
    gateway: String,
}

impl Signer {
    /// Sign in as the account `env` names, for `gateway`.
    ///
    /// # Errors
    /// When the file cannot be read or names no account, or Central refuses.
    pub fn sign_in(env: &Path, gateway: &str) -> Result<Self> {
        let (username, password) = credentials(env)?;
        let account = Account::login(
            Endpoint::live(),
            username.as_str().to_owned(),
            password.as_str().to_owned(),
            Vec::new(),
        )
        .map_err(|e| anyhow!("Central sign-in failed: {e:?}"))?;
        Ok(Self {
            account,
            gateway: gateway.to_owned(),
        })
    }

    /// A fresh gateway session: admitted again with the Central session.
    ///
    /// # Errors
    /// When the gateway does not admit the account.
    pub fn admit(&self) -> Result<Session> {
        let admission = self
            .account
            .admit(&self.gateway)
            .map_err(|e| anyhow!("the gateway did not admit the account: {e:?}"))?;
        Session::from_line(&admission.token)
    }
}

/// The account's name and password from `path`.
fn credentials(path: &Path) -> Result<(Zeroizing<String>, Zeroizing<String>)> {
    let text = Zeroizing::new(
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?,
    );
    let vars = parse(&text);
    let first = |keys: &[&str]| {
        keys.iter()
            .find_map(|key| vars.get(*key).filter(|value| !value.is_empty()))
            .map(|value| Zeroizing::new(value.as_str().to_owned()))
    };
    let username = first(&["BAYLEE_AUTO_LOGIN_USERNAME", "USERNAME"])
        .context("no BAYLEE_AUTO_LOGIN_USERNAME (or USERNAME) in the file")?;
    let password = first(&["BAYLEE_AUTO_LOGIN_PASSWORD", "PASSWORD"])
        .context("no BAYLEE_AUTO_LOGIN_PASSWORD (or PASSWORD) in the file")?;
    Ok((username, password))
}

/// `KEY=value` lines, `export` and quotes allowed, `#` comments skipped.
fn parse(text: &str) -> BTreeMap<String, Zeroizing<String>> {
    let mut vars = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        if let Some((key, value)) = line.split_once('=') {
            let value = value.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
                .unwrap_or(value);
            vars.insert(key.trim().to_owned(), Zeroizing::new(value.to_owned()));
        }
    }
    vars
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_env_file_is_read_as_the_client_reads_it() {
        let vars = parse("# qa\nexport USERNAME=\"qa\"\nBAYLEE_AUTO_LOGIN_PASSWORD='p w'\n\nX=1\n");
        assert_eq!(vars["USERNAME"].as_str(), "qa");
        assert_eq!(vars["BAYLEE_AUTO_LOGIN_PASSWORD"].as_str(), "p w");
        assert_eq!(vars["X"].as_str(), "1");
        assert_eq!(vars.len(), 3);
    }
}
