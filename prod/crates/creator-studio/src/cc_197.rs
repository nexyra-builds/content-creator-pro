//! CC-197 · Qualify professional camera profiles and RAW decoding
//! Assignment: planning/tickets/CC-197.md
//! Prerequisites: CC-43, CC-189

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-197 · Qualify professional camera profiles and RAW decoding
///
/// Catalog supported media by container, codec, profile and available controls before enabling each camera path.
///
/// Imported footage preserves timecode, orientation, sound and color and users can see what processing is supported.
///
/// # Implementation checklist
/// - [ ] `CC-197.01` Inventory decoder availability and redistribution rights per host.
/// - [ ] `CC-197.02` Read camera metadata, stream configuration, audio channels, timecode and orientation.
/// - [ ] `CC-197.03` Expose available nondestructive RAW decode settings.
/// - [ ] `CC-197.04` Generate optimized media and proxies tied to the full decode settings.
/// - [ ] `CC-197.05` Record import, edit, preview and export results per supported profile.
/// - [ ] `CC-197.06` Disclose inaccessible formats and offer lawful reviewed conversion where feasible.
///
/// # Required behavior and failure handling
/// Round-trip representative camera files through proxies and original-source export. Verify tags and audio, then present an unavailable proprietary decoder and confirm the workflow remains visibly unsupported.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn review_camera_decode_profile(
    ctx: &TaskContext,
    camera: &str,
    profile: &VideoProfile,
    evidence: &[Proof],
) -> Result<Review, Failure> {
    let cancelled = || ctx.cancelled.load(std::sync::atomic::Ordering::Acquire);
    if cancelled() {
        return Err(Failure::Cancelled("CC-197"));
    }
    if camera.trim().is_empty()
        || profile.codec.trim().is_empty()
        || profile.width == 0
        || profile.height == 0
    {
        return Err(Failure::Invalid("CC-197"));
    }
    let readers = creator_probe::verify_runtime();
    if cancelled() {
        return Err(Failure::Cancelled("CC-197"));
    }
    let readers = match readers {
        Ok(readers) => readers,
        Err(why) => return Ok(Review::Blocked(vec![why])),
    };
    let codec = profile.codec.trim().to_ascii_lowercase();
    let names: &[&str] = match codec.as_str() {
        "cr2" | "cr3" | "raf" | "rw2" | "orf" => &["raw"],
        "heic" => &["heif", "hevc"],
        "av1" | "avif" => &["libdav1d", "libaom-av1", "av1"],
        "h265" => &["hevc"],
        "h.264" => &["h264"],
        _ => &[&codec],
    };
    if !names.iter().any(|name| readers.contains(*name)) {
        return Ok(Review::Blocked(vec![format!(
            "No local decoder found for {codec}. Keep the original and import a supported copy from the camera vendor’s software."
        )]));
    }
    // Decoder presence alone cannot establish rights, controls or round trips.
    let mut pending = vec![
        format!(
            "A {codec} reader is present. Verify this camera profile, metadata, color, controls and original-source export."
        ),
        "Review redistribution rights for this host and build.".into(),
    ];
    if !evidence
        .iter()
        .any(|proof| proof.ticket == "CC-197" && !proof.reviewer.trim().is_empty())
    {
        pending.push("Reviewed camera profile evidence is missing.".into());
    }
    Ok(Review::Pending(pending))
}
