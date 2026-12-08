use super::p0::T014;
use super::p1;
use super::p2::T067;
use byteorder::{BigEndian, ReadBytesExt};
use std::io::{Read, Seek};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum T022 {
    Raw,
    Fast,
    Small,
    Unknown(u8),
}

impl From<u8> for T022 {
    fn from(v: u8) -> Self {
        match v {
            0x10 => T022::Raw,
            0x21 => T022::Fast,
            0x25 => T022::Small,
            other => {
                log::debug!("Unknown CompressOption serialize_no: {:#04X}", other);
                T022::Unknown(other)
            }
        }
    }
}

impl std::fmt::Display for T022 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            T022::Raw => write!(f, "RAW"),
            T022::Fast => write!(f, "FAST"),
            T022::Small => write!(f, "SMALL"),
            T022::Unknown(v) => write!(f, "UNKNOWN({:#04X})", v),
        }
    }
}

#[derive(Debug, Clone)]
pub struct T046 {
    pub file_path: String,
    pub tag: String,

    pub start_position: u64,
    pub file_size: u32,
    pub is_obfuscated: bool,
    pub compress_option: T022,
}

impl T046 {
    pub(super) const K070: u64 = 25;

    pub fn f472<R: Read + Seek>(reader: &mut R, key: T067) -> Result<Self, T014> {
        let file_path = p1::f467(reader, key)?;
        if file_path.is_empty() {
            log::warn!("Empty file path in entry metadata");
            return Err(T014::EmptyFilename);
        }

        let tag = p1::f467(reader, key)?;

        let raw_start_pos = reader.read_u64::<BigEndian>().map_err(T014::Io)?;
        let start_position = raw_start_pos ^ u64::from(key);
        log::trace!(
            "  raw_start_pos={:#018X}, decoded={:#018X}",
            raw_start_pos,
            start_position
        );

        let raw_file_size = reader.read_u32::<BigEndian>().map_err(T014::Io)?;
        let file_size = raw_file_size ^ u32::from(key);

        let raw_obf = reader.read_u8().map_err(T014::Io)?;
        let is_obfuscated = (raw_obf ^ u8::from(key)) != 0;

        let raw_compress = reader.read_u8().map_err(T014::Io)?;
        let compress_option = T022::from(raw_compress ^ u8::from(key));

        let mut pad = [0u8; 8];
        reader.read_exact(&mut pad).map_err(T014::Io)?;

        Ok(T046 {
            file_path,
            tag,
            start_position,
            file_size,
            is_obfuscated,
            compress_option,
        })
    }
}
