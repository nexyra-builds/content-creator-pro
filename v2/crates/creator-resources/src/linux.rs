//! CC-45 CC-134 · Apply all visible memory and CPU controller ancestors.
//! Cgroup v1 can mount memory and cpu separately, while a v2 delegation
//! might omit controllers at selected levels. Rust's available_parallelism
//! also accounts for Linux scheduler affinity where available.
use super::Readings;
use std::{
    fs,
    path::{Component, Path, PathBuf},
};

fn number(dir: &Path, name: &str) -> Option<u64> {
    fs::read_to_string(dir.join(name)).ok()?.trim().parse().ok()
}
fn quota(dir: &Path, v2: bool) -> Option<usize> {
    let (ticks, period): (u64, u64) = if v2 {
        let value = fs::read_to_string(dir.join("cpu.max")).ok()?;
        let mut fields = value.split_whitespace();
        (fields.next()?.parse().ok()?, fields.next()?.parse().ok()?)
    } else {
        (
            number(dir, "cpu.cfs_quota_us")?,
            number(dir, "cpu.cfs_period_us")?,
        )
    };
    // "max" and -1 above are unlimited, so they fail unsigned parsing.
    usize::try_from(ticks.checked_div(period)?)
        .ok()
        .map(|v| v.max(1))
}
fn memory(info: &mut Readings, dir: &Path, v2: bool) {
    let (maximum, current) = if v2 {
        ("memory.max", "memory.current")
    } else {
        ("memory.limit_in_bytes", "memory.usage_in_bytes")
    };
    let Some(limit) = number(dir, maximum) else {
        return;
    };
    // A v1 unconstrained memory controller often exports LONG_MAX rounded
    // down to page alignment. Real machines never approach this sentinel.
    if !v2 && limit >= i64::MAX as u64 - (1 << 30) {
        return;
    }
    // Even when procfs memory observations are restricted, a lower
    // visible cgroup limit must take precedence over default estimates.
    let total = info.total.get_or_insert_with(|| {
        info.warnings
            .push("Host memory capacity unavailable. Using a conservative cgroup estimate.".into());
        256 * 1024 * 1024
    });
    *total = (*total).min(limit);
    let available = info.available.get_or_insert_with(|| {
        info.warnings
            .push("Host free memory unavailable. Using a conservative cgroup estimate.".into());
        (64 * 1024 * 1024).min(*total / 4)
    });
    if let Some(used) = number(dir, current) {
        *available = (*available).min(limit.saturating_sub(used));
    } else {
        *available = (*available).min(limit / 4).min(64 * 1024 * 1024);
        info.warnings
            .push("Memory controller usage unavailable. Reducing the work budget.".into());
    }
}

/// CC-45. Decode kernel mountinfo path escapes once. Never traverse a
/// parent component provided by a cgroup namespace outside this mount.
fn path_from_proc(s: &str) -> Option<PathBuf> {
    let p = PathBuf::from(
        s.replace("\\040", " ")
            .replace("\\011", "\t")
            .replace("\\012", "\n")
            .replace("\\134", "\\"),
    );
    (p.is_absolute() && !p.components().any(|c| matches!(c, Component::ParentDir))).then_some(p)
}
fn controllers(info: &mut Readings, groups: &str, mounts: &str) {
    for line in mounts.lines() {
        let Some((fsdev, driver)) = line.split_once(" - ") else {
            continue;
        };
        let mut d = driver.split_whitespace();
        let v2 = match d.next() {
            Some("cgroup2") => true,
            Some("cgroup") => false,
            _ => continue,
        };
        let Some(opts) = d.nth(1) else { continue };
        let mut fields = fsdev.split_whitespace().skip(3);
        let (Some(root), Some(base)) = (
            fields.next().and_then(path_from_proc),
            fields.next().and_then(path_from_proc),
        ) else {
            continue;
        };
        for membership in groups.lines() {
            let mut parts = membership.splitn(3, ':');
            let (Some(id), Some(names), Some(value)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            if v2 != (id == "0" && names.is_empty()) {
                continue;
            }
            let enabled = |name: &str| {
                v2 || (names.split(',').any(|n| n == name) && opts.split(',').any(|n| n == name))
            };
            let (cpu, ram) = (enabled("cpu"), enabled("memory"));
            if !cpu && !ram {
                continue;
            }
            let Some(relative) = path_from_proc(value) else {
                continue;
            };
            // With a namespaced hierarchy, /proc/self/cgroup can be
            // relative to the container root rather than the host mount.
            let Ok(tail) = relative
                .strip_prefix(&root)
                .or_else(|_| relative.strip_prefix("/"))
            else {
                continue;
            };
            let leaf = base.join(tail);
            for dir in leaf.ancestors().take_while(|dir| dir.starts_with(&base)) {
                if cpu
                    && let Some(cap) = quota(dir, v2)
                    && let Some(n) = info.threads.as_mut()
                {
                    *n = (*n).min(cap);
                }
                if ram {
                    memory(info, dir, v2);
                }
            }
        }
    }
}
pub(super) fn detect(info: &mut Readings) {
    if let Ok(stats) = fs::read_to_string("/proc/meminfo") {
        let kb = |key: &str| {
            let mut fields = stats
                .lines()
                .find_map(|line| line.strip_prefix(key))?
                .split_whitespace();
            let n = fields.next()?.parse::<u64>().ok()?;
            (fields.next() == Some("kB"))
                .then_some(n)?
                .checked_mul(1024)
        };
        info.total = kb("MemTotal:").filter(|n| *n != 0);
        info.available = kb("MemAvailable:").or_else(|| kb("MemFree:"));
    }
    if let (Ok(groups), Ok(mounts)) = (
        fs::read_to_string("/proc/self/cgroup"),
        fs::read_to_string("/proc/self/mountinfo"),
    ) {
        controllers(info, &groups, &mounts);
    } else {
        info.warnings.push(
            "Cgroup limits unavailable. Using host observations and process parallelism.".into(),
        );
    }
}
