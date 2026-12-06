//! Conservative parser for the public SmartDLC DVPL footer format.
//! Footer layout: input size, stored/compressed size, CRC32 of stored block,
//! compression type, then ASCII "DVPL". See docs/RESOURCE-RESEARCH.md.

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

/// Decode compression types 0 (none), 1 (LZ4 block), and 2 (LZ4-HC block).
/// RFC1951 is identified but intentionally not decoded yet.
pub fn decode(data: &[u8]) -> Result<Vec<u8>, DvplError> {
    let info = inspect(data)?;
    let payload = &data[info.payload_range];
    let expected = info.input_size as usize;

    let output = match info.compression {
        Compression::None => payload.to_vec(),
        Compression::Lz4 | Compression::Lz4Hc => {
            lz4_flex::block::decompress(payload, expected).map_err(|_| DvplError::Lz4)?
        }
        Compression::Rfc1951 => return Err(DvplError::UnsupportedCompression(3)),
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
