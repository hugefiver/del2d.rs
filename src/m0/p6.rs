use super::p0::T014;
use super::p2::T067;
use super::p3::Version;
use super::p4::T022;
use byteorder::{BigEndian, LittleEndian, WriteBytesExt};
use std::io::{self, Cursor, Seek, SeekFrom, Write};

const EDITOR_GUARD_BYTES: [u8; 2] = [0x62, 0x63];

#[derive(Clone, Copy)]
struct BorrowedEntry<'a> {
    file_path: &'a str,
    tag: &'a str,
    data: &'a [u8],
    compress_option: T022,
    is_obfuscated: bool,
}

pub struct T247 {
    pub file_path: String,
    pub tag: String,
    pub data: Vec<u8>,
    pub compress_option: T022,
    pub is_obfuscated: bool,
}

impl T247 {
    fn borrowed(&self) -> BorrowedEntry<'_> {
        BorrowedEntry {
            file_path: &self.file_path,
            tag: &self.tag,
            data: &self.data,
            compress_option: self.compress_option,
            is_obfuscated: self.is_obfuscated,
        }
    }
}

pub fn write_archive<W: Write + Seek>(
    w: &mut W,
    format_identifier: [u8; 4],
    format_version: Version,
    archive_version: Version,
    key: T067,
    entries: &[T247],
) -> Result<(), T014> {
    f643(key, entries)?;

    let mut processed = Vec::new();
    processed.try_reserve(entries.len()).map_err(|_| {
        T014::InvalidInput(format!(
            "CAFF entry count {} exceeds allocatable processed-data capacity",
            entries.len()
        ))
    })?;
    for entry in entries {
        processed.push(f436(entry, key)?);
    }
    let mut processed_sizes = Vec::new();
    processed_sizes.try_reserve(processed.len()).map_err(|_| {
        T014::InvalidInput(format!(
            "CAFF entry count {} exceeds allocatable size-table capacity",
            processed.len()
        ))
    })?;
    for data in &processed {
        processed_sizes.push(u32::try_from(data.len()).map_err(|_| {
            T014::InvalidInput("CAFF entry data exceeds u32 file_size".to_string())
        })?);
    }

    write_header(
        w,
        format_identifier,
        format_version,
        archive_version,
        key,
        entries.len(),
    )?;

    let mut start_pos_offsets = Vec::new();
    start_pos_offsets.try_reserve(entries.len()).map_err(|_| {
        T014::InvalidInput(format!(
            "CAFF entry count {} exceeds allocatable start-position table capacity",
            entries.len()
        ))
    })?;

    for (i, entry) in entries.iter().enumerate() {
        let offset = write_metadata(w, entry.borrowed(), key, 0, processed_sizes[i])?;
        start_pos_offsets.push(offset);
    }

    let mut actual_positions = Vec::new();
    actual_positions.try_reserve(entries.len()).map_err(|_| {
        T014::InvalidInput(format!(
            "CAFF entry count {} exceeds allocatable data-position table capacity",
            entries.len()
        ))
    })?;
    for data in &processed {
        actual_positions.push(w.stream_position()?);
        w.write_all(data)?;
    }
    w.write_all(&EDITOR_GUARD_BYTES)?;

    for (i, &offset) in start_pos_offsets.iter().enumerate() {
        backfill_start_position(w, offset, actual_positions[i], key)?;
    }

    Ok(())
}

pub(crate) fn animation_bytes(xml: &[u8]) -> Result<Vec<u8>, T014> {
    let entry = T247 {
        file_path: "main.xml".to_string(),
        tag: "main_xml".to_string(),
        data: xml.to_vec(),
        compress_option: T022::Small,
        is_obfuscated: false,
    };
    let mut out = Cursor::new(Vec::new());
    write_archive(
        &mut out,
        *b"can3",
        Version {
            major: 4,
            minor: 1,
            patch: 5,
        },
        Version {
            major: 1,
            minor: 0,
            patch: 0,
        },
        T067::K107,
        &[entry],
    )?;
    Ok(out.into_inner())
}

fn f643(key: T067, entries: &[T247]) -> Result<(), T014> {
    for entry in entries {
        validate_entry_key(key, entry.borrowed())?;
    }

    Ok(())
}

fn f436(entry: &T247, key: T067) -> Result<Vec<u8>, T014> {
    let mut data = Cursor::new(Vec::new());
    write_entry_data(&mut data, entry.borrowed(), key)?;
    Ok(data.into_inner())
}

fn validate_entry_key(key: T067, entry: BorrowedEntry<'_>) -> Result<(), T014> {
    if key != T067::K107 && !entry.is_obfuscated {
        return Err(T014::InvalidInput(format!(
            "nonzero CAFF key requires obfuscated file data for entry '{}'",
            entry.file_path
        )));
    }
    Ok(())
}

fn write_header<W: Write>(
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

fn write_metadata<W: Write + Seek>(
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

fn backfill_start_position<W: Write + Seek>(
    w: &mut W,
    offset: u64,
    position: u64,
    key: T067,
) -> Result<(), T014> {
    w.seek(SeekFrom::Start(offset))?;
    w.write_u64::<BigEndian>(position ^ u64::from(key))?;
    Ok(())
}

fn write_entry_data<W: Write + Seek>(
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
