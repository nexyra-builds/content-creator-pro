# CCP2-5 — Customer destinations, shortlinks and installed website experience

**Issue type:** Story · **Parent Epic:** CCP2-1

## User story

As a business creator or agency operator, I need this workflow so that a prospect follows an approved placement link to the customer page, sees the intended video experience and can immediately take the existing business action.

## Implementation walkthrough

Verify destination ownership, freeze route versions and preserve original placement separately from website embed placement. The resolver returns a redirect; it does not inject scripts. Install the public-site SDK and consent-aware initialization before collecting independent events or assigning an eligible visitor. Own-DOM callbacks report configured exposures and actions, while official iframe playback remains a separate interface.

Trace redirect request, served redirect, actual arrival, configuration, owned element and CTA events separately. Scanners, absent SDK, lost tokens and direct Product Hunt routes produce incomplete attribution rather than fabricated identity. Browser/WASM bindings, bounded delivery and accessible fallbacks are required integration work, not fulfilled by a Rust state function alone.

## Implementing children in context

The following tutorials are implementation owners. Consult the global dependency order; list order here is thematic, not permission to skip prerequisites.

### [CCP2-119 — Register verified domains and versioned customer destinations](../tickets/CCP2-119.md)

Register customer-controlled domains and versioned destinations used by promotional links and website embeds. A shortlink must resolve to an approved customer page, not an arbitrary redirect supplied by a requester. Domain ownership/control evidence, allowed scheme/host/path behavior, site identity and lifecycle are distinct from publication approval. The pure function evaluates the registration intent and verification observations; the real executor performs supported ownership checks and the settings UI exposes unresolved state. Preserve a direct-destination route for providers such as Product Hunt.

Primary function: `prod/crates/creator-cloud/src/links/ccp2_119.rs::plan_destination_registration`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-120 — Resolve placement shortlinks and preserve direct-route attribution](../tickets/CCP2-120.md)

Implement placement-specific shortlink creation/resolution and preserve the alternative direct-route path. One video can have many campaigns, posts and creative variants, so the public token maps to a placement/destination version rather than serving as a universal video identity. Resolution emits a redirect decision and independent acquisition observations without delaying the prospect for an interstitial or AI call. The actual HTTP resolver must execute that decision and retain explicit gaps if analytics delivery fails. Product Hunt direct links bypass this redirect path.

Primary function: `prod/crates/creator-cloud/src/links/ccp2_120.rs::resolve_campaign_route`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-122 — Initialize the public website SDK and consent-aware configuration](../tickets/CCP2-122.md)

Specify and implement the installed website integration as a consent-aware browser state machine whose Rust core produces explicit effects. The initial delivered skeleton is not a working browser SDK. The engineer must supply the actual loader/WASM or supported JavaScript binding, connect customer consent callbacks and execute configuration/assignment requests without placing private workspace credentials on the page. Analytics initialization failure must leave the existing page, CTA and otherwise permitted provider playback usable.

Primary function: `prod/crates/creator-web-sdk/src/bootstrap/ccp2_122.rs::initialize_website_session`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-123 — Capture owned-page exposures, CTAs and meaningful interactions](../tickets/CCP2-123.md)

Implement the owned-page observation vocabulary for meaningful engagement and logical-element heatmaps. Capture what the business controls: its poster, CTA, offer, transcript and optional supporting content. Keep rendering, opportunity to interact, requested action and actual downstream business outcome separate. The Rust state core must be connected to real browser visibility, intersection, activation and lifecycle callbacks; it must not inspect the YouTube iframe or create session replay.

Primary function: `prod/crates/creator-web-sdk/src/engagement/ccp2_123.rs::observe_owned_page_action`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

## Story-level integration acceptance

- Each child implements its complete tutorial, numbered criteria and actual caller/effect integration; returned plans alone are insufficient.
- Ownership and source/capture relationships remain traceable in the generated catalog; no unknown data is silently filled with fabricated success or identity.
- Durable state and actual Save/Auto-save/snapshot/restore coverage are recorded in the persistence inventory; pending external capabilities remain visibly gated.
- Status and evidence are drawn from leaf records. A Story is not added to the58-task implementation count.
- Existing relevant checks and actual manual/provider evidence are recorded without authoring new tests or claiming human UAT from automatic checks.

## Reporting and readiness

Keep code implementation, account-specific access, measured performance and human acceptance separate. Use the source decisions when older research text conflicts with current instructions. The original 293 baseline remains external and unverified.
