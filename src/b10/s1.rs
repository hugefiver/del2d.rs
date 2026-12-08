use crate::*;

pub(crate) fn f549(output: &Path, raw: &str) -> Option<PathBuf> {
    let mut relative = PathBuf::new();
    for component in Path::new(raw).components() {
        match component {
            Component::Normal(part) => relative.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if relative.as_os_str().is_empty() {
        return None;
    }

    let dest = output.join(relative);
    dest.starts_with(output).then_some(dest)
}

#[cfg(windows)]
pub(crate) fn normalize_unicode_nfc(value: &str) -> Option<String> {
    #[link(name = "Normaliz")]
    unsafe extern "system" {
        fn NormalizeString(
            norm_form: i32,
            source: *const u16,
            source_len: i32,
            destination: *mut u16,
            destination_len: i32,
        ) -> i32;
    }

    let source: Vec<u16> = value.encode_utf16().collect();
    let source_len = i32::try_from(source.len()).ok()?;
    let required =
        unsafe { NormalizeString(1, source.as_ptr(), source_len, std::ptr::null_mut(), 0) };
    if required <= 0 {
        return None;
    }
    let mut destination = vec![0u16; required as usize];
    let written = unsafe {
        NormalizeString(
            1,
            source.as_ptr(),
            source_len,
            destination.as_mut_ptr(),
            required,
        )
    };
    if written <= 0 {
        return None;
    }
    String::from_utf16(&destination[..written as usize]).ok()
}

#[cfg(not(windows))]
pub(crate) fn normalize_unicode_nfc(value: &str) -> Option<String> {
    Some(value.to_string())
}

pub(crate) fn f297(component: &str) -> bool {
    let stem = component.split('.').next().unwrap_or(component);
    let upper = stem.to_uppercase();
    matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        upper.strip_prefix(prefix).is_some_and(|suffix| {
            matches!(
                suffix,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    })
}

pub(crate) fn f389(raw: &str) -> Result<String, String> {
    if raw.is_empty() {
        return Err("archive entry path is empty".to_string());
    }
    let slash_path = raw.replace('\\', "/");
    if slash_path.starts_with('/') || slash_path.ends_with('/') {
        return Err("archive entry path must be a nonempty relative file path".to_string());
    }

    let mut normalized = Vec::new();
    for component in slash_path.split('/') {
        if component.is_empty() || component == "." || component == ".." {
            return Err(
                "archive entry path contains an empty, current, or parent component".to_string(),
            );
        }
        if component
            .chars()
            .any(|character| character <= '\u{1f}' || "<>:\"|?*".contains(character))
        {
            return Err(
                "archive entry path contains a Windows-invalid character or ADS/drive colon"
                    .to_string(),
            );
        }
        if component.ends_with(['.', ' ']) {
            return Err("archive entry path component has a trailing dot or space".to_string());
        }
        if f297(component) {
            return Err("archive entry path contains a reserved Windows device name".to_string());
        }
        let component = normalize_unicode_nfc(component)
            .ok_or_else(|| "archive entry path Unicode NFC normalization failed".to_string())?;
        normalized.push(component);
    }
    Ok(normalized.join("/"))
}

pub(crate) fn f317(path: &Path) -> Result<PathBuf, String> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|error| format!("cannot resolve current directory: {error}"))?
            .join(path)
    };
    let mut normalized = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::Prefix(_) | Component::RootDir | Component::Normal(_) => {
                normalized.push(component.as_os_str());
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() {
                    return Err(format!(
                        "path escapes its filesystem root: {}",
                        path.display()
                    ));
                }
            }
        }
    }
    Ok(normalized)
}

pub(crate) fn f346(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;

        const K039: u32 = 0x400;
        metadata.file_attributes() & K039 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

pub(crate) fn f496(path: &Path) -> std::io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if f346(&metadata) => Err(std::io::Error::other(format!(
            "refusing reparse point or symlink output leaf: {}",
            path.display()
        ))),
        Ok(metadata) if metadata.is_file() => Ok(()),
        Ok(_) => Err(std::io::Error::other(format!(
            "output leaf is not a regular file: {}",
            path.display()
        ))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(windows)]
pub(crate) struct T072 {
    pub(crate) _handles: Vec<File>,
}

#[cfg(windows)]
pub(crate) fn f328(path: &Path) -> std::io::Result<T072> {
    f327(path, 0x1 | 0x2)
}

#[cfg(windows)]
pub(crate) fn f327(path: &Path, share_mode: u32) -> std::io::Result<T072> {
    use std::os::windows::fs::OpenOptionsExt;

    const K040: u32 = 0x0200_0000;
    const K041: u32 = 0x0020_0000;

    let absolute =
        f317(path).map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    let mut handles = Vec::new();
    let mut current = PathBuf::new();
    for component in absolute.components() {
        current.push(component.as_os_str());
        if matches!(component, Component::Prefix(_)) {
            continue;
        }
        let mut options = OpenOptions::new();
        options.read(true).share_mode(share_mode);
        options.custom_flags(K040 | K041);
        let handle = match options.open(&current) {
            Ok(handle) => handle,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                match fs::create_dir(&current) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(error),
                }
                options.open(&current)?
            }
            Err(error) => return Err(error),
        };
        let metadata = handle.metadata()?;
        if f346(&metadata) || !metadata.is_dir() {
            return Err(std::io::Error::other(format!(
                "refusing non-directory or reparse point in extraction path: {}",
                current.display()
            )));
        }
        handles.push(handle);
    }
    if handles.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "extraction destination has no lockable parent directory",
        ));
    }
    Ok(T072 { _handles: handles })
}

#[cfg(not(windows))]
pub(crate) fn f149(path: &Path) -> Result<(), std::io::Error> {
    let absolute =
        f317(path).map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    let mut current = PathBuf::new();
    for component in absolute.components() {
        current.push(component.as_os_str());
        if matches!(component, Component::Prefix(_)) {
            continue;
        }
        match fs::symlink_metadata(&current) {
            Ok(metadata) => {
                if f346(&metadata) || !metadata.is_dir() {
                    return Err(std::io::Error::other(format!(
                        "refusing non-directory or reparse point in extraction path: {}",
                        current.display()
                    )));
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                match fs::create_dir(&current) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(error),
                }
                let metadata = fs::symlink_metadata(&current)?;
                if f346(&metadata) || !metadata.is_dir() {
                    return Err(std::io::Error::other(format!(
                        "created extraction directory became a reparse point or non-directory: {}",
                        current.display()
                    )));
                }
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

pub(crate) fn f019(path: &Path) -> Result<String, String> {
    let absolute = f317(path)?;
    let value = absolute
        .to_str()
        .ok_or_else(|| "destination path is not valid Unicode".to_string())?;
    let normalized = normalize_unicode_nfc(&value.replace('/', "\\"))
        .ok_or_else(|| "destination path Unicode NFC normalization failed".to_string())?;
    Ok(normalized.to_lowercase())
}

pub(crate) fn f020(first: &str, second: &str) -> bool {
    first == second
        || first
            .strip_prefix(second)
            .is_some_and(|suffix| suffix.starts_with('\\'))
        || second
            .strip_prefix(first)
            .is_some_and(|suffix| suffix.starts_with('\\'))
}
