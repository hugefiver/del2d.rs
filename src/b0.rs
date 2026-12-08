use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static K103: AtomicU64 = AtomicU64::new(0);

const K068: usize = 128;

pub(crate) fn f031<F>(destination: &Path, writer: F) -> io::Result<()>
where
    F: FnOnce(&mut File) -> io::Result<()>,
{
    f032(destination, writer)
}

fn f032(destination: &Path, writer: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let destination_name = destination.file_name().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "atomic replacement destination must have a file name",
        )
    })?;
    fs::create_dir_all(parent)?;

    let (temp_path, mut temp_file) = f150(parent, destination_name)?;
    let write_result = (|| {
        writer(&mut temp_file)?;
        temp_file.flush()?;
        temp_file.sync_all()
    })();
    drop(temp_file);

    if let Err(error) = write_result {
        let _ = fs::remove_file(&temp_path);
        return Err(error);
    }

    let installed = publish_temp_file(&temp_path, destination);
    if let Err(error) = installed {
        let _ = fs::remove_file(&temp_path);
        return Err(error);
    }

    Ok(())
}

pub(crate) fn f030(path: &Path, bytes: &[u8]) -> io::Result<()> {
    f031(path, |writer| writer.write_all(bytes))
}

pub(crate) fn f029(source: &Path, destination: &Path) -> io::Result<u64> {
    let mut copied = 0;
    f031(destination, |writer| {
        let mut reader = BufReader::new(File::open(source)?);
        copied = io::copy(&mut reader, writer)?;
        Ok(())
    })?;
    Ok(copied)
}

fn f150(parent: &Path, destination_name: &std::ffi::OsStr) -> io::Result<(PathBuf, File)> {
    for _ in 0..K068 {
        let sequence = K103.fetch_add(1, Ordering::Relaxed);
        let mut temp_name = OsString::from(destination_name);
        temp_name.push(format!(".del2d-tmp-{}-{sequence}", std::process::id()));
        let temp_path = parent.join(temp_name);
        match OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp_path)
        {
            Ok(file) => return Ok((temp_path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "failed to create a unique atomic replacement temp file after 128 attempts",
    ))
}

#[cfg(not(windows))]
fn publish_temp_file(temp_path: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(temp_path, destination)
}

#[cfg(windows)]
fn f702(path: &Path) -> io::Result<Vec<u16>> {
    use std::os::windows::ffi::OsStrExt;

    const SEP: u16 = b'\\' as u16;
    const K002: u16 = b'/' as u16;
    const K030: u16 = b':' as u16;
    const DOT: u16 = b'.' as u16;
    const K090: u16 = b'?' as u16;
    const K105: &[u16] = &[SEP, SEP, K090, SEP];
    const K076: &[u16] = &[SEP, K090, K090, SEP];
    const K104: &[u16] = &[
        SEP,
        SEP,
        K090,
        SEP,
        b'U' as u16,
        b'N' as u16,
        b'C' as u16,
        SEP,
    ];

    let mut wide = path.as_os_str().encode_wide().collect::<Vec<_>>();
    if wide.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "atomic replacement path contains an interior NUL",
        ));
    }
    wide.push(0);
    if wide.starts_with(K105) || wide.starts_with(K076) {
        return Ok(wide);
    }
    const K050: usize = 248;
    if wide.len() < K050 {
        match wide.as_slice() {
            [drive, K030, 0] | [drive, K030, SEP | K002, ..] if *drive != SEP && *drive != K002 => {
                return Ok(wide);
            }
            [SEP | K002, SEP | K002, ..] => return Ok(wide),
            _ => {}
        }
    }

    let absolute = std::path::absolute(path)?;
    let absolute = absolute.as_os_str().encode_wide().collect::<Vec<_>>();
    let (prefix, tail) = match absolute.as_slice() {
        [_, K030, SEP, ..] => (K105, absolute.as_slice()),
        [SEP, SEP, DOT, SEP, ..] => (K105, &absolute[4..]),
        [SEP, SEP, K090, SEP, ..] | [SEP, K090, K090, SEP, ..] => (&[][..], absolute.as_slice()),
        [SEP, SEP, ..] => (K104, &absolute[2..]),
        _ => (&[][..], absolute.as_slice()),
    };
    let mut result = Vec::with_capacity(prefix.len() + tail.len() + 1);
    result.extend_from_slice(prefix);
    result.extend_from_slice(tail);
    result.push(0);
    Ok(result)
}

#[cfg(windows)]
fn publish_temp_file(temp_path: &Path, destination: &Path) -> io::Result<()> {
    const K073: u32 = 0x1;
    const K074: u32 = 0x8;

    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(
            existing_file_name: *const u16,
            new_file_name: *const u16,
            flags: u32,
        ) -> i32;
    }

    let source = f702(temp_path)?;
    let target = f702(destination)?;
    let moved = unsafe { MoveFileExW(source.as_ptr(), target.as_ptr(), K073 | K074) };
    if moved == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
