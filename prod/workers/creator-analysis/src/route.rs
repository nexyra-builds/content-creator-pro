//! CC-131 CC-132 CC-133 CC-135 CC-139 CC-142 CC-144. Probe the actual operation,
//! including copies and synchronization. No renderer or codec inherits this decision.
use creator_accelerate::Engine;
use creator_analysis::{MIB, Route};
use creator_compute::cc_142::{SAMPLES, delta};
use creator_resources::{Budget, Mode};
use std::{hint::black_box, time::Instant};
pub struct Scorer {
    engine: Option<Engine>,
    pub route: Route,
}
impl Scorer {
    pub fn open(mode: Mode, budget: Budget) -> Self {
        let mut route = Route {
            selected: "CPU".into(),
            ..Default::default()
        };
        let engine = match qualify(mode, budget, &mut route) {
            Ok(engine) => Some(engine),
            Err(reason) => {
                route.reason = reason;
                None
            }
        };
        Self { engine, route }
    }
    /// CC-135 / CC-144. Nothing leaves the batch until all scores are
    /// valid. Fall back once using the same ordered planes.
    pub fn score(&mut self, planes: &[&[f32]]) -> [f32; 32] {
        let mut scores = [0.; 32];
        if planes.len() < 2 {
            return scores;
        }
        if let Some(device) = self.engine.as_mut() {
            #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
            let result = device.mean_abs_diff_batch(planes).map(|(batch, peak)| {
                self.route.mlx_peak_bytes = Some(peak);
                scores[..batch.len()].copy_from_slice(&batch);
            });
            #[cfg(not(all(target_arch = "aarch64", target_os = "macos")))]
            let result = planes
                .windows(2)
                .zip(&mut scores)
                .try_for_each(|(p, out)| device.mean_abs_diff(p[1], p[0]).map(|v| *out = v));
            match result {
                Ok(()) => return scores,
                Err(reason) => {
                    self.route.reason =
                        format!("Device failed during analysis. CPU took over. {reason}");
                    self.route.selected = "CPU".into();
                    self.engine = None;
                }
            }
        }
        for (pair, out) in planes.windows(2).zip(&mut scores) {
            *out = delta(pair[1], pair[0]);
        }
        scores
    }
}
fn qualify(mode: Mode, budget: Budget, route: &mut Route) -> Result<Engine, String> {
    if mode == Mode::Cpu {
        return Err("CPU only. No device libraries loaded.".into());
    }
    if budget.memory_bytes < 256 * MIB {
        return Err("Low memory headroom. CPU selected.".into());
    }
    let a: Vec<f32> = (0..SAMPLES)
        .map(|n| ((31 * n) % 256) as f32 / 255.)
        .collect();
    let b: Vec<f32> = (0..SAMPLES)
        .map(|n| ((97 * n + 3) % if cfg!(target_os = "macos") { 64 } else { 256 }) as f32 / 255.)
        .collect();
    let mut cpu = [0u64; 11];
    // CUDA submits one pair. The MLX probe below times the CPU on
    // exactly the same overlapping batch used for the device measurement.
    if !cfg!(target_os = "macos") {
        for i in 0..12 {
            let now = Instant::now();
            black_box(delta(black_box(&a), black_box(&b)));
            let host = now.elapsed().as_nanos() as u64;
            if i > 0 {
                cpu[i - 1] = host;
            }
        }
        cpu.sort_unstable();
        route.cpu_ns = cpu[5];
    }
    let mut engine = Engine::open(SAMPLES)?;
    route.device = Some(engine.name());
    use creator_compute::cc_133::choose_stage_routes;
    use creator_contracts::{TaskContext, domain::*};
    let stage = Stage::SceneAnalysis;
    let backend = if cfg!(target_os = "macos") {
        Backend::Mlx
    } else {
        Backend::Cuda
    };
    let unit = NonZeroU32::MIN;
    let profile = VideoProfile {
        width: 160,
        height: 90,
        pixel_aspect: Rate {
            numerator: unit,
            denominator: unit,
        },
        fps: Rate {
            numerator: NonZeroU32::new(creator_analysis::VIDEO_FPS as u32).unwrap_or(unit),
            denominator: unit,
        },
        codec: "gray-f32".into(),
        color_space: "BT.709 full-range luma".into(),
        alpha_mode: "opaque".into(),
    };
    let measured = |adapter, backend, ns| Capability {
        adapter,
        stage,
        backend,
        profile: profile.clone(),
        status: ProbeStatus::Measured,
        median_ns: Some(ns),
        headroom_ok: true,
    };
    let device = if backend == Backend::Cuda {
        // The native session has already reserved its two FP32 planes.
        creator_compute::cc_139::probe_cuda_analysis(
            &TaskContext::default(),
            None,
            &ResourceBudget {
                threads: budget.threads,
                ram_bytes: budget.memory_bytes,
                gpu_bytes: (2 * SAMPLES * size_of::<f32>()) as u64,
                scratch_bytes: 0,
            },
            stage,
            &engine.name(),
            &profile,
            (&a, &b),
            |a, b| engine.mean_abs_diff(a, b),
        )
        .map_err(|_| "Cannot complete the local CUDA check.")?
    } else {
        #[cfg(not(all(target_arch = "aarch64", target_os = "macos")))]
        return Err("MLX requires Apple silicon.".into());
        #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
        {
            // Include the same shared predecessor and materialization cost
            // as a full analysis batch. Compare the steady-state per-pair median.
            let gray_a: Vec<u8> = a.iter().map(|x| (x * 255.).round() as u8).collect();
            let gray_b: Vec<u8> = b.iter().map(|x| (x * 255.).round() as u8).collect();
            let mut planes = Vec::with_capacity(64);
            let mut pixels = Vec::with_capacity(64);
            let mut reference: Vec<ShotScore> = Vec::with_capacity(64);
            let mut peaks = creator_compute::cc_142::Peaks::default();
            let step = delta(&a, &b);
            for ticks in 0..64 {
                let pts = Timestamp {
                    ticks,
                    rate: profile.fps,
                };
                let (plane, rgb) = if (ticks / 8) % 2 == 0 {
                    (b.as_slice(), gray_b.as_slice())
                } else {
                    (a.as_slice(), gray_a.as_slice())
                };
                let difference = if ticks != 0 && ticks % 8 == 0 {
                    step
                } else {
                    0.
                };
                if peaks.push(difference, 0.6, rgb)
                    && let Some(last) = reference.last_mut()
                {
                    last.suggested = true;
                }
                planes.push((pts, plane));
                pixels.push(rgb);
                reference.push(ShotScore {
                    pts,
                    difference,
                    suggested: false,
                });
            }
            let mut samples = [0u64; 11];
            creator_compute::cc_144::score_mlx_shot_changes(
                &TaskContext::default(),
                |run| {
                    let mut values = Vec::new();
                    let passes = if run.len() == 33 { samples.len() } else { 1 };
                    for (pass, elapsed) in samples[..passes].iter_mut().enumerate() {
                        let now = Instant::now();
                        for pair in run.windows(2) {
                            black_box(delta(black_box(pair[1]), black_box(pair[0])));
                        }
                        cpu[pass] = now.elapsed().as_nanos() as u64 / (run.len() - 1) as u64;
                        let now = Instant::now();
                        let (scores, peak) = engine.mean_abs_diff_batch(run)?;
                        let wall = now.elapsed().as_nanos() as u64;
                        if run.len() == 32 {
                            route.warmup_ns = Some(wall);
                        }
                        *elapsed = wall / (run.len() - 1) as u64;
                        route.mlx_peak_bytes = Some(peak);
                        // Check every measured pass against the existing
                        // reference rather than trusting only the last run.
                        let first = if run.len() == 33 { 32 } else { 1 };
                        if scores
                            .iter()
                            .zip(&reference[first..])
                            .any(|(v, r)| (*v - r.difference).abs() > 0.00001)
                        {
                            return Err("MLX scores diverged during calibration.".into());
                        }
                        values = scores;
                    }
                    Ok(values)
                },
                &planes,
                &reference,
                &pixels,
                0.6,
            )
            .map_err(|_| "MLX scene scores or markers did not match Rust.")?;
            cpu.sort_unstable();
            route.cpu_ns = cpu[5];
            samples.sort_unstable();
            measured(engine.name(), backend.clone(), samples[5])
        }
    };
    match &device.status {
        ProbeStatus::Failed(msg) | ProbeStatus::Unavailable(msg) => return Err(msg.clone()),
        ProbeStatus::Busy => return Err("The device is busy. Using CPU.".into()),
        _ => {}
    }
    route.device_ns = device.median_ns;
    let probes = [measured("CPU".into(), Backend::Cpu, cpu[5]), device];
    let mode = match mode {
        Mode::Cpu => RoutingMode::CpuOnly,
        Mode::Auto => RoutingMode::Automatic,
        Mode::Accelerated => RoutingMode::Preferred(vec![(stage, backend)]),
    };
    let decision = choose_stage_routes(&TaskContext::default(), &profile, &probes, mode)
        .ok()
        .and_then(|mut r| r.pop())
        .ok_or("Cannot validate the device policy.")?;
    if decision.selected == Backend::Cpu {
        return Err(decision.reason);
    }
    route.selected = engine.name();
    route.reason = decision.reason;
    Ok(engine)
}
