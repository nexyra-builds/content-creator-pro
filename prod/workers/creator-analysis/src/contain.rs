//! CC-04 CC-45 CC-134 CC-135 · Own one local analysis process tree.
//! The supervisor owns and reaps the direct child. Keep Tree next to that
//! child and drop it immediately after reaping, including on cancellation,
//! timeout, decoder failure, worker crash and CPU retry. The worker and
//! decoder run on the blocking executor, never on the UI thread.

#[cfg(unix)]
mod platform {
    use std::{
        io,
        os::unix::process::CommandExt,
        process::{Child, Command},
    };

    /// CC-04. Process-group containment is for cooperating workers and
    /// decoders that inherit this group. It is not an OS security sandbox.
    #[must_use]
    pub struct Tree(libc::pid_t);

    impl Drop for Tree {
        fn drop(&mut self) {
            // SAFETY: process_group(0) installed this private group before
            // exec. Never signal the caller's group, all processes, or a
            // new leader already reusing a reaped PID. The supervisor
            // always reaps the original leader before this guard drops.
            let pgid = self.0;
            if pgid <= 1 || unsafe { libc::getpgrp() } == pgid {
                return;
            }
            if unsafe { libc::getpgid(pgid) } != -1
                || io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
            {
                return;
            }
            // Members may outlive the departed leader. This call does not
            // wait on orphaned decoder children. An empty group is normal.
            unsafe {
                libc::kill(-pgid, libc::SIGKILL);
            }
        }
    }

    /// CC-04 CC-135. Spawn fails if the child cannot establish its own
    /// group. No uncontained retry is permitted.
    pub fn launch(cmd: &mut Command) -> Result<(Child, Tree), String> {
        let mut child = cmd
            .process_group(0)
            .spawn()
            .map_err(|e| format!("Cannot start the installed analysis worker ({e})."))?;
        match libc::pid_t::try_from(child.id()) {
            Ok(id) if id > 1 => Ok((child, Tree(id))),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                Err("Cannot identify the analysis worker process group.".into())
            }
        }
    }
}

#[cfg(windows)]
mod platform {
    use std::{
        ffi::c_void,
        io,
        mem::size_of,
        os::windows::{
            io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle},
            process::{ChildExt, CommandExt},
        },
        process::{Child, Command},
        ptr,
    };

    const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: i32 = 9;
    const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;
    const CREATE_SUSPENDED: u32 = 0x0000_0004;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    /// CC-04. Win32 JOBOBJECT_BASIC_LIMIT_INFORMATION. Preserve the
    /// nested C layout including trailing alignment on Windows x64.
    #[derive(Default)]
    #[repr(C)]
    struct BasicLimits {
        process_time: i64,
        job_time: i64,
        flags: u32,
        min_working_set: usize,
        max_working_set: usize,
        process_count: u32,
        affinity: usize,
        priority: u32,
        scheduling: u32,
    }

    /// CC-04. Win32 JOBOBJECT_EXTENDED_LIMIT_INFORMATION.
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
        fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> RawHandle;
        fn SetInformationJobObject(
            job: RawHandle,
            class: i32,
            info: *const c_void,
            len: u32,
        ) -> i32;
        fn AssignProcessToJobObject(job: RawHandle, process: RawHandle) -> i32;
        fn ResumeThread(thread: RawHandle) -> u32;
    }

    /// CC-04. No other handle to this unnamed job is inherited by the
    /// child. Closing the last handle terminates all remaining members,
    /// including when the controller exits unexpectedly.
    #[must_use]
    pub struct Tree(Option<OwnedHandle>);
    impl Drop for Tree {
        fn drop(&mut self) {
            drop(self.0.take());
        }
    }

    fn job() -> Result<OwnedHandle, String> {
        // SAFETY: both parameters are documented nullable inputs. A
        // non-null return is a new, exclusively owned Win32 job handle.
        let raw = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        if raw.is_null() {
            return Err(format!(
                "Cannot create analysis job ({}).",
                io::Error::last_os_error()
            ));
        }
        let job = unsafe { OwnedHandle::from_raw_handle(raw) };
        let limits = ExtendedLimits {
            basic: BasicLimits {
                flags: JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                ..Default::default()
            },
            ..Default::default()
        };
        // SAFETY: job retains the handle, and the input lives through this
        // synchronous call with the exact extended limit ABI and size.
        let set = unsafe {
            SetInformationJobObject(
                job.as_raw_handle(),
                JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                ptr::from_ref(&limits).cast(),
                size_of::<ExtendedLimits>() as u32,
            )
        };
        if set == 0 {
            return Err(format!(
                "Cannot protect the analysis job ({}).",
                io::Error::last_os_error()
            ));
        }
        Ok(job)
    }

    /// CC-04 CC-135. The worker starts suspended so it cannot create any
    /// decoder outside the job before enrollment. Rust 1.100's ChildExt
    /// borrows the original primary thread handle without PID enumeration.
    pub fn launch(cmd: &mut Command) -> Result<(Child, Tree), String> {
        let job = job()?;
        let mut child = cmd
            .creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Cannot start the installed analysis worker ({e})."))?;
        // SAFETY: job, child and its main thread remain owned and open.
        // Resume exactly once, only after successful job assignment.
        let assigned =
            unsafe { AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle()) };
        let failure = if assigned == 0 {
            Some(format!(
                "Cannot assign the analysis worker to a protected job ({}).",
                io::Error::last_os_error()
            ))
        } else {
            match unsafe { ResumeThread(child.main_thread_handle().as_raw_handle()) } {
                1 => None,
                u32::MAX => Some(format!(
                    "Cannot resume the analysis worker ({}).",
                    io::Error::last_os_error()
                )),
                _ => Some("Unexpected suspension count for the analysis worker.".to_owned()),
            }
        };
        if let Some(message) = failure {
            let _ = child.kill();
            drop(job);
            let _ = child.wait();
            return Err(message);
        }
        Ok((child, Tree(Some(job))))
    }
}

#[cfg(not(any(unix, windows)))]
mod platform {
    use std::process::{Child, Command};
    pub struct Tree;
    pub fn launch(_: &mut Command) -> Result<(Child, Tree), String> {
        Err("Analysis process isolation is unavailable on this platform.".into())
    }
}

pub use platform::{Tree, launch};
