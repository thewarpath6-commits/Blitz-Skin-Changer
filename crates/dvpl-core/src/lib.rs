//! Conservative parser for the public SmartDLC DVPL footer format.
//! Footer layout: input size, stored/compressed size, CRC32 of stored block,
//! compression type, then ASCII "DVPL". See docs/RESOURCE-RESEARCH.md.

use std::io::Read;
use thiserror::Error;

const FOOTER_LEN: usize = 20;
const MAGIC: &[u8; 4] = b"DVPL";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    None,
    Lz4,
    Lz4Hc,
    Rfc1951,
    Unknown(u32),
}

impl From<u32> for Compression {
    fn from(value: u32) -> Self {
        match value {
            0 => Self::None,
            1 => Self::Lz4,
            2 => Self::Lz4Hc,
            3 => Self::Rfc1951,
            other => Self::Unknown(other),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DvplInfo {
    pub input_size: u32,
    pub stored_size: u32,
    pub crc32: u32,
    pub compression: Compression,
    pub payload_range: std::ops::Range<usize>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DvplError {
    #[error("file is shorter than the 20-byte DVPL footer")]
    TooShort,
    #[error("missing DVPL footer magic")]
    BadMagic,
    #[error("stored size does not match payload length")]
    StoredSizeMismatch,
    #[error("CRC32 mismatch")]
    CrcMismatch,
    #[error("unsupported compression type: {0}")]
    UnsupportedCompression(u32),
    #[error("decompressed output size does not match footer")]
    OutputSizeMismatch,
    #[error("LZ4 decompression failed")]
    Lz4,
    #[error("RFC1951 decompression failed")]
    Deflate,
}

fn u32le(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(
        bytes[offset..offset + 4]
            .try_into()
            .expect("fixed footer slice"),
    )
}

/// Parse and validate the footer and stored payload checksum.
pub fn inspect(data: &[u8]) -> Result<DvplInfo, DvplError> {
    if data.len() < FOOTER_LEN {
        return Err(DvplError::TooShort);
    }
    let footer_start = data.len() - FOOTER_LEN;
    let footer = &data[footer_start..];
    if &footer[16..20] != MAGIC {
        return Err(DvplError::BadMagic);
    }

    let input_size = u32le(footer, 0);
    let stored_size = u32le(footer, 4);
    let crc32 = u32le(footer, 8);
    let compression = Compression::from(u32le(footer, 12));
    let payload = &data[..footer_start];

    if stored_size as usize != payload.len() {
        return Err(DvplError::StoredSizeMismatch);
    }
    let actual_crc = crc32fast::hash(payload);
    if actual_crc != crc32 {
        return Err(DvplError::CrcMismatch);
    }

    Ok(DvplInfo {
        input_size,
        stored_size,
        crc32,
        compression,
        payload_range: 0..footer_start,
    })
}

/// Decode supported DVPL payloads, limiting RFC1951 output to the declared size.
pub fn decode(data: &[u8]) -> Result<Vec<u8>, DvplError> {
    let info = inspect(data)?;
    let payload = &data[info.payload_range];
    let expected = info.input_size as usize;

    let output = match info.compression {
        Compression::None => payload.to_vec(),
        Compression::Lz4 | Compression::Lz4Hc => {
            lz4_flex::block::decompress(payload, expected).map_err(|_| DvplError::Lz4)?
        }
        Compression::Rfc1951 => {
            let decoder = flate2::read::DeflateDecoder::new(payload);
            let mut limited = decoder.take(info.input_size as u64 + 1);
            let mut output = Vec::with_capacity(expected.min(8 * 1024 * 1024));
            limited
                .read_to_end(&mut output)
                .map_err(|_| DvplError::Deflate)?;
            output
        }
        Compression::Unknown(value) => return Err(DvplError::UnsupportedCompression(value)),
    };

    if output.len() != expected {
        return Err(DvplError::OutputSizeMismatch);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{write::DeflateEncoder, Compression as DeflateLevel};
    use std::io::Write;

    fn fixture(payload: &[u8], input_size: u32, kind: u32) -> Vec<u8> {
        let mut bytes = payload.to_vec();
        bytes.extend_from_slice(&input_size.to_le_bytes());
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&crc32fast::hash(payload).to_le_bytes());
        bytes.extend_from_slice(&kind.to_le_bytes());
        bytes.extend_from_slice(MAGIC);
        bytes
    }

    #[test]
    fn inspect_uncompressed_fixture() {
        let bytes = fixture(b"synthetic test", 14, 0);
        let info = inspect(&bytes).unwrap();
        assert_eq!(info.compression, Compression::None);
        assert_eq!(decode(&bytes).unwrap(), b"synthetic test");
    }

    #[test]
    fn decodes_rfc1951_fixture() {
        let original = b"synthetic RFC1951 payload for unit testing";
        let mut encoder = DeflateEncoder::new(Vec::new(), DeflateLevel::default());
        encoder.write_all(original).unwrap();
        let compressed = encoder.finish().unwrap();
        let bytes = fixture(&compressed, original.len() as u32, 3);
        assert_eq!(decode(&bytes).unwrap(), original);
    }

    #[test]
    fn rejects_rfc1951_output_larger_than_declared_size() {
        let original = b"payload larger than declared";
        let mut encoder = DeflateEncoder::new(Vec::new(), DeflateLevel::default());
        encoder.write_all(original).unwrap();
        let compressed = encoder.finish().unwrap();
        let bytes = fixture(&compressed, 4, 3);
        assert_eq!(decode(&bytes), Err(DvplError::OutputSizeMismatch));
    }

    #[test]
    fn detects_corrupt_payload() {
        let mut bytes = fixture(b"synthetic", 9, 0);
        bytes[0] ^= 0xFF;
        assert_eq!(inspect(&bytes), Err(DvplError::CrcMismatch));
    }

    #[test]
    fn rejects_wrong_magic() {
        let mut bytes = fixture(b"x", 1, 0);
        let last = bytes.len() - 1;
        bytes[last] = b'X';
        assert_eq!(inspect(&bytes), Err(DvplError::BadMagic));
    }
}
