use std::fs::File;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct T015 {
    volume_or_device: u64,
    file_id: [u8; 16],
}

#[cfg(windows)]
pub fn file_identity(file: &File) -> Option<T015> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ID_INFO, FileIdInfo, GetFileInformationByHandleEx,
    };

    let mut info = std::mem::MaybeUninit::<FILE_ID_INFO>::uninit();

    let success = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileIdInfo,
            info.as_mut_ptr().cast(),
            std::mem::size_of::<FILE_ID_INFO>() as u32,
        )
    };
    if success == 0 {
        return None;
    }
    let info = unsafe { info.assume_init() };
    Some(T015 {
        volume_or_device: info.VolumeSerialNumber,
        file_id: info.FileId.Identifier,
    })
}

#[cfg(unix)]
pub fn file_identity(file: &File) -> Option<T015> {
    use std::os::unix::fs::MetadataExt;

    let metadata = file.metadata().ok()?;
    let mut file_id = [0; 16];
    file_id[..8].copy_from_slice(&metadata.ino().to_be_bytes());
    Some(T015 {
        volume_or_device: metadata.dev(),
        file_id,
    })
}

#[cfg(not(any(windows, unix)))]
pub fn file_identity(_file: &File) -> Option<T015> {
    None
}
