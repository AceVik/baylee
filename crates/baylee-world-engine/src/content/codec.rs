//! Decode by signature, independent of the path used by an operator.
use super::schema::{FORMAT, MAGIC};
use super::{ContentError, MAX_PACK_BYTES, Package, World, wire};

/// Authoring and deployment formats for Adventure packages.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PackFormat {
    /// Versioned CBOR container.
    Binary,
    /// Original editable text format.
    Json,
}

fn checked(bytes: &[u8]) -> Result<(), ContentError> {
    if bytes.len() > MAX_PACK_BYTES {
        return Err(ContentError::TooLarge);
    }
    Ok(())
}

fn json_error(e: &serde_json::Error) -> ContentError {
    ContentError::Json {
        line: e.line(),
        column: e.column(),
    }
}

impl Package {
    pub(super) fn json(bytes: &[u8]) -> Result<Self, ContentError> {
        checked(bytes)?;
        serde_json::from_slice(bytes).map_err(|e| json_error(&e))
    }

    pub(super) fn parse(bytes: &[u8]) -> Result<Self, ContentError> {
        let Some(container) = bytes.strip_prefix(MAGIC) else {
            return Self::json(bytes);
        };
        checked(bytes)?;
        let (&version, payload) = container.split_first().ok_or(ContentError::Binary)?;
        if version != FORMAT {
            return Err(ContentError::Format(version));
        }
        wire::decode(payload).map_err(|_| ContentError::Binary)
    }
}

impl PackFormat {
    /// Encode a raw editor CBOR record using the package schema's field
    /// order, defaults, signature and version. As with other untrusted file
    /// bytes, validate the result with `convert` before use.
    ///
    /// # Errors
    /// Invalid CBOR, mismatched package schema or oversized container.
    pub fn frame_editor_record(payload: &[u8]) -> Result<Vec<u8>, ContentError> {
        let package: Package = wire::decode(payload).map_err(|_| ContentError::Binary)?;
        package.binary().ok_or(ContentError::TooLarge)
    }

    /// Validate an entire package and prepare the requested bytes for export.
    /// Retain the original bytes if the format already matches.
    ///
    /// # Errors
    /// Invalid content, or either representation exceeds the package limit.
    pub fn convert(self, bytes: &[u8]) -> Result<Vec<u8>, ContentError> {
        self.convert_with_world(bytes).map(|(output, _)| output)
    }

    /// Validate and return both the exact export bytes and the simulation
    /// assembled from them. Editors can preview computed positions without
    /// building a second navigation graph. The digest covers the export.
    ///
    /// # Errors
    /// Invalid content, or either representation exceeds the package limit.
    pub fn convert_with_world(self, bytes: &[u8]) -> Result<(Vec<u8>, World), ContentError> {
        let package = Package::parse(bytes)?;
        // Encode authored data before assembly adds synthetic version 1 gates.
        let converted = match (self, bytes.starts_with(MAGIC)) {
            (Self::Json, true) => serde_json::to_vec(&package).map_err(|e| json_error(&e))?,
            (Self::Binary, false) => package.binary().ok_or(ContentError::TooLarge)?,
            _ => bytes.to_vec(),
        };
        checked(&converted)?;
        let world = World::assemble(package, &converted)?;
        Ok((converted, world))
    }
}
