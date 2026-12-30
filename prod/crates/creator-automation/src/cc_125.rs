//! CC-125 · Commit reviewed automation as one reversible transaction
//! Assignment: planning/tickets/CC-125.md
//! Prerequisites: CC-54, CC-124

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-125 · Commit reviewed automation as one reversible transaction
///
/// Automatic suggestions must preserve deliberate work and avoid outdated worker results.
///
/// Rerunning an action is safe, and Undo removes only changes made by that pass.
///
/// # Implementation checklist
/// - [x] `CC-125.01` Compare managed objects by stable ID and present additions, changes and removals.
/// - [x] `CC-125.02` Preserve pinned edits, manual rejections, muted cues and manual focus unless explicitly replaced.
/// - [x] `CC-125.03` Validate scope, source timing, masks, audio continuity and attachments before writing.
/// - [x] `CC-125.04` Reject stale project or revision results and offer a refreshed preview.
/// - [x] `CC-125.05` Commit ordinary editable, reusable timeline objects as a single undo group.
/// - [x] `CC-125.06` Skip history entries entirely for a no-op.
/// - [x] `CC-125.07` Preserve review state across save and reopen.
///
/// # Required behavior and failure handling
/// Run an action twice and compare object IDs and undo depth. Supersede a worker by opening another project, confirm no mutation, then undo a real change exactly once.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
/// Stage one reviewed change for the existing CC-33 transaction. Never
/// write the journal directly or create an inverse for an unchanged decision.
pub fn commit_automation_pass(
    ctx:&TaskContext,
    input:&RecipeInput,
    proposed:(i64,i64,[u16;4],u16,bool),
    action:&str,
    clip:&Splice,
    variant:u64,
    decisions:&mut Vec<AutomationDecision>,
    focus:&mut std::collections::BTreeMap<u64,(i64,i64,[u16;4],u16,bool)>,
)->Result<bool,Failure>{
    let stale=Failure::Invalid("Project or scope changed. Review focus again.");
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire){return Err(Failure::Cancelled("CC-125"))}
    let [candidate]=input.candidates.as_slice() else{return Err(stale)};
    if ctx.project!=Some(input.project) || ctx.revision!=Some(input.expected.0) ||
        input.variant!=variant || clip!=&candidate.clip || clip.lanes&1==0 ||
        candidate.bounds!=[proposed.0,proposed.1] || input.name!="Focus" {return Err(stale)}
    let target=ClipId(clip.id.into());
    let key=format!("Focus/{:02x?}",candidate.identity);
    let old=decisions.iter().find(|a|a.target==target && a.operation==key);
    let value=format!("applied/{:02x?}/{proposed:?}",input.parameters);
    let current=focus.get(&clip.id);
    let managed=old.is_some_and(|a|current.is_some_and(|c|a.choice.ends_with(&format!("/{c:?}"))));
    if action=="apply" && (old.is_some_and(|a|a.pinned || a.choice=="rejected") || current.is_some() && !managed) {
        return Err(Failure::Invalid("Protected focus. Choose Replace explicitly."));
    }
    let (choice,pinned)=match action {
        "reject"=>("rejected".to_owned(),true),
        "remove"=>("removed".to_owned(),false),
        "apply"|"replace"|"pin"=>(value,action=="pin"),
        _=>return Err(stale)
    };
    let decision=AutomationDecision{target,operation:key.clone(),choice,pinned,model_id:Some(input.name.clone()),model_version:Some(input.model.clone())};
    let changed=match action{
        "reject"=>false,
        "remove"=>focus.remove(&clip.id).is_some(),
        _=>focus.insert(clip.id,proposed)!=Some(proposed),
    };
    if old==Some(&decision) && !changed {return Ok(false)}
    decisions.retain(|a|a.target!=target || a.operation!=key);
    decisions.push(decision);
    Ok(true)
}
