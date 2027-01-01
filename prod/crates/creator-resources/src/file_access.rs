//! CC-19, CC-32, CC-35, CC-36, CC-50, CC-84. Local volume and file authorization.
//! The platform supplies access. Project paths and hashes never grant permissions.
use std::{io, path::Path};

/// Only a canonical, local directory may host a live database and its WAL.
pub fn local_volume(parent: &Path) -> io::Result<bool> {
    #[cfg(target_os = "linux")]
    {
        // Strict Snaps cannot read /proc/self/mountinfo. Ask the kernel about
        // this open directory only. Keep the local filesystem allowlist and
        // fail closed for FUSE, network storage and unknown filesystem types.
        let dir = std::fs::File::open(parent)?;
        let filesystem = rustix::fs::fstatfs(&dir)?.f_type;
        // Linux statfs magic values not exposed by libc.
        const ZFS: libc::c_long = 0x2fc1_2fc1;
        const EXFAT: libc::c_long = 0x2011_bab0;
        const NTFS3: libc::c_long = 0x7366_746e;
        const JFS: libc::c_long = 0x3153_464a;
        const UBIFS: libc::c_long = 0x2405_1905;
        Ok(matches!(
            filesystem as libc::c_long,
            libc::EXT4_SUPER_MAGIC // ext2, ext3 and ext4 share this value
                | libc::XFS_SUPER_MAGIC
                | libc::BTRFS_SUPER_MAGIC
                | libc::F2FS_SUPER_MAGIC
                | ZFS
                | libc::BCACHEFS_SUPER_MAGIC
                | libc::OVERLAYFS_SUPER_MAGIC
                | libc::MSDOS_SUPER_MAGIC // vfat
                | EXFAT
                | NTFS3
                | JFS
                | libc::REISERFS_SUPER_MAGIC
                | UBIFS
        ))
    }

    #[cfg(target_os = "macos")]
    {
        use std::{mem::MaybeUninit, os::fd::AsRawFd};
        let dir = std::fs::File::open(parent)?;
        let mut info = MaybeUninit::<libc::statfs>::uninit();
        // SAFETY: the directory stays open and the kernel initializes statfs on success.
        unsafe {
            if libc::fstatfs(dir.as_raw_fd(), info.as_mut_ptr()) != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(info.assume_init().f_flags & libc::MNT_LOCAL as u32 != 0)
        }
    }
    #[cfg(windows)]
    {
        use std::{
            os::windows::ffi::OsStrExt,
            path::{Component, Prefix},
        };
        use windows_sys::Win32::{
            Storage::FileSystem::{GetDriveTypeW, GetVolumePathNameW},
            System::WindowsProgramming::{DRIVE_FIXED, DRIVE_REMOVABLE},
        };
        let Some(Component::Prefix(prefix)) = parent.components().next() else {
            return Ok(false);
        };
        if !matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)) {
            return Ok(false);
        }
        let path: Vec<_> = parent.as_os_str().encode_wide().chain([0]).collect();
        let mut root = vec![0u16; 32768];
        // SAFETY: the canonical path is NUL-terminated. The returned volume root
        // is used only on success, with its buffer alive for both calls.
        unsafe {
            if GetVolumePathNameW(path.as_ptr(), root.as_mut_ptr(), root.len() as u32) == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(matches!(
                GetDriveTypeW(root.as_ptr()),
                DRIVE_FIXED | DRIVE_REMOVABLE
            ))
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    Ok(false)
}

/// Session-owned, cheap to clone, deliberately absent from serialized projects.
#[derive(Clone, Default, Debug)]
pub struct Grants {
    #[cfg(target_os = "macos")]
    active: std::sync::Arc<
        std::collections::BTreeMap<(std::path::PathBuf, Kind), std::sync::Arc<apple::Access>>,
    >,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Kind {
    Document = 0,
    Media = 1,
    Folder = 2,
    MediaFolder = 3,
}

#[cfg(target_os = "macos")]
pub use apple::{Access, picked, receive, sandboxed, transfer};

/// The sandbox-specific temporary directory is supplied by Foundation.
pub fn scratch_directory() -> std::path::PathBuf {
    #[cfg(target_os = "macos")]
    if sandboxed() {
        return objc2_foundation::NSTemporaryDirectory().to_string().into();
    }
    std::env::temp_dir()
}

/// Snap and packaged Win32 use the host's file permissions and actual opens.
/// No secondary permission token is minted on those platforms.
#[cfg(not(target_os = "macos"))]
pub fn sandboxed() -> bool {
    false
}

#[cfg(not(target_os = "macos"))]
impl Grants {
    pub fn authorize(&mut self, _path: &Path, _kind: Kind, _selected: bool) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod apple {
    use super::*;
    use core_foundation_sys::{
        base::{CFRelease, CFTypeRef},
        number::kCFBooleanTrue,
    };
    use objc2::{
        rc::{Retained, autoreleasepool},
        runtime::Bool,
    };
    use objc2_foundation::{
        NSData, NSString, NSURL, NSURLBookmarkCreationOptions as Create,
        NSURLBookmarkResolutionOptions as Resolve,
    };
    use sha2::{Digest, Sha256};
    use std::{
        fs::{DirBuilder, File},
        io::{Read, Write},
        os::unix::fs::{DirBuilderExt, OpenOptionsExt},
        path::PathBuf,
        sync::{Arc, OnceLock},
    };

    const LIMIT: usize = 1 << 20;
    const DENIED: &str = "File access expired. Select the file again with Open or Locate.";
    const STORE: &str = "Cannot remember file access. Check the app's private storage.";

    /// Inspect the signed entitlement once, independent of bundle name and launch environment.
    pub fn sandboxed() -> bool {
        #[link(name = "Security", kind = "framework")]
        unsafe extern "C" {
            fn SecTaskCreateFromSelf(allocator: CFTypeRef) -> CFTypeRef;
            fn SecTaskCopyValueForEntitlement(
                task: CFTypeRef,
                key: CFTypeRef,
                error: *mut CFTypeRef,
            ) -> CFTypeRef;
        }
        static ENABLED: OnceLock<bool> = OnceLock::new();
        *ENABLED.get_or_init(|| {
            let key = NSString::from_str("com.apple.security.app-sandbox");
            // SAFETY: NSString bridges to CFString. Create/Copy each return one
            // owned reference when non-null. No entitlement is treated as absent.
            unsafe {
                let task = SecTaskCreateFromSelf(std::ptr::null());
                if task.is_null() {
                    return true;
                }
                let value = SecTaskCopyValueForEntitlement(
                    task,
                    std::ptr::from_ref(&*key).cast(),
                    std::ptr::null_mut(),
                );
                CFRelease(task);
                if value.is_null() {
                    return false;
                }
                let enabled = value == kCFBooleanTrue.cast();
                CFRelease(value);
                enabled
            }
        })
    }

    // Use separate keys for read-only media, documents and explicitly selected
    // save folders. Never resolve an ancestor by walking up a supplied path.
    fn location(path: &Path, kind: Kind) -> Result<PathBuf, String> {
        if !path.is_absolute()
            || path
                .components()
                .any(|v| v == std::path::Component::ParentDir)
        {
            return Err(DENIED.into());
        }
        let settings = crate::Settings::path()?;
        let dir = settings.parent().ok_or(STORE)?.join("File Access");
        let digest = Sha256::new()
            .chain_update([kind as u8])
            .chain_update(path.as_os_str().as_encoded_bytes())
            .finalize();
        Ok(dir.join(format!("{digest:x}.bookmark")))
    }

    /// One start per scope. All session/worker clones share the same stop.
    pub struct Access(Retained<NSURL>);
    impl std::fmt::Debug for Access {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("FileAccess")
        }
    }
    impl Drop for Access {
        fn drop(&mut self) {
            // SAFETY: constructed only after explicit or implicit start on this retained URL.
            unsafe { self.0.stopAccessingSecurityScopedResource() }
        }
    }

    /// NSOpenPanel/NSSavePanel already started access. rfd exposes only
    /// the filesystem representation. Balance that implicit grant separately
    /// from any durable scope, even on cancellation or failed validation.
    pub fn picked(path: &Path, directory: bool) -> Option<Access> {
        if !sandboxed() {
            return None;
        }
        if directory {
            NSURL::from_directory_path(path)
        } else {
            NSURL::from_file_path(path)
        }
        .map(Access)
    }

    fn store(url: &NSURL, target: &Path, kind: Kind) -> Result<(), String> {
        let mut options = Create::WithSecurityScope;
        if matches!(kind, Kind::Media | Kind::MediaFolder) {
            options |= Create::SecurityScopeAllowOnlyReadAccess;
        }
        let bytes = url
            .bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(
                options, None, None,
            )
            .map_err(|_| DENIED)?;
        if bytes.is_empty() || bytes.len() > LIMIT {
            return Err(STORE.into());
        }
        let dir = target.parent().ok_or(STORE)?;
        DirBuilder::new()
            .mode(0o700)
            .recursive(true)
            .create(dir)
            .map_err(|_| STORE)?;
        if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return Err(STORE.into());
        }
        let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|_| STORE)?;
        tmp.write_all(&bytes.to_vec()).map_err(|_| STORE)?;
        tmp.persist(target).map_err(|_| STORE)?;
        Ok(())
    }

    /// Remember only a user-selected item or the successfully published document.
    fn remember(path: &Path, kind: Kind) -> Result<(), String> {
        autoreleasepool(|_| {
            let url = if matches!(kind, Kind::Folder | Kind::MediaFolder) {
                NSURL::from_directory_path(path)
            } else {
                NSURL::from_file_path(path)
            }
            .ok_or(DENIED)?;
            store(&url, &location(path, kind)?, kind)
        })
    }

    fn resolve(bytes: &[u8], explicit: bool) -> Result<(Arc<Access>, bool), String> {
        let mut options = Resolve::WithoutUI | Resolve::WithoutMounting;
        if explicit {
            options |= Resolve::WithSecurityScope;
        }
        let data = NSData::with_bytes(bytes);
        let mut stale = Bool::NO;
        // SAFETY: stale is valid writable storage for this synchronous call.
        let url = unsafe {
            NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(
                &data, options, None, &mut stale,
            )
        }
        .map_err(|_| DENIED)?;
        // IPC bookmarks start implicitly on resolution. Persistent app scopes
        // require an explicit start. The retained URL is balanced in Drop.
        if explicit && !unsafe { url.startAccessingSecurityScopedResource() } {
            return Err(DENIED.into());
        }
        Ok((Arc::new(Access(url)), stale.as_bool()))
    }

    /// Restore only the exact authorized path. A moved item requires a new
    /// selection, never silently redirect a pending save to another filename.
    fn restore(path: &Path, kind: Kind) -> Result<Arc<Access>, String> {
        autoreleasepool(|_| {
            let target = location(path, kind)?;
            let file = File::options()
                .read(true)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
                .open(&target)
                .map_err(|_| DENIED)?;
            if !file
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= LIMIT as u64)
            {
                return Err(DENIED.into());
            }
            let mut bytes = Vec::new();
            file.take((LIMIT + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|_| DENIED)?;
            if bytes.is_empty() || bytes.len() > LIMIT {
                return Err(DENIED.into());
            }
            let (access, stale) = resolve(&bytes, true)?;
            if access.0.to_file_path().as_deref() != Some(path) {
                return Err(DENIED.into());
            }
            if stale {
                store(&access.0, &target, kind)?;
            }
            Ok(access)
        })
    }

    impl Grants {
        /// Called by the file worker only for explicit user selections, the local
        /// recent list, or a successfully committed Save. Never for a manifest.
        pub fn authorize(&mut self, path: &Path, kind: Kind, selected: bool) -> Result<(), String> {
            if !sandboxed()
                || path.starts_with(scratch_directory())
                || crate::Settings::path()?
                    .parent()
                    .is_some_and(|dir| path.starts_with(dir))
            {
                return Ok(());
            }
            let key = (path.to_owned(), kind);
            if !selected && self.active.contains_key(&key) {
                return Ok(());
            }
            if selected {
                remember(path, kind)?;
            }
            let access = restore(path, kind)?;
            Arc::make_mut(&mut self.active).insert(key, access);
            Ok(())
        }
    }

    /// CC-84. Create a one-job implicit bookmark for the inherited analysis
    /// helper. App-scoped persistence data never leaves the editor.
    pub fn transfer(path: &Path) -> Result<Vec<u8>, String> {
        autoreleasepool(|_| {
            let url = NSURL::from_file_path(path).ok_or(DENIED)?;
            let data = url
                .bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(
                    Create::empty(),
                    None,
                    None,
                )
                .map_err(|_| DENIED)?;
            if data.is_empty() || data.len() > LIMIT {
                return Err(DENIED.into());
            }
            let mut packet = (data.len() as u32).to_le_bytes().to_vec();
            packet.extend_from_slice(&data.to_vec());
            Ok(packet)
        })
    }

    pub fn receive(mut input: impl Read) -> Result<(PathBuf, Arc<Access>), String> {
        let mut size = [0; 4];
        input.read_exact(&mut size).map_err(|_| DENIED)?;
        let size = u32::from_le_bytes(size) as usize;
        if !(1..=LIMIT).contains(&size) {
            return Err(DENIED.into());
        }
        let mut bytes = vec![0; size];
        input.read_exact(&mut bytes).map_err(|_| DENIED)?;
        autoreleasepool(|_| {
            let (access, stale) = resolve(&bytes, false)?;
            if stale {
                return Err(DENIED.into());
            }
            Ok((access.0.to_file_path().ok_or(DENIED)?, access))
        })
    }
}
