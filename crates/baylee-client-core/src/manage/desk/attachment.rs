//! Report files have no path or address. Decode on the worker, never in a frame.
use super::{Block, Trouble, code::Language, sheet::PictureSource};
use central_api::{
    admin::client::Ask,
    reports::{MAX_CLIENT_GZIP, MAX_RECORD_GZIP, Part},
};
use serde_json::Value;
use std::io::Read;
use std::sync::Arc;

/// One bounded text preview and the optional embedded screenshot.
#[derive(Clone)]
pub struct File {
    text: Arc<str>,
    image: Option<Arc<[u8]>>,
}
impl std::fmt::Debug for File {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Attachment")
    }
}
impl File {
    pub(crate) fn sample() -> Self {
        Self {
            text: Arc::from("{\n  \"build\": \"0.6.0\",\n  \"screen\": \"album\"\n}"),
            image: None,
        }
    }
    pub(super) fn blocks(&self, title: String) -> Vec<Block> {
        let mut blocks = vec![];
        if let Some(bytes) = &self.image {
            blocks.push(Block::Picture {
                source: PictureSource::Bytes(bytes.clone()),
                alt: title.clone(),
            });
        }
        blocks.push(Block::Code {
            title,
            text: self.text.to_string(),
            lang: Language::Json,
        });
        blocks
    }
}

/// Read the exact successive chunks of one file.
/// # Errors
/// A refusal, inconsistent length or malformed compression stops the read.
pub fn download(
    ask: &Ask,
    mut get: impl FnMut(Ask) -> Result<Value, Trouble>,
) -> Result<File, Trouble> {
    let Ask::Attachment {
        report,
        part,
        offset: 0,
    } = *ask
    else {
        return Err(Trouble::Unfit);
    };
    let limit = match part {
        Part::Client => MAX_CLIENT_GZIP,
        Part::Record => MAX_RECORD_GZIP,
    };
    let mut buffer = Vec::new();
    let mut length = None;
    loop {
        let offset = u32::try_from(buffer.len()).map_err(|_| Trouble::Unfit)?;
        let mut answer = get(Ask::Attachment {
            report,
            part,
            offset,
        })?;
        if answer["answer"] != "attachment" {
            return Err(Trouble::Missing);
        }
        let total = answer["total"]
            .as_u64()
            .filter(|n| *n <= u64::from(limit))
            .ok_or(Trouble::Unfit)?;
        let chunk: Vec<u8> =
            serde_json::from_value(answer["bytes"].take()).map_err(|_| Trouble::Unfit)?;
        if chunk.is_empty()
            || length.is_some_and(|was| was != total)
            || u64::from(offset) + u64::try_from(chunk.len()).unwrap_or(u64::MAX) > total
        {
            return Err(Trouble::Unfit);
        }
        buffer.extend_from_slice(&chunk);
        if u64::try_from(buffer.len()).ok() == Some(total) {
            break;
        }
        length = Some(total);
    }
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(buffer.as_slice())
        .take(5 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|_| Trouble::Unfit)?;
    let mut image = None;
    let text = if part == Part::Client
        && let Ok(mut client) = serde_json::from_slice::<Value>(&bytes)
    {
        if let Some(png) = client.pointer_mut("/screenshot/png_base64") {
            image = png
                .as_str()
                .and_then(|s| baylee_seal::b64::std_padded::decode(s).ok())
                .map(Arc::from);
            *png = Value::Null;
        }
        serde_json::to_string_pretty(&client).map_err(|_| Trouble::Unfit)?
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    };
    Ok(File {
        text: Arc::from(text),
        image,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;
    #[test]
    fn only_embedded_bytes_make_a_picture_and_an_empty_chunk_stops() {
        let ask = || Ask::Attachment {
            report: [1; 16],
            part: Part::Client,
            offset: 0,
        };
        let mut writer = flate2::write::GzEncoder::new(vec![], flate2::Compression::fast());
        writer
            .write_all(
                br#"{"screenshot":{"png_base64":"YWJj"},"text":"https://example.test/a.jpg"}"#,
            )
            .unwrap();
        let data = writer.finish().unwrap();
        let file=download(&ask(),|q|{
            let Ask::Attachment{offset,..}=q else{panic!()};
            let start=usize::try_from(offset).unwrap();
            Ok(json!({"answer":"attachment","total":data.len(),"bytes":&data[start..(start+12).min(data.len())]}))
        }).unwrap();
        assert_eq!(file.image.as_deref(), Some(b"abc".as_slice()));
        assert!(file.text.contains("https://example.test/a.jpg"));
        assert!(
            download(&ask(), |_| Ok(
                json!({"answer":"attachment","bytes":[],"total":9})
            ))
            .is_err()
        );
    }
}
