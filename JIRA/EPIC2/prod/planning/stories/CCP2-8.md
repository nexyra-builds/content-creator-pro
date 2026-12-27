# CCP2-8 — Measured sharing, referrals and optional nonblocking questions

**Issue type:** Story · **Parent Epic:** CCP2-1

## User story

As a business creator or agency operator, I need this workflow so that creators can measure observable referral value and learn from an optional question without fabricating completed shares or forcing visitors through a gate.

## Implementation walkthrough

Separate share intent, copied link, browser handoff and later referred arrival. Preserve opaque root/parent link lineage and independent recipient assignment; deduplicate business credit. Referral dependence affects both the experiment design and uncertainty, so record the declared cluster/credit/window rules before claiming incremental downstream value.

The one-question panel is disabled by default, adjacent to the official player, dismissible and nonblocking. Its trigger identifies page elapsed time, media position or accumulated observed playback explicitly. Capture eligible, shown, answered, skipped and suppressed states. Evaluate poll-versus-none over all assigned units, not only responders.

## Implementing children in context

The following tutorials are implementation owners. Consult the global dependency order; list order here is thematic, not permission to skip prerequisites.

### [CCP2-135 — Create share links and record incomplete referral lineage](../tickets/CCP2-135.md)

Create an observable sharing route from the customer page while preserving the difference between intent, browser handoff and actual referral arrival. The Rust/browser core plans shortlink requests and consumes real copy/share callbacks; it cannot know a recipient's identity or whether a native app delivered a message. Lineage is scoped to observed links, and recipient experiment assignment remains separate from the referrer's treatment.

Primary function: `prod/crates/creator-web-sdk/src/sharing/ccp2_135.rs::plan_share_observation`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-136 — Aggregate referred outcomes using declared interference rules](../tickets/CCP2-136.md)

Evaluate measured referral outcomes with explicit lineage coverage, business deduplication and a declared experimental design. Produce useful observational referral yield even when network causality cannot be established, but do not analyze dependent recipients as independent original randomized units. The function keeps seed-level effects, recipient-page experiments and accounting credit separate.

Primary function: `prod/crates/creator-cloud/src/referrals/ccp2_136.rs::evaluate_referral_cohort`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-137 — Run optional adjacent nonblocking questions with explicit clocks](../tickets/CCP2-137.md)

Implement one optional marketer-configured multiple-choice question beside or below the video. It is off by default, never covers the player and never requires an answer to watch or continue. Use an explicit clock and lifecycle state machine so seeking, page time, background intervals and real observed playback cannot be confused. Record the effect of offering the question through the original assigned population rather than treating respondents as a randomized segment.

Primary function: `prod/crates/creator-web-sdk/src/polls/ccp2_137.rs::advance_optional_question`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

## Story-level integration acceptance

- Each child implements its complete tutorial, numbered criteria and actual caller/effect integration; returned plans alone are insufficient.
- Ownership and source/capture relationships remain traceable in the generated catalog; no unknown data is silently filled with fabricated success or identity.
- Durable state and actual Save/Auto-save/snapshot/restore coverage are recorded in the persistence inventory; pending external capabilities remain visibly gated.
- Status and evidence are drawn from leaf records. A Story is not added to the58-task implementation count.
- Existing relevant checks and actual manual/provider evidence are recorded without authoring new tests or claiming human UAT from automatic checks.

## Reporting and readiness

Keep code implementation, account-specific access, measured performance and human acceptance separate. Use the source decisions when older research text conflicts with current instructions. The original 293 baseline remains external and unverified.
