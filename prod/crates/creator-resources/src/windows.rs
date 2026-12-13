//! CC-45 CC-134 · Windows memory and job limits.
//! Use Win32's process-specific available commit in addition to physical
//! RAM. Peak historical job usage is not current free memory.
use super::Readings;
use std::{ffi::c_void, mem::size_of, ptr};

/// CC-45. MEMORYSTATUSEX from sysinfoapi.h.
#[derive(Default)]
#[repr(C)]
struct MemoryStatus {
    length: u32,
    load: u32,
    physical: u64,
    available: u64,
    commit_limit: u64,
    available_commit: u64,
    user_virtual: u64,
    available_virtual: u64,
    reserved: u64,
}

/// CC-45. JOBOBJECT_BASIC_LIMIT_INFORMATION from winnt.h.
/// The explicit nested struct retains platform-specific trailing alignment.
#[derive(Default)]
#[repr(C)]
struct BasicLimits {
    per_process_time: i64,
    per_job_time: i64,
    flags: u32,
    min_working_set: usize,
    max_working_set: usize,
    process_count: u32,
    affinity: usize,
    priority: u32,
    scheduling: u32,
}

/// CC-45. JOBOBJECT_EXTENDED_LIMIT_INFORMATION.
#[derive(Default)]
#[repr(C)]
struct ExtendedLimits {
    basic: BasicLimits,
    io_counters: [u64; 6],
    process_memory: usize,
    job_memory: usize,
    peak_process: usize,
    peak_job: usize,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GlobalMemoryStatusEx(memory: *mut MemoryStatus) -> i32;
    fn QueryInformationJobObject(
        job: *mut c_void,
        class: i32,
        out: *mut c_void,
        size: u32,
        written: *mut u32,
    ) -> i32;
}
pub(super) fn detect(info: &mut Readings) {
    let mut mem = MemoryStatus {
        length: size_of::<MemoryStatus>() as u32,
        ..Default::default()
    };
    // SAFETY: memory has the required C layout, valid size and a live
    // exclusive pointer throughout this synchronous call.
    if unsafe { GlobalMemoryStatusEx(&mut mem) } == 0 || mem.physical == 0 {
        return;
    }
    let mut total = mem.physical.min(mem.commit_limit);
    let mut available = mem
        .available
        .min(mem.available_commit)
        .min(mem.available_virtual);
    const EXTENDED_LIMIT_INFO: i32 = 9;
    const PROCESS_MEMORY: u32 = 0x100;
    const JOB_MEMORY: u32 = 0x200;
    let mut job = ExtendedLimits::default();
    let size = size_of::<ExtendedLimits>() as u32;
    let mut written = 0;
    // SAFETY: NULL references the calling process's current job. A
    // process outside a job gets a failed query. No handles are retained.
    let ok = unsafe {
        QueryInformationJobObject(
            ptr::null_mut(),
            EXTENDED_LIMIT_INFO,
            ptr::from_mut(&mut job).cast(),
            size,
            &mut written,
        )
    };
    if ok != 0 && written >= size {
        if job.basic.flags & PROCESS_MEMORY != 0 {
            total = total.min(job.process_memory as u64);
        }
        if job.basic.flags & JOB_MEMORY != 0 {
            total = total.min(job.job_memory as u64);
        }
        available = available.min(total);
    }
    info.total = Some(total);
    info.available = Some(available);
}
