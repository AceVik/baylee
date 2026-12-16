//! One bounded CBOR value per packet. Named fields keep optional and legacy
//! appearance fields unambiguous. Links enforce their own smaller budgets.
use serde::{Serialize, de::DeserializeOwned};

const LIMIT: usize = 512 * 1024;

/// Never propagate payload fragments (including credentials) to a log.
#[derive(Debug, thiserror::Error)]
#[error("invalid or oversized Adventure payload")]
pub struct Error;

/// Encode a packet or a persistent record.
///
/// # Errors
/// Unserializable values or records larger than the package limit.
pub fn encode<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    ciborium::into_writer(value, &mut bytes).map_err(|_| Error)?;
    if bytes.len() > LIMIT {
        return Err(Error);
    }
    Ok(bytes)
}

/// Decode exactly one record, with a nesting limit independent of frame size.
///
/// # Errors
/// Reject malformed, oversized, deeply nested and concatenated records.
pub fn decode<T: DeserializeOwned>(mut bytes: &[u8]) -> Result<T, Error> {
    if bytes.len() > LIMIT {
        return Err(Error);
    }
    let result =
        ciborium::de::from_reader_with_recursion_limit(&mut bytes, 48).map_err(|_| Error)?;
    if !bytes.is_empty() {
        return Err(Error);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Appearance, Event};

    #[test]
    fn exactly_one_bounded_record() {
        let look = Appearance {
            beard: 6,
            ..Appearance::default()
        };
        let mut bytes = encode(&look).unwrap();
        assert_eq!(decode::<Appearance>(&bytes).unwrap(), look);
        assert!(bytes.len() < serde_json::to_vec(&look).unwrap().len());
        assert!(decode::<Appearance>(&bytes[..bytes.len() - 1]).is_err());
        bytes.push(0);
        assert!(decode::<Appearance>(&bytes).is_err());
        assert!(decode::<Event>(br#""Create""#).is_err());
        assert!(decode::<Vec<u8>>(&vec![0; LIMIT + 1]).is_err());
        assert!(decode::<serde::de::IgnoredAny>(&[0x81; 96]).is_err());
    }
}
