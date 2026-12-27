//! CCP2-137: Run optional adjacent nonblocking questions with explicit clocks.
//! Pending runtime entrypoint; see the complete tutorial before implementation.

use creator_contracts::*;

#[derive(Clone, Debug)]
pub struct AdvanceOptionalQuestionInput {
    /// Enabled flag, question/choice IDs and text versions, adjacent placement, trigger clock/threshold and suppression rules.
    pub question_configuration: Snapshot,
    /// Permitted session/embed, original assignment and question-versus-none treatment.
    pub session_experiment_context: Snapshot,
    /// Named clock, current value or unknown, continuity/visibility and any exact provider-use permission reference.
    pub clock_observation: Snapshot,
    /// Dormant/waiting/shown/answered/skipped/dismissed/suppressed state, prior transitions and display generation.
    pub prior_question_state: Snapshot,
    /// Known same-session CTA/verified outcome state used by the configured suppression policy.
    pub business_action_context: Snapshot,
    /// Actual configured answer choice, skip or dismissal activation; no free-text identity capture.
    pub user_action: Option<Snapshot>,
}

#[derive(Clone, Debug)]
pub struct AdvanceOptionalQuestionOutput {
    /// Versioned terminal/waiting/display state and reason.
    pub next_question_state: Snapshot,
    /// Accessible own-DOM presentation/removal/update instruction outside the provider iframe.
    pub adjacent_ui_instruction: Option<Snapshot>,
    /// Eligibility, suppression, shown, answer, skip and dismissal events with original assignment.
    pub question_events: Vec<Snapshot>,
    /// Waiting, Satisfied, UnknownClock, Suppressed or Disabled without silently substituting clocks.
    pub trigger_status: String,
    /// Proposed writes; no persistence is performed by this skeleton.
    pub writes: Vec<PlannedWrite>,
    /// Approved effect intents; no remote action is performed by this skeleton.
    pub effects: Vec<EffectCommand>,
}

/// # Jira CCP2-137 — Run optional adjacent nonblocking questions with explicit clocks
///
/// Ticket: `prod/planning/tickets/CCP2-137.md`.
/// Parent story: `CCP2-8`; epic: `CCP2-1`.
///
/// ## Intended outcome
/// Implement one optional marketer-configured multiple-choice question beside or below the video. It is off by default, never covers the player and never requires an answer to watch or continue. Use an explicit clock and lifecycle state machine so seeking, page time, background intervals and real observed playback cannot be confused. Record the effect of offering the question through the original assigned population rather than treating respondents as a randomized segment.
///
/// ## Required implementation sequence
/// 1. Validate the immutable question configuration.
/// 2. Establish eligibility and once-only behavior.
/// 3. Use the named clock without substitution.
/// 4. Advance a deterministic lifecycle.
/// 5. Implement accessible nonblocking browser presentation.
/// 6. Record only actual declared responses.
/// 7. Preserve experimental interpretation.
/// 8. Persist state and honor withdrawal.
///
/// ## Exact acceptance criteria — match the complete Jira tutorial verbatim
/// 1. [CCP2-137-AC01] The feature defaults off and supports one versioned multiple-choice question per configured embed scope.
/// 2. [CCP2-137-AC02] The question is adjacent and nonblocking, never covers player controls and never requires an answer for playback.
/// 3. [CCP2-137-AC03] The primary customer CTA is immediately usable in every question state.
/// 4. [CCP2-137-AC04] Each trigger names its clock and unavailable provider timing is not replaced by another clock silently.
/// 5. [CCP2-137-AC05] Eligibility, suppression, display, answer, skip and dismissal are separate observable transitions.
/// 6. [CCP2-137-AC06] Duplicate callbacks and restoration do not cause repeated prompting or duplicate response events.
/// 7. [CCP2-137-AC07] Responses attach only to permitted session context and do not create a subscriber or inferred identity.
/// 8. [CCP2-137-AC08] Question-versus-none evaluation preserves original assigned denominators, including early converters and nonrespondents.
///
/// ## Dependencies and end-to-end completion
/// Prerequisites: CCP2-122, CCP2-123, CCP2-127.
/// The CCP2-122 browser loader runs advance_optional_question and executes adjacent UI effects; CCP2-123 supplies independent CTA/visibility facts. Optional CCP2-133/134 may supply an approved clock without becoming a prerequisite for a separately configured page-clock question. CCP2-148 reports response distributions and the all-assigned experiment separately.
///
/// ## Implementation status
/// This function is intentionally pending. Do not return fabricated success.
/// Do not author tests. Implement only the ticket-authorized logic and connections.
pub fn advance_optional_question(
    _input: AdvanceOptionalQuestionInput,
    _context: &ExecutionContext,
) -> TaskResult<AdvanceOptionalQuestionOutput> {
    // CCP2 scaffold: runtime implementation pending.
    Err(TaskError::NotImplemented { ticket: "CCP2-137" })
}
