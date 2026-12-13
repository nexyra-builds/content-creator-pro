//! CC-139. CC-132 / CC-135 / CC-142. CUDA Driver API and cuBLAS 12/13 FP32 reduction.
//! https://docs.nvidia.com/cuda/cublas/index.html (AXPY and ASUM).
//! Synchronous operations stay in the isolated analysis process on one thread.
//! The process owns library lifetimes. Device resources belong to Session.
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod host;
#[cfg(target_os = "windows")]
#[path = "windows.rs"]
mod host;

use libloading::Library;
use std::{
    ffi::{c_char, c_void},
    ptr::null_mut,
    sync::OnceLock,
};

type Handle = *mut c_void;
type DevicePtr = u64;
macro_rules! table {
    ($name:ident { $($field:ident : $symbol:ident ($($arg:ty),*)),* $(,)? })=>{
        struct $name {
            $($field: unsafe extern "system" fn($($arg),*)->i32,)*
            _library:Library,
        }
        impl $name{
            fn load(lib:Library)->Result<Self,String>{
                // SAFETY: These are versioned driver and cuBLAS C ABI functions
                // on 64-bit desktop targets. The table retains the owning module.
                unsafe {Ok(Self {
                    $($field:*lib.get::<unsafe extern "system" fn($($arg),*)->i32>(
                        concat!(stringify!($symbol),"\0").as_bytes()
                    ).map_err(|_|concat!("Incompatible NVIDIA library, missing ",stringify!($symbol)))?,)*
                    _library:lib,
                })}
            }
        }
    }
}
table! {Driver{
    init:cuInit(u32), count:cuDeviceGetCount(*mut i32), device:cuDeviceGet(*mut i32,i32),
    label:cuDeviceGetName(*mut c_char,i32,i32),
    retain:cuDevicePrimaryCtxRetain(*mut Handle,i32), release:cuDevicePrimaryCtxRelease_v2(i32),
    push:cuCtxPushCurrent_v2(Handle), pop:cuCtxPopCurrent_v2(*mut Handle),
    space:cuMemGetInfo_v2(*mut usize,*mut usize),
    alloc:cuMemAlloc_v2(*mut DevicePtr,usize),free:cuMemFree_v2(DevicePtr),
    copy:cuMemcpyHtoD_v2(DevicePtr,*const c_void,usize),
    sync:cuStreamSynchronize(Handle),
}}
table! {Blas{
    create:cublasCreate_v2(*mut Handle),destroy:cublasDestroy_v2(Handle),
    axpy:cublasSaxpy_v2(Handle,i32,*const f32,DevicePtr,i32,DevicePtr,i32),
    asum:cublasSasum_v2(Handle,i32,DevicePtr,i32,*mut f32),
}}
static DRIVER: OnceLock<Result<Driver, String>> = OnceLock::new();
static BLAS: OnceLock<Result<Blas, String>> = OnceLock::new();

fn check(code: i32, step: &str) -> Result<(), String> {
    if code == 0 {
        Ok(())
    } else if code == 100 {
        Err("No accessible NVIDIA CUDA GPU.".into())
    } else {
        Err(format!("NVIDIA {step} returned status {code}."))
    }
}

/// CC-135. Match each push with a pop, including all early errors.
struct Current(&'static Driver);
impl Drop for Current {
    fn drop(&mut self) {
        let mut ctx = null_mut();
        // SAFETY: Created only by a successful context push on this thread.
        unsafe {
            (self.0.pop)(&mut ctx);
        }
    }
}

pub(super) struct Session {
    d: &'static Driver,
    b: &'static Blas,
    device: i32,
    context: Handle,
    blas: Handle,
    a: DevicePtr,
    bptr: DevicePtr,
    plane_bytes: usize,
    name: String,
}
impl Session {
    fn enter(&self) -> Result<Current, String> {
        // SAFETY: Session holds one primary context reference until drop.
        check(unsafe { (self.d.push)(self.context) }, "context activation")?;
        Ok(Current(self.d))
    }
    pub(super) fn open(capacity: usize) -> Result<Self, String> {
        let d = DRIVER
            .get_or_init(|| Driver::load(host::driver().ok_or("NVIDIA CUDA driver unavailable.")?))
            .as_ref()
            .map_err(Clone::clone)?;
        let mut count = 0;
        // SAFETY: Driver table is valid for the worker lifetime. Out-pointers
        // designate initialized locals of exactly the requested size.
        unsafe {
            check((d.init)(0), "initialization")?;
            check((d.count)(&mut count), "device enumeration")?;
        }
        if count <= 0 {
            return Err("No accessible NVIDIA CUDA GPU.".into());
        }
        let b = BLAS
            .get_or_init(|| {
                Blas::load(
                    host::blas()
                        .ok_or("NVIDIA GPU detected but cuBLAS 12 or 13 is unavailable.")?,
                )
            })
            .as_ref()
            .map_err(Clone::clone)?;
        let mut reason = "No compatible NVIDIA GPU.".to_owned();
        for ordinal in 0..count {
            match Self::device(d, b, ordinal, capacity * size_of::<f32>()) {
                Ok(session) => return Ok(session),
                Err(e) => reason = e,
            }
        }
        Err(reason)
    }
    fn device(
        d: &'static Driver,
        b: &'static Blas,
        ordinal: i32,
        bytes: usize,
    ) -> Result<Self, String> {
        let mut id = 0;
        let mut context = null_mut();
        let mut label = [0u8; 256];
        // SAFETY: Fixed-size label, bounded device ordinal, initialized outputs.
        unsafe {
            check((d.device)(&mut id, ordinal), "device")?;
            check(
                (d.label)(label.as_mut_ptr().cast(), label.len() as i32, id),
                "device name",
            )?;
            check((d.retain)(&mut context, id), "primary context")?;
        }
        let mut s = Self {
            d,
            b,
            device: id,
            context,
            blas: null_mut(),
            a: 0,
            bptr: 0,
            plane_bytes: bytes,
            name: String::new(),
        };
        let _active = s.enter()?;
        let mut free = 0;
        let mut total = 0;
        // SAFETY: Resources are initialized in dependency order while current.
        // The session's destructor can also clean partially initialized states.
        unsafe {
            check((d.space)(&mut free, &mut total), "memory query")?;
            if free < bytes * 2 + 64 * 1024 * 1024 {
                return Err("Low NVIDIA memory headroom.".into());
            }
            // A failed C call need not preserve its output slot. Move only
            // successful results into the destructor's ownership.
            let mut handle = null_mut();
            check((b.create)(&mut handle), "cuBLAS setup")?;
            s.blas = handle;
            let mut address = 0;
            check((d.alloc)(&mut address, bytes), "first plane allocation")?;
            s.a = address;
            check((d.alloc)(&mut address, bytes), "second plane allocation")?;
            s.bptr = address;
        }
        let end = label.iter().position(|&v| v == 0).unwrap_or(label.len());
        s.name = format!("CUDA · {} · cuBLAS", String::from_utf8_lossy(&label[..end]));
        Ok(s)
    }
    pub(super) fn name(&self) -> String {
        self.name.clone()
    }
    pub(super) fn score(&mut self, a: &[f32], b: &[f32]) -> Result<f32, String> {
        if a.is_empty() || a.len() != b.len() || size_of_val(a) > self.plane_bytes {
            return Err("Luma input exceeds the CUDA allocation.".into());
        }
        let _active = self.enter()?;
        let n = a.len() as i32;
        let mut sum = 0f32;
        // SAFETY: Engine validated lengths and capacity. Host slices outlive
        // synchronous copies. Default cuBLAS host pointers keep the scalar
        // result on the caller's stack and the default stream orders all work.
        unsafe {
            check(
                (self.d.copy)(self.a, a.as_ptr().cast(), size_of_val(a)),
                "frame upload",
            )?;
            check(
                (self.d.copy)(self.bptr, b.as_ptr().cast(), size_of_val(b)),
                "previous upload",
            )?;
            check(
                (self.b.axpy)(self.blas, n, &-1f32, self.bptr, 1, self.a, 1),
                "AXPY",
            )?;
            check((self.b.asum)(self.blas, n, self.a, 1, &mut sum), "ASUM")?;
            check((self.d.sync)(null_mut()), "synchronization")?;
        }
        Ok(sum / n as f32)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        if let Ok(_active) = self.enter() {
            // SAFETY: Only free successful acquisitions. Synchronize even if
            // a launch failed before the reduction and avoid destructor panics.
            unsafe {
                (self.d.sync)(null_mut());
                if !self.blas.is_null() {
                    (self.b.destroy)(self.blas);
                }
                if self.bptr != 0 {
                    (self.d.free)(self.bptr);
                }
                if self.a != 0 {
                    (self.d.free)(self.a);
                }
            }
        }
        // SAFETY: Exactly one matching retain. Never reset a shared context.
        unsafe {
            (self.d.release)(self.device);
        }
    }
}
