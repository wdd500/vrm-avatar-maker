//! Native folder picker for downloads.
//!
//! wry asks where a download should go from inside WebView2's
//! `decide_destination` callback. That callback is synchronous, so GPUI's async
//! `prompt_for_paths` cannot be awaited there; a plain Win32 folder dialog runs
//! its own message loop and returns the answer directly.

#[cfg(windows)]
use std::ffi::{OsStr, OsString};
#[cfg(windows)]
use std::os::windows::ffi::{OsStrExt, OsStringExt};
#[cfg(windows)]
use std::path::{Path, PathBuf};

/// Use only the file name from the page's suggested path, never its folders.
#[cfg(windows)]
pub fn destination(folder: &Path, suggested: &str) -> PathBuf {
    let name = Path::new(suggested)
        .file_name()
        .unwrap_or_else(|| OsStr::new("avatar.vrm"));
    folder.join(name)
}

#[cfg(windows)]
pub fn pick(initial: &Path) -> Option<PathBuf> {
    #[repr(C)]
    struct BrowseInfoW {
        hwnd_owner: *mut std::ffi::c_void,
        pidl_root: *const std::ffi::c_void,
        display_name: *mut u16,
        title: *const u16,
        flags: u32,
        callback: Option<unsafe extern "system" fn(*mut std::ffi::c_void, u32, isize, isize) -> i32>,
        param: isize,
        image: i32,
    }

    unsafe extern "system" {
        fn SHBrowseForFolderW(info: *mut BrowseInfoW) -> *mut std::ffi::c_void;
        fn SHGetPathFromIDListW(pidl: *const std::ffi::c_void, path: *mut u16) -> i32;
        fn CoTaskMemFree(ptr: *mut std::ffi::c_void);
        fn SendMessageW(hwnd: *mut std::ffi::c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn CoInitializeEx(reserved: *mut std::ffi::c_void, coinit: u32) -> i32;
        fn CoUninitialize();
    }

    const BIF_RETURNONLYFSDIRS: u32 = 0x0001;
    const BIF_EDITBOX: u32 = 0x0010;
    const BIF_NEWDIALOGSTYLE: u32 = 0x0040;
    const BFFM_INITIALIZED: u32 = 1;
    const BFFM_SETSELECTIONW: u32 = 0x0467;
    const COINIT_APARTMENTTHREADED: u32 = 2;

    unsafe extern "system" fn select_initial(
        hwnd: *mut std::ffi::c_void,
        msg: u32,
        _lparam: isize,
        data: isize,
    ) -> i32 {
        if msg == BFFM_INITIALIZED && data != 0 {
            unsafe { SendMessageW(hwnd, BFFM_SETSELECTIONW, 1, data) };
        }
        0
    }

    fn wide(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    unsafe {
        // WebView2 normally initialises COM on this thread already; only undo
        // the init if this call actually acquired one.
        let hr = CoInitializeEx(std::ptr::null_mut(), COINIT_APARTMENTTHREADED);
        let owned = hr >= 0;

        let title = wide(OsStr::new("选择下载文件夹 / Choose a download folder"));
        let initial = wide(initial.as_os_str());
        let mut display = [0u16; 260];
        let mut info = BrowseInfoW {
            hwnd_owner: std::ptr::null_mut(),
            pidl_root: std::ptr::null(),
            display_name: display.as_mut_ptr(),
            title: title.as_ptr(),
            flags: BIF_RETURNONLYFSDIRS | BIF_EDITBOX | BIF_NEWDIALOGSTYLE,
            callback: Some(select_initial),
            param: initial.as_ptr() as isize,
            image: 0,
        };
        let pidl = SHBrowseForFolderW(&mut info);
        let chosen = if pidl.is_null() {
            None
        } else {
            let mut buffer = [0u16; 260];
            let ok = SHGetPathFromIDListW(pidl, buffer.as_mut_ptr()) != 0;
            CoTaskMemFree(pidl);
            if ok {
                let end = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
                let path = PathBuf::from(OsString::from_wide(&buffer[..end]));
                (!path.as_os_str().is_empty()).then_some(path)
            } else {
                None
            }
        };
        if owned {
            CoUninitialize();
        }
        chosen
    }
}

#[cfg(not(windows))]
pub fn pick(_initial: &std::path::Path) -> Option<std::path::PathBuf> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_suggested_file_name() {
        let p = destination(Path::new("D:/avatars"), "../some/where/avatar.vrm");
        assert_eq!(p, Path::new("D:/avatars/avatar.vrm"));
        let p = destination(Path::new("D:/avatars"), "avatar.glb");
        assert_eq!(p, Path::new("D:/avatars/avatar.glb"));
    }

    #[test]
    fn an_empty_suggestion_never_escapes_the_folder() {
        let p = destination(Path::new("D:/avatars"), "");
        assert_eq!(p.parent().unwrap(), Path::new("D:/avatars"));
    }
}
