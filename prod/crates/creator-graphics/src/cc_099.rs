//! CC-99 · Ship editable broadcast groups and callout templates
//! Assignment: planning/tickets/CC-99.md
//! Prerequisites: CC-96, CC-97

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-99 · Ship editable broadcast groups and callout templates
///
/// The reference graphics should be usable offline with the user's own wording and media.
///
/// A single click adds an editable group that can be dragged, restyled and saved for reuse.
///
/// # Implementation checklist
/// - [x] `CC-99.01` Use Templates, Create and My graphics in the existing asset panel with a route to custom animation.
/// - [x] `CC-99.02` Provide original lower third, headline, topic ribbon, Up next card, corner mark and split comparison.
/// - [x] `CC-99.03` Expose headline accent strip, logo slot, padding, thumbnail, divider, crop, border, title and reveal properties as applicable.
/// - [x] `CC-99.04` Support editable arrows, rings, steps, connectors, labels, shapes, highlighters, underlines and metric/result cards.
/// - [x] `CC-99.05` Group native text, shapes and media under one timeline object with editable children.
/// - [x] `CC-99.06` Wrap long text and warn about unresolved overflow without silent truncation.
///
/// # Required behavior and failure handling
/// Add a headline with a long name and emoji, reposition and animate it, then switch to portrait. Verify editable children, reversible reflow and no cropped text or missing media disguised as ready.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn instantiate_graphic_group(
    ctx: &TaskContext,
    card: &GraphicCard,
) -> Result<(String, [u32; 4]), Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-99"));
    }
    let color = ["#42e8ec", "#ffae58", "#ff7184", "#ffffff", "#8df0ab"]
        .get(card.accent as usize)
        .ok_or(Failure::Invalid("Unknown accent."))?;
    let b = card.border;
    let p = u32::from(card.padding.min(96)) + u32::from(b);
    let x = if card.thumbnail.is_some() {
        360 + p
    } else {
        p + 24
    };
    let mut slot = [x, p, 1200 - x - p, 360 - 2 * p];
    let shape = match card.kind.as_str() {
        "Arrow" => "<path d='M60 180H1090M1000 80L1110 180L1000 280'/>",
        "Connector" => {
            "<path d='M40 320H600V40H1160'/><circle cx='40' cy='320' r='16'/><circle cx='1160' cy='40' r='16'/>"
        }
        "Ring" => "<ellipse cx='600' cy='180' rx='570' ry='160'/>",
        "Underline" => "<path d='M30 310Q530 280 1170 310'/>",
        "Highlighter" => {
            "<rect x='18' y='20' width='1164' height='320' opacity='.35' fill='currentColor'/>"
        }
        "Shape" => "<rect x='20' y='20' width='1160' height='320' rx='40'/>",
        "Split comparison" => {
            slot[2] = (1160 - x - p) / 2;
            "<rect x='10' y='10' width='1180' height='340' rx='18' fill='#102638'/>"
        }
        "Up next" | "Metric" | "Result" | "Corner mark" => {
            "<rect x='10' y='10' width='1180' height='340' rx='48' fill='#112139'/><path d='M60 330H1140'/>"
        }
        "Topic ribbon" => "<path d='M10 10H1190L1130 180L1190 350H10Z' fill='#1d3044'/>",
        "Intro" | "Ending" | "Chapter" | "Steps" | "Label" | "Headline" | "Lower third" => {
            "<rect x='10' y='10' width='1180' height='340' rx='10' fill='#091a2d'/><path d='M24 12V348' stroke-width='24'/>"
        }
        _ => return Err(Failure::Invalid("Unknown graphic.")),
    };
    let divider = if card.kind == "Split comparison" {
        let mid = x + slot[2] + 20;
        format!("<path d='M{mid} 16V344' stroke-width='{}'/>", card.divider)
    } else {
        String::new()
    };
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='1200' height='360'><g color='{color}' fill='none' stroke='{color}' stroke-width='{b}' stroke-linecap='round'>{shape}{divider}</g></svg>"
    );
    Ok((svg, slot))
}
