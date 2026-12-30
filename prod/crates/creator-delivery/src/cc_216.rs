//! CC-216 · Qualify MOV and WebM container combinations
//! Assignment: planning/tickets/CC-216.md
//! Prerequisites: CC-131, CC-213

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-216 · Qualify MOV and WebM container combinations
///
/// Expose container-specific choices based on the capabilities in each installed build.
///
/// Every offered MOV or WebM combination yields a decodable file with its declared streams.
///
/// # Implementation checklist
/// - [ ] `CC-216.01` Define supported video, audio, pixel format and alpha combinations per container.
/// - [ ] `CC-216.02` Probe the exact bundled codecs and retain platform results.
/// - [ ] `CC-216.03` Bind requested audio layout, rate, duration and metadata to the shared evaluator.
/// - [ ] `CC-216.04` Reject incompatible container and stream combinations before queueing.
/// - [ ] `CC-216.05` Test independent players and preserve the previous successful destination.
///
/// # Required behavior and failure handling
/// Export a layered sample with sound to both formats on each OS. Request an unsupported alpha or audio combination and verify a preflight explanation without writing a broken output.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn review_mov_webm_profiles(
    ctx: &TaskContext,
    profiles: &[DeliveryProfile],
    _decodes: &[Proof],
) -> Result<Review, Failure> {
    use std::sync::atomic::Ordering;
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-216"));
    }
    if profiles.is_empty() {
        return Err(Failure::Invalid("CC-216"));
    }
    let encoders = match crate::cc_214::available_encoders(ctx) {
        Ok(encoders) => encoders,
        Err(error) => return Ok(Review::Blocked(vec![error])),
    };
    let options = crate::cc_214::EncodingOptions {
        rate_control: "Quality".into(),
        quality: 20,
        compression: "medium".into(),
        audio_bitrate: 192_000,
        channels: 2,
        audio_quality: 10,
        target_bytes: None,
        project_digest: [0; 32],
    };
    let mut blocked = Vec::new();
    for profile in profiles {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-216"));
        }
        if let Err(error) = options.validate(profile) {
            blocked.push(error);
            continue;
        }
        if let Err(reason) =
            creator_compute::cc_131::plan_cpu_only_route(ctx, profile, &[Stage::Encode])
        {
            if matches!(reason, Failure::Cancelled(_)) {
                return Err(Failure::Cancelled("CC-216"));
            }
            blocked.push("Select a supported BT.709 video profile and a matching audio rate, or turn off audio and its sample rate.".into());
            continue;
        }
        let video = options
            .video_encoder(profile)
            .map_err(|_| Failure::Invalid("CC-216"))?;
        if !encoders.contains(video) {
            blocked.push(format!(
                "The installed FFmpeg does not provide {video}. Choose an available video codec."
            ));
        }
        if let Some(audio) = &profile.audio_codec {
            let audio =
                crate::cc_214::audio_encoder(audio).map_err(|_| Failure::Invalid("CC-216"))?;
            if !encoders.contains(audio) {
                blocked.push(format!("The installed FFmpeg does not provide {audio}. Choose an available audio codec."));
            }
        }
    }
    if !blocked.is_empty() {
        return Ok(Review::Blocked(blocked));
    }
    // Encoder inventory establishes availability, not native-player acceptance.
    // Every job still runs independent decode validation before publication.
    Ok(Review::Pending(vec!["Container and encoders are compatible. Installed player qualification remains separate from per-output decoding validation.".into()]))
}
