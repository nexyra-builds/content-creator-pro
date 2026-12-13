//! CC-143, CC-144. Apple silicon analysis worker only. MLX-C 0.4.1 ABI.
//! https://ml-explore.github.io/mlx-c/build/html/array.html
//! https://ml-explore.github.io/mlx-c/build/html/ops.html
//! Gate dynamic loading on a signed, complete application bundle. The release
//! pipeline must pin the MLX build, retain library validation and ship its Metal
//! resources. Keep the framework mapped for the entire worker process.
use libloading::Library;
use std::{
    ffi::{c_char, c_void},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::OnceLock,
};
#[repr(C)]
#[derive(Copy, Clone)]
struct Array(*mut c_void);
#[repr(C)]
#[derive(Copy, Clone)]
struct Stream(*mut c_void);
type ErrorHandler = unsafe extern "C" fn(*const c_char, *mut c_void);
type Destructor = unsafe extern "C" fn(*mut c_void);

/// CC-143. No Homebrew search paths, implicit installs or environment override.
/// Validate only once in a supervised helper, never on the paint thread.
fn runtime_path() -> Result<PathBuf, String> {
    let exe = std::env::current_exe()
        .and_then(|p| p.canonicalize())
        .map_err(|_| "No MLX helper location.")?;
    let contents = exe
        .ancestors()
        .find(|p| {
            p.ends_with("Contents")
                && p.parent()
                    .and_then(Path::extension)
                    .is_some_and(|x| x == "app")
        })
        .ok_or("MLX requires a signed application bundle.")?;
    let bundle = contents.parent().ok_or("Missing MLX bundle.")?;
    let file = contents.join("Frameworks/libmlxc.dylib");
    let path = file
        .canonicalize()
        .map_err(|_| "Optional MLX-C runtime missing.")?;
    if !path.is_file() || !path.starts_with(contents.join("Frameworks")) {
        return Err("MLX runtime lies outside the signed Frameworks directory.".into());
    }
    let signed = Command::new("/usr/bin/codesign")
        .args(["--verify", "--strict", "--deep", "-R=anchor apple generic"])
        .arg(bundle)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !signed {
        return Err("MLX bundle signature verification failed.".into());
    }
    Ok(path)
}
macro_rules! table {
    ($($field:ident : $sym:ident ($($arg:ty),*) -> $result:ty),* $(,)?)=>{
        struct Api{
            $($field:unsafe extern "C" fn($($arg),*)->$result,)*
            _lib:Library,
        }
        impl Api{
            fn load()->Result<Self,String>{
                let path=runtime_path()?;
                // SAFETY: Resolved absolute, signed and sealed application path.
                // Match the published MLX-C 0.4.1 ABI. Keep the dynamic library
                // mapped for the duration of all streams, arrays and callbacks.
                unsafe{
                    let lib=Library::new(path).map_err(|_|"MLX-C failed to load on this Mac.")?;
                    Ok(Self{
                        $($field:*lib.get::<unsafe extern "C" fn($($arg),*)->$result>(
                            concat!(stringify!($sym),"\0").as_bytes()
                        ).map_err(|_|concat!("Incompatible MLX-C build, missing ",stringify!($sym)))?,)*
                        _lib:lib,
                    })
                }
            }
        }
    }
}
table! {
    handler:mlx_set_error_handler(Option<ErrorHandler>,*mut c_void,Option<Destructor>)->(),
    available:mlx_metal_is_available(*mut bool)->i32,
    stream:mlx_default_gpu_stream_new()->Stream,
    sync:mlx_synchronize(Stream)->i32,
    free_stream:mlx_stream_free(Stream)->i32,
    new:mlx_array_new()->Array,
    from_data:mlx_array_new_data(*const c_void,*const i32,i32,i32)->Array,
    free:mlx_array_free(Array)->i32,
    sub:mlx_subtract(*mut Array,Array,Array,Stream)->i32,
    abs:mlx_abs(*mut Array,Array,Stream)->i32,
    mean:mlx_mean(*mut Array,Array,bool,Stream)->i32,
    eval:mlx_array_eval(Array)->i32,
    scalar:mlx_array_item_float32(*mut f32,Array)->i32,
}
static API: OnceLock<Result<Api, String>> = OnceLock::new();
/// CC-135. Override MLX's process-global fatal default only in this worker.
/// Keep diagnostics independent of user paths and handle status codes inline.
unsafe extern "C" fn on_error(_: *const c_char, _: *mut c_void) {}
fn check(code: i32) -> Result<(), String> {
    if code == 0 {
        Ok(())
    } else {
        Err(format!("MLX-C operation failed with status {code}."))
    }
}
struct Owned(&'static Api, Array);
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: One wrapper per new, including empty output handles.
        unsafe {
            (self.0.free)(self.1);
        }
    }
}
pub(super) struct Session {
    api: &'static Api,
    stream: Stream,
}
impl Session {
    pub(super) fn open(_capacity: usize) -> Result<Self, String> {
        let api = API
            .get_or_init(|| {
                let api = Api::load()?;
                // SAFETY: Static callback, no captured data, no destructor.
                unsafe {
                    (api.handler)(Some(on_error), std::ptr::null_mut(), None);
                }
                Ok(api)
            })
            .as_ref()
            .map_err(Clone::clone)?;
        let mut available = false;
        // SAFETY: local bool outlives the operation. The resulting stream is
        // held by exactly one Session until its destructor executes.
        unsafe {
            check((api.available)(&mut available))?;
            if !available {
                return Err("MLX Metal GPU unavailable.".into());
            }
            let stream = (api.stream)();
            if stream.0.is_null() {
                return Err("No MLX GPU stream.".into());
            }
            Ok(Self { api, stream })
        }
    }
    pub(super) fn name(&self) -> String {
        "Apple silicon · MLX Metal".into()
    }
    fn input(&self, values: &[f32]) -> Result<Owned, String> {
        const FLOAT32: i32 = 10;
        let shape = i32::try_from(values.len()).map_err(|_| "Plane exceeds MLX indexing.")?;
        // SAFETY: mlx_array_new_data copies the supplied f32 slice and the
        // matching 1D extent. Input storage remains valid until this returns.
        let a = unsafe { (self.api.from_data)(values.as_ptr().cast(), &shape, 1, FLOAT32) };
        if a.0.is_null() {
            return Err("MLX input allocation failed.".into());
        }
        Ok(Owned(self.api, a))
    }
    pub(super) fn score(&mut self, a: &[f32], b: &[f32]) -> Result<f32, String> {
        let api = self.api;
        let x = self.input(a)?;
        let y = self.input(b)?;
        let mut result = f32::NAN;
        // SAFETY: Fresh owned outputs, valid immutable inputs and one GPU
        // stream. Explicit materialization includes GPU completion in timing.
        unsafe {
            let mut delta = Owned(api, (api.new)());
            let mut magnitude = Owned(api, (api.new)());
            let mut score = Owned(api, (api.new)());
            check((api.sub)(&mut delta.1, x.1, y.1, self.stream))?;
            check((api.abs)(&mut magnitude.1, delta.1, self.stream))?;
            check((api.mean)(&mut score.1, magnitude.1, false, self.stream))?;
            check((api.eval)(score.1))?;
            check((api.sync)(self.stream))?;
            check((api.scalar)(&mut result, score.1))?;
        }
        Ok(result)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: Exactly one matching mlx_default_gpu_stream_new.
        unsafe {
            (self.api.sync)(self.stream);
            (self.api.free_stream)(self.stream);
        }
    }
}
