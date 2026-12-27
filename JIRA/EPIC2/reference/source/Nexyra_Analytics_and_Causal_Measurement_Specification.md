# Nexyra: Analytics and Causal Measurement Specification

**Product:** Content Creator Pro — optional paid cloud distribution and website optimization service  
**Date:** December 26, 2026  
**Status:** Research and product specification; no Jira items or implementation created  
**Engineering gate:** Phase 2 starts after the original 293 tickets are code complete and accepted end to end  
**Inputs:** The supplied `Nexyra_Premium_Video_Research_and_Product_Blueprint(1).md`, subsequent user requirements, and the corrected official Product Hunt MCP workflow.

## 1. The decision this measurement system must support

The product should answer: **“What specific change should I make to the next video, promotional creative, or buying experience—and what evidence supports making it?”**

Capture enough information to connect an immutable creative revision to its randomized assignment, independently observed website actions, and authoritative business outcomes. Track how a recommendation becomes an edit, an experiment, and an adoption decision. Engagement and sharing are useful objectives and intermediate signals; they do not substitute for paid-customer and economic outcomes when sales is the goal.

No live visitor, experiment, or sales dataset was supplied. This document defines proposed measurements and decision rules. Examples are illustrative, not measured Nexyra results. Event names below describe proposed semantic events; the CSV groups them into canonical capture families. For example, `cta_clicked` belongs to `cta_activated`, and `assignment_created` belongs to `experiment_assignment`. Connectors must map actual provider records into these families; these are not claimed provider event names.

### Scope retained from the requirements

- YouTube hosts full videos and renditions. Nexyra stores configuration, creative metadata, analytics and outcomes; it does not host or proxy the video stream.
- Supported social destinations receive the approved poster image, title, description, CTA and customer-page destination. Each normal placement has its own tracked shortlink. Social APIs/MCP provide publication operations and status, not audience-performance telemetry.
- The customer installs the website SDK and embed. The embed receives its experiment assignment and loads the chosen YouTube rendition.
- Product Hunt uses its official MCP for supported launch operations. Its primary product link is a direct customer URL, following its launch guide. Website measurement still works; no shortlink redirect is invented for that route. [R9, R10]
- Existing checkout, booking, authenticated product, payment and CRM systems supply authorized business outcomes. Anonymous traffic remains anonymous. No new lead-capture forms or identity inference are required.
- The marketer's optional single-question poll is off by default and nonblocking in the YouTube experience. It must not cover the player or its controls. Its measurements have their own experiment and response-bias labels.
- The free desktop recording, editing and local-export workflow remains separate from this paid service.

### Priority labels

| Label | Meaning |
|---|---|
| P0 | Required for a credible first release that tests an edit against a verified paid outcome. Includes measurement quality. |
| P1 | Required when the corresponding sharing, SEO, poll, CRM, nurture or longer-term customer-value feature is enabled. |
| CONDITIONAL | Technical access and the exact intended provider-data use must both be validated before collection, derivation, joining or AI analysis. |

The companion `Nexyra_Analytics_Capture_Catalog.csv` provides implementation-oriented record families, required fields, rules, uses and limitations. It is a capture specification, not a list of Jira tasks.

## 2. Evidence levels that must appear in the product

| Evidence label | Meaning | Appropriate creator-facing language |
|---|---|---|
| Observed | A recorded event or authoritative business state. | “This placement generated 84 measured website arrivals.” |
| Diagnostic | A pattern that helps propose an explanation, with competing explanations remaining. | “The mobile CTA was frequently below the visible area; test moving it nearer the offer.” |
| Hypothesis | An exact proposed change that has not yet demonstrated improvement. | “Move the setup demonstration into the opening; test whether this improves first purchases.” |
| Experimental result | A valid randomized comparison estimates the effect of the assigned treatment in the tested population and period. | “The demonstration-first version increased the defined paid-conversion outcome in this test.” |
| Forecast | An estimate about future traffic, campaigns, customer value or results. | “Projected additional contribution at the specified future traffic volume.” |

**Metrics are measurements; causal evidence comes from an appropriate comparison.** A heatmap, attribution model, feature-importance score or language-model explanation does not turn an association into a causal result. Trustworthy experiments also require valid assignment and data quality. [R1]

Use a fixed stopping plan or a validated sequential method. A continuously refreshed dashboard must not repeatedly apply an ordinary fixed-sample significance test and stop at the first favorable result. [R2]

## 3. Common data envelope and immutable creative records

### Common event envelope

Apply these fields when relevant; use null plus a reason when a relationship is unknown. Do not manufacture joins.

| Field group | Required information | Why it matters |
|---|---|---|
| Event identity | `event_id`, `event_type`, `schema_version`, `source_event_id`, `source_object_version` | Deduplication, correction history and reproducible interpretation. |
| Time | `occurred_at_utc`, `received_at_utc`, browser sequence and monotonic time where applicable | Late delivery, out-of-order events and timing uncertainty. |
| Tenant and site | `workspace_id`, `client_id`, `site_id`, `connection_id` where applicable | Agency/client separation and source authority. |
| Creative and offer | `campaign_id`, `offer_id`, `creative_variant_id`, `source_revision_id`, `page_version` | Identify exactly what was offered and changed. |
| Distribution | `publication_id`, `origin_placement_id`, `shortlink_id`, `click_id` | Separate the social placement from the website location. |
| Website | `page_view_id`, `embed_placement_id`, permitted `session_id` and experiment-unit reference | Reconstruct the observed journey without assuming a known person. |
| Experiment | `experiment_id`, `configuration_version`, `assignment_id`, assigned variant | Preserve the original treatment assignment. |
| Collection and use | `source_class`, collection eligibility, consent state/version, permitted-use profile, retention profile | Prevent an allowed observation from being reused in an unauthorized way. |
| Quality | SDK version, production/test flag, validation status, missingness reason | Exclude test traffic by declared rules and expose collection failures. |

Source classes should distinguish creator-supplied material, Nexyra configuration, redirect observations, independent website observations, provider-player data, search aggregates, authorized business records and derived statistical results. A shared database does not make their permitted uses interchangeable.

Store a canonical page path and allowlisted campaign parameters rather than arbitrary query strings. Do not put email addresses, private API keys, OAuth tokens or sensitive customer details into public links or browser events. Public browser events are observations, not payment authority. Existing authorized customer/account references belong in a scoped identity mapping, not in public referral URLs.

### Creative and business-context registry — P0

| Capture | Specific fields | Decision enabled |
|---|---|---|
| Business objective | Product/service, offer and pricing version, intended buyer, buying stage, primary outcome | Optimize for the customer's actual buying decision. |
| Promotional package | Poster asset, crop, play-icon treatment, headline, description, CTA text, destination, platform/account | Identify the exact packaging used for each publication. |
| Video revision | Original source revision, rendered rendition, duration, aspect ratio, caption/audio configuration | Compare reproducible treatments. |
| Original transcript | Transcript version, source word/segment times, alignment confidence and source-to-render mapping | Return a suggested edit to the correct local timeline. |
| Content structure | Hook, problem, promise, demonstration, proof, objection, price and CTA intervals | Propose concrete changes to sequence and emphasis. |
| Measured content features | Time to first demonstration/proof/CTA, introduction duration, source-measured pacing or product screen time | Generate testable creative hypotheses. |
| Annotation provenance | Human/model origin, annotation version, confidence, reviewed status | Distinguish a measured duration from an uncertain semantic label. |
| Edit manifest | Changed intervals/text, source and target revisions, elements held constant | Attribute a test to the actual change or explicitly to a package of changes. |

Analyze the creator's authorized original files and transcript. Do not assume a newly downloaded platform transcript or player-derived record has the same use rights. A feature associated with historical success is a candidate to test, not a proven sales driver.

## 4. Capture list by stage of the customer journey

### A. Publishing and acquisition — P0

| Record or event | Capture | Metric or decision |
|---|---|---|
| `publication_approved` | Approved creative/destination versions, account, approval time, planned publication time | Connect measured results to what the creator actually approved. |
| `publication_status_changed` | Provider/API-or-MCP adapter, remote ID/URL, scheduled/published/failed/uncertain state, actual time, reconciliation time | Detect absent or duplicate distribution before blaming creative. |
| `shortlink_created` | Opaque token, original placement, allowed destination/version, creation and retirement times | Placement-specific measurement and controlled routing. |
| `redirect_requested` | Link/click IDs, occurrence time, supported coarse context, request classification and classification version | Raw redirect volume, including known previews/scanners. |
| `redirect_served` / `redirect_failed` | Destination/version, response status, processing latency, failure reason | Find routing failures that lose prospects. |
| `landing_arrived` | Actual page arrival, available click ID, allowed campaign tags, referrer origin, page version, collection eligibility | Confirm arrival separately from serving a redirect. |
| `acquisition_source_resolved` | Resolution method and confidence: placement token, supported tag, referrer, direct/unknown | Preserve source coverage instead of guessing missing placement identity. |

A redirect request is not necessarily a human visit. Link previews, safety scanners, retries and repeat clicks need explicit handling. Keep raw requests, classified requests and website arrivals separate. A served redirect does not prove the page loaded, and no SDK event is not proof of abandonment when collection was unavailable.

**Unavailable in the agreed scope:** social-feed impression counts, native-video views and social-feed CTR. Arrivals per post can be reported as a count/yield with its context, but without impressions it is not a click-through rate. Different organic posts also reach different audiences at different times; comparing them alone is not a randomized creative test.

### B. Independent website experience — P0

| Record or event | Capture | Metric or decision |
|---|---|---|
| `page_initialized` | Common initializer success, eligible collection state, SDK/configuration version | Define who can enter the experiment before treatment. |
| `embed_configuration_delivered` | Requested and configured rendition, configuration version, delivery/fallback reason | Know what the service instructed the page to display. |
| `embed_dom_mounted` / `embed_render_failed` | Owned container state, actual configuration, timing and error | Diagnose delivery. Mounted DOM is not proof of playback. |
| `element_exposure_observed` | Owned poster/CTA/offer element, visibility threshold, duration, document visibility | Distinguish a displayed opportunity from a click. |
| `poster_play_requested` | Owned play-button click, poster/version, assigned rendition | Measure play intent without calling it a confirmed video play. |
| `page_visibility_changed` | Foreground/background state and timestamps | Interpret observed active-page intervals. |
| `content_action` | Explicit allowed action: transcript expand, chapter request, proof expand, comparison open, offer reveal | Learn which supporting information visitors request. |
| `cta_clicked` | CTA ID/text/version, destination, placement, elapsed time and assignment | Compare next-step behavior and identify offer friction. |
| `destination_action_started` | Existing checkout/trial/booking handoff and supported destination context | Connect the page to the customer's normal buying process. |

Define exposure precisely. For example, “at least 50% of the owned CTA visible for one continuous second” can be an initial product definition; it is not proof of attention or a universal standard. Record the definition version. Active-page time is not video watch time. Avoid collecting keystrokes, form values or full session replay to answer these questions.

### C. Experiment records — P0

| Record | Required fields |
|---|---|
| `experiment_specification` | Hypothesis, treatment/control revisions, eligible population, randomization unit, allocation, primary outcome, outcome window, minimum worthwhile effect, power plan, stopping rule, guardrails, exclusion rules, referral policy. |
| `eligibility_evaluated` | Eligible/ineligible, reason, rule version, timestamp, common-initializer status, permitted pre-treatment strata. |
| `assignment_created` | Assignment/unit IDs, timestamp, assigned variant, assigned probability, randomization/configuration version, reused prior assignment. |
| `treatment_delivery_recorded` | Actual configured variant, requested variant, mounting state, failure/fallback, deviation from assignment. |
| `assignment_conflict_detected` | Known cross-device/account conflicts, multiple treatments, cause and handling rule. |
| `outcome_followup_updated` | Window end, matured flag, source synchronization watermark, ascertainment status, missing reason, linkage status, last reconciliation. |
| `experiment_quality_snapshot` | Expected/observed allocation, sample-ratio test, missingness by arm, contamination, outcome reconciliation and definition versions. |
| `experiment_result_versioned` | Dataset cutoff, estimator, effect/interval, original denominators, maturity, guardrails, decision and supporting evidence IDs. |

For a 30/70 test, persist 0.30 and 0.70 with each assignment. Compare rates or value per assigned unit, not totals. Check assignment balance against the configured probabilities, not a 50/50 expectation. Unexplained sample-ratio mismatch prevents a winner declaration until investigated. [R1]

### D. Video playback and transcript proximity — CONDITIONAL

The IFrame API exposes state, readiness, errors, autoplay blocking and playback rate, and permits querying media position. Milestones, seeks, viewing duration and retention require additional application interpretation; there is no general native `timeupdate` or seek-completed event to assume. A reached timestamp or ended state does not prove the intervening content was watched. [R3]

YouTube's baseline policy restricts derived API metrics; a separate permission route exists for audited analytics developers. Independent metrics may be displayed alongside API data with clear attribution. Exact collection, derivation, CRM joins and AI use need a validated permitted-use profile; being on the customer's domain is not an exemption. Disable embedded-video tracking where the Made for Kids policy requires it. [R4]

| Conditional capture | Fields / interpretation |
|---|---|
| Raw player observation | Event/state, provider ID, observation time, player/configuration version. |
| Position sample | Media position, player state, playback rate, sample age, sequence, monotonic timestamp and visibility context. |
| Timing discontinuity | Observed jump/gap, buffering/state transition, inferred-versus-observed classification. |
| Derived observation interval | Valid playing interval and uncertainty; distinguish unique content covered, repeat coverage and wall-clock playback. |
| `cta_media_context` | Independent CTA time plus, only when permitted, contemporaneous media-position estimate and timing error bound. |
| Transcript match | Correct source/render/transcript version, intersecting segment, alignment uncertainty and invalidation reason. |

A ±2-second transcript association is permitted only when the combined timing uncertainty supports that resolution. Otherwise show a wider range or “timecode unavailable.” Do not silently extrapolate across seeking, throttled background tabs, large sample gaps or buffering. Do not use zero as a missing timecode.

This can identify an interval near an action. To establish whether changing that interval improves outcomes, randomize an edited rendition and compare the prespecified business outcome. A phrase close to a click is not established as the cause of the click or purchase.

### E. Sharing and measured referrals — P1

| Event | Capture | What it establishes |
|---|---|---|
| `share_button_clicked` | Owned action, CTA/copy version, page and assignment | Share intent. |
| `share_link_created` | Opaque share token, seed assignment, parent token, generation, destination/version | A measurable link lineage, not a person's identity. |
| `copy_link_succeeded` | Clipboard-operation outcome and share token | A link was copied, not necessarily sent. |
| `share_api_requested` / `share_api_resolved` / `share_api_rejected` | Browser operation and supported error category | Attempt or handoff, not proven publication or receipt. |
| `referral_arrived` | Child-link arrival, root/parent lineage, recipient visit, deduplication and known repeat/self-referral flags | Observed downstream traffic. |
| `referral_outcome_linked` | Authorized business outcome reference, lineage, fixed credit rule, maturity | Measured downstream business value. |

Web Share success indicates handoff to a share target or operating system; it does not establish recipient delivery. The API does not disclose the user's selected target. Therefore do not emit a fabricated `share_completed`, recipient-read event or platform-specific share count from it. [R5]

Report share intent, observed referred arrivals, verified referred customers and net referred value. Describe lineage coverage explicitly: copied untagged URLs, inaccessible devices and private sharing can be unobserved. A measured referral yield is not a global virality coefficient.

Sharing introduces dependence between people and treatments. Predeclare recipient assignment, root/cluster handling, generations, observation windows and unique business-outcome credit; use a design and inference appropriate to interference before claiming incremental downstream effects. [R6]

### F. Optional question — P1

Capture question and choice versions, experiment assignment, eligibility, configured trigger basis, shown/answered/skipped/dismissed/suppressed events, selected choice, response time and reason for suppression. Attach answers to the permitted session, not an inferred identity.

Keep three clocks distinct: **page elapsed time, current media position, and accumulated observed playback**. A “30 seconds” configuration must name one. Provider-dependent triggers are conditional on their permitted use. Measure poll-versus-no-poll business outcomes across all assigned units, including people who act before the prompt. Answer distribution among respondents is a self-selected description; it does not establish that response groups would react differently to an edit. Use a later appropriate test for that question.

### G. Buying and customer lifecycle — P0 for the selected paid path; P1 for additional paths

Connect the customer's existing systems. Enable the paths that fit the business rather than forcing every business through all of them.

| Event family | Authoritative fields | Business question |
|---|---|---|
| Booking | Booking ID, service, created/scheduled/attended/cancelled/no-show state and times, existing qualification | Did the video produce useful sales conversations? |
| Trial and activation | Account/plan, trial dates, activation event and definition version | Did visitors experience product value? |
| Qualification and pipeline | Authorized contact/account/deal references, qualification rule, stage, effective time | Did interest become qualified demand? |
| Deal won/lost | Unique deal, booked amount, currency, close date, available reason | What booked business progressed? |
| Checkout and orders | Order/product/quantity, price/offer version, discounts and currency | Where does the buying flow start and stall? |
| Payment | Payment/order/invoice IDs, collected/failed state, actual amount, currency, effective time, test flag | Which purchases actually produced money? |
| Refund and chargeback | Unique adjustment, original payment, amount, status and effective time | Did initial sales survive reversals? |
| Subscription | Account/subscription/invoice, plan, paid/free/trial state, renewal, requested/effective cancellation and end | Do acquired customers remain paying customers? |
| Cost | Product/outcome, variable-cost category, amount, actual/estimate, allocation rule/version | Does a change improve contribution? |
| Campaign cost | Production, distribution, software or labor cost; amount/currency; actual/estimate; period; total/incremental classification; allocation version | Does the measured gain justify the cost of producing and deploying the change? |
| First paid status | Verified new/existing/unknown, first qualifying payment date, history coverage | How many customers were newly acquired? |

**A booked deal is not collected cash. A renewal or repeat order is not a newly acquired customer.** Define the qualifying paid event before the experiment. Derive first-time payer status from authoritative purchase history, with explicit incomplete-history status. If customer identity cannot be established, report orders/payments rather than inventing unique-customer counts.

Preserve provider event IDs, object revisions and correction history. Duplicate webhook delivery must not create another payment; two real partial refunds must not be collapsed into one. Avoid subtracting the same economic reversal twice. Reconcile many contact-to-deal associations to one business outcome.

Store amounts in their original currency and correct minor-unit scale. Converted reporting needs an FX source, date and rate. Define tax, fees, refunds and variable costs explicitly. Unknown cost is not zero. Separate booked revenue, net receipts, contribution and forecast lifetime value.

### H. CRM and existing nurture — P1

HubSpot's deal model provides transactions, pipeline stages and associations to contacts/companies. Map available authorized records into the lifecycle model above; do not imply every customer account exposes every proposed field. [R11]

Mailchimp can receive events for an existing list member. Use supported mappings for eligible existing members; preserve unsubscribes and suppression. A page visit or poll answer does not create a subscriber. [R12]

Capture connector health, actual existing lifecycle/nurture states, flow/campaign version, authorization/eligibility and suppression state. If testing follow-up, randomize among previously known eligible customers and record the assignment. Ordinary before/after pipeline movement cannot establish that the video or nurture caused the change. Keep this test separate from an embed test unless a joint experimental design was declared.

### I. SEO and discovery — P1

| Capture | Use |
|---|---|
| Canonical customer URL, page/title/description/transcript version | Connect search performance to the published page. |
| Rendered embed availability, metadata validity, thumbnail availability, page and video indexing status | Find discoverability problems before rewriting the video. |
| Search Console clicks, impressions, CTR and average position | Describe aggregate search discovery. |
| Query/page/date/device/country/search-type/scope dimensions, source/reporting time zone, interval, freshness and completeness | Identify buyer questions and compare compatible reporting periods without mixing aggregate definitions. |
| Existing on-site organic arrivals and independently linked business outcomes | Evaluate the observed business journey after arrival. |

Google distinguishes page and video indexing, and a JavaScript embed must be discoverable in rendered HTML. Keep these health states separate; valid markup is not a ranking guarantee. [R7]

Search Console returns grouped records and may omit rows. It supplies no visitor/session key for identifying the query that brought a specific buyer. Do not join an individual purchase to a search phrase merely because date and page match. [R8]

Use query demand to propose useful next-video topics, comparisons and objections to address. An on-page video A/B test estimates its effect on assigned visitors; it does not establish an SEO ranking effect.

### J. Measurement health — P0

Capture SDK/configuration version, event validation failures, duplicates, sequence gaps, late arrivals, clock skew, collection eligibility, consent transitions, request-classification version, connector delays, source synchronization watermark, outcome linkage coverage, test traffic, configuration mismatch and missingness by arm.

Every chart should expose its population, date range, denominator, freshness, definition version and known coverage limits. Near-real-time event arrival is compatible with an immature 30-day conversion window; label these separately. Never let a stale CRM sync masquerade as poor creative performance. Differential telemetry and changing metric denominators can distort experiment interpretation. [R13]

### K. Recommendation learning loop — P0

Record `recommendation_generated`, creator review/accept/reject, actual applied edit manifest, resulting rendition, experiment launch, result, adoption/rollback and reason. Link the entire chain to evidence and source revisions.

Measure time to a useful decision, exact-edit acceptance, successful application, experiments completed, and verified business effects. A creator accepting a suggestion measures usefulness or preference, not proven conversion improvement.

## 5. KPI dictionary: denominators and interpretation

Let **N** be the number of eligible units originally randomized to a variant. Choose the unit before launch—such as a permitted visitor or known business account. Do not mix sessions, people, accounts and orders. All primary comparisons retain original assignments, including delivery failures.

Where follow-up or linkage is incomplete, distinguish observed linked outcomes from a fully ascertained conversion rate. Do not zero-fill unknown outcomes or drop missing units and call the resulting comparison unbiased.

| KPI | Definition | Role |
|---|---|---|
| Website arrivals | Deduplicated observed eligible arrivals, with resolution/coverage | Acquisition count; not feed CTR. |
| Redirect-to-arrival linkage | Matched arrivals / comparable classified served redirects, with matching window | Delivery/measurement diagnostic, not definitive human abandonment. |
| Poster play-intent rate | Units requesting play / units meeting the owned-poster exposure definition | Conditional diagnostic; no confirmed playback claim. |
| CTA response among exposed units | Unique CTA-clicking units / units with observed CTA exposure | Conditional website CTR. Exposure may be treatment-affected. |
| CTA action per assigned unit | Assigned units with at least one eligible CTA click / N | Experimental intermediate outcome. |
| Defined page-engagement rate | Assigned units with a prespecified meaningful owned-page interaction / N | Independent engagement outcome; definition must be useful to the business. |
| Qualified attended-booking rate | Assigned units producing a qualifying attended booking in the window / N | Service-business outcome. |
| Activation rate | Assigned units achieving the versioned activation event / N | Product outcome; not payment. |
| Paid-conversion rate | Assigned units with at least one qualifying verified collected payment in the window / N | Direct business outcome when adequately ascertained. |
| New-paying-customer rate | Assigned units linked to a verified first-time payer / N in the prespecified eligible population | Acquisition outcome; disclose history/identity coverage. |
| Net collected value per unit | Qualifying receipts less applicable refunds/reversals / N | Economic result before defined costs. |
| Contribution per unit | Net collected value less declared variable costs / N | Recommended decision metric when cost data are reliable. |
| Share-intent rate | Assigned units initiating an owned share action / N | Observable share propensity; not completed delivery. |
| Measured referral yield | Deduplicated downstream referred arrivals / original assigned seed units | Limited to observed links, fixed generations and window. |
| Referred new-customer yield | Uniquely credited verified new referred customers / original assigned seed units | Business outcome; requires interference-aware design for causal interpretation. |
| Retained paid outcome | Original assigned units with the prespecified paid-active outcome at a fixed horizon / N | Matured downstream quality, not a comparison only among selected purchasers. |
| Refund/cancellation diagnostics | Defined reversals or cancellations / the relevant purchase/subscription cohort | Useful conditional quality measures; also assess reversals/value per assigned unit. |
| Search CTR | Search Console clicks / impressions within matching aggregate dimensions | Genuine search CTR; separate from website CTA and feed CTR. |
| Acquisition cost | Explicit included spend / verified new customers | Accounting ratio; incremental acquisition cost needs an incremental-customer estimate. |
| Causal effect | Treatment rate or mean minus control rate or mean | Report absolute effect, uncertainty, maturity, population and guardrails. |

### Incomplete outcomes

For a matured binary outcome, if Y assigned units are confirmed successes, U units have unknown outcomes, and the remaining units are confirmed nonsuccesses, a basic range is **Y/N to (Y+U)/N**. This is a missing-data bound, not a statistical confidence interval. If missingness could reverse the decision, the system must not announce a winner. For financial or multiple-referral outcomes, use an appropriate separate sensitivity analysis; the binary bound does not apply.

### Helpful numerical illustration

If 3,000 units are assigned to A and 7,000 to B, and 90 and 280 assigned units respectively each have at least one qualifying verified outcome, the rates are 3% and 4%. The observed difference is **1 percentage point**, or **33.3% relative** to A. The 280-versus-90 count comparison is misleading because allocation differs. A causal adoption decision additionally needs the declared design, uncertainty, mature follow-up, quality checks and guardrails. These numbers are illustrative.

## 6. Designs needed for the claimed outcomes

| Question | Appropriate test | What the result can support |
|---|---|---|
| Does the new opening sell better? | Randomize A/B renditions on the same eligible page population; hold other intended factors constant. | Effect of that assigned rendition/edit under the tested conditions. |
| Does having a video add value? | If desired, randomize a suitable page experience with versus without the video. | Incremental effect of including the video experience; an A/B test of two videos alone does not answer this. |
| Does the website poster or CTA improve action? | Randomize the owned-page element before exposure. | Effect on that website population, not on social-feed audiences. |
| Which organic social poster/headline caused more feed clicks? | No valid answer from the current website-only data alone. | Keep publication comparisons diagnostic; an upstream randomized design and appropriate denominators would be a separate requirement. |
| Does an optional question help sales? | Randomize question versus none, preserve the immediate CTA, analyze all original units. | Total effect of adding the question, including friction. |
| Does a sharing prompt create more referred buyers? | Randomize eligible seed units with declared referral/cluster design and follow-up. | Incremental measured referral outcomes under that design. |
| Does follow-up help previously known prospects? | Separately randomize eligible authorized nurture treatments/holdout. | Incremental follow-up effect in that population. |

### Experiment rules

1. Define the business question, population, unit, primary outcome, horizon, practical improvement threshold and guardrails before exposure.
2. Complete common collection/consent initialization before assignment. This defines the eligible measured population; do not claim coverage of every redirect.
3. Persist assignment before returning treatment configuration. Stable assignments prevent a returning visitor from casually crossing arms.
4. Preserve assigned treatment even when mounting fails or a fallback is displayed. A pre-assignment failure is an unassigned fallback, not a control participant.
5. Predeclare cross-device/account handling. Never credit the same buyer independently to several arms or rewrite assignment to the last successful touch.
6. Keep primary denominators as all assigned units. Watchers, clickers, respondents and purchasers are treatment-affected groups and unsuitable as a replacement denominator for the main effect.
7. Verify allocation, outcome reconciliation, exposure/configuration consistency and differential missingness. Do not choose retrospective exclusions because they improve the result.
8. Account for multiple variants/outcomes and the stopping method. Version allocation changes; do not treat adaptive allocation as an ordinary unchanged fixed-ratio test.
9. Respect conversion/refund/retention maturation. Show provisional data without presenting it as a final business conclusion.
10. Adopt on a prespecified cost-aware rule. Report “inconclusive,” “measurement blocked” or “harmful” when supported. Do not manufacture a winner to satisfy a dashboard.

For low-traffic customers, prioritize fewer materially different treatments and one valuable outcome. Offer exact hypotheses and repair obvious delivery defects while evidence accumulates. Historical or cross-customer patterns can help prioritize ideas but are not causal proof for the customer's next campaign.

## 7. What should the software recommend?

Each recommendation must identify an exact change, the evidence, its evidential status, an alternative explanation, the next comparison, and the business criterion for adoption.

| Observed situation | Exact next action to propose | Evidence required to call it an improvement |
|---|---|---|
| Long introduction before any product proof | Move a named demonstration interval to the opening and shorten a specified introduction interval. | Randomized rendition comparison on paid conversion/contribution; transcript proximity is supporting diagnosis only. |
| CTA clicks increase but payments do not | Rewrite the CTA to match the actual offer and clarify the price/next step before the click. | Test the declared edit against collected payments; inspect checkout failures separately. |
| More purchases accompany more refunds | Add an accurate capability/limitation statement before the CTA; retain the successful demonstration. | Matured net contribution and reversal guardrails. |
| More bookings but weak qualified attendance | State who the service is for, required preparation and meeting expectations in the video/CTA. | Qualified attended bookings, followed by paid outcomes where feasible. |
| Mobile delivery frequently fails | Repair the recorded embed/configuration or CTA-layout failure before testing new copy. | Healthy delivery and a clean rerun where the previous failure compromised interpretation. |
| Share attempts produce few measured referrals | Validate destination, link preview and copy behavior; test a more specific sharing prompt. | Referral arrivals and referred buyers over the fixed follow-up, with lineage coverage. |
| Poll answers are plentiful but sales decline | Test removing or relocating the question while keeping the immediate buying action available. | All-assigned business outcome, not answer rate alone. |
| Relevant search impressions are high but clicks are weak | Propose a page title/summary that answers the actual buyer question; prepare a corresponding useful video. | Search diagnostics plus a suitable evaluation; an embed test does not establish ranking causality. |
| A source yields many visits but few qualified outcomes | Propose a clearer audience qualification in the next promotional package and destination. | Current evidence is diagnostic; future distribution needs a valid comparison before claiming an acquisition effect. |
| A/B result is uncertain | Keep the current version, state the useful effect still unresolved, and prioritize the next feasible test. | More suitable evidence, not stronger AI wording. |

“Shorten the hook” is insufficient. A usable instruction names source intervals or replacement copy, for example: **“Move the existing 00:42–00:58 setup demonstration to the beginning; remove 00:00–00:11 of the introduction; preserve pricing and the website CTA; compare against revision A on verified first purchases.”** This is an illustrative hypothesis until tested.

An experiment can support the effect of an edit without proving the psychological mechanism. If several elements change together, label the result as the effect of that package. Future campaigns, audiences and offers require validation; no measurement system guarantees every subsequent video will outperform.

## 8. Data supplied to the AI recommendation service

Statistical services compute counts, denominators, uncertainty, experiment validity and financial values. The language model receives a validated, permission-filtered evidence packet and proposes/editorially explains changes.

| Required output field | Purpose |
|---|---|
| Objective and audience/offer | Identify the business outcome and intended buyer. |
| Evidence IDs and data cutoff | Make each factual assertion inspectable. |
| Evidence tier and missing evidence | Prevent a hypothesis from becoming a causal assertion. |
| Exact proposed change | Source intervals, replacement text, poster/crop or CTA version. |
| Proposed mechanism and alternative explanation | Explain why the change is worth testing without claiming proof. |
| Test specification | Unit, treatments, allocation, primary metric, horizon and guardrails. |
| Effect/uncertainty where available | Use calculated results rather than model-invented percentages. |
| Cost and adoption rule | Translate the result into a decision. |
| Source-to-editor mapping | Produce a reviewable, reversible local edit manifest. |
| Approval and result history | Learn whether the suggestion was applied and whether it subsequently worked. |

Do not send restricted provider data through a combined CRM/LLM payload merely because it is in the same warehouse. Default combined analysis uses authorized creator material, independent website records and authorized business outcomes. Enforce data-use rules before retrieval/export. Use aggregates and scoped references where sufficient; no email address is necessary to explain an experiment.

## 9. Desktop presentation

The primary screen should show **the next action and its evidence**, with drill-down into metrics.

1. **Decision card:** exact edit, hypothesis/result label, expected business objective, uncertainty, and apply/test controls.
2. **Experiment card:** A/B allocation, original denominators, treatment difference, interval, maturity and quality status.
3. **Observed journey:** measured acquisition, website arrival, optional engagement, CTA, the relevant purchase/booking/trial branch, payment and downstream value.
4. **Referral branch:** attempts, link handoffs, referred arrivals and uniquely credited referred outcomes.
5. **Diagnostics:** delivery, missing source/identity coverage, conditional player evidence, poll responses and aggregate SEO.

Do not force every visitor through a strictly descending watch-to-click-to-buy funnel. Someone can buy immediately without watching, book instead of checking out, return later, or share before acting. Show stage reach and explicit transition definitions. The causal comparison retains everyone assigned even when the detailed path is incomplete.

Label three distinct click rates: website CTA response, Search Console CTR and unavailable social-feed CTR. Also label observed associated revenue separately from experimentally estimated incremental contribution. Show provider-specific evidence attribution on the same screen where needed.

## 10. First-release measurement acceptance

Before adding more charts, the first supported business path should demonstrate these concrete outcomes:

- Where a valid placement identifier or approved mapping exists, the promotional revision, publication and destination are recoverable. Otherwise preserve the observed destination and website assignment while marking the unresolved publication/placement as unknown.
- Product Hunt's direct route works without a fabricated redirect; unknown placement stays unknown.
- A 30/70 assignment is persisted and reused, and the actual configured variant is recorded.
- Render failures and fallbacks remain visible in the original assigned arm.
- An immediate CTA click can lead through the existing checkout to one verified payment.
- Repeated delivery of a payment record does not add another customer or another receipt.
- Refunds, repeat orders and existing-customer status produce the intended separate counts/value.
- Lost linkage or an unavailable outcome source produces an unknown state and visible coverage, not a silent zero.
- An optional share can yield a separately observed referral arrival and uniquely credited outcome.
- A recommendation maps to exact local source intervals, creates a new rendition when applied, and links to its subsequent experiment.
- An inconclusive or invalid experiment does not emit an unsupported causal winner.

These are measurement acceptance conditions for later implementation, not new tickets. The recommended launch priority is the complete **creative → assignment → website action → verified payment → adjustment → decision** loop. Referral, SEO, optional poll and additional lifecycle paths extend that loop when enabled; policy-gated player analytics do not block independent website conversion experiments.

## 11. Sources and verification notes

The attached blueprint supplies product requirements. The primary sources below support platform capabilities and methodological boundaries; proposed schemas, priorities, KPIs and action rules are Nexyra design recommendations. Public sources were checked December 26, 2026. Actual account scopes and permitted uses must be verified for deployment.

| ID | Primary source | Supports |
|---|---|---|
| R1 | [Microsoft Research — Diagnosing Sample Ratio Mismatch in Online Controlled Experiments](https://www.microsoft.com/en-us/research/publication/diagnosing-sample-ratio-mismatch-in-online-controlled-experiments-a-taxonomy-and-rules-of-thumb-for-practitioners/) | Experiment validity and allocation-quality checks. |
| R2 | [Johari, Pekelis and Walsh — Always Valid Inference](https://arxiv.org/abs/1512.04922) | Sequential inference and early-stopping limits. |
| R3 | [YouTube IFrame Player API reference](https://developers.google.com/youtube/iframe_api_reference) | Available player observations and methods. |
| R4 | [YouTube Developer Policies](https://developers.google.com/youtube/terms/developer-policies) | Data use, derived metrics, permissions and embedded-player obligations. |
| R5 | [W3C Web Share specification](https://www.w3.org/TR/web-share/) | Share handoff and unavailable target/recipient information. |
| R6 | [Ugander et al. — Graph Cluster Randomization](https://arxiv.org/abs/1305.6979) | Network interference and experiment design. |
| R7 | [Google Search Central — Video SEO best practices](https://developers.google.com/search/docs/appearance/video) | Rendered-video discovery and indexing distinctions. |
| R8 | [Search Console API — Search Analytics query](https://developers.google.com/webmaster-tools/v1/searchanalytics/query) | Grouped search metrics and incomplete-row limitations. |
| R9 | [Product Hunt official MCP documentation](https://www.producthunt.com/mcp/install.md) | Authorized launch workflow and operational metadata. |
| R10 | [Product Hunt — Build your product page](https://help.producthunt.com/en/articles/17834537-4-build-your-product-page) | Direct product URL requirement. |
| R11 | [HubSpot — Deals API guide](https://developers.hubspot.com/docs/api-reference/legacy/crm/objects/deals/guide) | Deals, stages and associations. |
| R12 | [Mailchimp — Add member event](https://mailchimp.com/developer/marketing/api/lists/members/create-member-event) | Events for existing audience members. |
| R13 | [Microsoft Research — Patterns of Trustworthy Experimentation: Post-Experiment Stage](https://www.microsoft.com/en-us/research/articles/patterns-of-trustworthy-experimentation-post-experiment-stage/) | Telemetry consistency, denominator interpretation, guardrails and retaining experiment history. |

