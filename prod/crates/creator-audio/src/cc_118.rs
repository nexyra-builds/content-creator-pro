//! CC-118 · Clean and level narration with reversible processing
//! Assignment: planning/tickets/CC-118.md
//! Prerequisites: CC-52

/// NEA-07. The same BSD-licensed nnnoiseless 0.5.2 weights used at
/// capture, transcribed into FFmpeg's six-layer RNNoise text format.
/// See assets/nnnoiseless-LICENSE. No model download or user path.
pub const VOICE_MODEL: &[u8] = include_bytes!("../assets/voice-v1.rnnn");

/// CC-118.01 / NEA-09. Local, volatile speaker matching for Acoustic Signal Tracing.
/// See assets/WeSpeaker-NOTICE.md for the exact revision and attribution.
pub const SPEAKER_MODEL: &[u8] = include_bytes!("../assets/voxceleb_resnet34.onnx");

/// CC-118. Full wet speech preset before lane gain and mixing. At 48 kHz
/// afftdn uses 600-sample hops and 1200 samples of latency. Flush the
/// final partial hop before compensating. Callers trim to the source span.
/// The soft gate attenuates pauses without hard cuts between syllables.
pub const TRADE_SHOW_FILTER: &str = concat!(
    "highpass=f=95:p=2,lowpass=f=11000:p=2,",
    "apad=pad_len=1800,afftdn=nr=30:nf=-35:tn=1:gs=6,",
    "atrim=start_sample=1200,asetpts=PTS-STARTPTS,",
    "agate=threshold=0.015:ratio=4:attack=2:release=170:range=0.01,",
    "equalizer=f=2800:width_type=q:w=1:g=2,",
    "alimiter=limit=0.89:level=0:latency=1"
);

/// CC-118 · Clean and level narration with reversible processing
///
/// Peak limiting alone cannot repair hum, uneven recording levels or noise.
///
/// The user can improve intelligibility while preserving a natural synchronized voice.
///
/// # Implementation checklist
/// - [ ] `CC-118.01` Build per-source hum filtering, mild denoise, EQ, voice isolation, leveling and peak protection.
/// - [ ] `CC-118.02` Expose Voice clarity with advanced parameters and complete bypass.
/// - [ ] `CC-118.03` Compare a CPU RNNoise candidate to bypass on quiet and noisy speech.
/// - [ ] `CC-118.04` Measure and compensate algorithm delay.
/// - [ ] `CC-118.05` Compare level-matched preview and master for pumping, clipped phonemes and excess silence.
/// - [ ] `CC-118.06` Preserve source samples and editable settings.
///
/// # Required behavior and failure handling
/// Mix an uneven noisy mic with unprocessed system audio. Verify consonants and cue alignment, no clipping and exact return to the unprocessed voice on bypass.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
/// CC-118.01/.04/.06. A fresh state belongs to one mic tap. Process in
/// 10 ms blocks. Preserve the unmodified stereo tap separately and align
/// dry and wet samples by discarding priming and flushing the delayed tail.
pub fn enhance_narration(
    state: &mut Narration,
    input: &[f32],
    settings: creator_ipc::capture::Tuning,
    finish: bool,
    output: &mut Vec<f32>,
) {
    output.clear();
    let wet = f32::from(settings.noise_reduction.min(100)) / 100.;
    let gain = 10f32.powf(f32::from(settings.gain_db.clamp(-18, 12)) / 20.);
    // On a wet-to-dry change, retain the outstanding block exactly
    // once and discard the old recurrent state before a future restart.
    if wet == 0. && state.engine.is_some() {
        output.append(&mut state.previous);
        state.engine = None;
    }
    if wet == 0. && gain == 1. && !settings.low_cut && !settings.limit && !settings.level_voice {
        output.append(&mut state.buffer);
        output.extend_from_slice(input);
        *state = Narration::default();
        return;
    }
    if !settings.low_cut {
        state.notches = Default::default();
        state.x = [0.; 2];
        state.y = [0.; 2];
    }
    // CC-118.01. Two narrow mains notches ahead of the voice processor.
    // 48 kHz stereo, Q=12. Use f64 poles near DC and keep separate
    // delay elements for each channel and microphone, never system audio.
    let notches = [50., 60.].map(|hz| {
        let (sin, cos) = (std::f64::consts::TAU * hz / 48000.).sin_cos();
        let alpha = sin / 24.;
        let b0 = (1. + alpha).recip();
        (b0, -2. * cos * b0, (1. - alpha) * b0)
    });
    state.buffer.extend_from_slice(input);
    let mut used = 0;
    while state.buffer.len() - used >= 960
        || (finish && (used < state.buffer.len() || !state.previous.is_empty()))
    {
        let count = 960.min(state.buffer.len() - used);
        let mut mono = [0.; 480];
        let mut filtered = [0.; 960];
        for (i, &sample) in state.buffer[used..used + count].iter().enumerate() {
            let channel = i % 2;
            // One-pole high pass near 90 Hz for rumble and handling noise.
            let x = if settings.low_cut {
                let y = 0.9883 * (state.y[channel] + sample - state.x[channel]);
                state.x[channel] = sample;
                state.y[channel] = y;
                let mut value = f64::from(y);
                for (delay, (b0, b1, a2)) in state.notches[channel].iter_mut().zip(notches) {
                    let filtered = b0 * value + delay[0];
                    delay[0] = b1 * (value - filtered) + delay[1];
                    delay[1] = b0 * value - a2 * filtered;
                    value = filtered;
                }
                value as f32
            } else {
                sample
            };
            filtered[i] = x;
            mono[i / 2] += x * 16384.;
        }
        let mut enhanced = [0.; 480];
        let dry = if wet > 0. {
            state
                .engine
                .get_or_insert_with(nnnoiseless::DenoiseState::new)
                .process_frame(&mut enhanced, &mono);
            &state.previous[..]
        } else {
            &filtered[..count]
        };
        // Use the already aligned 10 ms block for stereo-linked RMS. A
        // 2:1 ratio above -20 dBFS, with no makeup gain on room noise.
        let mut mixed = [0.; 960];
        let mut energy = 0.;
        for (i, &x) in dry.iter().enumerate() {
            let sample = x * (1. - wet) + enhanced[i / 2] * (wet / 32768.);
            mixed[i] = sample;
            energy += sample * sample;
        }
        let target = if settings.level_voice {
            let rms = (energy / dry.len().max(1) as f32).sqrt();
            1. - (0.1 / rms.max(0.1)).sqrt()
        } else {
            0.
        };
        for pair in mixed[..dry.len()].chunks(2) {
            // One-pole attack and release at 48 kHz, 5 and 75 ms.
            let step = if target > state.reduction {
                0.004158
            } else {
                0.00027774
            };
            state.reduction += (target - state.reduction) * step;
            for x in pair {
                let y = x * (1. - state.reduction) * gain;
                // Smooth knee with about 1 dB of sample headroom for AAC.
                output.push(if settings.limit && y.abs() > 0.75 {
                    y.signum() * (0.75 + 0.14 * ((y.abs() - 0.75) / 0.14).tanh())
                } else {
                    y.clamp(-1., 1.)
                });
            }
        }
        if wet > 0. {
            state.previous.clear();
            state.previous.extend_from_slice(&filtered[..count]);
        }
        used += count;
    }
    state.buffer.drain(..used);
    if finish {
        *state = Narration::default();
    }
}

#[derive(Default)]
pub struct Narration {
    engine: Option<Box<nnnoiseless::DenoiseState<'static>>>,
    buffer: Vec<f32>,
    previous: Vec<f32>,
    notches: [[[f64; 2]; 2]; 2],
    reduction: f32,
    x: [f32; 2],
    y: [f32; 2],
}
