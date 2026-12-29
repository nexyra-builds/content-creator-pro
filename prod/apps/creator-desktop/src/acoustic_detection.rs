{
    // CC-118 / NEA-03,04,07..09. All analysis stays on the producer.
    // A speaker turn can contain many independent, very short events.
    let mut result = AcousticFrame {
        speaker: route.map(|v| v as u8),
        score: similarity.map(|s| (s.unwrap_or_default() * 100.) as u8),
        ..Default::default()
    };
    let mut band_power = [0f32; 16];
    let mut dry_power = 0.;
    let mut speech_power = 0.;
    let mut peaks = [0f32; 2];
    let mut halves = [0f32; 2];
    let mut hot = [0f32; 2];
    for (n, p) in block.iter().enumerate() {
        let half = usize::from(n >= len.div_ceil(2));
        for c in 0..2 {
            let dry = p[c] + p[c + 2] + p[c + 4] + p[c + 6];
            peaks[half] = peaks[half].max(dry.abs());
            halves[half] += dry * dry;
            hot[c] += dry * dry;
            dry_power += dry * dry;
            speech_power += p[c] * p[c];
            for k in (c..16).step_by(2) {
                let sample = match k / 2 {
                    0 => p[k] - p[k + 14],
                    5..=7 => p[k] - p[k - 2],
                    _ => p[k],
                };
                band_power[k] += sample * sample / len as f32;
            }
        }
    }
    let side = usize::from(hot[1] > hot[0]);
    let crest = (0..2)
        .map(|i| peaks[i] * ((len as f32) / (halves[i] + 1e-12)).sqrt())
        .fold(0f32, f32::max);
    let ratio = speech_power / (dry_power + 1e-12);
    let bin_hz = rate as f32 / fft_len as f32;
    // A short symmetric window measures positive spectral change. Analyze
    // the louder side to avoid a polarity cancellation in the mono sum.
    input.fill(0.);
    for (i, p) in block.iter().enumerate() {
        input[i] = (p[side] + p[side + 2] + p[side + 4] + p[side + 6]) * window[i * fft_len / len];
    }
    fft.process_with_scratch(&mut input, &mut spectrum, &mut scratch)
        .map_err(|_| "Cannot measure noise events.")?;
    let bins = (8000. / bin_hz) as usize;
    let count = bins.min(spectrum.len() - 1).max(1);
    let mut sum = 0.;
    let mut log_sum = 0.;
    let mut flux = 0.;
    let mut matching = 0.;
    let mut peak_bin = 1;
    let mut peak_power = 0.;
    let mut shape = [0f32; 8];
    let mut bass = 0.;
    for k in 1..=count {
        let power = spectrum[k].norm_sqr();
        if power > peak_power {
            peak_power = power;
            peak_bin = k;
        }
        if k as f32 * bin_hz < 300. {
            bass += power;
        }
        sum += power;
        log_sum += (power + 1e-12).ln();
        shape[(k - 1) * 8 / count] += power;
    }
    let flatness = (log_sum / count as f32).exp() / (sum / count as f32 + 1e-12);
    for k in 1..=count {
        let amp = (spectrum[k].norm_sqr() / (sum + 1e-12)).sqrt();
        flux += (amp - previous_spectrum[k]).max(0.).powi(2);
        matching += previous_spectrum[k] * amp;
        previous_spectrum[k] = amp;
    }
    for x in &mut shape {
        *x = (*x / (sum + 1e-12)).sqrt();
    }
    let repeat = fingerprints.iter().any(|(v, t)| {
        lo - *t > 9600 && v.iter().zip(shape).map(|(a, b)| a * b).sum::<f32>() > 0.97
    });
    // Check the next 30 ms for a sustained syllable. Do not treat the
    // end of an inference batch as silence.
    let look = &samples[pos + len..loaded.min(pos + len + 3 * hop)];
    let after = if look.is_empty() {
        dry_power / len as f32
    } else {
        look.iter()
            .map(|p| {
                (0..2)
                    .map(|c| (p[c] + p[c + 2] + p[c + 4] + p[c + 6]).powi(2))
                    .sum::<f32>()
            })
            .sum::<f32>()
            / look.len() as f32
    };
    let falls = dry_power / len as f32 > after * 2.2;
    let growth = (0..16)
        .map(|k| band_power[k] / (energy_history[k] + 1e-7))
        .fold(0f32, f32::max);
    let level = dry_power / len as f32;
    let impact = bass > 0.53 * sum && flatness < 0.22;
    let impulse = crest > 5.0 || falls && growth > 9. || growth > 24. && flux > 0.46;
    let mut periodicity = 0f32;
    if impulse && level > 1e-7 {
        let context = &samples[pos.saturating_sub(2 * hop)..loaded.min(pos + len + hop)];
        let stride = (rate as usize / 8000).max(1);
        for lag in (rate as usize / 380..=rate as usize / 80).step_by(stride) {
            let mut dot = 0.;
            let mut norm = 1e-12;
            for i in (lag..context.len()).step_by(stride) {
                let a = context[i][side];
                let b = context[i - lag][side];
                dot += a * b;
                norm += a * a + b * b;
            }
            periodicity = periodicity.max(2. * dot / norm);
        }
    }
    let speech_like =
        ratio > 0.32 && (voice_memory > 0.24 || matching > 0.62 || !falls || periodicity > 0.68);
    if refractory > 0 {
        refractory -= 1;
    }
    if refractory == 0
        && level > 1e-7
        && impulse
        && (flux > 0.10 || crest > 5.5 || impact && growth > 18.)
        && (frame_count >= 2 || falls && crest > 4.)
    {
        let strength = (flux * 40.
            + (crest - 2.).max(0.) * 7.
            + growth.sqrt().min(9.) * 3.
            + flatness.min(1.) * 22.
            + if falls { 14. } else { 0. }
            + if repeat { 12. } else { 0. }
            - if speech_like { 25. } else { 0. })
        .clamp(0., 100.) as u8;
        if strength > 0 {
            active_event = AcousticFrame {
                onset: lo,
                event: if impact { 9 } else { 8 },
                strength,
                continuity: if speech_like {
                    94
                } else if ratio > 0.45 {
                    66
                } else {
                    15
                },
                ..Default::default()
            };
            age = 0;
            refractory = 4;
            last_peak = peak_bin as f32 * bin_hz;
            let mut accumulated = 0.;
            event_band = (0., last_peak);
            for (k, b) in spectrum.iter().enumerate().take(count + 1).skip(1) {
                accumulated += b.norm_sqr();
                if accumulated >= sum * 0.10 && event_band.0 == 0. {
                    event_band.0 = k as f32 * bin_hz;
                }
                if accumulated >= sum * 0.90 {
                    event_band.1 = k as f32 * bin_hz;
                    break;
                }
            }
            if fingerprints.len() >= 32 {
                fingerprints.pop_front();
            }
            fingerprints.push_back((shape, lo));
        }
    }
    // Keep only the excess above a local baseline, separately for each
    // frequency band and microphone. Do not learn an impulse as steady noise.
    if active_event.event != 0 {
        let mut any = false;
        for k in 0..16 {
            let floor = energy_history[k] + 1e-9;
            let excess = (1. - (floor / (band_power[k] + 1e-12)).sqrt()).clamp(0., 1.);
            let amount = if excess > 0.22 {
                (100. * excess).round() as u8
            } else {
                0
            };
            active_event.mask[k] = amount;
            any |= amount > 0;
        }
        if any && age < 14 && (age < 2 || !speech_like || crest > 4.5) {
            result.onset = active_event.onset;
            result.event = active_event.event;
            result.strength = active_event.strength;
            result.mask = active_event.mask;
            result.continuity = active_event.continuity;
            age += 1;
        } else {
            active_event = AcousticFrame::default();
        }
    }
    for k in 0..16 {
        let learn = if frame_count == 0 {
            1.
        } else if result.mask[k] != 0 {
            0.015
        } else {
            0.10
        };
        energy_history[k] += learn * (band_power[k] - energy_history[k]);
    }
    voice_memory = 0.75 * voice_memory + 0.25 * ratio.min(1.);
    frame_count += 1;

    // Personalized radial-basis mask. WeSpeaker labels clean examples;
    // a bounded bank of hidden units per speaker learns local harmonic
    // shapes. Competing voices can own different bands in the same frame.
    if tracking && pos % (10 * hop) == 0 {
        overlap = AcousticFrame::default();
        let chunk = &samples[pos..loaded.min(pos + 10 * hop)];
        if chunk.len() >= hop && result.event == 0 {
            let limits = [80., 320., 800., 1800., 3600., 8000.];
            spectral_patch.fill([0.; 8]);
            let mut power = [0f32; 5];
            let shared = route[0] == route[1];
            for part in chunk.chunks_exact(hop) {
                input.fill(0.);
                for (i, p) in part.iter().enumerate() {
                    input[i] = p[side] * window[i * fft_len / hop];
                }
                fft.process_with_scratch(&mut input, &mut spectrum, &mut scratch)
                    .map_err(|_| "Cannot measure speaker bands.")?;
                for (k, b) in spectrum.iter().enumerate().take(count + 1).skip(1) {
                    let hz = k as f32 * bin_hz;
                    if !(80.0..8000.).contains(&hz) {
                        continue;
                    }
                    let j = limits.partition_point(|&f| f <= hz) - 1;
                    let i = ((hz - limits[j]) * 8. / (limits[j + 1] - limits[j])) as usize;
                    spectral_patch[j][i.min(7)] += b.norm_sqr();
                    power[j] += b.norm_sqr();
                }
            }
            let total_power = power.iter().sum::<f32>();
            for (j, row) in spectral_patch.iter_mut().enumerate() {
                for v in row.iter_mut() {
                    *v = (*v / (power[j] + 1e-12)).sqrt();
                }
                if route[side] >= 4
                    && result.score[side] >= 65
                    && power[j] > total_power * 0.008
                    && total_power > 1e-6
                {
                    let bank = &mut centers[route[side] - 4][j];
                    if bank.len() == 24 {
                        bank.pop_front();
                    }
                    bank.push_back(*row);
                }
            }
            if shared
                && route[side] >= 4
                && result.score[side] < 72
                && total_power > 1e-6
                && centers
                    .iter()
                    .filter(|v| v.iter().any(|b| b.len() >= 3))
                    .count()
                    >= 2
            {
                let mut votes = [(0u8, 0u8); 5];
                let evaluate = |(j, v): (usize, &mut (u8, u8))| {
                    if power[j] < total_power * 0.012 {
                        return;
                    }
                    let mut best = (0, 0f32);
                    let mut runner = 0f32;
                    for (id, bank) in centers.iter().enumerate() {
                        if bank[j].len() < 3 {
                            continue;
                        }
                        let activation = bank[j]
                            .iter()
                            .map(|center| {
                                let d = center
                                    .iter()
                                    .zip(spectral_patch[j])
                                    .map(|(x, y)| (x - y).powi(2))
                                    .sum::<f32>();
                                (-12. * d).exp()
                            })
                            .sum::<f32>()
                            / bank[j].len() as f32;
                        if activation > best.1 {
                            runner = best.1;
                            best = (id + 4, activation);
                        } else {
                            runner = runner.max(activation);
                        }
                    }
                    if best.1 > 0.26 && best.1 > runner * 1.6 {
                        *v = (best.0 as u8, (100. * (1. - runner / best.1)).round() as u8);
                    }
                };
                if let Some(pool) = &pool {
                    use rayon::prelude::*;
                    pool.install(|| votes.par_iter_mut().enumerate().for_each(evaluate));
                } else {
                    votes.iter_mut().enumerate().for_each(evaluate);
                }
                // Independently reject a short competing interjection when
                // several bands disagree with the half-second speaker.
                if votes.iter().any(|a| {
                    a.0 != 0
                        && usize::from(a.0) != route[side]
                        && votes.iter().filter(|b| b.0 == a.0 && b.1 >= 55).count() >= 2
                }) && !votes.iter().any(|v| usize::from(v.0) == route[side])
                {
                    overlap.speaker = [1; 2];
                } else if votes
                    .iter()
                    .any(|a| a.0 != 0 && votes.iter().any(|b| b.0 != 0 && b.0 != a.0))
                {
                    for (j, (id, weight)) in votes.into_iter().enumerate() {
                        for ch in 0..2 {
                            let i = ((4 + j) % 8) * 2 + ch;
                            overlap.other[i] = id;
                            overlap.share[i] = weight;
                        }
                    }
                }
            }
        }
    }
    if tracking && result.event == 0 {
        if overlap.speaker[0] != 0 {
            result.speaker = [0; 2];
            result.score = [0; 2];
        }
        result.other = overlap.other;
        result.share = overlap.share;
    }
    // CC-118.01 / NEA-04,09. Examine every speech bin on the 10 ms
    // clock. Preserve the named secondary voices and the transient path.
    // Keep independent history for microphones with different speakers.
    if let Some((lead, expected, map)) = &lead_profile {
        let mut shared_excess = None;
        for ch in 0..2 {
            let owner = result.speaker[ch] as usize;
            let history = &mut spectral_history[ch];
            if noise_owner[ch] != owner {
                noise_owner[ch] = owner;
                history.fill(0.);
                for i in (ch..10).step_by(2) {
                    noise_share[i] = 0.;
                }
            }
            history.copy_within(len.., 0);
            for (dst, sample) in history[fft_len - len..].iter_mut().zip(block) {
                *dst = sample[ch];
            }
            if (owner != *lead && owner != 0) || result.event != 0 || hot[ch] < len as f32 * 1e-9 {
                for i in (ch..10).step_by(2) {
                    noise_share[i] = 0.;
                }
                continue;
            }
            let confidence = similarity[ch].unwrap_or_default().clamp(0., 1.);
            // Dual-mono narration needs only one transform per hop. Compare
            // the complete rolling window before sharing any measurements.
            let reuse = ch == 1
                && shared_excess.is_some()
                && spectral_history[0] == spectral_history[1]
                && similarity[0] == similarity[1];
            let raw = if reuse {
                shared_excess.unwrap()
            } else {
                let history = &spectral_history[ch];
                // Normalized autocorrelation on a reduced grid, then use the
                // strongest periodic spacing to protect harmonics of voiced sound.
                let stride = (rate as usize / 8000).max(1);
                let mut periodic = 0f32;
                let mut pitch = 0f32;
                for lag in (rate as usize / 380..=rate as usize / 75).step_by(stride) {
                    let mut dot = 0.;
                    let mut norm = 1e-12;
                    for i in (lag..fft_len).step_by(stride) {
                        let (x, y) = (history[i], history[i - lag]);
                        dot += x * y;
                        norm += x * x + y * y;
                    }
                    let corr = 2. * dot / norm;
                    if corr > periodic + 0.015 {
                        pitch = rate as f32 / lag as f32;
                        periodic = corr;
                    }
                }
                for ((x, s), w) in input.iter_mut().zip(history.iter()).zip(&window) {
                    *x = s * w;
                }
                fft.process_with_scratch(&mut input, &mut spectrum, &mut scratch)
                    .map_err(|_| "Cannot measure residual speech noise.")?;
                let mut local = [0f32; 64];
                for &(k, _, cell, _) in map {
                    local[cell] += spectrum[k].norm_sqr();
                }
                let total = local.iter().sum::<f32>();
                if total < 1e-8 {
                    continue;
                }
                for (x, &baseline) in local.iter_mut().zip(expected) {
                    *x = (1. - (baseline * total / (*x + 1e-12)).sqrt()).max(0.);
                }
                let mut energy = [0f32; 5];
                let mut excess = [0f32; 5];
                let harmonicity = ((periodic - 0.36) / 0.5).clamp(0., 1.);
                for &(k, hz, cell, band) in map {
                    let power = spectrum[k].norm_sqr();
                    energy[band] += power;
                    let unusual = local[cell];
                    let harmonic = if pitch > 0. {
                        let distance = (hz - (hz / pitch).round().max(1.) * pitch).abs();
                        harmonicity * (1. - distance / (bin_hz.max(0.32 * pitch))).max(0.)
                    } else {
                        0.
                    };
                    // Sibilants are often unpitched. Bias toward retaining them
                    // when the speaker match and neighboring speech are strong.
                    let consonant = if hz > 1800. && speech_like {
                        0.55 * (1. - harmonicity)
                    } else {
                        0.
                    };
                    let protect = harmonic.max(consonant) * (0.55 + 0.45 * confidence);
                    excess[band] += power * unusual * (1. - protect);
                }
                let raw: [f32; 5] =
                    std::array::from_fn(|j| (excess[j] / (energy[j] + 1e-12) - 0.08).max(0.));
                shared_excess = Some(raw);
                raw
            };
            for j in 0..5 {
                let i = j * 2 + ch;
                let tap = (8 + i) % 16;
                if result.other[tap] != 0 || band_power[tap] < 1e-10 {
                    noise_share[i] = 0.;
                    continue;
                }
                let target = (raw[j] * (1.4 - 0.65 * confidence)).min(0.96);
                let follow = if target > noise_share[i] { 0.55 } else { 0.3 };
                noise_share[i] += follow * (target - noise_share[i]);
                // Small gain steps allow adjacent edits to coalesce.
                result.residual[i] = (noise_share[i] * 50.).round() as u8 * 2;
            }
        }
    }
    result
}
