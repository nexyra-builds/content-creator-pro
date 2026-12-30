//! CC-150 · Confine authored scenes in a Windows worker
//! Assignment: planning/tickets/CC-150.md
//! Prerequisites: CC-148

#[cfg(windows)]
use creator_contracts::{Failure, domain::IsolationPolicy};

/// CC-150 · Confine authored scenes in a Windows worker
///
/// An ordinary child process inherits more host privileges than a render job requires.
///
/// Windows executes imported or generated modules only in a tested least-privilege environment.
///
/// # Implementation checklist
/// - [ ] `CC-150.01` Qualify restricted AppContainer access to the pinned runtime and named assets.
/// - [ ] `CC-150.02` Use a job object for process-tree control and resource accounting.
/// - [ ] `CC-150.03` Reject reparse point escapes.
/// - [ ] `CC-150.04` Remove credentials and implicit network capabilities.
/// - [ ] `CC-150.05` Clean temporary outputs on cancellation.
/// - [ ] `CC-150.06` Fail closed on unavailable isolation.
///
/// # Required behavior and failure handling
/// Probe sibling project access and a surviving descendant. Confirm denial and verify the last good render after worker failure.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[cfg(windows)]
#[allow(unsafe_code)]
pub(crate) fn confine_windows_scene(
    policy: &IsolationPolicy,
    job: &crate::cc_152::Invocation<'_>,
    root: &std::path::Path,
    exe: &std::path::Path,
    _media: &std::path::Path,
    args: &[String],
    env: &[(&str, String)],
    tick: &mut dyn FnMut() -> Result<(), Failure>,
) -> Result<(), Failure> {
    use std::{
        fs,
        os::windows::{
            io::{AsRawHandle, FromRawHandle, OwnedHandle},
            process::CommandExt,
        },
        path::PathBuf,
        process::{Command, Stdio},
        ptr::{null, null_mut},
    };
    use windows_sys::Win32::{
        Foundation::*,
        Security::{Authorization::ConvertSidToStringSidW, Isolation::*, *},
        System::{JobObjects::*, Threading::*},
    };
    let denied = Failure::Unavailable(
        "ISOLATION_UNAVAILABLE · Windows could not start a restricted animation job.",
    );
    let io = |_| denied.clone();
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    let work = root.join("work");
    let system = PathBuf::from(std::env::var_os("SystemRoot").ok_or(denied.clone())?);
    let acl = system.join("System32/icacls.exe");
    if !system.is_absolute() || !acl.is_file() {
        return Err(denied);
    }
    let path = exe.to_str().ok_or(denied.clone())?;
    // Quote for the Microsoft CRT argv parser, including backslashes at
    // closing quotes. No argument passes through cmd.exe or PowerShell.
    let mut line = String::new();
    for arg in std::iter::once(path).chain(args.iter().map(String::as_str)) {
        if arg.contains('\0') {
            return Err(denied);
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push('"');
        let mut slashes = 0;
        for c in arg.chars() {
            if c == '\\' {
                slashes += 1;
                continue;
            }
            line.extend(std::iter::repeat_n(
                '\\',
                if c == '"' { slashes * 2 + 1 } else { slashes },
            ));
            slashes = 0;
            line.push(c);
        }
        line.extend(std::iter::repeat_n('\\', slashes * 2));
        line.push('"');
    }
    let mut line = wide(&line);
    let mut vars = env
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>();
    vars.push(format!("SystemRoot={}", system.display()));
    vars.sort_by_key(|s| s.to_ascii_uppercase());
    let block = vars
        .iter()
        .flat_map(|s| wide(s))
        .chain([0])
        .collect::<Vec<_>>();
    let name = wide(&format!(
        "Nexyra.Scene.{}",
        root.file_name().ok_or(denied.clone())?.to_string_lossy()
    ));
    let directory = wide(work.to_str().ok_or(denied.clone())?);
    let mut sid = null_mut();
    tick()?;
    // SAFETY: Windows owns the returned SID. Keep the unique profile and
    // SID alive through process creation, then release both on every result.
    if unsafe {
        CreateAppContainerProfile(
            name.as_ptr(),
            name.as_ptr(),
            name.as_ptr(),
            null(),
            0,
            &mut sid,
        )
    } != 0
    {
        return Err(denied);
    }
    let result = (|| {
        let mut text = null_mut();
        // SAFETY: ConvertSid returns a LocalAlloc NUL-terminated UTF-16 SID.
        let id = unsafe {
            if ConvertSidToStringSidW(sid, &mut text) == 0 {
                return Err(denied.clone());
            }
            let mut n = 0;
            while *text.add(n) != 0 {
                n += 1;
            }
            let id = String::from_utf16_lossy(std::slice::from_raw_parts(text, n));
            LocalFree(text.cast());
            id
        };
        // The runtime and inputs are fresh copies. Never grant an ACL on
        // the installed application, the original media or the project.
        for (folder, op, value) in [
            (root, "/grant", format!("*{id}:(OI)(CI)RX")),
            (&work, "/grant", format!("*{id}:(OI)(CI)M")),
            (&work, "/setintegritylevel", "(OI)(CI)L".into()),
        ] {
            if !Command::new(&acl)
                .creation_flags(CREATE_NO_WINDOW)
                .env_clear()
                .env("SystemRoot", &system)
                .arg(folder)
                .args([op, &value, "/Q", "/L"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(io)?
                .success()
            {
                return Err(denied.clone());
            }
        }
        tick()?;
        let input = fs::File::open("NUL").map_err(io)?;
        let output = fs::File::create_new(root.join("stdout")).map_err(io)?;
        let log = fs::OpenOptions::new()
            .write(true)
            .open(root.join("stderr"))
            .map_err(io)?;
        let handles = [
            input.as_raw_handle(),
            output.as_raw_handle(),
            log.as_raw_handle(),
        ];
        // SAFETY: All handles come from owned files or newly created kernel
        // objects. Attribute backing values and aligned storage outlive
        // CreateProcessW. No child runs before job assignment and token setup.
        unsafe {
            let handle = CreateJobObjectW(null(), null());
            if handle.is_null() {
                return Err(denied.clone());
            }
            let _job = OwnedHandle::from_raw_handle(handle);
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
                | JOB_OBJECT_LIMIT_JOB_MEMORY
                | JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
            limits.BasicLimitInformation.ActiveProcessLimit = 16;
            limits.JobMemoryLimit = policy.budget.ram_bytes as usize;
            if SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of_val(&limits) as u32,
            ) == 0
            {
                return Err(denied.clone());
            }
            let cores = std::thread::available_parallelism().map_or(1, usize::from);
            let mut cpu = JOBOBJECT_CPU_RATE_CONTROL_INFORMATION::default();
            cpu.ControlFlags =
                JOB_OBJECT_CPU_RATE_CONTROL_ENABLE | JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP;
            cpu.Anonymous.CpuRate =
                (10000 * policy.budget.threads.min(cores) / cores).max(1) as u32;
            if SetInformationJobObject(
                handle,
                JobObjectCpuRateControlInformation,
                (&raw const cpu).cast(),
                size_of_val(&cpu) as u32,
            ) == 0
            {
                return Err(denied.clone());
            }
            let caps = SECURITY_CAPABILITIES {
                AppContainerSid: sid,
                ..Default::default()
            };
            let opt_out = 1u32; // PROCESS_CREATION_ALL_APPLICATION_PACKAGES_OPT_OUT (LPAC)
            let mut size = 0;
            InitializeProcThreadAttributeList(null_mut(), 4, 0, &mut size);
            if size == 0 {
                return Err(denied.clone());
            }
            let mut storage = vec![0usize; size.div_ceil(size_of::<usize>())];
            let list = storage.as_mut_ptr().cast();
            if InitializeProcThreadAttributeList(list, 4, 0, &mut size) == 0 {
                return Err(denied.clone());
            }
            let mut info = PROCESS_INFORMATION::default();
            let created = (|| {
                for (tag, value, bytes) in [
                    (
                        PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES,
                        (&raw const caps).cast(),
                        size_of_val(&caps),
                    ),
                    (
                        PROC_THREAD_ATTRIBUTE_ALL_APPLICATION_PACKAGES_POLICY,
                        (&raw const opt_out).cast(),
                        size_of_val(&opt_out),
                    ),
                    (
                        PROC_THREAD_ATTRIBUTE_JOB_LIST,
                        (&raw const handle).cast(),
                        size_of_val(&handle),
                    ),
                    (
                        PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
                        handles.as_ptr().cast(),
                        size_of_val(&handles),
                    ),
                ] {
                    if UpdateProcThreadAttribute(
                        list,
                        0,
                        tag as usize,
                        value,
                        bytes,
                        null_mut(),
                        null(),
                    ) == 0
                    {
                        return false;
                    }
                }
                let mut si = STARTUPINFOEXW::default();
                si.StartupInfo.cb = size_of_val(&si) as u32;
                si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
                si.StartupInfo.hStdInput = handles[0];
                si.StartupInfo.hStdOutput = handles[1];
                si.StartupInfo.hStdError = handles[2];
                si.lpAttributeList = list;
                for h in handles {
                    if SetHandleInformation(h, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) == 0 {
                        return false;
                    }
                }
                CreateProcessW(
                    wide(path).as_ptr(),
                    line.as_mut_ptr(),
                    null(),
                    null(),
                    1,
                    EXTENDED_STARTUPINFO_PRESENT
                        | CREATE_UNICODE_ENVIRONMENT
                        | CREATE_NO_WINDOW
                        | CREATE_SUSPENDED,
                    block.as_ptr().cast(),
                    directory.as_ptr(),
                    &si.StartupInfo,
                    &mut info,
                ) != 0
            })();
            DeleteProcThreadAttributeList(list);
            for h in handles {
                SetHandleInformation(h, HANDLE_FLAG_INHERIT, 0);
            }
            if !created {
                return Err(denied.clone());
            }
            let _thread = OwnedHandle::from_raw_handle(info.hThread);
            let _process = OwnedHandle::from_raw_handle(info.hProcess);
            // Verify the OS actually assigned the requested profile and job
            // before the primary thread can load user code. Dropping the
            // kill-on-close job also covers a failed or cancelled preflight.
            let mut member = 0;
            let mut token = null_mut();
            if IsProcessInJob(info.hProcess, handle, &mut member) == 0
                || member == 0
                || OpenProcessToken(info.hProcess, TOKEN_QUERY, &mut token) == 0
            {
                return Err(denied.clone());
            }
            let _token = OwnedHandle::from_raw_handle(token);
            let mut actual = [0usize; 32];
            let mut bytes = 0;
            if GetTokenInformation(
                token,
                TokenAppContainerSid,
                actual.as_mut_ptr().cast(),
                size_of_val(&actual) as u32,
                &mut bytes,
            ) == 0
                || bytes < size_of::<TOKEN_APPCONTAINER_INFORMATION>() as u32
            {
                return Err(denied.clone());
            }
            // The token API places the SID in the same aligned allocation.
            let profile = &*actual.as_ptr().cast::<TOKEN_APPCONTAINER_INFORMATION>();
            if profile.TokenAppContainer.is_null()
                || EqualSid(profile.TokenAppContainer, sid) == 0
                || GetTokenInformation(
                    token,
                    TokenCapabilities,
                    actual.as_mut_ptr().cast(),
                    size_of_val(&actual) as u32,
                    &mut bytes,
                ) == 0
                || bytes < size_of::<u32>() as u32
                || *actual.as_ptr().cast::<u32>() != 0
            {
                return Err(denied.clone());
            }
            tick()?;
            if ResumeThread(info.hThread) != 1 {
                return Err(denied.clone());
            }
            let status = loop {
                if let Err(e) = tick() {
                    break Err(e);
                }
                match WaitForSingleObject(info.hProcess, 25) {
                    WAIT_TIMEOUT => continue,
                    WAIT_OBJECT_0 => {
                        let mut code = 0;
                        break if GetExitCodeProcess(info.hProcess, &mut code) != 0 && code == 0 {
                            Ok(())
                        } else {
                            Err(Failure::Unavailable(job.failure))
                        };
                    }
                    _ => break Err(denied.clone()),
                }
            };
            TerminateJobObject(handle, 1);
            let mut counts = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
            for _ in 0..200 {
                if QueryInformationJobObject(
                    handle,
                    JobObjectBasicAccountingInformation,
                    (&raw mut counts).cast(),
                    size_of_val(&counts) as u32,
                    null_mut(),
                ) == 0
                {
                    break;
                }
                if counts.ActiveProcesses == 0 {
                    return status;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(denied.clone())
        }
    })();
    // SAFETY: paired with the successful profile creation above, after
    // closing every process, thread and job handle.
    unsafe {
        FreeSid(sid);
        if DeleteAppContainerProfile(name.as_ptr()) != 0 {
            return Err(denied);
        }
    }
    result
}
