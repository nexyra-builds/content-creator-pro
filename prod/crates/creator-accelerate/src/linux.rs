//! CC-132 / CC-135. Use verified app libraries or administrator-owned Linux installations.
use libloading::Library;
use std::{os::unix::fs::MetadataExt, path::Path};

/// CC-132. Ignore working directories, PATH, CUDA_HOME and relative search
/// paths. Refuse writable parents and follow alternatives to their real path.
fn trusted(path: &Path) -> Option<Library> {
    let path = path.canonicalize().ok()?;
    if !path.is_file()
        || !path.ancestors().all(|parent| {
            parent
                .metadata()
                .is_ok_and(|m| m.uid() == 0 && m.mode() & 0o022 == 0)
        })
    {
        return None;
    }
    // SAFETY: The resolved absolute path and each parent belong to root.
    // Distribution packaging must also verify native transitive dependencies.
    unsafe { Library::new(path).ok() }
}
const SYSTEM: &[&str] = &[
    "/usr/lib/x86_64-linux-gnu",
    "/usr/lib64",
    "/usr/lib",
    "/usr/lib/wsl/lib",
    "/usr/local/nvidia/lib64",
];
pub(super) fn driver() -> Option<Library> {
    SYSTEM
        .iter()
        .find_map(|dir| trusted(&Path::new(dir).join("libcuda.so.1")))
}
pub(super) fn blas() -> Option<Library> {
    // CC-11. The driver stays on the host. An explicitly staged CUDA
    // runtime must verify as a pair and cannot silently mix toolkit versions.
    let app = std::env::current_exe().ok()?.with_file_name("cuda");
    if app.try_exists().ok()? {
        for v in [13, 12] {
            let name = format!("libcublas.so.{v}");
            if app.join(&name).try_exists().ok()? {
                let lt = creator_probe::tool(&format!("libcublasLt.so.{v}")).ok()?;
                let blas = creator_probe::tool(&name).ok()?;
                // SAFETY: Both absolute paths were verified against the
                // application inventory. Bind the dependency before its user.
                let _lt = unsafe { Library::new(lt).ok()? };
                return unsafe { Library::new(blas).ok() };
            }
        }
        return None;
    }
    let mut dirs = SYSTEM
        .iter()
        .map(std::path::PathBuf::from)
        .collect::<Vec<_>>();
    let mut roots = vec![std::path::PathBuf::from("/usr/local/cuda")];
    if let Ok(entries) = std::fs::read_dir("/usr/local") {
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with("cuda-") {
                roots.push(entry.path());
            }
        }
    }
    roots.sort_unstable();
    for root in roots.iter().rev() {
        dirs.push(root.join("lib64"));
        dirs.push(root.join("targets/x86_64-linux/lib"));
    }
    [13, 12].into_iter().find_map(|v| {
        dirs.iter()
            .find_map(|dir| trusted(&dir.join(format!("libcublas.so.{v}"))))
    })
}
