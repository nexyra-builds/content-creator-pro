//! CC-132, CC-133, CC-135, CC-139, CC-142–CC-144. Optional native video processing.
//! Only an isolated worker may use this API. Neither backend decodes
//! nor encodes video. The controller owns timeout, qualification and CPU retry.
//! No library is linked into the application at startup.
#![deny(unsafe_op_in_unsafe_fn)]

use std::{marker::PhantomData, rc::Rc};

#[cfg(all(
    target_arch = "x86_64",
    any(target_os = "linux", target_os = "windows")
))]
#[path = "cuda.rs"]
mod backend;
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
#[path = "mlx.rs"]
mod backend;
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
pub use backend::scale_1080p_2x;
#[cfg(not(any(
    all(
        target_arch = "x86_64",
        any(target_os = "linux", target_os = "windows")
    ),
    all(target_arch = "aarch64", target_os = "macos")
)))]
mod backend {
    pub(super) enum Session {}
    impl Session {
        pub(super) fn open(_capacity: usize) -> Result<Self, String> {
            Err("This target uses CPU scene scoring.".into())
        }
        pub(super) fn name(&self) -> String {
            match *self {}
        }
        pub(super) fn score(&mut self, _a: &[f32], _b: &[f32]) -> Result<f32, String> {
            match *self {}
        }
    }
}

/// CC-133. A native stream and its handles stay on the owning worker thread.
/// The worker can retire a failed session without altering the source buffers.
pub struct Engine {
    session: backend::Session,
    capacity: usize,
    _thread_bound: PhantomData<Rc<()>>,
}
impl Engine {
    /// CC-132. Open resources for the requested thumbnail plane capacity.
    /// Input dimensions must fit both C int counts and host byte offsets.
    pub fn open(max_elements: usize) -> Result<Self, String> {
        if max_elements == 0
            || max_elements > i32::MAX as usize
            || max_elements > isize::MAX as usize / size_of::<f32>()
        {
            return Err("Unsupported native plane extent.".into());
        }
        Ok(Self {
            session: backend::Session::open(max_elements)?,
            capacity: max_elements,
            _thread_bound: PhantomData,
        })
    }
    /// CC-133. Report actual native hardware and runtime after acquisition.
    pub fn name(&self) -> String {
        self.session.name()
    }
    /// CC-144. One ordered run of 1–32 comparisons with shared overlap.
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    pub fn mean_abs_diff_batch(&mut self, planes: &[&[f32]]) -> Result<(Vec<f32>, usize), String> {
        if !(2..=33).contains(&planes.len())
            || self.capacity != 160 * 90
            || planes.iter().any(|p| p.len() != self.capacity)
        {
            return Err("Invalid MLX thumbnail batch.".into());
        }
        self.session.batch(planes)
    }
    /// CC-142 / CC-144. Score two equally sized, normalized luma planes. Both
    /// inputs remain valid until the backend returns its synchronized scalar.
    /// Callers validate normalized source data during luma conversion.
    pub fn mean_abs_diff(&mut self, current: &[f32], previous: &[f32]) -> Result<f32, String> {
        if current.is_empty() || current.len() != previous.len() || current.len() > self.capacity {
            return Err("Different or invalid luma plane sizes.".into());
        }
        let score = self.session.score(current, previous)?;
        if !(0.0..=1.00001).contains(&score) {
            return Err("Native luma score outside the normalized range.".into());
        }
        Ok(score.min(1.0))
    }
}
