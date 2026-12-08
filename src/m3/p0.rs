use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum T077 {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("Bad magic: expected MOC3, got {0:02X} {1:02X} {2:02X} {3:02X}")]
    BadMagic(u8, u8, u8, u8),

    #[error("Unsupported MOC3 version: {0}")]
    UnsupportedVersion(u8),

    #[error("Big-endian MOC3 files are not supported")]
    BigEndianUnsupported,

    #[error("MOC3 section {slot} ({name}) is missing for count {count}")]
    MissingSection {
        slot: usize,
        name: &'static str,
        count: usize,
    },

    #[error("MOC3 section {slot} ({name}) size overflow: count {count}, element size {elem_size}")]
    SectionSizeOverflow {
        slot: usize,
        name: &'static str,
        count: usize,
        elem_size: usize,
    },

    #[error(
        "MOC3 section {slot} ({name}) out of bounds: offset {offset}, byte length {byte_len}, file length {file_len}"
    )]
    SectionOutOfBounds {
        slot: usize,
        name: &'static str,
        offset: u64,
        byte_len: u64,
        file_len: u64,
    },

    #[error(
        "MOC3 parallel array length mismatch in {section}.{field}: expected {expected}, got {actual}"
    )]
    ParallelArrayLength {
        section: &'static str,
        field: &'static str,
        expected: usize,
        actual: usize,
    },

    #[error("MOC3 range out of bounds in {owner}.{field}: begin {begin}, count {count}, len {len}")]
    InvalidRange {
        owner: &'static str,
        field: &'static str,
        begin: i32,
        count: i32,
        len: usize,
    },

    #[error("MOC3 index out of bounds in {owner}.{field}: index {index}, len {len}")]
    InvalidIndex {
        owner: &'static str,
        field: &'static str,
        index: i32,
        len: usize,
    },

    #[error("MOC3 enum out of bounds in {owner}.{field}: value {value}")]
    InvalidEnum {
        owner: &'static str,
        field: &'static str,
        value: u32,
    },

    #[error("Invalid UTF-8 in MOC3 {section} id at index {index}: {source}")]
    InvalidUtf8 {
        section: &'static str,
        index: usize,
        #[source]
        source: std::string::FromUtf8Error,
    },
}
