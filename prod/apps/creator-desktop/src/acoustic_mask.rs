// CC-118. Shared projection for the device, individual event audition,
// and the source-relative edits consumed by the renderer. Keep this pure.
// Bands 0,4,5,6,7 partition speech. Bands 1..3 partition the residual.
// The transfer to the event is complementary, so unity always nulls.
|frame: &crate::AcousticFrame, levels: &[u8; 11], tuning: [u8; 3], cutoff: u8, removal:bool| -> [u8; 16] {
    let [isolation, sensitivity, protection] = tuning;
    let threshold = cutoff.max(45 + isolation.saturating_sub(50) * 3 / 5);
    let detected = sensitivity != 0 && frame.event != 0
        && u16::from(frame.strength) + u16::from(sensitivity) >= 100;
    std::array::from_fn(|i| {
        let side = i % 2;
        let speech = !(2..8).contains(&i);
        let mut gain = f32::from(levels[i / 2]);
        if speech {
            let slot = if frame.score[side] >= threshold { frame.speaker[side] as usize } else { 0 };
            gain = f32::from(levels[slot]);
            let alt = frame.other[i] as usize;
            if alt != 0 && isolation > 0 && slot!=0 {
                let blend = f32::from(frame.share[i]) * f32::from(isolation) / 10000.;
                gain += (f32::from(levels[alt]) - gain) * blend;
            }
        }
        // Complementary split of the speech estimate. The all-on mix
        // stays at unity. A deleted voice cannot return via Residual noise.
        if speech && (gain > 0. || !removal) {
            let band = if i < 2 { i + 8 } else { i - 8 };
            let share = f32::from(frame.residual[band]) * f32::from(isolation) / 10000.;
            gain += (f32::from(levels[10]) - gain) * share;
        }
        // A removed parent must never leak through a retained event.
        // A deliberate solo of just the events still has access to them.
        if detected && (gain>0. || !removal && levels[..8].iter().all(|&g|g==0)) {
            let protected = if speech { f32::from(frame.continuity) * f32::from(protection) / 10000. } else { 0. };
            let fraction = f32::from(frame.mask[i]) * 0.01 * (1. - protected);
            gain += (f32::from(levels[frame.event as usize]) - gain) * fraction;
        }
        gain.round().clamp(0., 200.) as u8
    })
}

