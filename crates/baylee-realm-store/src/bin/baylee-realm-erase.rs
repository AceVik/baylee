//! Offline operator command. Database access grants erasure authority.
#![forbid(unsafe_code)]

use baylee_realm_store::{Error, Store, valid_owner};
use baylee_world_protocol::owner;
use std::{io::Read, process::ExitCode};
use uuid::{Uuid, Variant};

const HELP: &str = "Usage: baylee-realm-erase [--central | --local]
Remove one Adventure character from the existing realm in DATABASE_URL.
Revoke access first. Supply exactly one identifier on standard input, then EOF.
  --central   Central UUIDv7 (lowercase, hyphenated)
  --local     gateway-local account or guest UUIDv7 (lowercase, hyphenated)
  no flag     64-digit lowercase hexadecimal owner pseudonym
A live encounter blocks deletion.";

#[derive(Clone, Copy)]
enum Input {
    Digest,
    Central,
    Local,
}

fn read_owner(input: impl Read, mode: Input) -> Result<String, Error> {
    let mut line = String::new();
    // At most the digest, CRLF and one byte that proves trailing input.
    input
        .take(67)
        .read_to_string(&mut line)
        .map_err(|_| Error::Invalid)?;
    let value = line
        .strip_suffix("\r\n")
        .or_else(|| line.strip_suffix('\n'))
        .unwrap_or(&line);
    if matches!(mode, Input::Digest) {
        return valid_owner(value)
            .then(|| value.to_owned())
            .ok_or(Error::Invalid);
    }
    let id = Uuid::parse_str(value).map_err(|_| Error::Invalid)?;
    if id.get_version_num() != 7
        || id.get_variant() != Variant::RFC4122
        || id.hyphenated().to_string() != value
    {
        return Err(Error::Invalid);
    }
    if matches!(mode, Input::Central) {
        Ok(owner::central(id))
    } else {
        Ok(owner::local(id))
    }
}

async fn run(mode: Input) -> Result<(), Error> {
    let url = std::env::var("DATABASE_URL").map_err(|_| Error::Invalid)?;
    let owner = read_owner(std::io::stdin().lock(), mode)?;
    Store::maintenance(&url).await?.erase(&owner).await
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let mode = match (args.next(), args.next()) {
        (None, None) => Input::Digest,
        (Some(flag), None) if flag == "--central" => Input::Central,
        (Some(flag), None) if flag == "--local" => Input::Local,
        (Some(flag), None) if flag == "--help" || flag == "-h" => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{HELP}");
            return ExitCode::from(2);
        }
    };
    match run(mode).await {
        Ok(()) => {
            println!("Realm character absent.");
            ExitCode::SUCCESS
        }
        Err(Error::Conflict) => {
            eprintln!("Character reserved by an active encounter. Retry after settlement.");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("Erasure unconfirmed: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exactly_one_owner_without_trailing_payload() {
        let owner = "abcdef01".repeat(8);
        for suffix in ["", "\n", "\r\n"] {
            assert_eq!(
                read_owner(format!("{owner}{suffix}").as_bytes(), Input::Digest),
                Ok(owner.clone())
            );
        }
        for bad in [
            owner.to_uppercase(),
            "a".repeat(63),
            "a".repeat(65),
            format!("{owner}\r\n0"),
            format!("{owner}\n{owner}"),
        ] {
            assert_eq!(
                read_owner(bad.as_bytes(), Input::Digest),
                Err(Error::Invalid)
            );
        }
    }

    #[test]
    fn account_input_is_canonical_and_domain_specific() {
        let id = Uuid::now_v7();
        let line = format!("{id}\n");
        assert_eq!(
            read_owner(line.as_bytes(), Input::Central),
            Ok(owner::central(id))
        );
        assert_eq!(
            read_owner(line.as_bytes(), Input::Local),
            Ok(owner::local(id))
        );
        for bad in [
            id.simple().to_string(),
            Uuid::nil().to_string(),
            owner::central(id),
            format!("{line}{line}"),
        ] {
            for mode in [Input::Central, Input::Local] {
                assert_eq!(read_owner(bad.as_bytes(), mode), Err(Error::Invalid));
            }
        }
    }
}
