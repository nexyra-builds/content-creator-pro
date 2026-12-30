//! CC-45 CC-134 CC-142 · Bounded CPU work inside the analysis process.
//! One executor per stream. Never borrow Rayon's global pool or nest a
//! native OpenMP team inside a Rayon task. Each result retains source order.
use creator_compute::cc_142::{SAMPLES, thumbnail};
use rayon::prelude::*;

enum Backend {
    Serial,
    Rayon(rayon::ThreadPool),
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    OpenMp(&'static openmp::Runtime, usize),
}
pub struct Pool(Backend);

impl Pool {
    /// CC-45 CC-134. A CC-142 batch has at most 32 independent new planes.
    /// The coordinator is separate from the bounded CPU work team.
    pub fn new(threads: usize) -> Self {
        let threads = threads.clamp(1, 32);
        if threads == 1 {
            return Self(Backend::Serial);
        }
        #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
        if let Some(runtime) = openmp::runtime() {
            return Self(Backend::OpenMp(runtime, threads));
        }
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .thread_name(|i| format!("cc-luma-{i}"))
            .build();
        Self(pool.map_or(Backend::Serial, Backend::Rayon))
    }

    /// CC-134. Report the selected implementation, never a detection hint.
    pub fn name(&self) -> String {
        match &self.0 {
            Backend::Serial => "Serial CPU".into(),
            Backend::Rayon(pool) => format!("Rayon · {} workers", pool.current_num_threads()),
            #[cfg(target_os = "linux")]
            Backend::OpenMp(_, n) => format!("GNU OpenMP · up to {n} workers"),
            #[cfg(any(target_os = "macos", target_os = "windows"))]
            Backend::OpenMp(_, n) => format!("LLVM OpenMP · up to {n} workers"),
        }
    }

    /// CC-142. Stream batches of RGB24 at 320×180 into ordered 160×90 planes.
    /// Dispatch without a team for a single frame or an empty tail.
    pub fn convert(&self, frames: &[Vec<u8>]) -> Result<Vec<Vec<f32>>, String> {
        if frames.len() > 32 || frames.iter().any(|f| f.len() != SAMPLES * 12) {
            return Err(
                "Expected up to 32 complete 320 × 180 RGB24 frames in a scene batch.".into(),
            );
        }
        if frames.len() > 1 && rayon::current_thread_index().is_none() {
            match &self.0 {
                Backend::Serial => {}
                Backend::Rayon(pool) => {
                    return Ok(
                        pool.install(|| frames.par_iter().map(|frame| thumbnail(frame)).collect())
                    );
                }
                #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
                Backend::OpenMp(runtime, threads) => {
                    return runtime.run(frames, (*threads).min(frames.len()));
                }
            }
        }
        Ok(frames.iter().map(|frame| thumbnail(frame)).collect())
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
mod openmp {
    use super::thumbnail;
    use libloading::Library;
    #[cfg(target_os = "linux")]
    use std::{ffi::c_uint, os::unix::fs::MetadataExt, path::Path};
    use std::{
        ffi::c_void,
        fs,
        panic::{AssertUnwindSafe, catch_unwind},
        sync::{
            OnceLock,
            atomic::{AtomicBool, AtomicUsize, Ordering},
        },
    };

    /// CC-45. GNU libgomp ABI. GOMP_parallel joins its entire team before
    /// returning. The callback and user pointer therefore have scoped lifetimes.
    #[cfg(target_os = "linux")]
    type Parallel =
        unsafe extern "C" fn(unsafe extern "C" fn(*mut c_void), *mut c_void, c_uint, c_uint);
    // CC-45 / CC-134. LLVM kmp.h ident_t and the fork/join ABI.
    // https://openmp.llvm.org/doxygen/group__PARALLEL.html
    #[cfg(not(target_os = "linux"))]
    #[repr(C)]
    struct Location {
        fields: [i32; 4],
        source: *const std::ffi::c_char,
    }
    // As in Clang's outlined region, the callback takes two thread ID
    // pointers and exactly one captured pointer. The fork itself is variadic,
    // which determines where Apple arm64 passes the captured argument.
    #[cfg(not(target_os = "linux"))]
    type Parallel = unsafe extern "C" fn(
        *mut Location,
        i32,
        unsafe extern "C" fn(*mut i32, *mut i32, *mut c_void),
        ...
    );
    pub(super) struct Runtime {
        _image: Library,
        parallel: Parallel,
        in_parallel: unsafe extern "C" fn() -> i32,
        #[cfg(not(target_os = "linux"))]
        thread_id: unsafe extern "C" fn(*mut Location) -> i32,
        #[cfg(not(target_os = "linux"))]
        push_threads: unsafe extern "C" fn(*mut Location, i32, i32),
    }

    /// CC-134. Accept only root-owned, non-group/world-writable libraries
    /// in root-owned system directories. Check every parent before resolving
    /// the SONAME link. Never search user folders or the working directory.
    #[cfg(target_os = "linux")]
    fn trusted(path: &Path, directory: bool) -> bool {
        fs::symlink_metadata(path).is_ok_and(|meta| {
            meta.uid() == 0
                && meta.mode() & 0o022 == 0
                && (if directory {
                    meta.is_dir()
                } else {
                    meta.is_file()
                })
        })
    }
    #[cfg(target_os = "linux")]
    fn load(dir: Option<&str>) -> Option<Runtime> {
        let file = if let Some(dir) = dir {
            let dir = Path::new(dir);
            if !dir.is_absolute() || !dir.ancestors().all(|p| trusted(p, true)) {
                return None;
            }
            let candidate = dir.join("libgomp.so.1");
            let md = fs::symlink_metadata(&candidate).ok()?;
            if md.uid() != 0 {
                return None;
            }
            let file = if md.is_symlink() {
                let dest = fs::read_link(candidate).ok()?;
                // Permit only a direct versioned sibling; no intermediate links.
                if dest.components().count() != 1 || dest.file_name().is_none() {
                    return None;
                }
                dir.join(dest)
            } else {
                candidate
            };
            if !trusted(&file, false) {
                return None;
            }
            file
        } else {
            creator_probe::tool("libgomp.so.1").ok()?
        };
        // SAFETY: the loader receives an absolute path to the manifest-verified
        // library or a trusted development runtime with the GOMP_4.0 ABI.
        // Store the library in the process-lifetime OnceLock because its
        // thread-local state can outlive any one pool or work dispatch.
        unsafe {
            let image = Library::new(file).ok()?;
            let parallel = *image.get::<Parallel>(b"GOMP_parallel\0").ok()?;
            Some(Runtime {
                in_parallel: *image.get(b"omp_in_parallel\0").ok()?,
                _image: image,
                parallel,
            })
        }
    }
    /// CC-134. Resolve and validate a single runtime once per analysis process.
    /// A missing or incompatible library leaves the private CPU pool available.
    pub(super) fn runtime() -> Option<&'static Runtime> {
        static RUNTIME: OnceLock<Option<Runtime>> = OnceLock::new();
        RUNTIME
            .get_or_init(|| {
                #[cfg(target_os = "linux")]
                {
                    // CC-11. A damaged portable copy falls back to Rayon.
                    // Only an unstaged Cargo worker may use system OpenMP.
                    let exe = std::env::current_exe().ok()?;
                    let root = exe.parent()?;
                    if !root.join(".cargo-lock").is_file()
                        || !matches!(root.join("runtime-manifest.json").try_exists(), Ok(false))
                    {
                        return load(None);
                    }
                    [
                        #[cfg(target_arch = "x86_64")]
                        "/usr/lib/x86_64-linux-gnu",
                        #[cfg(target_arch = "aarch64")]
                        "/usr/lib/aarch64-linux-gnu",
                        "/usr/lib64",
                        "/usr/lib",
                    ]
                    .into_iter()
                    .find_map(|dir| load(Some(dir)))
                }
                #[cfg(not(target_os = "linux"))]
                {
                    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
                    #[cfg(target_os = "macos")]
                    let image = {
                        use std::{
                            path::Path,
                            process::{Command, Stdio},
                        };
                        let contents = exe.ancestors().find(|p| {
                            p.ends_with("Contents")
                                && p.parent()
                                    .and_then(Path::extension)
                                    .is_some_and(|x| x == "app")
                        })?;
                        let file = contents.join("Frameworks/libomp.dylib");
                        if !fs::symlink_metadata(&file).ok()?.is_file()
                            || file.canonicalize().ok()? != file
                            || !Command::new("/usr/bin/codesign")
                                .args(["--verify", "--strict", "--deep", "-R=anchor apple generic"])
                                .arg(contents.parent()?)
                                .stdin(Stdio::null())
                                .stdout(Stdio::null())
                                .stderr(Stdio::null())
                                .status()
                                .ok()?
                                .success()
                        {
                            return None;
                        }
                        // SAFETY: Only the absolute, sealed Frameworks entry
                        // in this worker's verified application is eligible.
                        unsafe { Library::new(file).ok()? }
                    };
                    #[cfg(target_os = "windows")]
                    let image: Library = {
                        use libloading::os::windows::{
                            LOAD_LIBRARY_REQUIRE_SIGNED_TARGET, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR,
                            LOAD_LIBRARY_SEARCH_SYSTEM32, Library as Dll,
                        };
                        use std::os::windows::fs::MetadataExt;
                        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
                        let file = exe.parent()?.join("libomp.dll");
                        let meta = fs::symlink_metadata(&file).ok()?;
                        if !meta.is_file()
                            || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
                            || file.canonicalize().ok()? != file
                        {
                            return None;
                        }
                        // SAFETY: Load only a signed sibling. Resolve dependencies
                        // in its directory and System32, excluding PATH and CWD.
                        unsafe {
                            Dll::load_with_flags(
                                file,
                                LOAD_LIBRARY_REQUIRE_SIGNED_TARGET
                                    | LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR
                                    | LOAD_LIBRARY_SEARCH_SYSTEM32,
                            )
                            .ok()?
                            .into()
                        }
                    };
                    // SAFETY: The LLVM API is acquired as one unit. Keep all
                    // symbols and the owning image alive for the worker lifetime.
                    unsafe {
                        Some(Runtime {
                            parallel: *image.get(b"__kmpc_fork_call\0").ok()?,
                            in_parallel: *image.get(b"omp_in_parallel\0").ok()?,
                            thread_id: *image.get(b"__kmpc_global_thread_num\0").ok()?,
                            push_threads: *image.get(b"__kmpc_push_num_threads\0").ok()?,
                            _image: image,
                        })
                    }
                }
            })
            .as_ref()
    }

    struct Work<'a> {
        frames: &'a [Vec<u8>],
        output: Vec<OnceLock<Vec<f32>>>,
        next: AtomicUsize,
        failed: AtomicBool,
    }
    /// CC-142. No Rust panic may cross C. Atomic work claiming keeps
    /// ordering stable even if OpenMP dynamically shrinks the team.
    unsafe extern "C" fn consume(
        #[cfg(not(target_os = "linux"))] _global: *mut i32,
        #[cfg(not(target_os = "linux"))] _local: *mut i32,
        ptr: *mut c_void,
    ) {
        // SAFETY: Runtime::run borrows a Sync Work until the team joins.
        // Concurrent mutation is restricted to atomics and OnceLock.
        let task = unsafe { &*ptr.cast::<Work<'_>>() };
        let result = catch_unwind(AssertUnwindSafe(|| {
            while !task.failed.load(Ordering::Acquire) {
                let i = task.next.fetch_add(1, Ordering::Relaxed);
                let Some(frame) = task.frames.get(i) else {
                    break;
                };
                if task.output[i].set(thumbnail(frame)).is_err() {
                    task.failed.store(true, Ordering::Release);
                    break;
                }
            }
        }));
        if let Err(payload) = result {
            task.failed.store(true, Ordering::Release);
            // A custom panic payload's destructor can itself panic.
            std::mem::forget(payload);
        }
    }
    impl Runtime {
        pub(super) fn run(
            &self,
            frames: &[Vec<u8>],
            threads: usize,
        ) -> Result<Vec<Vec<f32>>, String> {
            // CC-45. A caller already in an OpenMP team owns its budget.
            // SAFETY: This thread-local query has no arguments or preconditions.
            if unsafe { (self.in_parallel)() } != 0 {
                return Ok(frames.iter().map(|frame| thumbnail(frame)).collect());
            }
            let task = Work {
                frames,
                output: (0..frames.len()).map(|_| OnceLock::new()).collect(),
                next: AtomicUsize::new(0),
                failed: AtomicBool::new(false),
            };
            // SAFETY: task has a stable address throughout this synchronous
            // dispatch. Both ABIs join the team, including reduced teams.
            // The C signature requires a mutable void pointer even though the
            // callback only constructs shared references to the borrowed work.
            unsafe {
                #[cfg(target_os = "linux")]
                (self.parallel)(
                    consume,
                    std::ptr::from_ref(&task).cast_mut().cast(),
                    threads as c_uint,
                    0,
                );
                #[cfg(not(target_os = "linux"))]
                {
                    // LLVM's source descriptor has static lifetime and the
                    // KMP_IDENT_KMPC flag. Only the runtime accesses its fields.
                    static mut SITE: Location = Location {
                        fields: [0, 2, 0, 0],
                        source: c";batch.rs;consume;0;0;;".as_ptr(),
                    };
                    let site = &raw mut SITE;
                    let id = (self.thread_id)(site);
                    // Set num_threads for this region only. Do not modify
                    // defaults used by other libraries sharing the process.
                    (self.push_threads)(site, id, threads as i32);
                    let capture: *mut c_void = std::ptr::from_ref(&task).cast_mut().cast();
                    (self.parallel)(site, 1, consume, capture);
                }
            }
            if task.failed.load(Ordering::Acquire) {
                return Err("OpenMP luma conversion failed.".into());
            }
            task.output
                .into_iter()
                .map(|slot| {
                    slot.into_inner()
                        .ok_or_else(|| "OpenMP returned an incomplete batch.".to_owned())
                })
                .collect()
        }
    }
}
