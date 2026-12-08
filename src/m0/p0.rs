use thiserror::Error;

#[derive(Error, Debug)]
pub enum T014 {
    #[error("Bad magic: expected CAFF header")]
    BadMagic,

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("XML serialization error: {0}")]
    Xml(#[from] crate::m1::T249),

    #[error("VarInt too large (> 4 bytes / >= 268435456)")]
    VarIntTooLarge,

    #[error("Invalid UTF-8 in string: {0}")]
    InvalidUtf8(#[from] std::string::FromUtf8Error),

    #[error("Entry index {0} out of range")]
    EntryIndexOutOfRange(usize),

    #[error("ZIP decompression error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("Empty filename in entry metadata")]
    EmptyFilename,

    #[error("Unexpected EOF while reading {context}")]
    UnexpectedEof { context: String },

    #[error("Invalid compression option: {0}")]
    InvalidCompression(u8),
}
