use std::io::{Seek, SeekFrom, Write};

use super::s0::{self, BorrowedEntry};
use super::{T014, T067, Version};

pub(crate) fn write_archive<W: Write + Seek>(
    w: &mut W,
    format_identifier: [u8; 4],
    format_version: Version,
    archive_version: Version,
    key: T067,
    entries: &[BorrowedEntry<'_>],
) -> Result<(), T014> {
    for &entry in entries {
        s0::validate_entry_key(key, entry)?;
    }
    s0::write_header(
        w,
        format_identifier,
        format_version,
        archive_version,
        key,
        entries.len(),
    )?;
    let mut metadata_position = w.stream_position()?;
    for &entry in entries {
        s0::write_metadata(w, entry, key, 0, 0)?;
    }

    let mut final_start = None;
    for &entry in entries {
        let start = w.stream_position()?;
        let size = s0::write_entry_data(w, entry, key)?;
        let end = w.stream_position()?;
        w.seek(SeekFrom::Start(metadata_position))?;
        let offset = s0::write_metadata(w, entry, key, start, size)?;
        metadata_position = w.stream_position()?;
        w.seek(SeekFrom::Start(end))?;
        final_start = Some((offset, start));
    }
    w.write_all(&s0::EDITOR_GUARD_BYTES)?;
    if let Some((offset, start)) = final_start {
        s0::backfill_start_position(w, offset, start, key)?;
    }
    Ok(())
}
