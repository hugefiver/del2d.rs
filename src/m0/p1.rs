use super::p0::T014;
use super::p2::T067;
use byteorder::ReadBytesExt;
use std::io::{Read, Seek, SeekFrom};

pub fn f484<R: Read + Seek>(reader: &mut R, key: T067) -> Result<usize, T014> {
    let key_byte: u8 = key.into();

    let b0 = reader.read_u8().map_err(T014::Io)? ^ key_byte;
    if (b0 & 0x80) == 0 {
        return Ok(b0 as usize);
    }

    let b1 = reader.read_u8().map_err(T014::Io)? ^ key_byte;
    if (b1 & 0x80) == 0 {
        return Ok((((b0 & 0x7F) as usize) << 7) | ((b1 & 0x7F) as usize));
    }

    let b2 = reader.read_u8().map_err(T014::Io)? ^ key_byte;
    if (b2 & 0x80) == 0 {
        return Ok((((b0 & 0x7F) as usize) << 14) | (((b1 & 0x7F) as usize) << 7) | (b2 as usize));
    }

    let b3 = reader.read_u8().map_err(T014::Io)? ^ key_byte;
    if (b3 & 0x80) == 0 {
        return Ok((((b0 & 0x7F) as usize) << 21)
            | (((b1 & 0x7F) as usize) << 14)
            | (((b2 & 0x7F) as usize) << 7)
            | (b3 as usize));
    }

    Err(T014::VarIntTooLarge)
}

pub fn f467<R: Read + Seek>(reader: &mut R, key: T067) -> Result<String, T014> {
    let len = f484(reader, key)?;
    if len == 0 {
        return Ok(String::new());
    }

    let start = reader.stream_position().map_err(T014::Io)?;
    let end = reader.seek(SeekFrom::End(0)).map_err(T014::Io)?;
    reader.seek(SeekFrom::Start(start)).map_err(T014::Io)?;
    if end
        .checked_sub(start)
        .is_none_or(|remaining| len as u64 > remaining)
    {
        return Err(super::invalid_input(format!(
            "CAFF string length {len} exceeds remaining input"
        )));
    }
    let key_byte: u8 = key.into();
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(len)
        .map_err(|_| super::invalid_input("CAFF string exceeds allocatable capacity"))?;
    bytes.resize(len, 0);
    reader.read_exact(&mut bytes).map_err(T014::Io)?;

    if key_byte != 0 {
        for b in bytes.iter_mut() {
            *b ^= key_byte;
        }
    }

    String::from_utf8(bytes).map_err(T014::InvalidUtf8)
}
