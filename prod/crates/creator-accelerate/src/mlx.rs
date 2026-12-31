//! CC-143, CC-144. Isolated Apple silicon workers only. MLX-C 0.4.1 ABI.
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
    slice:mlx_slice(*mut Array,Array,*const i32,usize,*const i32,usize,*const i32,usize,Stream)->i32,
    mean_axis:mlx_mean_axis(*mut Array,Array,i32,bool,Stream)->i32,
    floats:mlx_array_data_float32(Array)->*const f32,
    strides:mlx_array_strides(Array)->*const usize,
    peak:mlx_get_peak_memory(*mut usize)->i32,
    mean:mlx_mean(*mut Array,Array,bool,Stream)->i32,
    eval:mlx_array_eval(Array)->i32,
    scalar:mlx_array_item_float32(*mut f32,Array)->i32,
    size:mlx_array_size(Array)->usize,
    dtype:mlx_array_dtype(Array)->i32,
    bytes:mlx_array_data_uint8(Array)->*const u8,
    names:mlx_vector_string_new_value(*const c_char)->Names,
    release_names:mlx_vector_string_free(Names)->i32,
    args:mlx_vector_array_new_value(Array)->Arrays,
    outputs:mlx_vector_array_new()->Arrays,
    get:mlx_vector_array_get(*mut Array,Arrays,usize)->i32,
    release_args:mlx_vector_array_free(Arrays)->i32,
    kernel:mlx_fast_metal_kernel_new(*const c_char,Names,Names,*const c_char,*const c_char,bool,bool)->Kernel,
    release_kernel:mlx_fast_metal_kernel_free(Kernel)->(),
    config:mlx_fast_metal_kernel_config_new()->Config,
    release_config:mlx_fast_metal_kernel_config_free(Config)->(),
    output:mlx_fast_metal_kernel_config_add_output_arg(Config,*const i32,usize,i32)->i32,
    grid:mlx_fast_metal_kernel_config_set_grid(Config,i32,i32,i32)->i32,
    group:mlx_fast_metal_kernel_config_set_thread_group(Config,i32,i32,i32)->i32,
    apply:mlx_fast_metal_kernel_apply(*mut Arrays,Kernel,Arrays,Config,Stream)->i32,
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
    staging: Vec<f32>,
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
            Ok(Self {
                api,
                stream,
                staging: Vec::new(),
            })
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
    /// CC-144. Pack the shared predecessor only once. Each slice spans
    /// N rows of the same N+1 by 14400 normalized Float32 array.
    pub(super) fn batch(&mut self, planes: &[&[f32]]) -> Result<(Vec<f32>, usize), String> {
        const FLOAT32: i32 = 10;
        let rows = planes.len() as i32;
        let cols = planes[0].len() as i32;
        let api = self.api;
        self.staging.clear();
        self.staging
            .try_reserve_exact(planes.len() * planes[0].len())
            .map_err(|_| "MLX staging allocation failed.")?;
        for plane in planes {
            self.staging.extend_from_slice(plane);
        }
        // SAFETY: Engine bounds both dimensions and all row lengths. MLX
        // copies the shaped data. Owned handles outlive evaluation, GPU
        // synchronization and the copy of the contiguous reduction result.
        unsafe {
            let input = Owned(
                api,
                (api.from_data)(
                    self.staging.as_ptr().cast(),
                    [rows, cols].as_ptr(),
                    2,
                    FLOAT32,
                ),
            );
            if input.1.0.is_null() {
                return Err("No MLX batch storage.".into());
            }
            let mut older = Owned(api, (api.new)());
            let mut newer = Owned(api, (api.new)());
            for (out, i) in [(&mut older, 0), (&mut newer, 1)] {
                check((api.slice)(
                    &mut out.1,
                    input.1,
                    [i, 0].as_ptr(),
                    2,
                    [rows - 1 + i, cols].as_ptr(),
                    2,
                    [1, 1].as_ptr(),
                    2,
                    self.stream,
                ))?;
            }
            let mut delta = Owned(api, (api.new)());
            let mut magnitude = Owned(api, (api.new)());
            let mut output = Owned(api, (api.new)());
            check((api.sub)(&mut delta.1, newer.1, older.1, self.stream))?;
            check((api.abs)(&mut magnitude.1, delta.1, self.stream))?;
            check((api.mean_axis)(
                &mut output.1,
                magnitude.1,
                1,
                false,
                self.stream,
            ))?;
            check((api.eval)(output.1))?;
            check((api.sync)(self.stream))?;
            let count = planes.len() - 1;
            if (api.size)(output.1) != count || (api.dtype)(output.1) != FLOAT32 {
                return Err("Unexpected MLX reduction shape.".into());
            }
            let data = (api.floats)(output.1);
            let stride = (api.strides)(output.1);
            if data.is_null() || stride.is_null() || (count > 1 && *stride != 1) {
                return Err("MLX batch did not materialize contiguous scores.".into());
            }
            let mut scores = std::slice::from_raw_parts(data, count).to_vec();
            for v in &mut scores {
                if !(0.0..=1.00001).contains(v) {
                    return Err("Invalid MLX score.".into());
                }
                *v = v.min(1.);
            }
            let mut bytes = 0;
            check((api.peak)(&mut bytes))?;
            Ok((scores, bytes))
        }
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

// MLX-C opaque structs passed by value. A Handle owns exactly one
// reference, including when reading a frame or running Metal fails.
macro_rules! opaque {
    ($name:ident) => {
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct $name(*mut c_void);
    };
}
opaque!(Names);
opaque!(Arrays);
opaque!(Kernel);
opaque!(Config);
struct Handle<T: Copy, R>(T, unsafe extern "C" fn(T) -> R);
impl<T: Copy, R> Drop for Handle<T, R> {
    fn drop(&mut self) {
        // SAFETY: constructed with the matching destructor from the
        // process-lifetime API. Copies passed to MLX are borrowed.
        unsafe {
            (self.1)(self.0);
        }
    }
}

/// CC-143 / CC-214-sub-1. Exactly one planar 8-bit 4:2:0 frame per iteration.
/// CPU and Metal Lanczos paths clamp taps to the current plane. For a 2×
/// stretch the two pixel-center phases have mirrored normalized weights.
pub fn scale_1080p_2x() -> Result<(), String> {
    use std::io::{Read, Write};
    const INPUT: i32 = 1920 * 1080 * 3 / 2;
    const OUTPUT: i32 = INPUT * 4;
    const UINT8: i32 = 1;
    let session = Session::open(INPUT as usize)?;
    let api = session.api;
    let mut src = std::io::stdin().lock();
    let mut dst = std::io::stdout().lock();
    let mut frame = vec![0u8; INPUT as usize];
    let body = c"
        int idx = int(thread_position_in_grid.x);
        int base = idx < 8294400 ? 0 : (idx < 10368000 ? 8294400 : 10368000);
        int w = base == 0 ? 1920 : 960;
        int h = base == 0 ? 1080 : 540;
        int x = (idx - base) % (2*w);
        int y = (idx - base) / (2*w);
        const float taps[6] = {0.030112285f,-0.133274636f,0.892770774f,
                               0.271010568f,-0.067997263f,0.007378271f};
        float sum = 0.0f;
        for (int j=0;j<6;++j) {
            int sy = clamp(y/2 - 3 + (y&1) + j, 0, h-1);
            float row = 0.0f;
            for (int i=0;i<6;++i) {
                int sx = clamp(x/2 - 3 + (x&1) + i, 0, w-1);
                row += float(pixels[base/4 + sy*w + sx]) * taps[(x&1) ? i : 5-i];
            }
            sum += row * taps[(y&1) ? j : 5-j];
        }
        scaled[idx] = uchar(clamp(round(sum),0.0f,255.0f));
    ";
    // SAFETY: static C strings, checked non-null handles, one-dimensional
    // uint8 input copied from a full frame and an equal-size output grid.
    // All handles belong to this worker and outlive GPU evaluation.
    unsafe {
        let inputs = Handle((api.names)(c"pixels".as_ptr()), api.release_names);
        let outputs = Handle((api.names)(c"scaled".as_ptr()), api.release_names);
        if inputs.0.0.is_null() || outputs.0.0.is_null() {
            return Err("MLX names unavailable.".into());
        }
        let kernel = Handle(
            (api.kernel)(
                c"ccpro_lanczos".as_ptr(),
                inputs.0,
                outputs.0,
                body.as_ptr(),
                c"".as_ptr(),
                true,
                false,
            ),
            api.release_kernel,
        );
        let config = Handle((api.config)(), api.release_config);
        if kernel.0.0.is_null() || config.0.0.is_null() {
            return Err("MLX kernel unavailable.".into());
        }
        check((api.output)(config.0, &OUTPUT, 1, UINT8))?;
        check((api.grid)(config.0, OUTPUT, 1, 1))?;
        check((api.group)(config.0, 256, 1, 1))?;
        loop {
            if src.read(&mut frame[..1]).map_err(|_| "MLX input failed.")? == 0 {
                break;
            }
            src.read_exact(&mut frame[1..])
                .map_err(|_| "Incomplete MLX frame.")?;
            let input = Owned(
                api,
                (api.from_data)(frame.as_ptr().cast(), &INPUT, 1, UINT8),
            );
            if input.1.0.is_null() {
                return Err("MLX allocation failed.".into());
            }
            let args = Handle((api.args)(input.1), api.release_args);
            let mut result = Handle((api.outputs)(), api.release_args);
            if args.0.0.is_null() || result.0.0.is_null() {
                return Err("MLX arguments unavailable.".into());
            }
            check((api.apply)(
                &mut result.0,
                kernel.0,
                args.0,
                config.0,
                session.stream,
            ))?;
            let mut plane = Owned(api, (api.new)());
            check((api.get)(&mut plane.1, result.0, 0))?;
            check((api.eval)(plane.1))?;
            check((api.sync)(session.stream))?;
            if (api.size)(plane.1) != OUTPUT as usize || (api.dtype)(plane.1) != UINT8 {
                return Err("Invalid MLX output shape.".into());
            }
            let data = (api.bytes)(plane.1);
            if data.is_null() {
                return Err("Missing MLX output.".into());
            }
            // The kernel allocates a contiguous 1-D array. Borrow its
            // synchronized storage only while plane and result are alive.
            dst.write_all(std::slice::from_raw_parts(data, OUTPUT as usize))
                .map_err(|_| "MLX encoder disconnected.")?;
        }
    }
    dst.flush().map_err(|_| "MLX write failed.".into())
}
