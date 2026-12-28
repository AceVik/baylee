//! The website's half of a pairing, as `central-web-crypto` runs it: sign in
//! on the browser listener, start a pairing, seal the master key to what
//! claimed it.
use anyhow::{Context as _, Result, anyhow, bail};
use central_api::{
    Token,
    wire::{Discovery, Request, Response},
};
use central_crypto::{
    Context,
    opaque::Login,
    pairing::{self, PairingSecret, SealBinding},
    vault::{MasterKey, WrappedMasterKey},
};
use std::{
    io::{Read as _, Write as _},
    net::TcpStream,
};

pub struct Website {
    listener: u16,
    origin: String,
    issuer: [u8; 32],
    cookie: Option<String>,
    signed: Option<(Context, MasterKey)>,
    pairing: Option<(Token, i64, PairingSecret)>,
}

fn copy(token: &Token) -> Token {
    Token::from_secret_bytes(token.to_secret_bytes())
}

fn bad<E: std::fmt::Debug>(why: E) -> anyhow::Error {
    anyhow!("{why:?}")
}

impl Website {
    pub fn new(listener: u16, origin: String, issuer: [u8; 32]) -> Self {
        Self {
            listener,
            origin,
            issuer,
            cookie: None,
            signed: None,
            pairing: None,
        }
    }

    fn ask(&mut self, request: &Request) -> Result<Response> {
        let body = central_api::encode(request).map_err(bad)?;
        let mut stream = TcpStream::connect(("127.0.0.1", self.listener))?;
        let host = self.origin.trim_start_matches("http://");
        let mut head = format!(
            "POST /api/v1 HTTP/1.1\r\nHost: {host}\r\nOrigin: {}\r\nSec-Fetch-Site: same-origin\r\nContent-Type: application/json\r\nX-Baylee-Central: 1\r\nX-Forwarded-For: 198.51.100.31\r\nContent-Length: {}\r\n",
            self.origin,
            body.len()
        );
        if let Some(cookie) = &self.cookie {
            head += &format!("Cookie: {cookie}\r\n");
        }
        stream.write_all(format!("{head}\r\n").as_bytes())?;
        stream.write_all(&body)?;
        let mut said = Vec::new();
        stream.read_to_end(&mut said)?;
        let end = said
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .context("no answer")?;
        let head = String::from_utf8_lossy(&said[..end]).into_owned();
        if !head.contains(" 200 ") {
            bail!(
                "the website's listener: {}",
                head.lines().next().unwrap_or_default()
            );
        }
        for line in head
            .lines()
            .filter(|l| l.to_ascii_lowercase().starts_with("set-cookie: "))
        {
            let set = line[12..].split(';').next().unwrap_or_default();
            if !set.contains("refresh") {
                self.cookie = Some(set.to_owned());
            }
        }
        central_api::decode(&said[end + 4..]).map_err(bad)
    }

    pub fn sign_in(&mut self, name: &str, password: &str) -> Result<()> {
        let Response::Discovery {
            discovery: Discovery::Central { identity },
        } = self.ask(&Request::Discover {
            username: name.into(),
        })?
        else {
            bail!("the account is not Central's");
        };
        let context = Context::new(self.issuer, identity.account, identity.epoch).map_err(bad)?;
        let (login, message) = Login::start(password.into(), context).map_err(bad)?;
        let Response::LoginChallenge { attempt, message } =
            self.ask(&Request::LoginStart { identity, message })?
        else {
            bail!("no challenge");
        };
        let result = login.finish(&message).map_err(bad)?;
        let Response::BrowserSession { wrapped_master, .. } = self.ask(&Request::LoginFinish {
            attempt,
            message: result.finalization,
        })?
        else {
            bail!("no session");
        };
        let wrapped = WrappedMasterKey::from_bytes(&wrapped_master).map_err(bad)?;
        self.signed = Some((context, result.wrapping_key.unwrap(&wrapped).map_err(bad)?));
        Ok(())
    }

    /// What the link carries: the pairing's handle and the page's secret.
    pub fn start(&mut self) -> Result<(Vec<u8>, Vec<u8>)> {
        let Response::PairStarted { handle, expires_at } = self.ask(&Request::PairStart)? else {
            bail!("no pairing");
        };
        let secret = PairingSecret::generate().map_err(bad)?;
        let link = (
            handle.to_secret_bytes().to_vec(),
            secret.as_bytes().to_vec(),
        );
        self.pairing = Some((handle, expires_at, secret));
        Ok(link)
    }

    pub fn approve(&mut self) -> Result<String> {
        let (handle, expires_at, secret) = self.pairing.take().context("no pairing")?;
        let Response::PairClaimed {
            public_key,
            challenge,
            mac,
        } = self.ask(&Request::PairStatus {
            handle: copy(&handle),
        })?
        else {
            bail!("not claimed");
        };
        let bytes = *handle.to_secret_bytes();
        let public_key: [u8; 32] = public_key.try_into().map_err(bad)?;
        let challenge: [u8; 32] = challenge.try_into().map_err(bad)?;
        if !pairing::claim_ok(&secret, &self.issuer, &bytes, &public_key, &challenge, &mac) {
            bail!("the claim does not verify");
        }
        let (context, master) = self.signed.as_ref().context("not signed in")?;
        let binding = SealBinding {
            context: *context,
            handle: bytes,
            expires_at,
        };
        let sealed = master
            .seal_for_pairing(&secret, &public_key, &binding)
            .map_err(bad)?;
        let check = master.key_check(*context).map_err(bad)?;
        let proof =
            pairing::approval_proof(&check, &bytes, &public_key, &challenge, &sealed).to_vec();
        let code = pairing::comparison_code(&bytes, &public_key);
        self.ask(&Request::PairApprove {
            handle,
            sealed: sealed.to_vec(),
            proof,
        })?;
        Ok(code)
    }
}
