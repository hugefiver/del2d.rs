use super::{T014, f112, invalid_input};
use byteorder::{LittleEndian, ReadBytesExt};
use flate2::{Crc, Decompress, FlushDecompress, Status};
use std::io::Cursor;

const K051: u32 = 0x04034b50;
const K036: u32 = 0x08074b50;
const K099: usize = 32 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct T065 {
    crc32: u32,
    compressed_size: u64,
    uncompressed_size: u64,
}

struct T070 {
    method: u16,
    has_descriptor: bool,
    has_zip64: bool,
    integrity: T065,
    data_start: usize,
}

pub(super) fn decompress(data: &[u8]) -> Result<Vec<u8>, T014> {
    let header = T070::read(data)?;
    match header.method {
        0 if header.has_descriptor => Err(unsupported("STORED entry with data descriptor")),
        0 => f481(header.f135(data)?, header.integrity),
        8 if header.has_descriptor => {
            let compressed = &data[header.data_start..];
            let actual = f281(compressed, None, None)?;
            let descriptor_start = usize::try_from(actual.compressed_size)
                .map_err(|_| invalid_input("ZIP consumed size does not fit in usize"))?;
            let descriptor = compressed
                .get(descriptor_start..)
                .ok_or_else(|| invalid_input("ZIP descriptor starts outside data"))?;
            if !f169(descriptor, actual, header.has_zip64) {
                return Err(f291("Missing or inconsistent ZIP data descriptor"));
            }

            let output_size = usize::try_from(actual.uncompressed_size)
                .map_err(|_| invalid_input("ZIP output size does not fit in usize"))?;
            let mut output = Vec::new();
            output
                .try_reserve_exact(output_size)
                .map_err(|_| invalid_input("ZIP output exceeds allocatable capacity"))?;
            let materialized = f281(
                &compressed[..descriptor_start],
                Some(actual.uncompressed_size),
                Some(&mut output),
            )?;
            if materialized != actual {
                return Err(f291("ZIP materialized entry integrity mismatch"));
            }
            Ok(output)
        }
        8 => {
            usize::try_from(header.integrity.uncompressed_size)
                .map_err(|_| invalid_input("ZIP output size does not fit in usize"))?;
            let mut output = Vec::new();
            let actual = f281(
                header.f135(data)?,
                Some(header.integrity.uncompressed_size),
                Some(&mut output),
            )?;
            if actual != header.integrity {
                return Err(f291("ZIP local entry integrity mismatch"));
            }
            Ok(output)
        }
        _ => Err(unsupported("Unsupported compression method")),
    }
}

impl T070 {
    fn read(data: &[u8]) -> Result<Self, T014> {
        let fixed = f112(data.len(), 0, 30, "ZIP local header")?;
        let mut reader = Cursor::new(&data[fixed]);
        if reader.read_u32::<LittleEndian>()? != K051 {
            return Err(f291("Invalid local file header signature"));
        }
        let _version = reader.read_u16::<LittleEndian>()?;
        let flags = reader.read_u16::<LittleEndian>()?;
        if flags & 1 != 0 {
            return Err(unsupported("Encrypted ZIP entry"));
        }
        let method = reader.read_u16::<LittleEndian>()?;
        let _time = reader.read_u16::<LittleEndian>()?;
        let _date = reader.read_u16::<LittleEndian>()?;
        let crc32 = reader.read_u32::<LittleEndian>()?;
        let compressed_size = reader.read_u32::<LittleEndian>()?;
        let uncompressed_size = reader.read_u32::<LittleEndian>()?;
        let filename_size = usize::from(reader.read_u16::<LittleEndian>()?);
        let extra_size = usize::from(reader.read_u16::<LittleEndian>()?);
        let filename = f112(data.len(), 30, filename_size, "ZIP filename range")?;
        let extra = f112(data.len(), filename.end, extra_size, "ZIP extra range")?;
        let zip64 = f486(&data[extra.clone()])?;
        let has_descriptor = flags & 8 != 0;
        let (compressed_size, uncompressed_size) =
            if !has_descriptor && (compressed_size == u32::MAX || uncompressed_size == u32::MAX) {
                let (uncompressed, compressed) =
                    zip64.ok_or_else(|| f291("Missing ZIP64 local size pair"))?;
                (compressed, uncompressed)
            } else {
                (u64::from(compressed_size), u64::from(uncompressed_size))
            };
        Ok(Self {
            method,
            has_descriptor,
            has_zip64: zip64.is_some(),
            integrity: T065 {
                crc32,
                compressed_size,
                uncompressed_size,
            },
            data_start: extra.end,
        })
    }

    fn f135<'a>(&self, data: &'a [u8]) -> Result<&'a [u8], T014> {
        let size = usize::try_from(self.integrity.compressed_size)
            .map_err(|_| invalid_input("ZIP compressed size does not fit in usize"))?;
        let range = f112(data.len(), self.data_start, size, "ZIP entry data range")?;
        Ok(&data[range])
    }
}

fn f486(extra: &[u8]) -> Result<Option<(u64, u64)>, T014> {
    let mut offset = 0;
    let mut sizes = None;
    while offset < extra.len() {
        let fixed = f112(extra.len(), offset, 4, "ZIP extra header")?;
        let mut reader = Cursor::new(&extra[fixed.clone()]);
        let id = reader.read_u16::<LittleEndian>()?;
        let size = usize::from(reader.read_u16::<LittleEndian>()?);
        let field = f112(extra.len(), fixed.end, size, "ZIP extra payload")?;
        if id == 1 {
            if size < 16 {
                return Err(f291("Incomplete ZIP64 local size pair"));
            }
            let mut reader = Cursor::new(&extra[field.clone()]);
            let uncompressed = reader.read_u64::<LittleEndian>()?;
            let compressed = reader.read_u64::<LittleEndian>()?;
            if sizes.is_none() {
                sizes = Some((uncompressed, compressed));
            }
        }
        offset = field.end;
    }
    Ok(sizes)
}

fn f481(data: &[u8], expected: T065) -> Result<Vec<u8>, T014> {
    if expected.compressed_size != expected.uncompressed_size {
        return Err(f291("STORED ZIP entry size mismatch"));
    }
    let mut crc = Crc::new();
    for chunk in data.chunks(K099) {
        crc.update(chunk);
    }
    if crc.sum() != expected.crc32 {
        return Err(f291("STORED ZIP entry CRC mismatch"));
    }
    let mut output = Vec::new();
    f015(&mut output, data)?;
    Ok(output)
}

fn f281(
    input: &[u8],
    output_limit: Option<u64>,
    mut output: Option<&mut Vec<u8>>,
) -> Result<T065, T014> {
    let mut decoder = Decompress::new(false);
    let mut scratch = [0; K099];
    let mut crc = Crc::new();
    loop {
        let before_in = decoder.total_in();
        let before_out = decoder.total_out();
        let offset = usize::try_from(before_in)
            .map_err(|_| invalid_input("ZIP consumed size does not fit in usize"))?;
        let remaining = input
            .get(offset..)
            .ok_or_else(|| invalid_input("ZIP decoder consumed outside input"))?;
        let status = decoder
            .decompress(remaining, &mut scratch, FlushDecompress::None)
            .map_err(|error| {
                T014::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, error))
            })?;
        let consumed = decoder
            .total_in()
            .checked_sub(before_in)
            .ok_or_else(|| invalid_input("ZIP compressed byte count overflow"))?;
        let produced = decoder
            .total_out()
            .checked_sub(before_out)
            .and_then(|size| usize::try_from(size).ok())
            .filter(|&size| size <= scratch.len())
            .ok_or_else(|| invalid_input("ZIP output byte count overflow"))?;
        if output_limit.is_some_and(|limit| decoder.total_out() > limit) {
            return Err(f291("ZIP output exceeds local size"));
        }
        if let Some(output) = output.as_deref_mut() {
            f015(output, &scratch[..produced])?;
        }
        crc.update(&scratch[..produced]);
        if status == Status::StreamEnd {
            return Ok(T065 {
                crc32: crc.sum(),
                compressed_size: decoder.total_in(),
                uncompressed_size: decoder.total_out(),
            });
        }
        if consumed == 0 && produced == 0 {
            return Err(f291("Incomplete DEFLATE stream"));
        }
    }
}

fn f015(output: &mut Vec<u8>, bytes: &[u8]) -> Result<(), T014> {
    output
        .len()
        .checked_add(bytes.len())
        .ok_or_else(|| invalid_input("ZIP output size overflows usize"))?;
    output
        .try_reserve(bytes.len())
        .map_err(|_| invalid_input("ZIP output exceeds allocatable capacity"))?;
    output.extend_from_slice(bytes);
    Ok(())
}

fn f169(data: &[u8], actual: T065, has_zip64: bool) -> bool {
    let fits_32 = actual.compressed_size <= u64::from(u32::MAX)
        && actual.uncompressed_size <= u64::from(u32::MAX);
    if (has_zip64 || !fits_32)
        && (f168(data, true, false) == Some(actual) || f168(data, true, true) == Some(actual))
    {
        return true;
    }
    fits_32 && (f168(data, false, false) == Some(actual) || f168(data, false, true) == Some(actual))
}

fn f168(data: &[u8], zip64: bool, signed: bool) -> Option<T065> {
    let mut reader = Cursor::new(data);
    if signed && reader.read_u32::<LittleEndian>().ok()? != K036 {
        return None;
    }
    let crc32 = reader.read_u32::<LittleEndian>().ok()?;
    let (compressed_size, uncompressed_size) = if zip64 {
        (
            reader.read_u64::<LittleEndian>().ok()?,
            reader.read_u64::<LittleEndian>().ok()?,
        )
    } else {
        (
            u64::from(reader.read_u32::<LittleEndian>().ok()?),
            u64::from(reader.read_u32::<LittleEndian>().ok()?),
        )
    };
    Some(T065 {
        crc32,
        compressed_size,
        uncompressed_size,
    })
}

fn f291(message: &'static str) -> T014 {
    T014::Zip(zip::result::ZipError::InvalidArchive(message))
}

fn unsupported(message: &'static str) -> T014 {
    T014::Zip(zip::result::ZipError::UnsupportedArchive(message))
}
