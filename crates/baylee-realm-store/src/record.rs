//! Durable payloads have their own version independent of the network
//! protocol. Keep these limits in sync with the PostgreSQL bytea checks.
use super::Error;
use baylee_world_engine::Loot;
use baylee_world_protocol::{Character, Prize, wire};
use serde::{Serialize, de::DeserializeOwned};

pub(super) trait Record: Serialize + DeserializeOwned {
    const KIND: u8;
    const LIMIT: usize;
}

impl Record for Character {
    const KIND: u8 = b'C';
    const LIMIT: usize = 16 * 1024;
}

impl Record for Loot {
    const KIND: u8 = b'L';
    const LIMIT: usize = 512;
}

impl Record for Prize {
    const KIND: u8 = b'P';
    const LIMIT: usize = 128;
}

const CBOR_V1: u8 = 1;

pub(super) fn encode<T: Record>(value: &T) -> Result<Vec<u8>, Error> {
    let mut bytes = wire::encode(value).map_err(|_| Error::Invalid)?;
    let header = [CBOR_V1, T::KIND];
    if bytes.len() + header.len() > T::LIMIT {
        return Err(Error::Invalid);
    }
    bytes.splice(..0, header);
    Ok(bytes)
}

pub(super) fn decode<T: Record>(bytes: &[u8]) -> Result<T, Error> {
    if bytes.len() > T::LIMIT {
        return Err(Error::Corrupt);
    }
    match bytes {
        [CBOR_V1, kind, payload @ ..] if *kind == T::KIND => {
            wire::decode(payload).map_err(|_| Error::Corrupt)
        }
        // COMPAT(realm JSON records): serde_json::to_vec wrote an object
        // for each of the three types. Only a genuine legacy prefix can
        // enter this branch. Never retry a failed binary decode as JSON.
        [b'{', ..] => serde_json::from_slice(bytes).map_err(|_| Error::Corrupt),
        _ => Err(Error::Corrupt),
    }
}
