//! CC-164 · manim_read_selection — Read authorized editor context
//! Assignment: planning/tickets/CC-164.md
//! Prerequisites: CC-146, CC-154

use crate::cc_154::{DENIED, Host, INVALID, Reply};
use creator_contracts::domain::{Rate, TimeSpan, Timestamp};
use serde_json::{Value, json};

/// CC-164. Only selected clip descriptors and permitted scopes are supplied.
/// The host's current predicate must cover selection and timeline changes.
pub struct Timeline<'a> {
    pub id: &'a str,
    pub revision: u64,
    pub selection_id: Option<&'a str>,
    pub range: Option<TimeSpan>,
    pub selected: &'a [SelectedClip<'a>],
    pub width: u32,
    pub height: u32,
    pub rate: Rate,
    pub color_profile_id: &'a str,
    pub scopes: &'a [MutationScope<'a>],
}
pub struct SelectedClip<'a> {
    pub id: &'a str,
    pub revision: u64,
    pub track: &'a str,
    pub span: TimeSpan,
    pub asset_id: Option<&'a str>,
}
pub struct MutationScope<'a> {
    pub id: &'a str,
    pub span: TimeSpan,
    pub tracks: &'a [&'a str],
    pub operations: &'a [&'a str],
}

/// CC-164 · manim_read_selection — Read authorized editor context
///
/// Read the current authorized timeline selection, selected clips, project settings and available asset metadata. No whole-library scan or source-media upload is implied.
///
/// Return the precise allowed selection and available asset metadata without attaching the entire recording.
///
/// # Implementation checklist
/// - [ ] `CC-164.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/2. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-164.02` Check host authorization and resource scope on each invocation. Required input fields include timeline_id.
/// - [ ] `CC-164.03` Resolve timeline and optional selection against live authorization.
/// - [ ] `CC-164.04` Return range, rate, shape and target settings.
/// - [ ] `CC-164.05` Limit asset details to the requested, permitted context.
/// - [ ] `CC-164.06` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Select 18–25 seconds, change timelines and reject the stale selection without leaking another project.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_read_selection(host: &Host<'_>, args: &Value) -> Reply {
    let timeline = host.selection.ok_or(DENIED)?;
    if args["timeline_id"] != timeline.id
        || timeline.revision != host.revision
        || args
            .get("selection_id")
            .is_some_and(|v| v.as_str() != timeline.selection_id)
    {
        return Err(DENIED);
    }
    let span = |s: TimeSpan| -> Reply {
        let seconds = |t: Timestamp| {
            (
                i128::from(t.ticks) * i128::from(t.rate.denominator.get()),
                i128::from(t.rate.numerator.get()),
            )
        };
        let (a, b) = seconds(s.start);
        let (c, d) = seconds(s.end_exclusive);
        if a < 0 || a * d >= c * b {
            return Err(INVALID);
        }
        let time = |n: i128, den: i128| -> Reply {
            let (mut x, mut y) = (n, den);
            while y != 0 {
                (x, y) = (y, x % y);
            }
            Ok(
                json!({"numerator":i64::try_from(n/x).map_err(|_|INVALID)?,"denominator":(den/x) as i64}),
            )
        };
        Ok(json!({"start":time(a,b)?,"end":time(c,d)?}))
    };
    let mut clips = Vec::new();
    for clip in timeline.selected {
        let asset = clip.asset_id.filter(|a| host.assets.contains_key(*a));
        clips.push(json!({"clip_id":clip.id,"clip_revision":clip.revision.to_string(),"track_id":clip.track,
       "interval":span(clip.span)?,"asset_id":asset}));
    }
    let mut assets = Vec::new();
    if args["include_asset_metadata"] == true {
        for (id, asset) in host.assets {
            if asset.metadata["asset_id"] != *id {
                return Err(DENIED);
            }
            assets.push(asset.metadata);
        }
    }
    let mut scopes = Vec::new();
    for grant in timeline.scopes {
        scopes.push(json!({"scope_id":grant.id,"interval":span(grant.span)?,"track_ids":grant.tracks,"operations":grant.operations}));
    }
    Ok(
        json!({"timeline_id":timeline.id,"timeline_revision":timeline.revision.to_string(),"selection_id":timeline.selection_id,
     "interval":timeline.range.map(span).transpose()?,"selected_clips":clips,"authorized_assets":assets,"allowed_mutation_scopes":scopes,
     "composition":{"width":timeline.width,"height":timeline.height,"frame_rate":timeline.rate,"color_profile_id":timeline.color_profile_id}}),
    )
}
