use std::io::{self, Seek, SeekFrom, Write};

use byteorder::{BigEndian, LittleEndian, WriteBytesExt};

use super::{T014, T022, T067, Version};

pub(super) const EDITOR_GUARD_BYTES: [u8; 2] = [0x62, 0x63];

#[derive(Clone, Copy)]
pub(crate) struct BorrowedEntry<'a> {
    pub file_path: &'a str,
    pub tag: &'a str,
    pub data: &'a [u8],
    pub compress_option: T022,
    pub is_obfuscated: bool,
}

pub(super) fn validate_entry_key(key: T067, entry: BorrowedEntry<'_>) -> Result<(), T014> {
    if key != T067::K107 && !entry.is_obfuscated {
        return Err(T014::InvalidInput(format!(
            "nonzero CAFF key requires obfuscated file data for entry '{}'",
            entry.file_path
        )));
    }
    Ok(())
}

pub(super) fn write_header<W: Write>(
    w: &mut W,
    format_identifier: [u8; 4],
    format_version: Version,
    archive_version: Version,
    key: T067,
    entry_count: usize,
) -> Result<(), T014> {
    w.write_all(b"CAFF")?;
    write_version(w, &archive_version)?;
    w.write_all(&format_identifier)?;
    write_version(w, &format_version)?;
    w.write_u32::<BigEndian>(u32::from(key))?;
    w.write_all(&[0u8; 8])?;

    w.write_all(&[127, 127, 0, 0])?;
    w.write_u16::<BigEndian>(0)?;
    w.write_u16::<BigEndian>(0)?;
    w.write_u64::<BigEndian>(0)?;
    w.write_u32::<BigEndian>(0)?;
    w.write_all(&[0u8; 8])?;

    let entry_count = u32::try_from(entry_count)
        .map_err(|_| T014::InvalidInput("CAFF entry count exceeds u32".to_string()))?;
    w.write_u32::<BigEndian>(entry_count ^ u32::from(key))?;
    Ok(())
}

pub(super) fn write_metadata<W: Write + Seek>(
    w: &mut W,
    entry: BorrowedEntry<'_>,
    key: T067,
    start_position: u64,
    file_size: u32,
) -> Result<u64, T014> {
    write_encrypted_string(w, entry.file_path, key)?;
    write_encrypted_string(w, entry.tag, key)?;
    let offset = w.stream_position()?;
    w.write_u64::<BigEndian>(start_position ^ u64::from(key))?;
    w.write_u32::<BigEndian>(file_size ^ u32::from(key))?;
    w.write_u8(u8::from(entry.is_obfuscated) ^ u8::from(key))?;
    let compression = match entry.compress_option {
        T022::Raw => 0x10,
        T022::Fast => 0x21,
        T022::Small => 0x25,
        T022::Unknown(value) => value,
    };
    w.write_u8(compression ^ u8::from(key))?;
    w.write_all(&[0u8; 8])?;
    Ok(offset)
}

pub(super) fn backfill_start_position<W: Write + Seek>(
    w: &mut W,
    offset: u64,
    position: u64,
    key: T067,
) -> Result<(), T014> {
    w.seek(SeekFrom::Start(offset))?;
    w.write_u64::<BigEndian>(position ^ u64::from(key))?;
    Ok(())
}

pub(super) fn write_entry_data<W: Write + Seek>(
    w: &mut W,
    entry: BorrowedEntry<'_>,
    key: T067,
) -> Result<u32, T014> {
    let start = w.stream_position()?;
    let mut out = XorWriter {
        inner: w,
        key: if entry.is_obfuscated {
            u8::from(key)
        } else {
            0
        },
    };
    match entry.compress_option {
        T022::Fast => write_zip(&mut out, entry.data, flate2::Compression::fast())?,
        T022::Small => write_zip(&mut out, entry.data, flate2::Compression::best())?,
        T022::Raw | T022::Unknown(_) => {
            u32::try_from(entry.data.len()).map_err(|_| {
                T014::InvalidInput("CAFF entry data exceeds u32 file_size".to_string())
            })?;
            out.write_all(entry.data)?;
        }
    }
    let end = out.stream_position()?;
    encoded_size(start, end, "CAFF entry data exceeds u32 file_size")
}

fn encoded_size(start: u64, end: u64, message: &str) -> Result<u32, T014> {
    end.checked_sub(start)
        .and_then(|size| u32::try_from(size).ok())
        .ok_or_else(|| T014::InvalidInput(message.to_string()))
}

struct XorWriter<'a, W> {
    inner: &'a mut W,
    key: u8,
}

impl<W: Write> Write for XorWriter<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.key == 0 {
            return self.inner.write(bytes);
        }
        let mut scratch = [0; 4096];
        let count = bytes.len().min(scratch.len());
        for (target, source) in scratch[..count].iter_mut().zip(bytes) {
            *target = *source ^ self.key;
        }
        self.inner.write(&scratch[..count])
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

impl<W: Seek> Seek for XorWriter<'_, W> {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        self.inner.seek(position)
    }
}

fn write_version<W: Write>(w: &mut W, version: &Version) -> Result<(), T014> {
    w.write_all(&[version.major, version.minor, version.patch])?;
    Ok(())
}

fn write_varint<W: Write>(w: &mut W, value: usize, key: T067) -> Result<(), T014> {
    let kb = u8::from(key);
    if value < 0x80 {
        w.write_u8((value as u8) ^ kb)?;
    } else if value < 0x4000 {
        w.write_u8((((value >> 7) as u8 & 0x7F) | 0x80) ^ kb)?;
        w.write_u8(((value & 0x7F) as u8) ^ kb)?;
    } else if value < 0x200000 {
        w.write_u8((((value >> 14) as u8 & 0x7F) | 0x80) ^ kb)?;
        w.write_u8((((value >> 7) as u8 & 0x7F) | 0x80) ^ kb)?;
        w.write_u8(((value & 0x7F) as u8) ^ kb)?;
    } else if value < 0x10000000 {
        w.write_u8((((value >> 21) as u8 & 0x7F) | 0x80) ^ kb)?;
        w.write_u8((((value >> 14) as u8 & 0x7F) | 0x80) ^ kb)?;
        w.write_u8((((value >> 7) as u8 & 0x7F) | 0x80) ^ kb)?;
        w.write_u8(((value & 0x7F) as u8) ^ kb)?;
    } else {
        return Err(T014::VarIntTooLarge);
    }
    Ok(())
}

fn write_encrypted_string<W: Write>(w: &mut W, value: &str, key: T067) -> Result<(), T014> {
    write_varint(w, value.len(), key)?;
    XorWriter {
        inner: w,
        key: u8::from(key),
    }
    .write_all(value.as_bytes())?;
    Ok(())
}

fn write_zip<W: Write + Seek>(
    w: &mut W,
    data: &[u8],
    level: flate2::Compression,
) -> Result<(), T014> {
    let uncompressed_len = u32::try_from(data.len())
        .map_err(|_| T014::InvalidInput("ZIP uncompressed data exceeds u32".to_string()))?;
    let mut crc = flate2::Crc::new();
    crc.update(data);
    let header_start = w.stream_position()?;
    let size_offset = header_start
        .checked_add(18)
        .ok_or_else(|| T014::InvalidInput("ZIP size offset overflows u64".to_string()))?;

    w.write_u32::<LittleEndian>(0x04034b50)?;
    w.write_u16::<LittleEndian>(20)?;
    w.write_u16::<LittleEndian>(0)?;
    w.write_u16::<LittleEndian>(8)?;
    w.write_u16::<LittleEndian>(0)?;
    w.write_u16::<LittleEndian>(0)?;
    w.write_u32::<LittleEndian>(crc.sum())?;
    w.write_u32::<LittleEndian>(0)?;
    w.write_u32::<LittleEndian>(uncompressed_len)?;
    w.write_u16::<LittleEndian>(8)?;
    w.write_u16::<LittleEndian>(0)?;
    w.write_all(b"contents")?;
    let data_start = w.stream_position()?;
    let mut encoder = flate2::write::DeflateEncoder::new(&mut *w, level);
    encoder.write_all(data)?;
    encoder.finish()?;
    let end = w.stream_position()?;
    let compressed_len = encoded_size(data_start, end, "ZIP compressed data exceeds u32")?;
    w.seek(SeekFrom::Start(size_offset))?;
    w.write_u32::<LittleEndian>(compressed_len)?;
    w.seek(SeekFrom::Start(end))?;
    Ok(())
}
