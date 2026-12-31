{
    // CC-118 / NEA-01..07. Called on the existing editor blocking pool.
    // The only PCM queue holds *unmixed* pairs. The device never waits for
    // a transform, UI frame, file, mutex or decoder.
    use cpal::SampleFormat::*;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::io::Read;
    let device = cpal::default_host().default_output_device();
    let format = device.as_ref().and_then(|d| d.default_output_config().ok());
    let rate = format.as_ref().map_or(48000, |cfg| cfg.sample_rate());
    if !(8000..=192000).contains(&rate) {
        return Err("Unsupported audio device rate.".into());
    }
    // CC-118 / NEA-08,09. The optional voice branch runs only on the
    // signal tracing worker. A separate bounded pool keeps the audio device
    // free of inference. The model contains weights, never user profiles.
    let cue = state.cue.get().cloned();
    let mut cached = state.turns.get().cloned();
    let mut spans = Vec::new();
    let net = if tracking && cached.is_none() && cue.is_none() {
        if memory < 128 << 20 {
            return Err(
                "Insufficient analysis memory. Turn off speaker tracking to use pooled speech."
                    .into(),
            );
        }
        let model = rten::Model::load_static_slice(creator_media::cc_041::SPEAKER_MODEL)
            .map_err(|_| "Could not initialize voice matching. Turn off speaker tracking.")?;
        let pool = rten::ThreadPool::with_num_threads(threads.saturating_sub(2).clamp(1, 4));
        Some((
            model,
            rten::RunOptions::default().with_thread_pool(Some(Arc::new(pool))),
        ))
    } else {
        None
    };
    let mut inputs = (
        tempfile::tempdir().map_err(|_| "Cannot reserve a private audio workspace.")?,
        Default::default(),
    );
    let samples = move |tick: i64| (tick as u128 * rate as u128).div_ceil(48000) as u64;
    let total = cue
        .as_ref()
        .map_or_else(|| samples(end) - samples(start), |v| v.len() as u64);
    if total == 0 {
        return Err("Select a longer audio interval.".into());
    }
    let size = (rate as usize / 100 * 350).min(total as usize);
    let (mut write, mut read) =
        rtrb::RingBuffer::<([f32; 16], AcousticFrame, [u8; 16], u8)>::new(size);
    let clock = state.clone();
    let error = state.clone();
    let stream = if let (Some(device), Some(cfg)) = (device, format) {
        let channels = cfg.channels() as usize;
        let ty = cfg.sample_format();
        let width = ty.sample_size();
        let project = include!("acoustic_mask.rs");
        let mut gains = [0f32; 16];
        let mut last = [0u8; 16];
        let mut ramp = 0u32;
        let mut step = [0f32; 16];
        let mut prior = None;
        let mut previous_controls = None;
        let mut target = [0u8; 16];
        let isolated = cue.is_some();
        let removal = proxy.is_some();
        let mut snips: Arc<[(i64, u16)]> = Arc::default();
        let first_sample = samples(start);
        let mut boundary = 0usize;
        let mut next_boundary = u64::MAX;
        let mut muted = 0u16;
        let fade = (rate / 1000).max(1);
        let mut consumed = 0u64;
        if channels == 0 || !matches!(ty, F32 | F64 | I16 | U16 | I32) {
            None
        } else {
            device
                .build_output_stream_raw(
                    cfg.config(),
                    ty,
                    move |data, _| {
                        let buf = data.bytes_mut();
                        buf.fill(0);
                        if ty == U16 {
                            for c in buf.chunks_exact_mut(2) {
                                c.copy_from_slice(&32768u16.to_ne_bytes());
                            }
                        }
                        // The producer has stopped writing. Only the device owns the
                        // consumer, so it can discard stale frames without a lock.
                        let flush = clock.flush.load(Ordering::Acquire);
                        if flush != 0 {
                            let queued = read.slots();
                            if let Ok(chunk) = read.read_chunk(queued) {
                                chunk.commit_all();
                            }
                            consumed = flush - 1;
                            boundary = snips.partition_point(|&(t, _)| samples(t) <= first_sample + consumed);
                            muted = boundary.checked_sub(1).map_or(0, |n| snips[n].1);
                            next_boundary = snips.get(boundary).map_or(u64::MAX, |&(t, _)| samples(t) - first_sample);
                            prior = None;
                            ramp = 0;
                            gains.fill(0.);
                            last.fill(0);
                            clock.position.store(consumed * 48000 / u64::from(rate), Ordering::Release);
                            clock.flush.store(0, Ordering::Release);
                        }
                        if !clock.playing.load(Ordering::Acquire)
                            || clock.seek_to.load(Ordering::Acquire) != 0
                            || clock.buffering.load(Ordering::Acquire)
                            || clock.context.cancelled.load(Ordering::Relaxed)
                        {
                            return;
                        }
                        let cutoff = clock.cutoff.load(Ordering::Acquire);
                        let next = clock.mix.load(Ordering::Acquire).to_le_bytes();
                        let ctrl = clock.controls.load(Ordering::Acquire).to_le_bytes();
                        // Pick up an edit once per buffer, even for already decoded audio.
                        // Seek to the current interval on changes only. Never wait on the UI.
                        if let Ok(mut pending) = clock.next_snips.try_lock()
                            && pending.0
                        {
                            std::mem::swap(&mut snips,&mut pending.1);
                            pending.0=false;
                            boundary = snips.partition_point(|&(t, _)| samples(t) <= first_sample + consumed);
                            muted = boundary.checked_sub(1).map_or(0, |n| snips[n].1);
                            next_boundary = snips.get(boundary).map_or(u64::MAX, |&(t, _)| samples(t) - first_sample);
                            prior = None;
                        }
                        let levels = [
                            next[0], next[1], next[2], next[3], next[4], next[5], next[6], next[7],
                            ctrl[0], ctrl[1], ctrl[6],
                        ];
                        let knobs = (levels, ctrl, cutoff);
                        let changed = previous_controls != Some(knobs);
                        if changed {
                            prior = None;
                            previous_controls = Some(knobs);
                        }
                        let level = volume.load(Ordering::Relaxed) as f32 / 100.;
                        for frame in buf.chunks_exact_mut(channels * width) {
                            if consumed == total {
                                break;
                            }
                            let Ok((stems, mut evidence, saved, retired)) = read.pop() else {
                                clock.underruns.fetch_add(1, Ordering::Relaxed);
                                break;
                            };
                            if ctrl[5] != 0 && retired & 4 != 0 {
                                evidence.residual.fill(0);
                            }
                            while consumed >= next_boundary {
                                muted = snips[boundary].1;
                                boundary += 1;
                                next_boundary = snips.get(boundary).map_or(u64::MAX, |&(t, _)| samples(t) - first_sample);
                                prior = None;
                            }
                            if prior != Some((evidence, saved)) {
                                let bits = if ctrl[7] == 0 { muted } else { 0 };
                                let levels = std::array::from_fn(|i| if bits & (1 << i) != 0 { 0 } else { levels[i] });
                                target = if isolated {
                                    [100; 16]
                                } else {
                                    project(
                                        &evidence,
                                        &levels,
                                        [ctrl[2], ctrl[3], ctrl[4]],
                                        cutoff,
                                        removal || bits != 0,
                                    )
                                };
                                if ctrl[5] != 0 {
                                    for (weight, base) in target.iter_mut().zip(saved) {
                                        *weight = ((u16::from(*weight) * u16::from(base) + 50)
                                            / 100)
                                            .min(200)
                                            as u8;
                                    }
                                }
                                prior = Some((evidence, saved));
                                if target != last {
                                    ramp = if consumed == 0 || !changed {
                                        1
                                    } else {
                                        fade * 15
                                    };
                                    for k in 0..16 {
                                        step[k] =
                                            (f32::from(target[k]) * 0.01 - gains[k]) / ramp as f32;
                                    }
                                    last = target;
                                }
                            }
                            consumed += 1;
                            if ramp > 0 {
                                for k in 0..16 {
                                    gains[k] = if ramp == 1 {
                                        f32::from(target[k]) * 0.01
                                    } else {
                                        gains[k] + step[k]
                                    };
                                }
                                ramp -= 1;
                            }
                            let mut lr = [0.; 2];
                            for k in 0..16 {
                                lr[k % 2] += stems[k] * gains[k];
                            }
                            for (i, ch) in frame.chunks_exact_mut(width).take(2).enumerate() {
                                let value = if channels == 1 {
                                    (lr[0] + lr[1]) * 0.5
                                } else {
                                    lr[i]
                                };
                                let v = (value * level).clamp(-1., 1.);
                                match ty {
                                    F32 => ch.copy_from_slice(&v.to_ne_bytes()),
                                    F64 => ch.copy_from_slice(&(v as f64).to_ne_bytes()),
                                    I16 => ch.copy_from_slice(&((v * 32767.) as i16).to_ne_bytes()),
                                    U16 => ch.copy_from_slice(
                                        &((v * 32767. + 32768.) as u16).to_ne_bytes(),
                                    ),
                                    I32 => ch
                                        .copy_from_slice(&((v * 2147483647.) as i32).to_ne_bytes()),
                                    _ => {}
                                }
                            }
                        }
                        let position = if consumed == total && !isolated {
                            (end - start) as u64
                        } else {
                            consumed * 48000 / u64::from(rate)
                        };
                        clock.position.store(position, Ordering::Release);
                        if consumed == total && clock.seek_to.load(Ordering::Acquire) == 0 {
                            clock.ended.store(true, Ordering::Release);
                            clock.playing.store(false, Ordering::Release);
                        }
                    },
                    move |err| {
                        if !matches!(
                            err.kind(),
                            cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied
                        ) {
                            error.failed.store(true, Ordering::Release);
                        }
                    },
                    None,
                )
                .ok()
        }
    } else {
        None
    };
    // Only the decoder thread waits for device acknowledgement. Coalesce rapid
    // seeks at the next block boundary, keeping the decoded history and masks.
    let seek = |request: u64| -> Result<u64, String> {
        let at = (samples(start + (request - 1) as i64) - samples(start)).min(total - 1);
        state.buffering.store(true, Ordering::Release);
        state.flush.store(at + 1, Ordering::Release);
        let since = Instant::now();
        while state.flush.load(Ordering::Acquire) != 0 {
            if state.context.cancelled.load(Ordering::Acquire) {
                return Err("Preview closed.".into());
            }
            if state.failed.load(Ordering::Acquire) || since.elapsed() > Duration::from_secs(3) {
                return Err("Audio output did not respond. Reopen Acoustic Signal Tracing.".into());
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let _ = state.seek_to.compare_exchange(request, 0, Ordering::AcqRel, Ordering::Acquire);
        Ok(at)
    };
    if let Some(sound) = cue {
        let mut queue_event = |at: usize| -> Result<(), String> {
            for pair in &sound[at..] {
                let mut frame = [0.; 16];
                frame[..2].copy_from_slice(pair);
                write.push((frame, AcousticFrame::default(), [100;16], 0))
                    .map_err(|_| "Event exceeds audio buffer.")?;
            }
            Ok(())
        };
        queue_event(0)?;
        let stream = stream.ok_or("No supported audio output.")?;
        state.ready.store(true, Ordering::Release);
        stream.play().map_err(|_| "Cannot audition this event.")?;
        while !state.context.cancelled.load(Ordering::Acquire) {
            if state.failed.load(Ordering::Acquire) {
                return Err("Output disconnected.".into());
            }
            let request = state.seek_to.load(Ordering::Acquire);
            if request != 0 {
                let at = seek(request)?;
                queue_event(at as usize)?;
                state.buffering.store(false, Ordering::Release);
            }
            std::thread::sleep(Duration::from_millis(12));
        }
        return Ok(());
    }
    let (mut command, _) = export::render_splices(
        &state.context,
        &session,
        None,
        threads,
        None,
        Some((false, start, end, rate, 0, None)),
        &mut inputs,
    )?;
    if state.context.cancelled.load(Ordering::Acquire) {
        return Ok(());
    }
    let mut child = command
        .spawn()
        .map_err(|_| "Cannot start the local speech separator.")?;
    let mut pipe = child.stdout.take().ok_or("No audio pipe.")?;
    let mut playback: Option<std::process::Child> = None;
    let result = (|| -> Result<(), String> {
        let hop = rate as usize / 100;
        let fft_len = (2 * hop).next_power_of_two();
        let fft = realfft::RealFftPlanner::<f32>::new().plan_fft_forward(fft_len);
        let mut input = fft.make_input_vec();
        let mut spectrum = fft.make_output_vec();
        let mut scratch = fft.make_scratch_vec();
        let mut windows = vec![vec![0f32; fft_len]; 11];
        let window: Vec<_> = (0..fft_len)
            .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / fft_len as f32).cos())
            .collect();
        // Fixed 16 kHz identity branch, 25 ms Povey windows, 10 ms
        // hop, 80 log-Mel bins with per-window mean normalization.
        // Match on RNNoise speech only. Never feed the residual to the model.
        let mut planner = realfft::RealFftPlanner::<f32>::new();
        let voice_fft = planner.plan_fft_forward(512);
        let mut wave = voice_fft.make_input_vec();
        let mut bins = voice_fft.make_output_vec();
        let mut work = voice_fft.make_scratch_vec();
        let taper: Vec<_> = (0..400)
            .map(|i| (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / 399.).cos()).powf(0.85))
            .collect();
        let mel = |hz: f32| (1. + hz / 700.).ln();
        let filters: Vec<_> = (1..256)
            .filter_map(|k| {
                let pos = 81. * (mel(k as f32 * 31.25) - mel(20.)) / (mel(8000.) - mel(20.));
                (pos > 0.).then_some((k, pos as usize, pos.fract()))
            })
            .collect();
        let mut features = Vec::with_capacity(98 * 80);
        let mut anchors = profiles
            .lock()
            .map_err(|_| "Voice profiles unavailable.")?
            .clone();
        // Resolve prior source-clock gains once per retained occurrence.
        // The callback can switch between saved and dry without a seek.
        let mut saved_mix = Vec::new();
        for p in &chosen {
            let span = p.source_len.unwrap_or(p.len);
            let sample = |t: i64| {
                let offset = (i128::from((t - p.offset).clamp(0, span)) * i128::from(p.len)
                    / i128::from(span)) as i64;
                samples(start + p.start + offset) - samples(start)
            };
            let first = session
                .acoustic
                .partition_point(|e| (e.clip, e.end) <= (p.id, p.offset));
            for e in session.acoustic[first..]
                .iter()
                .take_while(|e| e.clip == p.id && e.start < p.offset + span)
            {
                let gains = e.bands.unwrap_or_else(|| {
                    std::array::from_fn(|k| {
                        if (2..8).contains(&k) {
                            e.gains[k / 2]
                        } else if k % 2 == 1 {
                            e.right_speech.unwrap_or(e.gains[0])
                        } else {
                            e.gains[0]
                        }
                    })
                });
                saved_mix.push((
                    sample(e.start),
                    sample(e.end),
                    gains,
                    e.removed_events.unwrap_or(0),
                ));
            }
        }
        let mut gain_index = 0;

        let mut route = [0usize; 2];
        let mut similarity = [None; 2];
        let mut speech_channels = [vec![0f32; 8000], vec![0f32; 8000]];
        let batch = rate as usize / if tracking { 4 } else { 2 };
        let mut bytes = vec![0; batch * 64];
        let mut samples = vec![[0f32; 16]; batch];
        let mut pos = 0;
        let mut loaded = 0;
        // Windowed sinc low-pass before decimation. A small phase table
        // handles fractional device rates without a per-sample trig loop.
        let cutoff = 0.94 * (16000. / rate as f32).min(1.);
        let phases: Vec<[f32; 48]> = (0..64)
            .map(|phase| {
                let mut taps = std::array::from_fn(|i| {
                    let x = i as f32 - 23. - phase as f32 / 64.;
                    let a = std::f32::consts::PI * x;
                    let sinc = if a.abs() < 1e-6 {
                        cutoff
                    } else {
                        (a * cutoff).sin() / a
                    };
                    sinc * (0.5 + 0.5 * (a / 24.).cos())
                });
                let norm = taps.iter().sum::<f32>();
                for x in &mut taps {
                    *x /= norm;
                }
                taps
            })
            .collect();
        // CC-118 / NEA-05,07. Chart progress is independent of device
        // consumption. Keep a bounded overview of the entire selection.
        let columns =
            (memory / 256 / std::mem::size_of::<(i64, [Ridge; 11])>() as u64).clamp(4096, 16384);
        let bin_ticks = ((end - start) as u64).div_ceil(columns).max(1) as i64;
        let mut event_bytes = 0usize;
        let event_budget = (memory / 32).clamp(8 << 20, 128 << 20) as usize;
        // Cache short scopes including preroll for random access. Long scopes use a second sequential
        // reader with the same filter graph. Only the analysis worker
        // computes speaker identities, event masks and chart summaries.
        let mut replay_position = 0u64;
        let mut cache = Vec::<[f32; 16]>::new();
        let buffered = stream.is_some() && total <= (memory / 16).clamp(8 << 20, 128 << 20) / 64
            && cache.try_reserve_exact(total as usize).is_ok();
        let mut sent = size as u64;
        let mut replay_bytes = vec![0u8; hop * 64];
        let mut region = 0;
        let mut mask_index = 0;
        // CC-118 / NEA-09. Complete local enrollment before publishing
        // speaker controls. Replaying the same selection reuses the turn map.
        if let Some((model, options)) = net.as_ref() {
            let intervals = total.div_ceil(batch as u64) as usize;
            // Keep compact fingerprints, never a full recording. Reserve for
            // both channels, the turn map and a bounded set of candidate means.
            if intervals.saturating_mul(3072) > (memory / 8).min(128 << 20) as usize {
                return Err(
                    "Voice analysis exceeds the current memory budget. Highlight a shorter range."
                        .into(),
                );
            }
            let mut observations: Vec<[Option<Arc<Vec<f32>>>; 2]> = Vec::with_capacity(intervals);
            // Reuse the enrollment FFT. Undo the power response of the
            // identity model's pre-emphasis before comparing to raw speech.
            let correction: [f32; 256] = std::array::from_fn(|k| {
                (1. + 0.97f32.powi(2) - 1.94 * (std::f32::consts::TAU * k as f32 / 512.).cos())
                    .recip()
            });
            let mut envelopes = Vec::with_capacity(intervals);
            let mut read_at = 0u64;
            // Prime with 125 ms so each following window is centered on a
            // quarter-second interval. The last partial interval is zero padded.
            for step in 0..=intervals {
                if state.context.cancelled.load(Ordering::Acquire) {
                    return Ok(());
                }
                let first = step == 0;
                let loaded =
                    (if first { batch / 2 } else { batch }).min((total - read_at) as usize);
                pipe.read_exact(&mut bytes[..loaded * 64])
                    .map_err(|_| "Incomplete audio. Check the source and FFmpeg arnndn support.")?;
                for (data, frame) in bytes.chunks_exact(64).zip(&mut samples).take(loaded) {
                    for (channel, x) in data.chunks_exact(4).zip(frame) {
                        *x = f32::from_le_bytes(channel.try_into().unwrap());
                        if !x.is_finite() {
                            return Err("Invalid audio sample.".into());
                        }
                    }
                }

                let n = ((loaded * 16000) / rate as usize).min(4000);
                let dest = if first { 6000 } else { 4000 };
                let mut shape = [[0f32; 64]; 2];
                let mut voices: [Option<Arc<Vec<f32>>>; 2] = [None, None];
                for ch in 0..2 {
                    let mono = &mut speech_channels[ch];
                    mono.copy_within(4000.., 0);
                    mono[4000..].fill(0.);
                    for (j, out) in mono[dest..dest + n].iter_mut().enumerate() {
                        let t = j * rate as usize;
                        let idx = t / 16000;
                        let phase = (t % 16000) * 64 / 16000;
                        for (k, &weight) in phases[phase].iter().enumerate() {
                            let x = &samples[(idx + k).saturating_sub(23).min(loaded - 1)];
                            *out += weight * x[ch] * 32768.;
                        }
                    }
                }
                read_at += loaded as u64;
                if first {
                    continue;
                }
                let (mut left, mut right, mut dot) = (0., 0., 0.);
                for (&l, &r) in speech_channels[0].iter().zip(&speech_channels[1]) {
                    left += l * l;
                    right += r * r;
                    dot += l * r;
                }
                let shared = dot >= 0.95 * (left * right).sqrt()
                    && left.min(right) >= 0.25 * left.max(right);
                for ch in 0..2 {
                    if ch == 1 && shared {
                        voices[1] = voices[0].clone();
                        shape[1] = shape[0];
                        continue;
                    }
                    let mono = &speech_channels[ch];
                    // Center a 500 ms embedding on a disjoint quarter-second.
                    // Real activity must be present in that quarter, not just a neighbor.

                    let speech = &mono[..(4000 + n).max(6000)];
                    features.clear();
                    let mut sums = [0f32; 80];
                    let mut voiced = 0;
                    let mut current_voiced = 0;
                    for frame in speech.windows(400).step_by(160) {
                        let mean = frame.iter().sum::<f32>() / 400.;
                        let mut prev = frame[0] - mean;
                        wave.fill(0.);
                        let mut energy = 0.;
                        let mut peak = 0f32;
                        for j in 0..400 {
                            let x = frame[j] - mean;
                            energy += x * x;
                            peak = peak.max(x.abs());
                            wave[j] = (x - 0.97 * prev) * taper[j];
                            prev = x;
                        }
                        voice_fft
                            .process_with_scratch(&mut wave, &mut bins, &mut work)
                            .map_err(|_| "Could not measure speech features.")?;
                        let mut bands = [0f32; 82];
                        for &(k, b, w) in &filters {
                            let power = bins[k].norm_sqr();
                            bands[b] += power * (1. - w);
                            bands[b + 1] += power * w;
                        }
                        let max = bands.iter().copied().fold(0., f32::max);
                        if energy > 400. * 1600.
                            && peak * peak * 400. < energy * 32.
                            && bands.iter().filter(|&&e| e > max * 0.01).count() >= 6
                        {
                            voiced += 1;
                            if (12..37).contains(&(features.len() / 80)) {
                                current_voiced += 1;
                                // One vote per voiced window, irrespective of level.
                                let mut energy = [0f32; 64];
                                for k in 2..256 {
                                    energy[k / 4] += bins[k].norm_sqr() * correction[k];
                                }
                                let total = energy.iter().sum::<f32>().max(1e-12);
                                for (value, power) in shape[ch].iter_mut().zip(energy) {
                                    *value += power / total;
                                }
                            }
                        }
                        for b in 0..80 {
                            let x = bands[b + 1].max(f32::EPSILON).ln();
                            features.push(x);
                            sums[b] += x;
                        }
                    }

                    let rows = features.len() / 80;
                    if current_voiced < 5 || voiced * 4 < rows {
                        continue;
                    }
                    for (i, f) in features.iter_mut().enumerate() {
                        *f -= sums[i % 80] / rows as f32;
                    }
                    let input = rten_tensor::NdTensor::from_data([1, rows, 80], features.clone());
                    let tensor:rten_tensor::Tensor<f32>=model.run_one(input.into(),Some(options.clone()))
                            .map_err(|_|"Voice model failed. Turn off speaker tracking to use pooled speech.")?
                            .try_into().map_err(|_|"Incompatible speaker model output.")?;
                    let mut voice = tensor.into_data();
                    let norm = voice.iter().map(|x| x * x).sum::<f32>().sqrt();
                    if voice.len() != 256 || !norm.is_finite() || norm < 1e-7 {
                        return Err("Invalid voice estimate. Turn off speaker tracking.".into());
                    }
                    for x in &mut voice {
                        *x /= norm;
                    }

                    for value in &mut shape[ch] {
                        *value /= current_voiced as f32;
                    }
                    voices[ch] = Some(Arc::new(voice));
                }
                envelopes.push(shape);
                observations.push(voices);
                state
                    .profile_progress
                    .store(step * 100 / intervals, Ordering::Release);
            }
            let cosine = |a: &[f32], b: &[f32]| {
                a.iter()
                    .zip(b)
                    .map(|(x, y)| x * y)
                    .sum::<f32>()
                    .clamp(-1., 1.)
            };
            let normalize = |v: &mut [f32]| {
                let scale = v
                    .iter()
                    .map(|x| x * x)
                    .sum::<f32>()
                    .sqrt()
                    .max(1e-7)
                    .recip();
                for x in v {
                    *x *= scale;
                }
            };
            // Bounded online clustering followed by a recording-wide reassignment.
            // An overlapping window or a copy on a second channel must never
            // count as another appearance. Never renumber a selection's anchors
            // when projecting it onto the full clip for a removal preview.
            let mut bank: Vec<(Vec<f32>, usize, usize, usize, usize)> = Vec::new();
            for (t, pair) in observations.iter().enumerate() {
                if state.context.cancelled.load(Ordering::Acquire) {
                    return Ok(());
                }
                for v in pair.iter().flatten() {
                    if anchors.iter().any(|c| cosine(v, c) >= 0.40) {
                        continue;
                    }
                    let best = bank
                        .iter()
                        .enumerate()
                        .map(|(i, c)| (i, cosine(v, &c.0)))
                        .max_by(|a, b| a.1.total_cmp(&b.1));
                    if let Some((idx, _)) = best.filter(|&(_, score)| score >= 0.38) {
                        let (center, n, _, last, appearances) = &mut bank[idx];
                        if *last == t {
                            continue;
                        }
                        if t > *last + 1 {
                            *appearances += 1;
                        }
                        *last = t;
                        let weight = (*n).min(24) as f32;
                        for (x, y) in center.iter_mut().zip(v.iter()) {
                            *x = *x * weight + y;
                        }
                        normalize(center);
                        *n += 1;
                    } else if bank.len() < 48 {
                        bank.push(((**v).clone(), 1, t, t, 1));
                    } else if let Some(idx) = bank.iter().position(|c| c.1 == 1 && c.3 + 8 < t) {
                        bank[idx] = ((**v).clone(), 1, t, t, 1);
                    }
                }
            }
            // Favor persistent speech. Promote a short deviation when it
            // recurs after a gap, even if it never spans two adjacent windows.
            bank.sort_by_key(|c| std::cmp::Reverse((c.1, c.4)));
            for (candidate, n, first, last, appearances) in bank {
                if anchors.len() == 4 {
                    break;
                }
                if last - first < 2 || (appearances < 2 && n < 4) {
                    continue;
                }
                if anchors.iter().any(|c| cosine(&candidate, c) >= 0.38) {
                    continue;
                }
                anchors.push(candidate);
            }
            let mut stats = [(0u32, 0i64, 0f32); 4];
            let mut last = [None; 4];
            let mut sums = [[0f32; 64]; 4];
            let mut support = [0f32; 4];
            for (t, pair) in observations.iter().enumerate() {
                if state.context.cancelled.load(Ordering::Acquire) {
                    return Ok(());
                }
                let lo = (t as u64 * batch as u64 * 48000 / u64::from(rate)) as i64;
                let hi = if t + 1 == intervals {
                    end - start
                } else {
                    ((t + 1) as u64 * batch as u64 * 48000 / u64::from(rate)) as i64
                };
                let mut ids = [0usize; 2];
                let mut scores = [None; 2];
                for (ch, v) in pair.iter().enumerate() {
                    let Some(v) = v else {
                        continue;
                    };
                    let (mut best, mut runner) = ((0, -1f32), -1f32);
                    for (i, anchor) in anchors.iter().enumerate() {
                        let score = cosine(anchor, v);
                        if score > best.1 {
                            runner = best.1;
                            best = (i, score);
                        } else {
                            runner = runner.max(score);
                        }
                    }
                    if best.1 < 0.45 || best.1 - runner < 0.075 {
                        continue;
                    }
                    ids[ch] = best.0 + 4;
                    scores[ch] = Some(best.1);
                    // Favor clean matches. Exclude ambiguous turns and
                    // duplicate channels from the recording-wide estimate.
                    if ch == 0 || ids[0] != ids[1] {
                        let weight = (best.1 - 0.4).powi(2) * (best.1 - runner).min(1.);
                        support[best.0] += weight;
                        for (sum, value) in sums[best.0].iter_mut().zip(envelopes[t][ch]) {
                            *sum += weight * value;
                        }
                    }
                }
                if ids == [0; 2] {
                    continue;
                }
                for (id, stat) in stats.iter_mut().enumerate() {
                    if !ids.contains(&(id + 4)) {
                        continue;
                    }
                    if last[id] != Some(lo) {
                        stat.0 += 1;
                    }
                    stat.1 += hi - lo;
                    last[id] = Some(hi);
                }
                spans.push((lo, hi, ids, scores));
            }
            if let Some((main, _)) = stats
                .iter()
                .enumerate()
                .filter(|(_, s)| s.1 > 0)
                .max_by_key(|(id, s)| (s.1, s.0, std::cmp::Reverse(*id)))
            {
                for (id, anchor) in anchors.iter().enumerate() {
                    stats[id].2 = cosine(&anchors[main], anchor);
                }
                state.dominant.store(main + 4, Ordering::Release);
                if support[main] > 0. {
                    let envelope = sums[main].map(|x| x / support[main]);
                    let _ = state.envelope.set((main + 4, envelope));
                }
            }
            *profiles.lock().map_err(|_| "Voice profiles unavailable.")? = anchors.clone();
            let _ = state.voice_stats.set(stats);
            let _ = state.turns.set(spans.into());
            cached = state.turns.get().cloned();
            state.voices.store(anchors.len(), Ordering::Release);
            if state.context.cancelled.load(Ordering::Acquire) {
                return Ok(());
            }
            // Replay the identical graph so the first sample uses the same
            // finalized routing as the last one, including cached playback.
            let _ = child.kill();
            let _ = child.wait();
            child = command
                .spawn()
                .map_err(|_| "Cannot replay voice analysis.")?;
            pipe = child.stdout.take().ok_or("No audio pipe.")?;
        }
        drop(net);
        let mut wrote = 0u64;
        let mut primed = false;
        let mut smooth = [0f32; 11];
        let mut prior_route = [0usize; 2];
        let mut masks: Vec<(i64, i64, AcousticFrame)> = Vec::new();
        let project = include!("acoustic_mask.rs");
        let mut energy_history = [0f32; 16];
        let mut previous_spectrum = vec![0f32; spectrum.len()];
        let mut fingerprints = std::collections::VecDeque::<([f32; 8], i64)>::new();
        let mut active_event = AcousticFrame::default();
        let mut refractory = 0usize;
        let mut voice_memory = 0f32;
        let mut age = 0usize;
        let mut last_peak = 0f32;
        let mut event_band = (0f32, 0f32);

        let mut centers: [[std::collections::VecDeque<[f32; 8]>; 5]; 4] =
            std::array::from_fn(|_| std::array::from_fn(|_| Default::default()));
        let mut overlap = AcousticFrame::default();
        let mut spectral_patch = [[0f32; 8]; 5];
        let mut frame_count = 0usize;
        // Prepare the frequency map once per device rate. Use the existing
        // runtime-dispatched real FFT plan and its reusable scratch storage.
        let lead_profile = state.envelope.get().map(|(lead, envelope)| {
            let expected: [f32; 64] = std::array::from_fn(|i| {
                // Allow movement across neighboring cells before attenuation.
                let mean = 0.6 * envelope[i]
                    + 0.2 * (envelope[i.saturating_sub(1)] + envelope[(i + 1).min(63)]);
                1.25 * mean + 0.0001
            });
            let width = rate as f32 / fft_len as f32;
            let map: Vec<_> = (1..spectrum.len())
                .filter_map(|k| {
                    let hz = k as f32 * width;
                    (60.0..8000.).contains(&hz).then(|| {
                        let band = [320., 800., 1800., 3600.].partition_point(|&x| x <= hz);
                        (k, hz, (hz / 125.) as usize, band)
                    })
                })
                .collect();
            (*lead, expected, map)
        });
        let mut spectral_history = [vec![0f32; fft_len], vec![0f32; fft_len]];
        let mut noise_share = [0f32; 10];
        let mut noise_owner = [0usize; 2];
        let pool = if threads > 2 && tracking {
            rayon::ThreadPoolBuilder::new()
                .num_threads((threads - 2).clamp(1, 4))
                .build()
                .ok()
        } else {
            None
        };

        while !state.context.cancelled.load(Ordering::Acquire) {
            if state.failed.load(Ordering::Acquire) {
                return Err("Output disconnected. Reopen Acoustic Signal Tracing.".into());
            }
            if !primed && wrote >= size as u64 {
                state.ready.store(true, Ordering::Release);
                if let Some(stream) = &stream {
                    stream.play().map_err(|_| "Could not start audio output.")?;
                }
                primed = true;
            }
            let finishing = state.finish_mix.load(Ordering::Acquire);
            let request = state.seek_to.load(Ordering::Acquire);
            if primed && !finishing && stream.is_some() && request != 0 {
                sent = seek(request)?;
                region = saved_mix.partition_point(|v| v.1 <= sent);
                let tick = start + (sent * 48000 / u64::from(rate)) as i64;
                mask_index = state.masks.get().unwrap_or(&masks).partition_point(|v| v.1 <= tick);
                if sent < replay_position && let Some(mut old) = playback.take() {
                    let _ = old.kill();
                    let _ = old.wait();
                    replay_position = 0;
                }
                continue;
            }
            // Give playback first access to each available device block.
            // Never wait for the listener to drain the queue before drawing.
            if !finishing
                && stream.is_some()
                && sent < wrote
                && write.slots() >= hop.min((wrote - sent) as usize)
            {
                let n = hop.min((wrote - sent) as usize);
                if !buffered {
                    if playback.is_none() {
                        playback = Some(
                            command
                                .spawn()
                                .map_err(|_| "Cannot stream audio preview.")?,
                        );
                    }
                    let input = playback.as_mut().and_then(|p| p.stdout.as_mut())
                        .ok_or("No preview pipe.")?;
                    // Preserve filter history. Reuse the open reader for forward
                    // seeks, including offsets that don't fall on a hop boundary.
                    while replay_position < sent {
                        if state.context.cancelled.load(Ordering::Acquire) {
                            return Ok(());
                        }
                        if state.seek_to.load(Ordering::Acquire) != 0 || state.finish_mix.load(Ordering::Acquire) {
                            break;
                        }
                        let skip = (sent - replay_position).min(hop as u64);
                        input.read_exact(&mut replay_bytes[..skip as usize * 64])
                            .map_err(|_| "Incomplete preview preroll.")?;
                        replay_position += skip;
                    }
                    if replay_position < sent { continue; }
                    input.read_exact(&mut replay_bytes[..n * 64])
                        .map_err(|_| "Incomplete audio preview.")?;
                    replay_position += n as u64;
                }
                let map = state.masks.get().unwrap_or(&masks);
                for j in 0..n {
                    let at = sent + j as u64;
                    let frame = if buffered {
                        cache[at as usize]
                    } else {
                        let bytes = &replay_bytes[j * 64..][..64];
                        let mut frame: [f32; 16] = std::array::from_fn(|k| {
                            f32::from_le_bytes(bytes[k * 4..][..4].try_into().unwrap())
                        });
                        if frame.iter().any(|v| !v.is_finite()) {
                            return Err("Invalid preview sample.".into());
                        }
                        for side in 0..2 {
                            frame[side] -= frame[14 + side];
                            for k in [14, 12, 10] {
                                frame[k + side] -= frame[k + side - 2];
                            }
                        }
                        frame
                    };
                    let tick = start + (at * 48000 / u64::from(rate)) as i64;
                    while map.get(mask_index).is_some_and(|v| v.1 <= tick) {
                        mask_index += 1;
                    }
                    let evidence = map
                        .get(mask_index)
                        .filter(|v| v.0 <= tick)
                        .map_or_else(AcousticFrame::default, |v| v.2);
                    while saved_mix.get(region).is_some_and(|v| v.1 <= at) {
                        region += 1;
                    }
                    let (base, retired) = saved_mix
                        .get(region)
                        .filter(|v| v.0 <= at)
                        .map_or(([100; 16], 0), |v| (v.2, v.3));
                    write
                        .push((frame, evidence, base, retired))
                        .map_err(|_| "Audio queue full.")?;
                }
                sent += n as u64;
                if sent == total || size - write.slots() >= 4 * hop {
                    state.buffering.store(false, Ordering::Release);
                }
                continue;
            }
            if wrote >= total {
                if stream.is_none() {
                    return Err("No supported audio output. Chart only.".into());
                }
                if finishing {
                    return Ok(());
                }
                // Keep the scope seekable after playback ends, just like Pause.
                let idle = !state.playing.load(Ordering::Acquire);
                std::thread::sleep(Duration::from_millis(if idle { 16 } else { 4 }));
                continue;
            }
            if pos == loaded {
                loaded = batch.min((total - wrote) as usize);
                pos = 0;
                pipe.read_exact(&mut bytes[..loaded * 64])
                    .map_err(|_| "Incomplete audio. Check the source and FFmpeg arnndn support.")?;
                for (data, frame) in bytes.chunks_exact(64).zip(&mut samples).take(loaded) {
                    for (channel, x) in data.chunks_exact(4).zip(frame) {
                        *x = f32::from_le_bytes(channel.try_into().unwrap());
                        if !x.is_finite() {
                            return Err("Invalid audio sample.".into());
                        }
                    }
                }

                if let Some(turns) = &cached {
                    let at = ((wrote + loaded as u64 / 2) * 48000 / u64::from(rate)) as i64;
                    let i = turns.partition_point(|&(_, hi, ..)| hi <= at);
                    (route, similarity) = turns
                        .get(i)
                        .filter(|&&(lo, ..)| lo <= at)
                        .map_or(([0; 2], [None; 2]), |&(_, _, id, score)| (id, score));
                }
            }
            if prior_route != route {
                for i in prior_route {
                    if !route.contains(&i) {
                        windows[i].fill(0.);
                        smooth[i] = 0.;
                    }
                }
                prior_route = route;
            }
            let len = hop
                .min(loaded - pos)
                .min(if finishing { hop } else { size });
            let len = if !primed {
                len.min(size - wrote as usize)
            } else {
                len
            };
            let block = &samples[pos..pos + len];
            let lo = start + (wrote * 48000 / u64::from(rate)) as i64;
            let hi = if wrote + len as u64 == total {
                end
            } else {
                start + ((wrote + len as u64) * 48000 / u64::from(rate)) as i64
            };
            let evidence: AcousticFrame = include!("acoustic_detection.rs");
            let mut evidence = evidence;
            // A selected event carries its original boundaries even if a
            // highlight was analyzed with a different FFT origin.
            if let Some(event) = &spike {
                evidence = event
                    .blocks
                    .iter()
                    .find(|(l, h, _)| *l < hi && *h > lo)
                    .map_or(AcousticFrame::default(), |v| v.2);
            }
            if evidence != AcousticFrame::default() && spike.is_none() {
                if let Some(last) = masks.last_mut().filter(|v| v.1 == lo && v.2 == evidence) {
                    last.1 = hi;
                } else {
                    if masks.len()
                        >= ((memory as usize / 16).clamp(4 << 20, 128 << 20)
                            / std::mem::size_of::<(i64, i64, AcousticFrame)>())
                    {
                        return Err(
                            "Analysis exceeds the memory budget. Select a shorter highlight."
                                .into(),
                        );
                    }
                    masks.push((lo, hi, evidence));
                }
            }
            if wrote + len as u64 == total {
                // The playhead can stay paused indefinitely after analysis.
                // Release the completed decoder without waiting for playback.
                if child.try_wait().ok().flatten().is_none() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                let _ = state.masks.set(
                    spike
                        .as_ref()
                        .map_or_else(|| std::mem::take(&mut masks), |s| s.blocks.clone()),
                );
            }
            if finishing {
                // Apply only needs the turn map. Keep the last audible chart
                // in view and skip the visualization transforms on the tail.
                pos += len;
                wrote += len as u64;
                state.analyzed.store(
                    if wrote == total {
                        (end - start) as u64
                    } else {
                        wrote * 48000 / u64::from(rate)
                    },
                    Ordering::Release,
                );
                continue;
            }
            let mut point = [Ridge::default(); 11];
            for i in (0..8).chain(std::iter::once(10)) {
                // Compute the actual stereo contribution of each source before
                // applying audition gains. Suppressed traces remain visible.
                let (l, r) = if i == 10 {
                    if !evidence.residual.iter().any(|&x| x != 0) {
                        if smooth[i] > 0. {
                            windows[i].fill(0.);
                            smooth[i] = 0.;
                        }
                        continue;
                    }
                    state.detected.fetch_or(1 << i, Ordering::Release);
                    (0, 1)
                } else if (1..4).contains(&i) {
                    (2 * i, 2 * i + 1)
                } else {
                    if !route.contains(&i) {
                        continue;
                    }
                    if i >= 4 {
                        point[i].similarity = if i == route[0] {
                            similarity[0]
                        } else {
                            similarity[1]
                        };
                    }
                    (0, 1)
                };
                let channels = |pair: &[f32; 16]| {
                    if i == 10 {
                        // Meter the full-strength residual from the same
                        // telescoping bands as playback, before live gains.
                        let mut lr = [0f32; 2];
                        for ch in 0..2 {
                            let mut previous = 0.;
                            for j in 0..5 {
                                let tap = pair[(8 + 2 * j + ch) % 16];
                                lr[ch] += (tap - previous)
                                    * f32::from(evidence.residual[2 * j + ch])
                                    * 0.01;
                                previous = tap;
                            }
                        }
                        return (lr[0], lr[1]);
                    }
                    (
                        if l == 0 && i != route[0] { 0. } else { pair[l] },
                        if r == 1 && i != route[1] { 0. } else { pair[r] },
                    )
                };
                let buf = &mut windows[i];
                buf.copy_within(len.., 0);
                let mut energy = 0.;
                let mut mid = 0.;
                for (x, pair) in buf[fft_len - len..].iter_mut().zip(block) {
                    let (l, r) = channels(pair);
                    *x = (l + r) * 0.5;
                    mid += *x * *x;
                    energy += (l * l + r * r) * 0.5;
                }
                // Side-dominant audio can disappear in a mono sum.
                if mid < energy * 0.01 {
                    for (x, pair) in buf[fft_len - len..].iter_mut().zip(block) {
                        let (l, r) = channels(pair);
                        *x = (l - r) * 0.5;
                    }
                }
                let db = 10. * (energy / len as f32).max(1e-12).log10();
                point[i].db = db;
                if db < -68. {
                    smooth[i] = 0.;
                    continue;
                }
                for ((x, s), w) in input.iter_mut().zip(buf.iter()).zip(&window) {
                    *x = s * w;
                }
                fft.process_with_scratch(&mut input, &mut spectrum, &mut scratch)
                    .map_err(|_| "Spectrum unavailable.")?;
                let mut power = 0.;
                let mut weighted = 0.;
                for (k, bin) in spectrum.iter().enumerate().skip(1) {
                    let e = bin.norm_sqr();
                    power += e;
                    weighted += k as f32 * e;
                }
                if power <= 1e-12 {
                    continue;
                }
                let hz = rate as f32 / fft_len as f32;
                let center = weighted * hz / power;
                smooth[i] = if smooth[i] > 0. {
                    0.84 * smooth[i] + 0.16 * center
                } else {
                    center
                };
                point[i].hz = smooth[i];
                let mut sum = 0.;
                for (k, bin) in spectrum.iter().enumerate().skip(1) {
                    sum += bin.norm_sqr();
                    if sum >= power * 0.1 && point[i].low == 0. {
                        point[i].low = k as f32 * hz;
                    }
                    if sum >= power * 0.9 {
                        point[i].high = k as f32 * hz;
                        break;
                    }
                }
            }
            let slot = evidence.event as usize;
            let ctrl = state.controls.load(Ordering::Acquire).to_le_bytes();
            let mut solo = [0; 11];
            solo[slot] = 100;
            let isolated = project(&evidence, &solo, [ctrl[2], 100, 0], 45, false);
            let mut sound = if slot >= 8 {
                Vec::with_capacity(len)
            } else {
                Vec::new()
            };
            let mut audible = [false; 11];
            for (n, frame) in block.iter().enumerate() {
                let mut source = *frame;
                for side in 0..2 {
                    source[side] -= frame[14 + side];
                    for k in [14, 12, 10] {
                        source[k + side] -= frame[k + side - 2];
                    }
                }
                let now = wrote + n as u64;
                while saved_mix.get(gain_index).is_some_and(|v| v.1 <= now) {
                    gain_index += 1;
                }
                let (base, retired) = saved_mix
                    .get(gain_index)
                    .filter(|v| v.0 <= now)
                    .map_or(([100; 16], 0), |v| (v.2, v.3));
                for k in 0..16 {
                    if base[k] > 0 {
                        let id = if (2..8).contains(&k) {
                            k / 2
                        } else {
                            route[k % 2]
                        };
                        audible[id] = true;
                        if !(2..8).contains(&k)
                            && retired & 4 == 0
                            && evidence.residual[(k + 8) % 16] != 0
                        {
                            audible[10] = true;
                        }
                    }
                }
                if slot >= 8 {
                    let mut pair = [0.; 4];
                    if retired & (1 << (slot - 8)) == 0 || ctrl[5] == 0 {
                        for k in 0..16 {
                            let idx = if (2..8).contains(&k) { 0 } else { 2 };
                            let level = if ctrl[5] != 0 {
                                f32::from(base[k]) * 0.01
                            } else {
                                1.
                            };
                            pair[idx + k % 2] += source[k] * level * f32::from(isolated[k]) * 0.01;
                            audible[slot] |= base[k] != 0
                                && isolated[k] != 0
                                && retired & (1 << (slot - 8)) == 0;
                        }
                    }
                    sound.push(pair);
                }
                if !primed {
                    write
                        .push((source, evidence, base, retired))
                        .map_err(|_| "Audio queue full.")?;
                }
                if buffered {
                    cache.push(source);
                }
            }
            if slot >= 8 {
                let keep = 1. - f32::from(evidence.continuity) * f32::from(ctrl[4]) / 10000.;
                let power = sound
                    .iter()
                    .map(|p| (p[0] + keep * p[2]).powi(2) + (p[1] + keep * p[3]).powi(2))
                    .sum::<f32>()
                    / (2 * len) as f32;
                if power > 1e-10 {
                    state.detected.fetch_or(1 << slot, Ordering::Release);
                    point[slot] = Ridge {
                        saved_off: false,
                        onset: Some(evidence.onset),
                        strength: evidence.strength,
                        hz: last_peak.max(60.),
                        low: event_band.0,
                        high: event_band.1,
                        db: 10. * power.log10(),
                        similarity: None,
                    };
                }
                if let Ok(mut events) = state.spikes.lock() {
                    event_bytes += sound.len() * std::mem::size_of::<[f32; 4]>();
                    while event_bytes > event_budget
                        && events.front().is_some_and(|v| v.at != evidence.onset)
                    {
                        if let Some(old) = events.pop_front() {
                            event_bytes -= old.sound.len() * std::mem::size_of::<[f32; 4]>();
                        }
                    }
                    if events.back().is_none_or(|v| v.at != evidence.onset) {
                        events.push_back(Spike {
                            at: evidence.onset,
                            slot,
                            blocks: Vec::new(),
                            sound: Vec::new(),
                        });
                    }
                    if let Some(hit) = events.back_mut() {
                        hit.blocks.push((lo, hi, evidence));
                        hit.sound.extend(sound);
                    }
                }
            }
            for (i, p) in point.iter_mut().enumerate() {
                p.saved_off = !audible[i] && p.hz > 0.;
            }
            if let Ok(mut history) = state.history.lock() {
                if let Some((_, values)) = history
                    .back_mut()
                    .filter(|v| (v.0 - start) / bin_ticks == (lo - start) / bin_ticks)
                {
                    for (best, candidate) in values.iter_mut().zip(point) {
                        if candidate.hz > 0.
                            && (best.hz <= 0.
                                || best.saved_off && !candidate.saved_off
                                || best.saved_off == candidate.saved_off && candidate.db > best.db)
                        {
                            *best = candidate;
                        }
                    }
                } else {
                    history.push_back((lo, point));
                }
            }
            pos += len;
            wrote += len as u64;
            state.analyzed.store(
                if wrote == total {
                    (end - start) as u64
                } else {
                    wrote * 48000 / u64::from(rate)
                },
                Ordering::Release,
            );
        }
        Ok(())
    })();
    if let Some(mut replay) = playback {
        let _ = replay.kill();
        let _ = replay.wait();
    }
    drop(pipe);
    let _ = child.kill();
    let _ = child.wait();
    result
}
