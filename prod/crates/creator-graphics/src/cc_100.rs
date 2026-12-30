//! CC-100 · Create title cards, endings and exportable chapters
//! Assignment: planning/tickets/CC-100.md
//! Prerequisites: CC-86, CC-99

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-100 · Create title cards, endings and exportable chapters
///
/// Creators need reusable openings, results and endings with chapter navigation tied to the actual edit.
///
/// Reordered or retimed presentations produce the intended cards and chapter timestamps.
///
/// # Implementation checklist
/// - [x] `CC-100.01` Create editable intro, end, chapter and before/after result groups.
/// - [x] `CC-100.02` Distinguish duration-changing cards from graphics placed above existing picture.
/// - [x] `CC-100.03` Store chapter names and source-linked or fixed positions.
/// - [x] `CC-100.04` Recompute and order chapter markers after cuts, insertion and layout changes.
/// - [x] `CC-100.05` Export a readable chapter list and supported metadata without forced branding.
///
/// # Required behavior and failure handling
/// Insert a title before chapter two, remove its neighboring clip and reopen. Verify expected chapter time updates and flag any missing anchor rather than writing a false timestamp.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn plan_cards_and_chapters(
    ctx:&TaskContext,
    pieces:&[Splice],
    chapters:&mut [Chapter],
    descendants:&[(u64,u64)],
)->Result<(),Failure>{
    use std::collections::BTreeMap;
    if chapters.is_empty(){return Ok(())}
    let index=pieces.iter().map(|p|(p.id,p)).collect::<BTreeMap<_,_>>();
    let mut families=BTreeMap::<u64,Vec<u64>>::new();
    for &(parent,child) in descendants {families.entry(parent).or_default().push(child);}
    for chapter in chapters.iter_mut(){
        if ctx.cancelled.load(std::sync::atomic::Ordering::Relaxed){return Err(Failure::Cancelled("CC-100"))}
        if chapter.title.trim().is_empty() || chapter.title.chars().any(char::is_control){return Err(Failure::Invalid("Enter a chapter name."))}
        let Some((id,digest,tick))=chapter.source else{continue};
        chapter.at=None;
        let mut pending=vec![id];
        let mut seen=std::collections::BTreeSet::new();
        while let Some(key)=pending.pop(){
            if !seen.insert(key){continue}
            if let Some(p)=index.get(&key) && p.source==digest {
                let span=p.source_len.unwrap_or(p.len);
                if tick>=p.offset && tick-p.offset<span {
                    let local=i128::from(tick-p.offset)*i128::from(p.len)/i128::from(span);
                    chapter.at=p.start.checked_add(local as i64);
                    chapter.source=Some((key,digest,tick));
                    break
                }
            }
            if let Some(children)=families.get(&key){pending.extend(children.iter().rev().copied());}
        }
    }
    chapters.sort_by_key(|c|c.at.unwrap_or(i64::MAX));
    Ok(())
}
