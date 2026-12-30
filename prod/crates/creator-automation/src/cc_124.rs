//! CC-124 · Build stable recipe identities and immutable analysis inputs
//! Assignment: planning/tickets/CC-124.md
//! Prerequisites: CC-34, CC-81, CC-86

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-124 · Build stable recipe identities and immutable analysis inputs
///
/// A change to parameters or project revision must not create another copy of an existing automation.
///
/// Each user action targets a known range and can update its own managed objects safely.
///
/// # Implementation checklist
/// - [x] `CC-124.01` Resolve the selected moment, clip, playhead duration or explicitly authorized whole video.
/// - [x] `CC-124.02` Capture immutable media, source anchors, target occurrence, layout variant and revision.
/// - [x] `CC-124.03` Derive stable identity from recipe kind, target instance, anchors and variant independent of mutable revisions.
/// - [x] `CC-124.04` Store input revision, model version and parameter digest separately.
/// - [x] `CC-124.05` Return candidates with reason, evidence, affected tracks and source bounds.
/// - [x] `CC-124.06` Ask only for missing required targets in the viewer.
///
/// # Required behavior and failure handling
/// Vary strength on the same selection and verify stable identity. Duplicate a source occurrence and ensure the two instances do not overwrite each other. Reject empty scope.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn freeze_recipe_inputs(
    ctx:&TaskContext,
    clips:&[Splice],
    selection:Selection,
    variant:u64,
    recipe:&str,
    model:&str,
    parameters:&[u8],
)->Result<RecipeInput,Failure>{
    use sha2::{Digest as _,Sha256};
    let bad=Failure::Invalid("Select the video or range to review.");
    let project=ctx.project.ok_or(bad.clone())?;
    let expected=Revision(ctx.revision.ok_or(bad.clone())?);
    let ticks=|t:Timestamp| i64::try_from(i128::from(t.ticks)*48000*i128::from(t.rate.denominator.get())/i128::from(t.rate.numerator.get()))
        .map_err(|_|bad.clone());
    let mut selected=std::collections::BTreeSet::new();
    let (start,end)=match &selection{
        Selection::Moment(t)=>{let at=ticks(*t)?;(at,at.saturating_add(1))}
        Selection::Range(r)=>(ticks(r.start)?,ticks(r.end_exclusive)?),
        Selection::Clips(ids)=>{
            if ids.is_empty(){return Err(bad)}
            selected.extend(ids.iter().map(|id|id.0));
            (0,i64::MAX)
        }
        Selection::WholeVideo=>(0,i64::MAX),
    };
    if start<0 || start>=end || recipe.is_empty() || model.is_empty(){return Err(bad)}
    let mut candidates=Vec::new();
    let mut evidence=Sha256::new();
    for p in clips{
        if ctx.cancelled.load(std::sync::atomic::Ordering::Relaxed){return Err(Failure::Cancelled("CC-124"))}
        if matches!(selection,Selection::Clips(_)) && !selected.remove(&u128::from(p.id)){continue}
        let lo=start.max(p.start);
        let hi=end.min(p.start.checked_add(p.len).ok_or(bad.clone())?);
        if lo>=hi{continue}
        let span=p.source_len.unwrap_or(p.len);
        if span<=0 || p.start<0 || p.offset<0{return Err(bad)}
        let source=|t|p.offset.checked_add((i128::from(t-p.start)*i128::from(span)/i128::from(p.len)) as i64).ok_or(bad.clone());
        let bounds=[source(lo)?,source(hi)?.max(source(lo)?.saturating_add(1))];
        let mut key=Sha256::new();
        key.update(recipe.as_bytes());
        key.update(project.to_le_bytes());
        key.update(p.id.to_le_bytes());
        key.update(p.source);
        for n in bounds {key.update(n.to_le_bytes());}
        key.update(variant.to_le_bytes());
        let identity=key.finalize().into();
        evidence.update(identity);
        evidence.update(p.start.to_le_bytes());
        evidence.update(p.len.to_le_bytes());
        candidates.push(RecipeCandidate{identity,clip:*p,bounds,
            reason:format!("{recipe} · clip #{} · track {} · source {:.3}–{:.3} s",p.id,p.track.unwrap_or_default(),bounds[0] as f64/48000.,bounds[1] as f64/48000.)});
    }
    if candidates.is_empty() || !selected.is_empty(){return Err(bad)}
    Ok(RecipeInput{project,expected,variant,model:model.into(),name:recipe.into(),parameters:Sha256::digest(parameters).into(),
        analysis:evidence.finalize().into(),scope:selection,candidates})
}
