mod p0;
mod p1;
mod p2;
mod p3;
mod p4;
mod p5;
pub mod p6;

pub use p0::T014;
pub use p2::T067;
pub use p3::{ColorType, Header, T062, T146, Version};
pub use p4::{T022, T046};

pub fn invalid_input(message: impl Into<String>) -> T014 {
    T014::InvalidInput(message.into())
}

use byteorder::{BigEndian, ReadBytesExt};
use std::io::{Read, Seek, SeekFrom};
use std::ops::Range;

#[derive(Debug)]
pub struct T004 {
    pub header: Header,
    pub entries: Vec<T046>,

    raw_data: Vec<T033>,
    data_slices: Vec<Option<T042>>,
}

#[derive(Debug)]
struct T033 {
    start: u64,
    end: u64,
    xor: u8,
    data: Vec<u8>,
}

#[derive(Debug)]
struct T042 {
    span_index: usize,
    range: Range<usize>,
}

struct T032 {
    entry_index: usize,
    start: u64,
    end: u64,
    xor: u8,
}

impl T004 {
    pub const K052: [u8; 4] = [0x43, 0x41, 0x46, 0x46];

    pub fn read<R: Read + Seek>(reader: &mut R) -> Result<Self, T014> {
        log::info!("Starting CAFF archive read");

        let header = Header::read(reader)?;
        log::debug!(
            "Header parsed: key={:?}, format_id={:?}",
            header.key,
            std::str::from_utf8(&header.format_identifier).unwrap_or("???")
        );

        let key = header.key;

        let file_count = reader.read_u32::<BigEndian>().map_err(T014::Io)? ^ u32::from(key);
        log::info!("Archive contains {} file entries", file_count);

        let metadata_start = reader.stream_position().map_err(T014::Io)?;
        let input_end = reader.seek(SeekFrom::End(0)).map_err(T014::Io)?;
        reader
            .seek(SeekFrom::Start(metadata_start))
            .map_err(T014::Io)?;
        let remaining = input_end
            .checked_sub(metadata_start)
            .ok_or_else(|| invalid_input("CAFF metadata starts outside the input"))?;
        if u64::from(file_count) > remaining / T046::K070 {
            return Err(invalid_input(format!(
                "CAFF file count {file_count} cannot fit in {remaining} remaining bytes"
            )));
        }

        let file_count_usize = usize::try_from(file_count).map_err(|_| {
            invalid_input(format!(
                "CAFF file count {file_count} does not fit in usize"
            ))
        })?;
        let mut entries = Vec::new();
        entries.try_reserve(file_count_usize).map_err(|_| {
            invalid_input(format!(
                "CAFF file count {file_count} exceeds allocatable capacity"
            ))
        })?;
        for i in 0..file_count {
            match T046::f472(reader, key) {
                Ok(entry) => {
                    log::debug!(
                        "Entry {}: path='{}', tag='{}', size={}, compressed={:?}",
                        i,
                        entry.file_path,
                        entry.tag,
                        entry.file_size,
                        entry.compress_option
                    );
                    entries.push(entry);
                }
                Err(e) => {
                    log::error!("Failed to read entry {} metadata: {}", i, e);
                    return Err(e);
                }
            }
        }

        let archive_len = reader.seek(SeekFrom::End(0)).map_err(T014::Io)?;
        let mut final_position = archive_len;
        for (i, entry) in entries.iter().enumerate() {
            let end = f644(i, entry, archive_len)?;
            if entry.file_size != 0 {
                final_position = end;
            }
        }

        let mut ranges = Vec::new();
        ranges.try_reserve_exact(entries.len()).map_err(|_| {
            invalid_input(format!(
                "CAFF entry count {} exceeds allocatable range-table capacity",
                entries.len()
            ))
        })?;
        for (i, entry) in entries.iter().enumerate() {
            if entry.file_size == 0 {
                continue;
            }
            ranges.push(T032 {
                entry_index: i,
                start: entry.start_position,
                end: entry
                    .start_position
                    .checked_add(u64::from(entry.file_size))
                    .ok_or_else(|| invalid_input("CAFF entry data range overflows u64"))?,
                xor: if entry.is_obfuscated { key.into() } else { 0 },
            });
        }
        ranges.sort_unstable_by_key(|range| (range.xor, range.start));

        let mut data_slices = Vec::new();
        data_slices.try_reserve_exact(entries.len()).map_err(|_| {
            invalid_input(format!(
                "CAFF entry count {} exceeds allocatable slice-table capacity",
                entries.len()
            ))
        })?;
        data_slices.resize_with(entries.len(), || None);
        let mut raw_data: Vec<T033> = Vec::new();
        raw_data.try_reserve_exact(ranges.len()).map_err(|_| {
            invalid_input(format!(
                "CAFF range count {} exceeds allocatable span-table capacity",
                ranges.len()
            ))
        })?;
        for range in ranges {
            if let Some(span) = raw_data
                .last_mut()
                .filter(|span| span.xor == range.xor && range.start <= span.end)
            {
                span.end = span.end.max(range.end);
            } else {
                raw_data.push(T033 {
                    start: range.start,
                    end: range.end,
                    xor: range.xor,
                    data: Vec::new(),
                });
            }
            let span_index = raw_data
                .len()
                .checked_sub(1)
                .ok_or_else(|| invalid_input("CAFF entry has no data span"))?;
            let span = &raw_data[span_index];
            let span_len = f159(span)?;
            let offset = range
                .start
                .checked_sub(span.start)
                .and_then(|offset| usize::try_from(offset).ok())
                .ok_or_else(|| invalid_input("CAFF entry slice offset does not fit in usize"))?;
            let size = range
                .end
                .checked_sub(range.start)
                .and_then(|size| usize::try_from(size).ok())
                .ok_or_else(|| invalid_input("CAFF entry slice length does not fit in usize"))?;
            data_slices[range.entry_index] = Some(T042 {
                span_index,
                range: f112(span_len, offset, size, "CAFF entry slice")?,
            });
        }

        let mut total_size = 0usize;
        for span in &raw_data {
            total_size = total_size
                .checked_add(f159(span)?)
                .ok_or_else(|| invalid_input("CAFF total data span length overflows usize"))?;
        }
        log::debug!(
            "Reading {} CAFF data spans, {} decoded bytes",
            raw_data.len(),
            total_size
        );
        for span in &mut raw_data {
            let size = f159(span)?;
            span.data.try_reserve_exact(size).map_err(|_| {
                invalid_input(format!(
                    "CAFF data span {}..{} exceeds allocatable capacity",
                    span.start, span.end
                ))
            })?;
            span.data.resize(size, 0);
            reader.seek(SeekFrom::Start(span.start)).map_err(T014::Io)?;
            reader.read_exact(&mut span.data).map_err(T014::Io)?;
            if span.xor != 0 {
                for byte in &mut span.data {
                    *byte ^= span.xor;
                }
            }
        }
        reader
            .seek(SeekFrom::Start(final_position))
            .map_err(T014::Io)?;

        log::info!("CAFF archive read complete: {} entries", entries.len());

        Ok(T004 {
            header,
            entries,
            raw_data,
            data_slices,
        })
    }

    pub fn f263(&self, index: usize) -> Result<Vec<u8>, T014> {
        let data = self.f265(index)?;
        let entry = &self.entries[index];

        match entry.compress_option {
            T022::Raw => Ok(data.to_vec()),
            T022::Fast | T022::Small => Self::f162(data).map_err(|e| {
                log::error!(
                    "Failed to decompress entry {} '{}': {}",
                    index,
                    entry.file_path,
                    e
                );
                e
            }),
            T022::Unknown(v) => {
                log::warn!(
                    "Unknown compression type {} for entry '{}', returning raw data",
                    v,
                    entry.file_path
                );
                Ok(data.to_vec())
            }
        }
    }

    pub fn f265(&self, index: usize) -> Result<&[u8], T014> {
        let slice = self
            .data_slices
            .get(index)
            .ok_or(T014::EntryIndexOutOfRange(index))?;
        match slice {
            Some(slice) => Ok(&self.raw_data[slice.span_index].data[slice.range.clone()]),
            None => Ok(&[]),
        }
    }

    pub fn f225(&self, path: &str) -> Option<(usize, &T046)> {
        self.entries
            .iter()
            .enumerate()
            .find(|(_, e)| e.file_path == path)
    }

    pub fn f226(&self, tag: &str) -> Option<(usize, &T046)> {
        self.entries.iter().enumerate().find(|(_, e)| e.tag == tag)
    }

    fn f162(data: &[u8]) -> Result<Vec<u8>, T014> {
        p5::decompress(data)
    }
}

fn f644(index: usize, entry: &T046, archive_len: u64) -> Result<u64, T014> {
    let end = entry
        .start_position
        .checked_add(u64::from(entry.file_size))
        .ok_or_else(|| {
            invalid_input(format!(
                "entry {index} '{}' data range overflows u64: start={}, size={}",
                entry.file_path, entry.start_position, entry.file_size
            ))
        })?;

    if end > archive_len {
        return Err(invalid_input(format!(
            "entry {index} '{}' data range {}..{} is outside archive bounds 0..{}",
            entry.file_path, entry.start_position, end, archive_len
        )));
    }

    Ok(end)
}

fn f159(span: &T033) -> Result<usize, T014> {
    span.end
        .checked_sub(span.start)
        .and_then(|size| usize::try_from(size).ok())
        .ok_or_else(|| invalid_input("CAFF data span length does not fit in usize"))
}

fn f112(data_len: usize, start: usize, size: usize, context: &str) -> Result<Range<usize>, T014> {
    let end = start.checked_add(size).ok_or_else(|| {
        invalid_input(format!(
            "{context} overflows usize: start={start}, size={size}, len={data_len}"
        ))
    })?;

    if end > data_len {
        return Err(invalid_input(format!(
            "{context} {start}..{end} is outside archive bounds 0..{data_len}"
        )));
    }

    Ok(start..end)
}
