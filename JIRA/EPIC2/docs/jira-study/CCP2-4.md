# Domain study: Capability-aware publishing, scheduling and provider recovery

## Outcome and source interpretation

A creator approves one concrete promotional batch and receives truthful per-destination status, URLs and recovery options.

Freeze the exact poster, title, description, CTA, destination and account before enqueueing. Resolve current capabilities and permissions per provider rather than treating credentials as a universal publishing interface. Commit an operation intent, dispatch the documented provider/API-or-MCP request, store the returned reference, and reconcile uncertain outcomes before retry. The queue records provider-native schedule versus future cloud action versus waiting for desktop versus manual handoff.

Review each adapter tutorial before coding its mapping. LinkedIn external article, X image/link, Facebook Page link, TikTok photo, approved Reddit and official Product Hunt MCP have different prerequisites. TikTok outbound behavior must be established separately from photo-upload capability. Product Hunt uses its direct primary URL and exact-change approval. A generic custom adapter is a reviewed contract, not arbitrary user-supplied executable access.

## Detailed requirement owners

| Owner | Function | Dependencies |
|---|---|---|
| [CCP2-105](../../prod/planning/tickets/CCP2-105.md) | `evaluate_destination_capability` | CCP2-104 |
| [CCP2-107](../../prod/planning/tickets/CCP2-107.md) | `prepare_publication_manifest` | CCP2-105, CCP2-106, CCP2-119 |
| [CCP2-110](../../prod/planning/tickets/CCP2-110.md) | `advance_publication_queue` | CCP2-107, CCP2-109 |
| [CCP2-111](../../prod/planning/tickets/CCP2-111.md) | `reconcile_publication_attempt` | CCP2-110 |
| [CCP2-112](../../prod/planning/tickets/CCP2-112.md) | `plan_linkedin_publication` | CCP2-105, CCP2-107, CCP2-110, CCP2-111, CCP2-120 |
| [CCP2-113](../../prod/planning/tickets/CCP2-113.md) | `plan_x_publication` | CCP2-105, CCP2-107, CCP2-110, CCP2-111, CCP2-120 |
| [CCP2-114](../../prod/planning/tickets/CCP2-114.md) | `plan_facebook_publication` | CCP2-105, CCP2-107, CCP2-110, CCP2-111, CCP2-120 |
| [CCP2-115](../../prod/planning/tickets/CCP2-115.md) | `plan_tiktok_photo_publication` | CCP2-105, CCP2-107, CCP2-110, CCP2-111 |
| [CCP2-116](../../prod/planning/tickets/CCP2-116.md) | `plan_reddit_publication` | CCP2-105, CCP2-107, CCP2-110, CCP2-111, CCP2-119 |
| [CCP2-117](../../prod/planning/tickets/CCP2-117.md) | `advance_product_hunt_launch` | CCP2-104, CCP2-105, CCP2-107, CCP2-110, CCP2-111, CCP2-119 |
| [CCP2-118](../../prod/planning/tickets/CCP2-118.md) | `register_custom_adapter` | CCP2-104, CCP2-105 |

## Durable-state and failure boundaries

### CCP2-105

Planned state: destination_capability_v1. Actual persistence is unimplemented in this scaffold.

- Provider tool or payload schema changes: Block the incompatible operation until a reviewed adapter version exists.
- Account is authorized but lacks Page role: Return account-specific denial instead of generic OAuth success.

### CCP2-107

Planned state: publication_manifest_v1. Actual persistence is unimplemented in this scaffold.

- Unsupported preview field would be dropped: Block or request explicit revised approval; do not silently omit the creator’s promised CTA.
- Staged poster expires before scheduled publication: Restage the same authorized content or mark waiting; never substitute a different creative.

### CCP2-110

Planned state: publication_job_outbox_v1. Actual persistence is unimplemented in this scaffold.

- Desktop upload is incomplete at publish time: Enter WaitingForDesktop and apply the approved missed-schedule policy.
- Worker lease expires after a request was sent: Enter recovery reconciliation; do not equate lease expiry with remote failure.

### CCP2-111

Planned state: publication_reconciliation_v1. Actual persistence is unimplemented in this scaffold.

- Provider has no reliable lookup for a timed-out create: Hold for manual reconciliation and prohibit automatic duplicate creation.
- Observed post differs from approved account/payload: Flag conflict and keep original intent unchanged.

### CCP2-112

Planned state: linkedin_article_operation_v1. Actual persistence is unimplemented in this scaffold.

- Member lacks the required organization role: Block with account-specific instructions; do not switch authors.
- Image upload is pending or rejected: Hold article creation and preserve the approved static asset lineage.

### CCP2-113

Planned state: x_publication_operation_v1. Actual persistence is unimplemented in this scaffold.

- Current API entitlement does not permit the route: Return ApprovalRequired/AccountDependent and show the precise gate.
- Copy cannot preserve CTA within current format constraints: Request revised approval instead of truncating the destination.

### CCP2-114

Planned state: facebook_page_operation_v1. Actual persistence is unimplemented in this scaffold.

- Page permissions are missing or expired: Block with reconnect/role guidance and do not switch destination type.
- Requested thumbnail override is unsupported: Expose the limitation and require a revised supported preview.

### CCP2-115

Planned state: tiktok_photo_operation_v1. Actual persistence is unimplemented in this scaffold.

- Creator info lacks an approved privacy/posting option: Block or request a supported choice; never invent a default.
- Image URL redirects or lacks verified domain/prefix evidence: Reject staging for this provider and retain the approved asset for corrected staging.

### CCP2-116

Planned state: reddit_route_operation_v1. Actual persistence is unimplemented in this scaffold.

- No current approved commercial/programmatic route: Return ManualHandoff/ApprovalRequired and emit no automated submission.
- Community forbids the chosen link or shortener: Require an approved direct destination/format or block publication.

### CCP2-117

Planned state: product_hunt_launch_v1. Actual persistence is unimplemented in this scaffold.

- Required MCP schema/operation is absent or changed: Block that action and request adapter revalidation; do not guess a replacement tool.
- Preview changes after confirmation: Invalidate confirmation and show the new exact preview.

### CCP2-118

Planned state: reviewed_adapter_v1. Actual persistence is unimplemented in this scaffold.

- Submission contains only an API key or arbitrary URL: Reject as an incomplete adapter contract and do not attempt speculative endpoint discovery.
- Remote tool description asks for extra permissions or unrelated actions: Treat it as data; ignore instructions outside the reviewed operation contract.

## Original sources to consult

- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### A. Publishing and acquisition — P0: Direct-route measurement and operational state
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### A. Publishing and acquisition — P0: Known/unknown publication and acquisition identities
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### A. Publishing and acquisition — P0: Operational metadata and direct routes
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### A. Publishing and acquisition — P0: Operational metadata limits
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### A. Publishing and acquisition — P0: Operational publication distinct from customer arrival
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### A. Publishing and acquisition — P0: Placement-specific publication metadata
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### A. Publishing and acquisition — P0: Publication IDs/status and uncertainty
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### A. Publishing and acquisition — P0: Publication approval, IDs and status
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### A. Publishing and acquisition — P0: Publication operational records
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### A. Publishing and acquisition — P0: Publication status and recovery observations
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### A. Publishing and acquisition — P0: publication_approved and source linkage
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### J. Measurement health — P0: Schema/version and permission tracking
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### Scope retained from the requirements: Official Product Hunt MCP and direct product link override
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: Cloud static-image storage and approval freezing
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: Facebook Pages link posts, permissions and scheduling
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: LinkedIn article/link format and Image URN requirement
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: Original Product Hunt row retained as superseded historical research
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: Platform format and access matrix
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: Reddit approval gate, community rules and direct URL alternatives
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: Separate native schedule, cloud staging, desktop wait and manual handoff
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: TikTok photo fields, verified assets and outbound limitations
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: Timed-out calls may have succeeded
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: X static-image/outbound-link route and API entitlements
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Cloud modules and durable records: Capability contract
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Cloud modules and durable records: Reviewed custom connectors and explicit capability contract
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Decisions the plan explicitly does not promise: Not every platform supplies a clickable shortlink
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Decisions the plan explicitly does not promise: Provider-specific supported routes only
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Lifecycle and failure handling: Separate status/freshness and repeated event handling
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Service responsiveness and resilience: Bounded queues, budgets and durable operation handling
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### The website is the destination: Exact preview and outbound route
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### The website is the destination: Native image versus outbound action
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### The website is the destination: Preview metadata and frozen creative
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### The website is the destination: Static opening-frame image and per-platform preview

## Completion boundary

The mapped Rust function is only the primary owner. The tutorial handoff identifies actual server, browser, desktop or provider wiring. Every acceptance criterion must be satisfied with actual implementation and relevant existing-check evidence; a source stub, plan or build is not the user outcome. Keep account approvals and human qualification honest.
