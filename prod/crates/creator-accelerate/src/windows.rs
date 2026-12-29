//! CC-132 / CC-135. System32 driver, verified app or machine-wide CUDA runtime.
use libloading::{
    Library,
    os::windows::{LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32, Library as Dll},
};
use std::{ffi::c_void, path::PathBuf};

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);
// FOLDERID_ProgramFiles. Use the shell's canonical location, never the environment.
const PROGRAM_FILES: Guid = Guid(
    0x905e63b6,
    0xc1bf,
    0x494e,
    [0xb2, 0x9c, 0x65, 0xb7, 0x32, 0xd3, 0xd2, 0x1a],
);
#[link(name = "shell32")]
unsafe extern "system" {
    fn SHGetKnownFolderPath(
        id: *const Guid,
        flags: u32,
        token: *mut c_void,
        out: *mut *mut u16,
    ) -> i32;
}
#[link(name = "ole32")]
unsafe extern "system" {
    fn CoTaskMemFree(p: *mut c_void);
}

fn base() -> Option<PathBuf> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    let mut p = std::ptr::null_mut();
    // SAFETY: SHGetKnownFolderPath writes a NUL-terminated UTF-16 allocation
    // on success. Release even on error if the system returned a buffer.
    unsafe {
        let hr = SHGetKnownFolderPath(&PROGRAM_FILES, 0, std::ptr::null_mut(), &mut p);
        if p.is_null() {
            return None;
        }
        let path = if hr >= 0 {
            let mut len = 0;
            while *p.add(len) != 0 {
                len += 1;
            }
            Some(PathBuf::from(OsString::from_wide(
                std::slice::from_raw_parts(p, len),
            )))
        } else {
            None
        };
        CoTaskMemFree(p.cast());
        path
    }
}
pub(super) fn driver() -> Option<Library> {
    // SAFETY: only the OS driver directory is searched.
    unsafe {
        Dll::load_with_flags("nvcuda.dll", LOAD_LIBRARY_SEARCH_SYSTEM32)
            .ok()
            .map(Into::into)
    }
}
pub(super) fn blas() -> Option<Library> {
    let app = std::env::current_exe().ok()?.with_file_name("cuda");
    if app.try_exists().ok()? {
        for v in [13, 12] {
            let name = format!("cublas64_{v}.dll");
            if app.join(&name).try_exists().ok()? {
                creator_probe::tool(&format!("cublasLt64_{v}.dll")).ok()?;
                let path = creator_probe::tool(&name).ok()?;
                // SAFETY: CC-11 validates and holds the pair without write
                // sharing. Restrict the dependency search to this directory
                // and OS libraries, never the working directory or PATH.
                return unsafe {
                    Dll::load_with_flags(
                        path,
                        LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
                    )
                    .ok()
                    .map(Into::into)
                };
            }
        }
        return None;
    }
    let root = base()?
        .join("NVIDIA GPU Computing Toolkit/CUDA")
        .canonicalize()
        .ok()?;
    if !root.is_absolute() {
        return None;
    }
    let mut folders = std::fs::read_dir(&root)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .collect::<Vec<_>>();
    folders.sort_unstable();
    for v in [13, 12] {
        for folder in folders.iter().rev() {
            for subdir in ["bin/x64", "bin"] {
                let Ok(path) = folder
                    .join(subdir)
                    .join(format!("cublas64_{v}.dll"))
                    .canonicalize()
                else {
                    continue;
                };
                if !path.starts_with(&root) || !path.is_file() {
                    continue;
                }
                // SAFETY: Restrict both the target and its dependencies to the
                // machine-wide toolkit and System32. No current-directory lookup.
                let dll = unsafe {
                    Dll::load_with_flags(
                        path,
                        LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
                    )
                };
                if let Ok(lib) = dll {
                    return Some(lib.into());
                }
            }
        }
    }
    None
}
