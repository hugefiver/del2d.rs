use super::{T014, T022, T067, Version, s0::BorrowedEntry, s2};
use std::io::{Cursor, Seek, Write};

const K043: Version = Version {
    major: 4,
    minor: 0,
    patch: 1,
};
const K042: Version = Version {
    major: 4,
    minor: 1,
    patch: 5,
};
const K003: Version = Version {
    major: 1,
    minor: 0,
    patch: 0,
};

fn f331(data: &[u8]) -> BorrowedEntry<'_> {
    BorrowedEntry {
        file_path: "main.xml",
        tag: "main_xml",
        data,
        compress_option: T022::Small,
        is_obfuscated: false,
    }
}

pub(crate) fn f351<'a>(
    xml: &'a [u8],
    files: &'a [(String, Vec<u8>)],
) -> impl Iterator<Item = BorrowedEntry<'a>> {
    std::iter::once(f331(xml)).chain(files.iter().map(|(path, data)| BorrowedEntry {
        file_path: path,
        tag: path,
        data,
        compress_option: T022::Raw,
        is_obfuscated: false,
    }))
}

pub(crate) fn f718(w: &mut (impl Write + Seek), entries: &[BorrowedEntry<'_>]) -> Result<(), T014> {
    s2::write_archive(w, *b"cmo3", K043, K003, T067::K107, entries)
}

pub(crate) fn f705(w: &mut (impl Write + Seek), xml: &[u8]) -> Result<(), T014> {
    s2::write_archive(w, *b"can3", K042, K003, T067::K107, &[f331(xml)])
}

pub(crate) fn f348(xml: &[u8], files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, T014> {
    let entries: Vec<_> = f351(xml, files).collect();
    let mut out = Cursor::new(Vec::new());
    f718(&mut out, &entries)?;
    Ok(out.into_inner())
}

pub(crate) fn animation_bytes(xml: &[u8]) -> Result<Vec<u8>, T014> {
    let mut out = Cursor::new(Vec::new());
    f705(&mut out, xml)?;
    Ok(out.into_inner())
}
