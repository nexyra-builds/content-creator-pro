# NEXYRA — Acoustic Source Tracker
## Rust engineering implementation guide
**Revision:** 1.0 · 29 December 2026  
**Scope:** Local Linux desktop module, full-band audio reconstruction, interactive frequency-versus-time chart, persistent source tracking, selectable source playback, 3–4 second controlled delay.  
**Reference hardware:** Intel Core i9 (approximately eight cores), 128 GB RAM, NVIDIA RTX A3000 Laptop (6 GB VRAM).  
**Status:** Proposed implementation specification and illustrative code. No target-machine benchmark or model integration has been performed.

---

## 1. Product specification

Build a single, interactive, frequency-versus-time visualization that continuously discovers estimated acoustic sources from a microphone or existing Nexyra audio input. Each source receives an immutable identity, a persistent color and a frequency trace with a translucent bandwidth envelope. Clicking any trace or its right-aligned label selects only that source for playback. Ctrl + Click adds or removes sources from the current selection. All non-selected sources remain visible but are attenuated in the reconstructed output.

The selected speaker can pause and resume talking without the user having to select them again. During a pause, show a dotted line labeled identity retained (not measured audio); on confidently associated new speech, return to a solid line with the same source ID and color. While the source is paused, its selected playback stem is silent or contains only the small residual allowed by the separation model; do not synthesize speech.

### 1.1 Interaction contract

| Action or state | Visual result | Audio result |
|---|---|---|
| Click trace or label | Exactly that source is highlighted | Only its estimated stem plays |
| Ctrl + Click unselected source | Add its highlight | Mix selected stems |
| Ctrl + Click selected source | Remove its highlight | Ramp that stem out |
| Ctrl + Click last selected source | No highlights; show none selected | Silence; never implicitly play everything |
| Explicit All / Original action | Clear distinction from selected-source mode | Play original mixture or all available stems, as labeled |
| Hover trace | Show measured frequency band, source type, confidence, dBFS and activity | No change |
| Speaker pauses | Same ID, color and label; dotted continuation | No fabricated audio |
| Speaker reacquired | Solid line with stable identity | Automatically resumes if selected |
| Uncertain association | Dashed line or ambiguous label; offer explicit user correction | Do not silently switch locked target |
| New source | New ID and color | Unselected by default |
| Source lost | Keep selected identity parked, mark unavailable | Silence or documented degraded behavior |
| Open history or scroll | View earlier time without selecting a different source | Playback stays live-buffered unless explicitly seeking |

Click prioritizes actual trace geometry, not the surrounding frequency band alone. Selectable lines may cross. A click on an ambiguous crossing opens a small source chooser instead of selecting a random trace. Keyboard selection and Ctrl + Click on the labels provide an accessible alternative.

### 1.2 What the chart measures

Human voices occupy overlapping frequencies and are not single sinusoids. FFT alone cannot separate competing speakers. The product presents one logical trace per estimated source, using its dominant spectral ridge or robust spectral centroid in Hz; it is a display summary, not the filter used to isolate that source.

- Vertical axis: logarithmic frequency, initially 60–8,000 Hz; allow 20–24,000 Hz at 48 kHz capture.
- Horizontal axis: rolling capture time, initially 12 seconds; display a playhead 3–4 seconds behind the live edge.
- Frequency envelope: estimated 10th–90th energy percentile band from that source spectrum.
- On silence: no measured frequency; if a dotted continuation is drawn, it is explicitly a tracking estimate.
- Loudness (dBFS) and confidence: tooltip or secondary annotations, not the Y-axis.
- Noise-like sources have diffuse spectra: report an energy-weighted centroid with uncertainty, rather than pretending to detect a stable tonal wavelength.
- Source identities are estimates; unresolved mixtures should be represented as one residual source. Never invent a separate trace for a speaker that has not been separated.

The visualization follows the Nexyra mockup: charcoal background, sparse grid, rainbow-like pastel traces, mint selection highlight, right-hand direct labels, no mixing console or separate faders.

---

## 2. Latency architecture: delayed real-time streaming

The user asked for analysis to run ahead of playback, not offline rendering and not a progressively accumulating queue. Distinguish **capture time**, **analysis readiness**, **playback time** and **UI refresh**.

### 2.1 Initial engineering parameters

| Parameter | Baseline | Reason |
|---|---:|---|
| Device rate | 48,000 Hz | Full-band capture/output |
| Device callback request | 256 samples/channel | Start stable, tune to 128 if validated |
| DSP hop | 480 samples (10 ms) | 100 updates/s |
| STFT window | 960 samples (20 ms) | Speech spectrum |
| FFT size | 1,024 | Efficient transform and 513 unique bins |
| Identity analysis rate | 16 kHz | Reduced-cost speaker embedding branch |
| Separation context | 1–2 s | Model-dependent; not necessarily causal |
| Separation hop | 250 ms | Four work units/s |
| Future context | 0.5–1 s | Improve boundaries/association; validate model |
| Fixed playback delay D | 3.5 s | Configurable 3–4 s |
| Output commit horizon | 20–40 ms | Keep selection responsive |
| Source-history retention | 12–20 s | Circular history; bounded |
| Initial discoverable stems | 4 plus residual | Limit expensive inference; expand after benchmarks |
| UI frame rate | 60 FPS default; 120 optional | Independent from DSP |

### 2.2 Absolute sample indexes and deadlines

At capture index C, the nominal playback content index is P = C - D × Fs. With D = 3.5 seconds, playback is 168,000 samples behind capture at 48 kHz. The audio device and backend add their own physical latency; measure and report that separately.

An input chunk with content timestamp t must be ready for playout before t + D - commit_margin. A 0.5-second future context means the worker cannot start definitive refinement of t until about t + 0.5 s. Queue time, inference time, reconstruction, reorder and commit must all fit in the remaining budget.

Example at capture time 12.0 s:
- Live display shows the newest near-12 s measurements.
- Playback is at approximately 8.5 s.
- Definitive refined stems might be ready through 10.5–11.0 s.
- That leaves about 2–2.5 s of ready processed content ahead of playback.
- The recent 11–12 s interval may be provisional until lookahead completes.

Do not confuse a 3.5-second intentional delay with 3.5 seconds of permissible compute per 250 ms job. If one serial worker takes 1 second for each 250 ms output interval, backlog grows by 750 ms per job and eventually exhausts any finite buffer.

### 2.3 Two-tier preparation

**Fast path**: continuous 10 ms frame analysis, minimal speech enhancement and provisional estimates. **Refinement path**: parallelizable or persistent-state model processing, source association, full-band reconstruction. Maintain a fallback for the same content index. The refinement worker may improve a block until its ownership is handed off to the playback path; committed audio is immutable. Never splice a late result into audio already played.

Suggested normal mode: refined stem availability lead ≥ 1.5 s ahead of playback after warm-up. If lead falls below 1.0 s, reduce refinement work; below 0.5 s, prioritize the lightweight aligned fallback. A 3.5 s delay does not make face-to-face conversations instantaneous: the listener will hear everything 3.5 seconds late. Provide a separately labeled low-latency mode later, with reduced context and potentially reduced isolation quality.

### 2.4 Why keep separated stems until playback?

**This is critical to the interactive chart.** If the application renders a final selected-source mix 3.5 seconds before playback, a click will take 3.5 seconds to be heard. Instead, retain source stems (or aligned spectral estimates) in an indexed history ring. The playback mixer reads the current selection immediately before committing the next 20–40 ms of audio. Thus selecting Speaker B now will play the already-captured, delayed content of Speaker B on the next safe mixer boundary; it cannot recover a source not yet separated.

Do not promise the new speaker's newly spoken words immediately: their words follow the same 3.5-second delay. The UI highlight changes immediately; selection controls the delayed timeline. Display a live edge and audible playhead, including the delay in seconds.

---

## 3. Process and thread architecture

```text
                     CPAL / PipeWire input callback
                              | bounded SPSC
                sample-indexed raw audio history (RAM)
                              |
                 DSP worker: streaming STFT + cheap features
                   /              |                 \
    live telemetry              16 kHz branch       fast fallback
       |                         VAD/embedding          |
       |                              |                 |
       |                     speaker/source tracker     |
       |                              |                 |
       |                   separation/refinement job(s)  |
       |                          (CPU/GPU)             |
       |                              |                 |
       |                    source-ID association       |
       |                         + WOLA                 |
       |                              |                 |
       |                   aligned immutable stem blocks
       |                              |
       |                     pre-playback mixer <--- selection snapshots
       |                  (current gains, crossfade, peak limit)
       |                              |
       |                       bounded PCM SPSC
       |                              |
       |                      CPAL output callback
       |
       +---> telemetry aggregation ---> wgpu renderer / egui interactions
                                         (independent, non-blocking)
```

### 3.1 Thread responsibilities

| Owner | Responsibility | Rules |
|---|---|---|
| Input callback | Copy device samples, sequence counters | No allocation, locks, FFT, neural inference or logging |
| DSP worker | Frame assembler, forward STFT, cheap acoustic proxies, fast path | Reuse scratch; bounded work |
| Embedding worker | VAD segments, 16 kHz embedding updates | Low rate; stale result tagged by content time |
| Tracker/coordinator | ID assignment, source association, bounded model job scheduling | One authority for tracking state |
| Separation worker(s) | Persistent ORT session, stem estimates | Limit threads, deadlines, explicit ownership |
| Reconstruction worker or DSP | WOLA/ISTFT, consistency checks, immutable stem publication | Keep sequence alignment |
| Playback mixer | Read aligned stems, apply current selection, gain ramp, limiter | Never waits for refinement |
| Output callback | Copy PCM, count underruns, apply emergency fade | No model/UI work |
| UI/render thread | GPU buffers, hit testing, events, source labels | Never blocks or controls audio scheduling |
| Diagnostics | Aggregate counters, optional logs | Off all real-time threads |

Start with 1–2 model compute threads and one DSP worker. On heterogeneous Core i9 CPUs, determine available physical cores and P/E-core topology; place deadline-sensitive workers on performant cores only if measurement improves tail latency. Treat affinity, priority and Linux RT configuration as optional validated deployments. Avoid unrestricted SCHED_FIFO busy loops: they can starve audio services.

### 3.2 Queue and ownership rules

Use rtrb or equivalent fixed-capacity SPSC queues at point-to-point boundaries. Do not share an SPSC producer across workers. Multiple inference workers publish to individual channels or a bounded coordinator-owned reorder buffer. Never send raw pointer ownership with unclear lifetime.

- Audio callback -> raw ingress queue: fixed capacity, explicit overrun counters.
- Raw history: single-writer circular buffer; publish complete blocks; readers get immutable leases or bounded copies. Do not read and write the same slot concurrently without a proven ownership protocol.
- Job queue: bounded, earliest deadline first, max in-flight configurable, reject stale jobs before execution.
- Inference result store: keyed by absolute sample index and source ID; reorder results by time and finalize only contiguous committed coverage.
- Telemetry: per-producer SPSC plus UI aggregation; discard stale intermediates/merge loss, never drop required playback blocks.
- Stems: preallocated slots leased from a pool; return slots via a free-list to their owner only when consumer releases them.
- Output queue: keep short (20–40 ms target), not an additional seconds-long buffer.
- Command queue: UI sends versioned complete selection snapshots; coalesce repeated input on the UI side until the newest snapshot can be published. Do not drop final intent.

If a queue fills, record the condition and apply a defined policy; do not silently overwrite audio data or increase delay. An exhausted raw ingress queue constitutes an engineering failure, not expected steady state. Input gaps are timestamped and flagged; restore continuity with bounded recovery rather than pretending missing samples exist.

---

## 4. Cargo workspace and dependencies

```text
nexyra-acoustic/
  Cargo.toml
  crates/
    acoustic-core/        # domain types, sample clocks, IDs, math
    audio-io/             # CPAL device adapter, callbacks, drift
    dsp/                  # STFT, WOLA, features, resampler, fallback
    speaker-tracker/      # embeddings, association, lifecycle
    separation/           # model adapters, stem mapping, deadlines
    playback/             # history, selection-aware mix, gain ramps
    visualization/        # wgpu chart, hit testing, interaction
    acoustic-diagnostics/ # histograms, counters, benchmark harness
    nexyra-desktop/       # native app integration/settings
  assets/models/          # model manifests and license records
  config/default.toml
  fixtures/               # licensed or consented benchmark recordings
  docs/
```

| Dependency | Purpose |
|---|---|
| cpal | Device discovery, input/output streams |
| rtrb | Preallocated wait-free point-to-point queues |
| realfft / rustfft | CPU real FFT/IFFT and SIMD transforms |
| rubato | Anti-aliased resampling, drift compensation |
| ort | ONNX Runtime model session adapter |
| nnnoiseless or DeepFilterNet | Candidate generic denoiser (benchmark both) |
| wgpu / winit / egui | GPU chart, native window, interaction |
| bytemuck | Transfer plain GPU data with explicit layout |
| serde / toml | Startup settings, not RT-path serialization |
| tracing | Structured logs off audio callbacks |
| hdrhistogram or equivalent | Off-thread latency distribution aggregation |

Pin tested compatible releases in Cargo.lock. Use Rust stable and Rust 2024 edition when dependencies allow. The snippets in this guide specify behavior and interfaces, not a complete tested crate. Check each dependency and model license before Nexyra distribution, including model weights and any training data terms; an open-source framework license does not guarantee model redistribution rights.

Build with `cargo build --release --locked`. Evaluate LTO thin, codegen-units=1, and target-cpu=native for a local optimized build; use a portable baseline and runtime dispatch for distributed binaries. Keep FP32 audio and spectral accumulators until specific tests justify reduced precision.

---

## 5. Core Rust data contracts

Use explicit clocks and fixed-size records. Sample indexes are monotonic within a stream epoch. IDs are session-unique, never reused when a slot is recycled. An optional connection to Nexyra's existing frontend must maintain this contract, rather than expose individual frequency bins as source IDs.

```rust
pub const FS: usize = 48_000;
pub const HOP: usize = 480;
pub const WINDOW: usize = 960;
pub const FFT: usize = 1024;
pub const BINS: usize = FFT / 2 + 1;
pub const MAX_STEMS: usize = 8;
pub const DEFAULT_DELAY_SAMPLES: u64 = 168_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SourceId(pub u64);

#[derive(Clone, Copy, Debug)]
pub struct SampleTime {
    pub epoch: u64,
    pub index: u64,
}

#[derive(Clone, Copy)]
pub struct AudioHop {
    pub start: SampleTime,
    pub pcm: [f32; HOP],
    pub discontinuity: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackState {
    Tentative, Active, Paused, Ambiguous, Lost,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    Speaker, TonalNoise, DiffuseNoise, Transient, Residual, Unknown,
}
#[derive(Clone, Copy)]
pub struct TracePoint {
    pub source: SourceId,
    pub time: SampleTime,
    pub dominant_hz: f32,
    pub low_hz: f32,
    pub high_hz: f32,
    pub level_dbfs: f32,
    pub confidence: f32,
    pub state: TrackState,
    pub measured: bool,
    pub provisional: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListenMode { Original, Selected }

#[derive(Clone, Copy)]
pub struct Selection {
    pub version: u64,
    pub mode: ListenMode,
    pub ids: [Option<SourceId>; MAX_STEMS],
}

pub struct StemBlock {
    pub start: SampleTime,
    pub id: SourceId,
    pub generation: u64,
    pub pcm: [f32; HOP],
    pub confidence: f32,
}
```

A multi-channel implementation stores per-channel samples in fixed-size planar buffers, rather than silently downmixing before beamforming. Stamp each adapter result with its actual sample-rate mapping and algorithmic delay. If a model produces 16 kHz output, resample its estimates and compensate for filter delay before pairing with 48 kHz stems. Preserve absolute sample indices at every conversion.

---

## 6. Audio ingestion and sample-clock synchronization

1. Enumerate devices using CPAL, negotiate sample format/channel count/rate and request 128 or 256 frames. Host may not honor exact callback size; assemble arbitrary input callback chunks into 480-sample hops. Distinguish frames from scalar interleaved samples.
2. Convert supported input sample types to FP32, deinterleave or use a planned channel mapping, and copy into preallocated ingress slots with sample counters. Device timestamp errors should be diagnostics rather than panics.
3. Build all queues, ring pools, FFT plans, neural sessions, windows and device adapters before starting streams.
4. Warm model sessions with representative tensor shapes, pre-touch allocations, measure initial run time and discard warm-up outputs.
5. Start capture; show visual data immediately. Prime the playback history and start audible output only when the delay target and sufficient contiguous ready content exist.
6. Device callback closure owns producer/consumer handles. Error callbacks send a bounded status flag for the control thread; device teardown/hotplug occurs outside RT threads.
7. Independent input/output devices may drift. Use PipeWire's synchronized graph where possible. If devices have separate clocks, use a slowly adjusted asynchronous resampler for drift, driven by observed playback-ring occupancy and timestamp estimates. Limit correction to an appropriate ppm range and verify pitch stability. Use real resampling, not repeatedly dropping samples.
8. On stream restart, increment epoch and clear incompatible frame/model state. Preserve target enrollment only if the user wants it; otherwise reinitialize. Never mix sample indexes from different epochs.

At 48 kHz FP32 mono, raw throughput is 192 kB/s. Twelve seconds of raw mono is 2.304 MB, and eight mono stem histories of that length are 18.432 MB. Add raw multichannel history, spectra, model caches, GPU buffers and working arrays separately. These are small compared with 128 GB RAM; extra copies and allocation jitter matter more than storage capacity.

---

## 7. DSP: shared STFT, FFT features and inverse reconstruction

### 7.1 Forward transform

A single shared STFT per required microphone channel should feed spectral features, noise estimation, compatible mask models and visualization. Do not independently compute the same FFT for every consumer. If a model has its own front end with different windowing, preserve that contract; share only compatible representations.

- Capture 960-sample analysis window using 480 new samples per hop.
- Apply Hann or square-root Hann; use a synthesis design with verified overlap normalization.
- Zero-pad to 1,024.
- Use realfft for 513 complex bins; real-input FFT avoids redundant negative-frequency work.
- Compute power P[k] = re² + im² once; do not compute square roots/logarithms unless needed.
- Keep FFT bin spacing 48,000/1,024 = 46.875 Hz. Window-limited spectral resolution is not improved by zero padding. Fine-pitch estimates below ~100 Hz may require longer windows or dedicated pitch methods.

Illustrative setup (check pinned dependency API):

```rust
use realfft::{RealFftPlanner, RealToComplex, ComplexToReal};
use rustfft::num_complex::Complex32;
use std::sync::Arc;

pub struct Transform {
    forward: Arc<dyn RealToComplex<f32>>,
    inverse: Arc<dyn ComplexToReal<f32>>,
    input: Vec<f32>,               // allocated once
    spectrum: Vec<Complex32>,
    forward_scratch: Vec<Complex32>,
    inverse_scratch: Vec<Complex32>,
    time_out: Vec<f32>,
    window: [f32; WINDOW],
}

impl Transform {
    pub fn new() -> Self {
        let mut p = RealFftPlanner::<f32>::new();
        let forward = p.plan_fft_forward(FFT);
        let inverse = p.plan_fft_inverse(FFT);
        let window = std::array::from_fn(|i| {
            let a = 2.0 * std::f32::consts::PI * i as f32 / WINDOW as f32;
            (0.5 - 0.5 * a.cos()).sqrt()
        });
        Self {
            input: forward.make_input_vec(),
            spectrum: forward.make_output_vec(),
            forward_scratch: forward.make_scratch_vec(),
            inverse_scratch: inverse.make_scratch_vec(),
            time_out: inverse.make_output_vec(),
            forward, inverse, window,
        }
    }

    pub fn analyze(&mut self, frame: &[f32; WINDOW])
        -> Result<&[Complex32], realfft::FftError>
    {
        for i in 0..WINDOW {
            self.input[i] = frame[i] * self.window[i];
        }
        self.input[WINDOW..].fill(0.0);
        self.forward.process_with_scratch(
            &mut self.input, &mut self.spectrum, &mut self.forward_scratch)?;
        Ok(&self.spectrum)
    }
}
```

The inverse path needs its own preallocated mutable spectrum because inverse processing can destroy its input. Allocate that workspace once; copy or form the selected masked spectrum without corrupting the analysis spectrum. RealFFT is unnormalized: apply 1/FFT on inverse output. For DC and Nyquist coefficients ensure valid real-valued endpoints.

### 7.2 Weighted overlap-add (WOLA)

For source estimate S_i[k,n], inverse-transform each frame, multiply by synthesis window and overlap-add into a rolling output accumulator. Normalize by the accumulated analysis × synthesis window products. With 50% overlap and a compatible periodic square-root Hann pair the steady-state normalization is constant, but test beginning/end and alternative windows explicitly. Account for FFT and framing delay in timestamps. Do not simply concatenate windowed inverse frames; that creates modulation and boundary clicks.

Unit acceptance: all-pass mask returns the original signal, excluding documented boundary latency/padding. Target relative RMS reconstruction error ≤ 1e-5 for representative in-range FP32 signals, and no sample count drift. Compare impulse, sine, chirp, speech and silence.

### 7.3 Cheap proxy measurements

| Measurement | Method | Rate | Why |
|---|---|---:|---|
| RMS/peak | SIMD sum of squares, max abs | 100 Hz | Strength and click detection |
| Crest factor | Peak/RMS | 50–100 Hz | Transient cue |
| Band power | Precomputed bin-index map | 100 Hz | Compact spectral profile |
| Spectral flux | Positive changes in normalized magnitude/power | 50–100 Hz | Onsets/change cues |
| Flatness | Geometric vs arithmetic power, stable epsilon | 25 Hz | Noise-like vs tonal |
| Dominant ridge | Peak pick + restricted parabolic interpolation | 25–100 Hz | Trace position |
| Centroid | Weighted power sum / total | 25–100 Hz | Diffuse traces |
| Frequency envelope | Cumulative power quantiles | 25–100 Hz | Bandwidth shading |
| Tonal persistence | Per-bin EMAs and narrowband power | 10–25 Hz | Hum, mechanical tones |
| Speech VAD | Lightweight trained VAD | 50–100 Hz | Route expensive speech work |
| Vocal periodicity | Autocorrelation on downsampled frames; restricted lag | 25–50 Hz | Pitch cue |
| Known hum | Goertzel for a few 50/60 Hz harmonics | 10–25 Hz | Efficient narrowband detection |
| Direction (optional) | GCC-PHAT / spatial covariance | 10–25 Hz | Multi-mic source cue |

Goertzel is attractive for a small number of known frequencies, not a universal substitute for a full FFT. Prefer precomputed bands and direct FFT bin aggregation when already transforming the whole signal. None of these proxies identifies an individual speaker reliably by itself.

### 7.4 Noise baseline and cheap fallback

Maintain per-band noise PSD estimates using minimum statistics or speech-absence-gated slow EMA. Freeze aggressive noise adaptation during likely target speech. Calculate a bounded Wiener-like gain using estimated signal/noise powers, smooth it across time/frequency and set a nonzero floor to limit musical noise. Handle transient spikes with an impulse detector or suitable noise model; do not classify all loud sounds as unwanted. Baseline generic denoising can reduce HVAC and crowd rumble, but will not reliably remove concurrent speech.

---

## 8. Source separation and persistent identity

### 8.1 Separate discovery from target extraction

For an arbitrary selectable source chart, target-only personalized enhancement is insufficient. It can yield target plus residual but cannot independently provide every competing speaker. Implement two modes:

**Discovery mode:** bounded multi-speaker separation + non-speech residual estimation. Produce K waveform stems or source masks, where K is limited by the chosen model. Identify each candidate using VAD, embedding, spectral features and optional spatial cues. Initially support two to four independently resolved speakers plus residual; group ambiguous/unresolved sources. Do not display invented named speakers.

**Target lock mode:** use the cached target speaker embedding to condition a personalized separation model for the selected individual, particularly during overlap. If multiple speakers selected, either mix existing stems or refine each selected target when resources permit. If selecting a known paused speaker, keep its profile and route future speech to the same ID. Target conditioning must not depend solely on instantaneous loudness or pitch.

Train or select model adapters that actually reconstruct waveform or complex masks, support overlapping audio and match sample rates. Do not choose a feature-to-ASR model as if it directly returns waveform. Personalized PercepNet and streaming personalized enhancement research are useful reference designs. DeepFilterNet2 is an efficient generic full-band denoiser, not a general speaker separator.

### 8.2 Model interface

```rust
pub struct ModelCaps {
    pub rate_hz: u32,
    pub max_stems: usize,
    pub context_samples: usize,
    pub output_hop_samples: usize,
    pub lookahead_samples: usize,
    pub recurrent: bool,
}

pub trait ModelAdapter {
    fn capabilities(&self) -> ModelCaps;
    fn warm_up(&mut self) -> Result<(), ModelError>;
    fn refine(&mut self, input: &ModelInput, out: &mut ModelOutput)
        -> Result<(), ModelError>;
}
```

ModelError, ModelInput and ModelOutput are implementation-owned bounded types; output includes source observations and calibrated or raw model confidence with a labeled distinction. Persistent/recurrent model instances process chunks sequentially; do not parallelize adjacent stateful chunks incorrectly. Stateless context windows can be batched/parallelized with overlap and association. ORT sessions stay resident per worker; reuse tensors, bind output if supported, and reject incompatible sample rates/shapes during initialization.

For discovery model outputs that permute stem indices per block, never use output index as identity. Associate adjacent blocks before reconstruction/crossfade. For time-domain model outputs, preserve group delay and overlap semantics. For STFT masks, prefer model-predicted complex masks if trained for them. If masks are nonnegative power/amplitude allocations, reconcile them with the mixture and residual; do not sum independently enhanced duplicates that double-count energy.

### 8.3 Feature extraction per candidate

Use source-isolated estimates for embeddings, not the entire microphone mixture if multiple speakers overlap. Downsample with anti-alias filtering to the embedding model's expected rate (often 16 kHz). Require model-specific usable speech duration, typically accumulating qualifying speech across approximately 0.5–2 s; use enrollment if available. Update reliably every ~250–500 ms where sufficient speech exists, not on every FFT.

Store a normalized target/speaker embedding, timestamp, confidence, running phenotype of pitch and spectral characteristics, and optional location. Cache it even when speaker pauses. Update only high-quality confidently matched non-overlap evidence; otherwise freeze. Slowly adapt and preserve an anchor profile to avoid drift toward a competing voice.

### 8.4 Persistent ID state machine

| Current | Condition | Transition |
|---|---|---|
| Tentative | Sufficient consistent observations | Active |
| Active | No reliable speech for 150–300 ms | Paused |
| Paused | Confident match to stored signature | Active, same ID |
| Active/Paused | Close competing match / insufficient evidence | Ambiguous |
| Ambiguous | Reliable re-association or user correction | Active |
| Paused | Inactive retention time exceeded | Lost (selected profiles remain parked) |
| Lost, selected | Strong validated re-acquisition | Active, same ID |
| Any | Explicit forget/reset | Retire ID; never reuse |

Initial inactive retention: 30–120 seconds for unselected speakers, selected identities retained for session until deselected/forgotten; configure privacy and RAM limits. Do not continuously allocate dormant records. Profile confidence is not speech probability. Separate a 'selected' boolean from track state.

### 8.5 Association algorithm

For each output window, compare candidate embeddings with existing tracks. Use gated weighted cost: speaker embedding distance (dominant cue), temporal overlap compatibility, spatial direction where present, spectral shape and relative continuity. Example cost = 0.70 × embedding distance + 0.15 × spatial distance + 0.10 × temporal continuity + 0.05 × spectral distance, normalized for missing features. These weights are calibration hypotheses, not certified probabilities. Use Hungarian assignment for the bounded candidate/track matrix, with dummy unmatched entries and hard gates. For K ≤ 8, O(K³) is trivial compared to neural inference.

Require both an absolute similarity threshold and a margin above the runner-up; thresholds depend on embedding model and real recordings. If uncertain, keep target locked/paused rather than borrowing another voice. Use previous overlap correlation as another continuity cue and flag conflicts. Two different speakers may have similar pitch; never re-identify by nearest Hz.

```rust
pub fn normalized_dot(a: &[f32], b: &[f32]) -> Option<f32> {
    if a.len() != b.len() || a.is_empty() { return None; }
    let (xy, aa, bb) = a.iter().zip(b).fold(
        (0.0f32, 0.0f32, 0.0f32),
        |(xy, aa, bb), (&x, &y)| (xy + x*y, aa + x*x, bb + y*y));
    let norm = (aa*bb).sqrt();
    (norm.is_finite() && norm > 1e-12)
        .then(|| (xy / norm).clamp(-1.0, 1.0))
}
```

For pre-normalized embeddings, direct dot product eliminates repeated normalization. Use explicit-state transformations for tracking, e.g. associate(previous_snapshot, observations, params, scratch) -> updates. Pure math stays stateless; stateful temporal DSP and recurrent model state must be explicit, not removed to satisfy a superficial functional-programming rule.

### 8.6 Optional microphone array

For synchronized array channels, compute shared forward STFT per microphone, GCC-PHAT time differences and stable direction estimates. Delay-and-sum beamforming is the first spatial baseline. MVDR with bounded covariance updates/regularization is an optional advanced mode. Use direction as an additional association feature, not a replacement for speaker identity; reverberation, motion and collinear sources reduce reliability. For a mono microphone, mark directional features unavailable.

### 8.7 Privacy

Speaker embeddings are sensitive biometric-like data. Default to volatile memory; do not send audio or embeddings to an external service. In-session automatic tracking needs clear disclosure and consent where required. Provide explicit profile forget, session reset and configurable retention. Export recordings or persistent embeddings only on explicit authorized action; never silently log them.


## 9. Buffered stem store, selection and seamless playback

### 9.1 History indexing and publication

Store completed 10 ms source blocks in a bounded history keyed by (epoch, absolute hop index, SourceId). Each slot has a generation number; a reference with an older generation must not match a reused slot. Separate availability from activity: a genuine silent stem is available with zero samples; missing data is not silence by definition.

A practical design is a coordinator-owned circular history with preallocated immutable block leases passed to the mixer in chronological order. Publish all required source stems plus residual with one availability record per content interval. Hold predicted/provisional estimates in a separate slot set until refinement is accepted. Apply refinement only before final mix commit. A low-overhead bounded reorder array (e.g. 12 s / 10 ms = 1,200 hop slots) is preferable to sorting an unbounded heap of audio segments. Reorder by sequence, not completion order.

Before sending a block to playback, validate epoch, coverage, model delay, source identity and output length. If refinement is not ready at deadline, deliver the aligned fallback. With selected-only mode, fallback should preserve target lock if a lightweight target model is available; otherwise prefer the documented strict-mode policy (fade/quiet rather than suddenly exposing unselected conversation). In Original mode, latency-aligned raw audio can be the fallback. In either mode, do not continue partially valid source data after its timestamp.

### 9.2 Click and Ctrl + Click selection reducer

The UI owns the authoritative selection request; audio receives complete snapshots, not individual toggle events that may be dropped. The tracker owns IDs. Only selectable known source IDs may enter a new selection. A lost previously selected ID remains retained until explicitly removed. Selection is independent of the line's current Hz and amplitude.

```rust
pub fn click_source(
    previous: Selection,
    id: SourceId,
    ctrl: bool,
) -> Selection {
    let mut next = previous;
    next.mode = ListenMode::Selected;
    if !ctrl || previous.mode == ListenMode::Original {
        next.ids = [None; MAX_STEMS];
        next.ids[0] = Some(id);
    } else if let Some(i) = next.ids.iter().position(|s| *s == Some(id)) {
        next.ids[i] = None;
    } else if let Some(i) = next.ids.iter().position(Option::is_none) {
        next.ids[i] = Some(id);
    } else {
        return previous; // UI reports maximum; do not evict a selected source.
    }
    if next.mode != previous.mode || next.ids != previous.ids {
        next.version += 1;
    }
    next
}

pub fn is_selected(s: &Selection, id: SourceId) -> bool {
    s.mode == ListenMode::Selected && s.ids.contains(&Some(id))
}
```

Handle modifier detection from the pointer event on Linux: Ctrl + primary click toggles; unmodified primary click replaces. A macOS-compatible adapter may map Command to the same action. The chart and label list call the identical reducer. Do not reinterpret Shift as Ctrl unless explicitly specified. Keep explicit All/Original mode distinct from no selected sources. Send the entire fixed-size snapshot to the mixer using a bounded queue. Drain to latest version before generating the next block; acknowledgements include applied version and content sample index. The UI shows requested highlights immediately and uses the applied acknowledgement for actual playing status.

For future feature expansion, a fixed bitset can replace the list for extremely large source counts, but it must be coupled to generation-safe IDs to prevent selecting an unrelated recycled slot.

### 9.3 Gain smoothing and sum

For each selected source at playback time, request target gain 1.0; for unselected sources, target 0.0 for strict solo (or an explicit user-chosen attenuation). Maintain per-source gain state in the mixer. Apply a sample-continuous ramp when target changes, including source discovery/disappearance. A 10–20 ms fade is a starting point; avoid hard cuts. Do not reset to zero on every block.

```rust
pub fn mix_ramped(
    dst: &mut [f32],
    src: &[f32],
    current_gain: &mut f32,
    target_gain: f32,
    ramp_len: usize,
) {
    // Caller supplies aligned, finite, equal-length samples and validated gain.
    debug_assert_eq!(dst.len(), src.len());
    let n = ramp_len.max(1);
    let start = *current_gain;
    let step = (target_gain - start) / n as f32;
    for (i, (out, &x)) in dst.iter_mut().zip(src).enumerate() {
        let gain = if i + 1 >= n { target_gain }
                   else { start + step * (i + 1) as f32 };
        *out += x * gain;
    }
    *current_gain = if dst.len() >= n { target_gain }
                    else { start + step * dst.len() as f32 };
}
```

For multi-hop fixed-duration ramps, maintain remaining sample count/step across hops. The illustrative function is a block-level helper, not a complete persistent ramp controller. Use a preallocated gain table and vectorize multiply-add after introducing ramps. When models have differing noise removal strength, do not abruptly switch between them; transition with a short equal-time crossfade on aligned content. Crossfading duplicated correlated audio can raise level, so measure and choose complementary linear or equal-power gains appropriately.

Multiple selected stems may clip when summed: leave headroom and use a bounded soft limiter, optionally short-lookahead limiter with known latency. Compare original-mode output to the original mixture. Where model estimates overlap, enforce mixture-consistent allocations or reconstruct jointly; blind stem summation can duplicate speech.

### 9.4 Clock discipline and continuous output

The output callback reads a prefilled bounded PCM ring; it does not inspect selection maps or run the model. Mixer schedules by the output device's consumed sample sequence, maintaining nominal content delay. A long run with input/output clock drift must not slowly accumulate or drain the buffer. Use a low-bandwidth controller steering the resampler ratio from desired vs actual occupancy and drift observations.

Startup: play silence until sufficient contiguous processed history exists, then fade in. Normal selection does not flush or rewind the playback queue. Pause/seek controls, if implemented later, must use an explicit playback mode; they must not be confused with speaker pauses. On output underrun, ramp down if possible, record affected samples, re-prime consistently and fade in. This is degraded operation and must fail the zero-underrun acceptance test; it is not a guarantee that any hardware can always play flawlessly.

### 9.5 Buffer policy examples

| Condition | Action |
|---|---|
| Ready lead > 1.5 s | Run normal discovery/refinement |
| 1.0–1.5 s | Prioritize selected sources, defer optional classification |
| 0.5–1.0 s | Reduce expensive discovery and use lighter model for difficult chunks |
| < 0.5 s | Commit aligned fallback; alert in diagnostics |
| Model timeout | Mark abandoned result by generation/deadline; no late overwrite |
| GPU/ORT failure | Switch to prewarmed CPU path if tested; otherwise strict degraded mode |
| Input gap | Timestamp missing region, reset affected DSP state, fade/recover |
| Output starvation | Record underrun, controlled fade/re-prime; acceptance failure |

All thresholds are initial tuning values. Set a maximum tolerated refinement job age; skipping a heavy job does not mean dropping its audio. The fast path must continue to produce a timely output for that timestamp. Avoid reducing “selected-only” fidelity by suddenly playing the unfiltered original; any permissive fallback must be an explicit user preference.

---

## 10. Interactive GPU chart

### 10.1 Layout and data model

Render one plot, not a set of mixer cards. Use a charcoal canvas, logarithmic frequency axis, timestamp X-axis, direct labels to the right, and smoothly animated 12 s scroll. Each source has a persistent pastel color using a session ID -> palette mapping; avoid recoloring when louder sources arrive. Selection uses a bright highlight and a small focus marker. Suppressed sources remain visible at reduced opacity. Label playing state separately from source activity (a selected paused source is retained, not actively speaking).

Store trace points in a bounded circular history for each track. At 100 Hz, 12 s gives 1,200 observations per track. Eight tracks × 1,200 × 32 bytes (example packed render record) is ~307 kB. Upload only new points or changed segments. Chart visual summaries are independent of audio PCM. Include uncertainty and gap flags. Recent estimates can be provisional and updated in place by timestamp/version, with a short settling transition instead of redrawing or moving history discontinuously.

For measured source spectrum power P_i[k], compute centroid = sum(f_k × P_i[k]) / sum(P_i[k]); estimate low/high bands from cumulative energy. Suppress display measurement below reliable energy/confidence floor. Provide a ridge estimator if stable peaks exist. Do not average speaker identity itself into the frequency position. Both speakers may cross or share bands on the true Hz axis.

### 10.2 Coordinates and logarithmic axis

```rust
pub fn frequency_to_y(
    hz: f32, min_hz: f32, max_hz: f32, top: f32, height: f32,
) -> f32 {
    let f = hz.clamp(min_hz, max_hz);
    top + height * (1.0 - (f / min_hz).ln() / (max_hz / min_hz).ln())
}
pub fn index_to_x(
    index: u64, live: u64, fs: f64, seconds: f64, left: f32, width: f32,
) -> f32 {
    let age = (live as i128 - index as i128) as f64 / fs;
    left + width * (1.0 - age / seconds) as f32
}
```

Validate min_hz > 0, max_hz > min_hz, valid viewport sizes and positive fs/window before drawing. Subtract absolute sample indexes before converting to floats to avoid precision loss during long sessions. GPU receives relative timestamps, or high/low index components if required.

### 10.3 Hit testing and user interaction

1. Process pointer events on the UI thread; query Ctrl state from the same event.
2. Map pointer x to content time, find adjacent points for each visible trace with binary search or direct hop index. Use actual rendered segment coordinates including log Y transform.
3. Calculate point-to-segment distance in screen pixels; tolerate ~8 logical pixels (scale for HiDPI).
4. Skip invalid/unmeasured gaps unless the user clicks explicitly labeled dotted tracking continuation; that continuation still represents the same retained ID.
5. If multiple candidates fall within the radius, choose closest only when clearly separated; otherwise present a small chooser with their labels.
6. On click, run reducer, publish complete snapshot, update highlight immediately. On applied mixer ack, update Playing/Muted. Right labels map directly to SourceId and call same reducer.
7. On Ctrl + Click, toggle without resetting other selections; no hit on blank canvas leaves selection unchanged.
8. A selected line's historical segment selects the ID for **future delayed playback**, not seek, unless a separate explicit history playback feature is active.

```rust
pub fn point_segment_distance_sq(
    p: [f32; 2], a: [f32; 2], b: [f32; 2],
) -> f32 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let ap = [p[0] - a[0], p[1] - a[1]];
    let len2 = ab[0]*ab[0] + ab[1]*ab[1];
    let t = if len2 > 1e-8 {
        ((ap[0]*ab[0] + ap[1]*ab[1]) / len2).clamp(0.0, 1.0)
    } else { 0.0 };
    let dx = p[0] - (a[0] + t*ab[0]);
    let dy = p[1] - (a[1] + t*ab[1]);
    dx*dx + dy*dy
}
```

The right-hand labels can use collision-aware vertical placement with short leaders. Never shift actual trace frequencies to create space. If labels cannot fit, use a scrollable/compact accessible list rather than hiding IDs. Hover statistics may include dBFS but do not add a second loudness scale to the main chart.

### 10.4 wgpu rendering

- Persistent static grid pipeline; draw log tick labels and time grid.
- Preallocated GPU vertex/storage buffers for trace samples, bands and style data.
- Use instanced line segments expanded to screen-space triangles for consistent line width and anti-aliasing across platforms; ordinary GPU line primitives are often limited to fixed width.
- Use a strip or instanced quads for the low/high frequency envelopes with low alpha.
- Draw solid active segments, skip invalid gaps, render retained dotted continuations with a dash pattern in screen pixels; visually distinguish provisional source estimates.
- Push live timestamp/scroll origin as a small uniform; shader computes x offset. Do not shift data arrays or copy all history per frame.
- Batch new points into contiguous ring ranges; handle wrap as at most two writes. Submit GPU work on render thread. Do not map/read GPU buffers for hit testing; use CPU history already owned by UI.
- Use egui overlay for labels, context menus, settings, current live/playback indicators and accessible source controls.
- CPU interpolation of observations for hover and rendering interpolation for smooth display uses timestamps, not UI arrival order.
- If the GPU is overloaded, render fewer points and reduce refresh to 30–60 Hz while preserving continuous audio. Never block output waiting for a redraw.

### 10.5 Visual and audio synchronization

Show an explicit vertical playhead moving on the delayed content timeline and a live-edge marker. Provisional live traces can be refined; already committed output remains fixed. Applied selection changes are shown with a short acknowledgement timestamp. A trace showing no activity now may still have speech under the playback cursor. Labels should support “Selected · paused live” and “Playing delayed speech” as appropriate rather than claiming immediate silence while old speech is being heard.

---

## 11. HPC acceleration and proxy-based scheduling

Optimize predictable deadline performance, not raw CPU utilization. The FFT is inexpensive relative to neural multi-talker separation. The delay buffer buys context and jitter tolerance but does not fix throughput deficit.

| Technique | Implementation | Expected benefit / caveat |
|---|---|---|
| Real FFT / SIMD | 1,024-point realfft with cached plans and scratch | O(N log N), 513 bins; avoid redundant work |
| Fused passes | Window, power, bands, energy in cache-friendly loops | Fewer memory traversals |
| AVX/FMA | rustfft runtime dispatch; explicit SIMD only after profiling | Efficient dot, masks, mixing; validate portable fallback |
| Restricted proxies | VAD, PSD, flux, periodicity, Goertzel | Cheap screening; not identity proof |
| Multirate branch | 16 kHz identity inference, 48 kHz output | Reduce identity CPU without discarding playback bandwidth |
| Incremental statistics | EMA, bounded quantile history, rolling accumulators | O(1) temporal updates per feature where applicable |
| Sparse/microbatched work | Refine active or uncertain intervals; batch compatible stateless windows | Reduce expensive jobs; do not batch recurrent dependencies blindly |
| Bounded concurrency | Explicit worker ownership and deadline scheduler | No oversubscription, predictable tails |
| Weight quantization | Compare FP32, calibrated INT8, GPU FP16 | Hardware/model-dependent; verify separation and identity degradation |
| BLAS | GEMV for small individual vectors, GEMM for compatible microbatches | Benchmark against optimized runtime kernels; often not worth call overhead |
| OpenMP | Only in native compute kernels where beneficial | Set bounded OMP threads and avoid nested BLAS/ORT pools |
| Cache reuse | Normalized embeddings, mel/band maps, windows, FFT plans | Eliminate recomputation; do not hash every raw frame |
| Preallocation | Pools, aligned buffers, fixed shapes, arena/scratch | Predictable memory use |
| SoA layout | Contiguous scalar feature arrays and spectral planes | Improve vectorization/locality |
| Memory mapping | Immutable model weights if runtime supports it | Startup convenience, not live-buffer acceleration; warm pages |
| GPU I/O binding | Preallocated on-device tensors, pinned staging if beneficial | Reduce copies/dispatch overhead; protect rendering latency |
| Bitsets / fixed arrays | Selection and active track metadata | Bounded operations; preserve IDs |
| Priority shedding | Defer optional re-ID, rendering detail, refinement | Keep deadline-critical paths running |

### 11.1 Numerical work estimates (analytical, not a benchmark)

One 1,024-point complex FFT has order N log2 N ≈ 10,240 butterfly-scale units; a common rough operation-count heuristic is 5N log2 N ≈ 51,200 real floating-point operations, not a precise count for realfft. At 100 transforms/s this is roughly 5.12 MFLOP/s by that heuristic, per transform stream. A forward stream plus five inverse streams would be on the order of 31 MFLOP/s by the same crude bound. Real transforms may reduce work; model inference, FFT memory access and reconstruction add costs. This is a very modest arithmetic requirement for a current CPU; benchmark actual sustained and p99 execution.

Raw FP32 mono 10 ms = 1,920 bytes. Five ready stems over 3.5 s ≈ 3.36 MB. A single 513-bin complex FP32 spectrum is ~4,104 bytes. Retaining 4 seconds at 100 Hz is ~1.64 MB per transform stream; prefer compact reusable data rather than retain all channels/history unnecessarily.

### 11.2 Real-time factor and queue stability

Define RTF = wall time required to produce valid audio / unique output audio duration. Use unique output duration, not input context duration, for overlapped chunk models. A 2-second input context producing 250 ms output and taking 100 ms has RTF 0.40, not 0.05.

| Effective RTF | Interpretation |
|---|---|
| 0.10 | 10× throughput |
| 0.25 | 4× |
| 0.50 | 2× |
| 1.00 | Exactly real time, no recovery margin |
| >1.00 | Sustained backlog for a serial stream |

Target end-to-end sustained RTF ≤ 0.5 on the intended hardware and quality preset; prefer ≤ 0.3 for headroom. For parallel stateless workers assess aggregate throughput, ordering delays and resource contention on the actual pipeline; recurrent stages remain serial within a stream. Measure p99 job deadline slack, not just average RTF.

### 11.3 Runtime scheduling example

Separate always-on stage work from conditional refinement. Every 10 ms DSP publishes cheap proxies and fallback. Every 250 ms scheduler checks selected tracks, overlapping speech probability, pending backlog and remaining deadline. Prioritize selected-source separation; if noise is stable and single target speech confidently isolated, prefer the validated lightweight path. For ambiguous overlap, require the heavy separation path when available. Never skip neural state advancement of a recurrent model that requires every frame: either keep state running, use a supported reset/warm start, or design a distinct stateless refinement path with overlap. Evaluate quality impacts of every shortcut.

Initial allocation budgets on reference hardware (targets, not measured values):
- Capture/output callbacks: <0.5 ms p99 for hardware callbacks, relative to actual device period.
- Shared DSP and lightweight analysis: <2 ms p99 per 10 ms audio hop.
- Background identity updates: <100 ms p99 per requested update, chronologically tagged.
- Refinement: <125 ms average per 250 ms unique output hop to achieve serial RTF <0.5, with deadline slack verified.
- Mixer: <1 ms p99 per 10 ms block and no allocation.
- UI: CPU + GPU frame time <16.67 ms p95 at 60 FPS; optional 120 FPS profile <8.33 ms.

### 11.4 CPU/GPU and threading configuration

Start CPU-only inference. Use ORT graph optimization, a single warm session for each actual model worker, fixed input dimensions, bounded intra-op threads (start 1–2), sequential graph execution, and one inter-op thread. Inspect build: OpenMP-backed execution may obey OMP_NUM_THREADS instead of ORT setting. BLAS and ORT thread counts must share the core budget. Measure latency with and without runtime thread spinning, CPU affinity and model prepacking.

Evaluate GPU execution for heavier source separation only when CPU misses target. Keep weights resident; preallocate input/output tensors, consider I/O binding and pinned host staging, use measured transfer and kernel completion time, and never include CUDA synchronization in the audio callback. GPU chart must not wait on model compute; separate scheduling and reduce renderer complexity under GPU contention. GTX/RTX generation support and exact INT8 speed depend on hardware/kernel provider. INT8 is not guaranteed faster and may reduce quality.

---

## 12. Effective configuration and observability

```toml
[audio]
sample_rate_hz = 48000
callback_frames_requested = 256
hop_frames = 480
fft_size = 1024
window_frames = 960
playback_delay_ms = 3500
playback_commit_horizon_ms = 30
strict_selected_only = true

[analysis]
identity_rate_hz = 16000
refine_hop_ms = 250
context_ms = 1500
future_context_ms = 750
max_active_stems = 5
max_tracks = 16
paused_retention_ms = 60000

[playback]
selection_fade_ms = 15
ready_lead_target_ms = 1500
ready_lead_warn_ms = 1000
ready_lead_critical_ms = 500

[visualization]
window_seconds = 12
frequency_min_hz = 60
frequency_max_hz = 8000
target_fps = 60
hit_radius_logical_px = 8

[compute]
inference_workers = 1
intra_op_threads = 2
inter_op_threads = 1
gpu_inference = false
```

Validate configuration before device start, match analysis dimensions to selected model requirements, and report effective settings if the hardware negotiates different values. Change delay or sample format only through a controlled re-prime; regular source clicks must not restart streams.

Expose metrics through an in-process snapshot consumed by Nexyra diagnostics; optional export occurs off the hot path.

| Metric | Requirement |
|---|---|
| Input/output underruns, overruns | Monotonic count, zero in accepted workload |
| Capture/synthesis epoch, sample positions | Verify chronology and drift |
| Ready contiguous processed lead | Current, minimum, percentiles |
| Callback/DSP/inference/mixer duration | p50/p95/p99/p99.9/max |
| Refinement missed deadlines and fallback usage | Counts, timestamps and model/preset |
| Effective RTF | By stage and full end-to-end, unique output duration |
| Selection requested/applied version | Verify click-to-audible control latency |
| Frame time and dropped telemetry | UI only; must not affect audio |
| Source association uncertainty/ID switches | Evaluate selected identity stability |
| Memory and CPU/GPU usage | Detect leaks, oversubscription, throttling |

Use monotonic clocks for timing, histogram aggregation outside callbacks and relaxed atomic counters for single quantities when appropriate. Use coherent snapshots for fields that must be mutually consistent. No audio samples, speaker embeddings or personal labels in diagnostic logs by default.

---

## 13. Implementation work packages and acceptance criteria

Execute in sequence so each stage has a measurable contract before heavier models are introduced.

| ID | Work package | Implementation and acceptance |
|---|---|---|
| NEA-01 | Audio core | CPAL capture/output, frame assembler, sample clock, bounded SPSC. Passthrough runs 30 min with zero dropouts under baseline, no allocations in callbacks. |
| NEA-02 | Delay and history | Indexed history, 3.5 s target, short commit queue, priming/clock drift. Loopback verifies configured delay, no gradual drift. |
| NEA-03 | STFT and WOLA | Real FFT, cached scratch, windows, inverse normalization. All-pass reconstruction preserves waveform and sample count within defined tolerance. |
| NEA-04 | Cheap analysis | RMS, peak, spectral bins, frequency envelope, VAD and noise baseline. Live traces at 100 Hz; known signal frequencies map correctly. |
| NEA-05 | Interactive Nexyra chart | wgpu + events, log axis, direct labels, source colors, scrolling playhead. Verified click and Ctrl + Click, crossings and pauses; steady 60 FPS target. |
| NEA-06 | Playback selection | Stem-shaped mock input, versioned snapshots, near-output mixer, 15 ms ramp. Click changes delayed content without restart or full delay penalty; multi-select correct. |
| NEA-07 | Noise enhancement | Evaluate generic denoisers and fallback, preserve timing, quantify intelligibility and attenuation. Report actual RTF and quality. |
| NEA-08 | Multi-source discovery | Integrate bounded waveform-separation model; residual and confidence; no fabricated stems. Evaluate K-source supported cases and overlap. |
| NEA-09 | Persistent speaker tracking | Enrollment, embedding adapter, assignment, paused/lost lifecycle, user correction. Stable target re-acquisition across pauses; measure false matches/ID switches. |
| NEA-10 | Target refinement | Selected-conditioned separator, overlap context, results reorder, source alignment and fallback. Refined stems ready before deadlines. |
| NEA-11 | HPC optimization | A/B SIMD, FFT sizes, batching, ORT CPU/GPU, INT8/FP16, thread counts, memory churn; retain only validated improvements. |
| NEA-12 | Stress and resilience | Thermal run, competing compute, device restart, GPU failure, model timeout, re-prime and strict fallback. Document unavoidable degraded modes. |

### 13.1 Performance acceptance gates

Proposed baseline for reference i9 device and selected model configuration:
- 30-minute and 2-hour runs: zero measured playback underruns/ingress overruns in validated normal workload; no growing backlog; stable bounded memory.
- Full pipeline RTF ≤ 0.5 preferred; document p99 deadline slack and minimum ready lead. Model requiring RTF ≥ 1 is rejected or configured with a validated lighter preset.
- 60 Hz chart: p95 frame duration ≤ 16.67 ms under normal workload. UI stalls cannot block audio.
- Visual selection response within one rendered frame when normal rendering is available; control-to-audio application ≤ 50 ms p95 measured to mixer/commit, plus physical audio output latency. This is distinct from capture-to-playback latency.
- Configured content delay 3–4 s, target 3.5 s; physical loopback within ±50 ms of measured configured target plus calibrated backend latency under stable clocks.
- No discontinuities introduced by selection, chunk joins or normal pause/reacquisition: inspect waveforms and listen to speech, sine phase continuity and impulse boundaries. Use positive acceptance for fades/crossfades, not simply zero sample-to-sample difference.
- No blocking or heap allocations in instrumented capture/output callbacks; no file/network I/O in streaming data plane.
- Silence when no selected sources, original action restores original, non-selected target stems do not enter mix except measurable separation leakage.
- If selected speaker pauses, selection remains unchanged; on confidently validated reacquisition after 1, 3, 10 and 30 s pauses, retain same ID, color and audio route. Include speaker of similar pitch and louder interference. Report failure cases rather than hiding ambiguous tracks.

### 13.2 Quality test dataset design

Create consented or properly licensed isolated stems; mix with ground truth at known levels and reverberation. Include single speaker, two/three overlapping speakers, varying SNR, louder competing speech, similar voices, HVAC, music-like noise, transient applause, moving speakers and microphone changes. Use distinct enrollment/test segments. Verify both mono and synchronized array modes if supported.

Measure SI-SDR improvement (target estimate vs reference), STOI or appropriate speech-intelligibility measure, estimated interference attenuation, target speech distortion, source attribution/ID switches, re-identification precision/recall, false matches, selected leakage and human listening. Choose numeric quality thresholds only after establishing baseline datasets and model capabilities. Do not imply every sound will be separated perfectly. Report failure cases such as unresolved crowd overlap and out-of-range microphones.

### 13.3 Benchmark matrix

Run same input, output interval and quality requirements across:
- FFT sizes 512/1,024/2,048 with correct windows/hops.
- CPU scalar vs library SIMD vs custom optimized kernels.
- ORT 1/2/4 bounded intra-op thread configurations; compatible GPU variant.
- FP32 vs calibrated quantized model.
- Refinement hop 125/250/500 ms and context 1/1.5/2 s, where model allows.
- Mono vs multi-mic; 1/2/4 selected sources; active source load.
- Graphics off/60/120 Hz; artificial UI stall, CPU load and long thermal run.
- Playback delay 3/3.5/4 s; separate low-latency mode only when validated.

Report median and tail latency, effective RTF, ready lead, fallback volume, STEADY memory, quality metrics and CPU/GPU utilization. A microbenchmark of FFT throughput alone does not validate the system.

---

## 14. Validation evidence and implementation references

The technical approach is supported by existing documented libraries and published research, but the integrated implementation is not yet benchmarked on Nexyra hardware. DeepFilterNet2 reported RTF 0.04 (about 25× real time) on a notebook Core i5 for generic full-band speech enhancement. That result must not be extrapolated to multiple simultaneous source extraction, GUI or complete buffered playback. VoiceFilter-Lite demonstrates a streaming target-conditioned approach for speech recognition, not automatically a waveform playback system. Personalized PercepNet and the streaming personalized enhancement paper address target speech more directly; verify actual available weights, licensing, runtime shape and audio reconstruction before adopting any research architecture.

Official library documentation:
1. CPAL: https://docs.rs/cpal/latest/cpal/ — callbacks, device negotiation.
2. CPAL callback buffer request: https://docs.rs/cpal/latest/cpal/enum.BufferSize.html
3. rtrb: https://docs.rs/rtrb/latest/rtrb/ — fixed-capacity SPSC queues.
4. RustFFT: https://docs.rs/rustfft/latest/rustfft/ — SIMD and planned FFT.
5. RealFFT: https://docs.rs/realfft/latest/realfft/ — real transforms and scratch.
6. RealFFT inverse interface: https://docs.rs/realfft/latest/realfft/trait.ComplexToReal.html
7. nnnoiseless: https://docs.rs/nnnoiseless/latest/nnnoiseless/
8. DeepFilterNet: https://github.com/Rikorose/DeepFilterNet
9. Rust ONNX bindings: https://docs.rs/ort/latest/ort/
10. ONNX thread management: https://onnxruntime.ai/docs/performance/tune-performance/threading.html
11. ONNX quantization: https://onnxruntime.ai/docs/performance/model-optimizations/quantization.html
12. ONNX I/O binding: https://onnxruntime.ai/docs/performance/tune-performance/iobinding.html
13. Rubato: https://docs.rs/rubato/latest/rubato/ — clock drift and resampling.
14. wgpu Queue: https://docs.rs/wgpu/latest/wgpu/struct.Queue.html
15. egui: https://docs.rs/egui/latest/egui/
16. PipeWire configuration: https://docs.pipewire.org/page_man_pipewire_1.html

Research:
17. Schröter et al., DeepFilterNet2: Towards Real-Time Speech Enhancement on Embedded Devices for Full-Band Audio (2022). https://arxiv.org/abs/2205.05474
18. Giri et al., Personalized PercepNet: Real-time, Low-complexity Target Voice Separation and Enhancement (2021). https://arxiv.org/abs/2106.04129
19. Zhang et al., Cross-Attention is all you need: Real-Time Streaming Transformers for Personalised Speech Enhancement (2022). https://arxiv.org/abs/2211.04346
20. Wang et al., VoiceFilter-Lite: Streaming Targeted Voice Separation for On-Device Speech Recognition (2020). https://research.google/pubs/voicefilter-lite-streaming-targeted-voice-separation-for-on-device-speech-recognition/

---

## 15. Definition of done

Nexyra presents one real-time, interactive, color-coded frequency chart. A user can click a source trace or its label, Ctrl + Click other sources, hear the selected estimate(s) in continuous delayed playback, and visually follow the selected speaker across natural pauses. The chart shows current capture and delayed playback positions coherently. Tracking is source-identity-based rather than fixed frequency filtering. All source separation, ranking, audio reconstruction and visualization run locally with bounded RAM, preallocated hot paths, measured deadline headroom and an explicit overload policy.

No claim of perfect isolation or glitch-free behavior on arbitrary hardware is warranted. The engineering release gate is demonstrated continuous operation with zero audible dropouts under documented validated workloads, measured source quality and no unbounded latency growth. The selected model, source count and target hardware determine the final performance envelope.
