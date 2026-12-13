//! CC-131 CC-132 CC-133 CC-135 CC-142 CC-144. Probe the actual operation,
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
    let mut engine = Engine::open(SAMPLES)?;
    route.device = Some(engine.name());
    let a: Vec<f32> = (0..SAMPLES)
        .map(|n| ((31 * n) % 256) as f32 / 255.)
        .collect();
    let b: Vec<f32> = (0..SAMPLES)
        .map(|n| ((97 * n + 3) % 256) as f32 / 255.)
        .collect();
    let expected = delta(&a, &b);
    let mut cpu = [0u64; 11];
    let mut device = [0u64; 11];
    for i in 0..12 {
        let now = Instant::now();
        black_box(delta(black_box(&a), black_box(&b)));
        let host = now.elapsed().as_nanos() as u64;
        let now = Instant::now();
        let score = engine.mean_abs_diff(&a, &b)?;
        let elapsed = now.elapsed().as_nanos() as u64;
        if (score - expected).abs() > 0.00001 {
            return Err("Device diverged from the CPU reference.".into());
        }
        if i > 0 {
            cpu[i - 1] = host;
            device[i - 1] = elapsed;
        }
    }
    cpu.sort_unstable();
    device.sort_unstable();
    route.cpu_ns = cpu[5];
    route.device_ns = Some(device[5]);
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
            numerator: NonZeroU32::new(4).unwrap_or(unit),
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
    let probes = [
        measured("CPU".into(), Backend::Cpu, cpu[5]),
        measured(engine.name(), backend.clone(), device[5]),
    ];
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
