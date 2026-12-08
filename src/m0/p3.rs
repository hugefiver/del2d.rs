use super::p0::T014;
use super::p2::T067;
use byteorder::{BigEndian, ReadBytesExt};
use std::io::{Read, Seek};

const K007: [u8; 4] = [0x43, 0x41, 0x46, 0x46];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum T062 {
    NotInit,
    Png,
    NoPreview,
    Unknown(u8),
}

impl From<u8> for T062 {
    fn from(v: u8) -> Self {
        match v {
            0 => T062::NotInit,
            1 => T062::Png,
            127 => T062::NoPreview,
            other => {
                log::debug!("Unknown ImageType: {}", other);
                T062::Unknown(other)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorType {
    NotInit,
    Argb,
    Rgb,
    NoPreview,
    Unknown(u8),
}

impl From<u8> for ColorType {
    fn from(v: u8) -> Self {
        match v {
            0 => ColorType::NotInit,
            1 => ColorType::Argb,
            2 => ColorType::Rgb,
            127 => ColorType::NoPreview,
            other => {
                log::debug!("Unknown ColorType: {}", other);
                ColorType::Unknown(other)
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct T146 {
    pub image_type: T062,
    pub color_type: ColorType,
    pub width: u16,
    pub height: u16,
    pub start_position: u64,
    pub file_size: u32,
}

impl T146 {
    pub fn f274(&self) -> bool {
        self.image_type != T062::NoPreview && self.image_type != T062::NotInit && self.file_size > 0
    }

    fn read<R: Read + Seek>(reader: &mut R) -> Result<Self, T014> {
        let image_type = T062::from(reader.read_u8().map_err(T014::Io)?);
        let color_type = ColorType::from(reader.read_u8().map_err(T014::Io)?);

        let mut pad = [0u8; 2];
        reader.read_exact(&mut pad).map_err(T014::Io)?;

        let width = reader.read_u16::<BigEndian>().map_err(T014::Io)?;
        let height = reader.read_u16::<BigEndian>().map_err(T014::Io)?;

        let start_position = reader.read_u64::<BigEndian>().map_err(T014::Io)?;

        let file_size = reader.read_u32::<BigEndian>().map_err(T014::Io)?;

        Ok(T146 {
            image_type,
            color_type,
            width,
            height,
            start_position,
            file_size,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version {
    pub major: u8,
    pub minor: u8,
    pub patch: u8,
}

impl Version {
    fn read<R: Read>(reader: &mut R) -> Result<Self, T014> {
        let major = reader.read_u8().map_err(T014::Io)?;
        let minor = reader.read_u8().map_err(T014::Io)?;
        let patch = reader.read_u8().map_err(T014::Io)?;
        Ok(Version {
            major,
            minor,
            patch,
        })
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[derive(Debug, Clone)]
pub struct Header {
    pub archive_version: Version,
    pub format_identifier: [u8; 4],
    pub format_version: Version,
    pub key: T067,
    pub preview_image: T146,
}

impl Header {
    pub fn read<R: Read + Seek>(reader: &mut R) -> Result<Self, T014> {
        let mut magic = [0u8; 4];
        reader.read_exact(&mut magic).map_err(T014::Io)?;
        if magic != K007 {
            log::error!("Bad magic: expected {:02X?}, got {:02X?}", K007, magic);
            return Err(T014::BadMagic);
        }

        let archive_version = Version::read(reader)?;
        log::debug!("Archive version: {}", archive_version);

        let mut format_identifier = [0u8; 4];
        reader
            .read_exact(&mut format_identifier)
            .map_err(T014::Io)?;
        log::debug!(
            "Format identifier: {:?}",
            std::str::from_utf8(&format_identifier).unwrap_or("???")
        );

        let format_version = Version::read(reader)?;
        log::debug!("Format version: {}", format_version);

        let key_raw = reader.read_u32::<BigEndian>().map_err(T014::Io)?;
        let key = T067::new(key_raw);
        log::debug!("Obfuscation key: {}", key);

        let mut pad = [0u8; 8];
        reader.read_exact(&mut pad).map_err(T014::Io)?;

        let preview_image = T146::read(reader)?;
        if preview_image.f274() {
            log::debug!(
                "Preview image: {}x{}, type={:?}",
                preview_image.width,
                preview_image.height,
                preview_image.image_type
            );
        } else {
            log::debug!("No preview image");
        }

        let mut pad2 = [0u8; 8];
        reader.read_exact(&mut pad2).map_err(T014::Io)?;

        Ok(Header {
            archive_version,
            format_identifier,
            format_version,
            key,
            preview_image,
        })
    }
}
