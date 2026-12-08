#[cfg(windows)]
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use del2d::m5::{T015, file_identity};

pub(crate) fn f399(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other(format!(
            "protected input is not a regular file: {}",
            path.display()
        )));
    }
    identity(&file)?;
    Ok(file)
}

pub(crate) fn identity(file: &File) -> io::Result<T015> {
    file_identity(file).ok_or_else(|| io::Error::other("cannot determine actual file identity"))
}

pub(crate) struct Input {
    pub(crate) path: PathBuf,
    pub(crate) file: File,
    identity: T015,
    #[cfg(windows)]
    entry: File,
}

pub(crate) fn f398(path: &Path) -> io::Result<Input> {
    #[cfg(windows)]
    let entry = f397(path)?;
    let file = f399(path)?;
    let identity = identity(&file)?;
    #[cfg(windows)]
    if self::identity(&entry)? != self::identity(&f397(path)?)? {
        return Err(io::Error::other(
            "source final directory entry changed while opening input",
        ));
    }
    Ok(Input {
        path: path.to_path_buf(),
        file,
        identity,
        #[cfg(windows)]
        entry,
    })
}

#[cfg(windows)]
fn f397(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    OpenOptions::new()
        .read(true)
        .share_mode(1)
        .custom_flags(0x0020_0000)
        .open(path)
}

pub(crate) struct T064 {
    entries: Vec<Input>,
}

pub(crate) struct Output<'a> {
    pub(crate) path: PathBuf,
    pub(crate) passthrough: Option<&'a Path>,
}

pub(crate) struct T000 {
    no_op: Vec<PathBuf>,
}

struct T071 {
    path: PathBuf,
    identity: Option<T015>,
    parent: T015,
    case_sensitive: bool,
}

impl T064 {
    pub(crate) fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub(crate) fn f276(&mut self, path: &Path) -> io::Result<()> {
        if self.entries.iter().any(|entry| entry.path == path) {
            return Ok(());
        }
        self.entries.push(f398(path)?);
        Ok(())
    }

    pub(crate) fn insert(&mut self, input: Input) {
        self.entries.push(input);
    }

    pub(crate) fn admit(&self, outputs: &[Output<'_>]) -> io::Result<T000> {
        let mut inputs = Vec::new();
        for input in &self.entries {
            #[cfg(windows)]
            if identity(&input.entry)? != identity(&f397(&input.path)?)? {
                return Err(io::Error::other(
                    "protected source final entry changed before publication",
                ));
            }
            let location = location(&input.path, false)?;
            if location.identity != Some(input.identity) || identity(&input.file)? != input.identity
            {
                return Err(io::Error::other(
                    "protected input path changed before publication",
                ));
            }
            inputs.push(location);
        }
        let mut destinations: Vec<T071> = Vec::new();
        let mut no_op = Vec::new();
        for output in outputs {
            let destination = location(&output.path, true)?;
            if destinations.iter().any(|prior| f009(prior, &destination)) {
                return Err(io::Error::other(format!(
                    "different products alias the same output: {}",
                    output.path.display()
                )));
            }
            let matches: Vec<_> = inputs
                .iter()
                .enumerate()
                .filter(|(_, input)| f009(input, &destination))
                .collect();
            if !matches.is_empty() {
                let corresponding = output
                    .passthrough
                    .and_then(|path| self.entries.iter().find(|entry| entry.path == path));
                if !corresponding.is_some_and(|input| destination.identity == Some(input.identity))
                {
                    return Err(io::Error::other(format!(
                        "output aliases a protected input: {}",
                        output.path.display()
                    )));
                }
                no_op.push(output.path.clone());
            }
            destinations.push(destination);
        }
        Ok(T000 { no_op })
    }
}

impl T000 {
    pub(crate) fn f295(&self, path: &Path) -> bool {
        self.no_op.iter().any(|entry| entry == path)
    }
}

fn location(path: &Path, create_parent: bool) -> io::Result<T071> {
    let parent_path = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if create_parent {
        fs::create_dir_all(parent_path)?;
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0200_0000);
    }
    let parent = options.open(parent_path)?;
    let identity = match File::open(path) {
        Ok(file) => {
            if !file.metadata()?.is_file() {
                return Err(io::Error::other("output is not a regular file"));
            }
            Some(identity(&file)?)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    if path.file_name().is_none() {
        return Err(io::Error::other("output has no file name"));
    }
    Ok(T071 {
        path: path.to_path_buf(),
        identity,
        parent: self::identity(&parent)?,
        case_sensitive: directory_case_sensitive(&parent)?,
    })
}

fn f009(a: &T071, b: &T071) -> bool {
    (a.identity.is_some() && a.identity == b.identity)
        || (a.parent == b.parent
            && leaf_equal(&a.path, &b.path, a.case_sensitive || b.case_sensitive))
}

#[cfg(not(windows))]
fn directory_case_sensitive(_: &File) -> io::Result<bool> {
    Ok(true)
}

#[cfg(windows)]
fn directory_case_sensitive(file: &File) -> io::Result<bool> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::GetFileInformationByHandleEx;
    let mut flags = 0u32;
    let result = unsafe {
        GetFileInformationByHandleEx(file.as_raw_handle(), 23, (&mut flags as *mut u32).cast(), 4)
    };
    if result == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(flags & 1 != 0)
}

#[cfg(not(windows))]
fn leaf_equal(a: &Path, b: &Path, _: bool) -> bool {
    a.file_name() == b.file_name()
}

#[cfg(windows)]
fn leaf_equal(a: &Path, b: &Path, case_sensitive: bool) -> bool {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn CompareStringOrdinal(
            a: *const u16,
            a_len: i32,
            b: *const u16,
            b_len: i32,
            ignore_case: i32,
        ) -> i32;
    }
    fn f314(path: &Path) -> Vec<u16> {
        let mut value: Vec<_> = path
            .file_name()
            .unwrap_or(OsStr::new(""))
            .encode_wide()
            .collect();
        if !path.as_os_str().encode_wide().take(4).eq([92, 92, 63, 92]) {
            while matches!(value.last(), Some(32 | 46)) {
                value.pop();
            }
        }
        value
    }
    let a = f314(a);
    let b = f314(b);
    if case_sensitive {
        return a == b;
    }
    let (Ok(a_len), Ok(b_len)) = (i32::try_from(a.len()), i32::try_from(b.len())) else {
        return false;
    };
    unsafe { CompareStringOrdinal(a.as_ptr(), a_len, b.as_ptr(), b_len, 1) == 2 }
}
