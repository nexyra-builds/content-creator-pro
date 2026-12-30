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
    /// CC-135. A device error retries the current pair using immutable source planes.
    pub fn score(&mut self, a: &[f32], b: &[f32]) -> f32 {
        if let Some(device) = self.engine.as_mut() {
            match device.mean_abs_diff(a, b) {
                Ok(score) => return score,
                Err(reason) => {
                    self.route.reason =
                        format!("Device failed during analysis. CPU took over. {reason}");
                    self.route.selected = "CPU".into();
                    self.engine = None;
                }
            }
        }
        delta(a, b)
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
        .map(|n| ((97 * n + 3) % 256) as f32 / 255.)
        .collect();
    let mut cpu = [0u64; 11];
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
        let older = Timestamp {
            ticks: 0,
            rate: profile.fps,
        };
        let newer = Timestamp {
            ticks: 1,
            rate: profile.fps,
        };
        let planes = [(older, b.as_slice()), (newer, a.as_slice())];
        let reference = [
            ShotScore {
                pts: older,
                difference: 0.,
                suggested: false,
            },
            ShotScore {
                pts: newer,
                difference: delta(&a, &b),
                suggested: false,
            },
        ];
        let mut samples = [0u64; 11];
        for i in 0..=samples.len() {
            creator_compute::cc_144::score_mlx_shot_changes(
                &TaskContext::default(),
                |current, previous| {
                    let now = Instant::now();
                    let value = engine.mean_abs_diff(current, previous)?;
                    if i > 0 {
                        samples[i - 1] = now.elapsed().as_nanos() as u64;
                    }
                    Ok(value)
                },
                &planes,
                &reference,
            )
            .map_err(|_| "MLX did not match the CPU reference.")?;
        }
        samples.sort_unstable();
        measured(engine.name(), backend.clone(), samples[5])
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
