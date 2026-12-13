//! CC-45 CC-134 · macOS physical and unified memory estimates.
//! CPU, Metal and MLX share physical memory on Apple silicon. Do not count
//! this capacity a second time when admitting accelerator work.
use super::Readings;
use std::{mem::size_of, ptr};

unsafe extern "C" {
    fn mach_port_deallocate(
        task: libc::mach_port_t,
        name: libc::mach_port_t,
    ) -> libc::kern_return_t;
}

fn total() -> Option<u64> {
    let mut bytes = 0u64;
    let mut len = size_of::<u64>();
    // SAFETY: Read-only sysctl writes into a live u64 with an in/out size.
    let ok = unsafe {
        libc::sysctlbyname(
            c"hw.memsize".as_ptr(),
            ptr::from_mut(&mut bytes).cast(),
            &mut len,
            ptr::null_mut(),
            0,
        )
    };
    (ok == 0 && len == size_of::<u64>() && bytes > 0).then_some(bytes)
}

#[allow(deprecated)]
fn available() -> Option<u64> {
    // SAFETY: mach_host_self returns one owned send right. The stats
    // buffer is initialized, aligned and sized in natural integer units.
    // Release that send right after the call, including on kernel failure.
    let (stats, status, count, page) = unsafe {
        let host = libc::mach_host_self();
        if host == 0 {
            return None;
        }
        let mut info = std::mem::zeroed::<libc::vm_statistics64>();
        let mut count = libc::HOST_VM_INFO64_COUNT;
        let status = libc::host_statistics64(
            host,
            libc::HOST_VM_INFO64,
            ptr::from_mut(&mut info).cast(),
            &mut count,
        );
        mach_port_deallocate(libc::mach_task_self(), host);
        (info, status, count, libc::sysconf(libc::_SC_PAGESIZE))
    };
    if status != 0 || count < 3 || page <= 0 {
        return None;
    }
    // Apple's free_count already includes speculative pages. Treat only
    // half the inactive list as reusable to avoid relying on swap.
    let pages = u64::from(stats.free_count) + u64::from(stats.inactive_count) / 2;
    pages.checked_mul(page as u64)
}

pub(super) fn detect(info: &mut Readings) {
    info.total = total();
    info.available = available();
}
