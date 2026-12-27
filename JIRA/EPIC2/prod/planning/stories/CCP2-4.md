# CCP2-4 — Capability-aware publishing, scheduling and provider recovery

**Issue type:** Story · **Parent Epic:** CCP2-1

## User story

As a business creator or agency operator, I need this workflow so that a creator approves one concrete promotional batch and receives truthful per-destination status, URLs and recovery options.

## Implementation walkthrough

Freeze the exact poster, title, description, CTA, destination and account before enqueueing. Resolve current capabilities and permissions per provider rather than treating credentials as a universal publishing interface. Commit an operation intent, dispatch the documented provider/API-or-MCP request, store the returned reference, and reconcile uncertain outcomes before retry. The queue records provider-native schedule versus future cloud action versus waiting for desktop versus manual handoff.

Review each adapter tutorial before coding its mapping. LinkedIn external article, X image/link, Facebook Page link, TikTok photo, approved Reddit and official Product Hunt MCP have different prerequisites. TikTok outbound behavior must be established separately from photo-upload capability. Product Hunt uses its direct primary URL and exact-change approval. A generic custom adapter is a reviewed contract, not arbitrary user-supplied executable access.

## Implementing children in context

The following tutorials are implementation owners. Consult the global dependency order; list order here is thematic, not permission to skip prerequisites.

### [CCP2-105 — Validate adapter capabilities, provider schemas and access gates](../tickets/CCP2-105.md)

Create the capability decision used before showing a destination as publishable. A capability is specific to a reviewed adapter version, provider account, requested operation and evidence date. Separate image publication, outbound-link location, thumbnail control, scheduling, public URL retrieval, video hosting and player-data uses. The result must explain Unsupported, ApprovalRequired and AccountDependent states instead of treating possession of credentials as universal API access. This contract supports both conventional APIs and official MCP while preventing schema drift from silently changing an approved post.

Primary function: `prod/crates/creator-cloud/src/distribution/ccp2_105.rs::evaluate_destination_capability`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-107 — Stage static posters and freeze publication approval manifests](../tickets/CCP2-107.md)

Prepare a per-destination publication manifest that freezes the exact approved static image, copy, outbound route and account. Stage only static poster assets needed for supported image/link publication; Nexyra does not stage full-video playback media. The manifest binds creative revision, hosted-video availability, capability evidence and destination version to a creator approval. Staging or preflight changes that alter what users will see require a new preview and approval. This ticket joins desktop creative records to the durable publication queue.

Primary function: `prod/crates/creator-cloud/src/distribution/ccp2_107.rs::prepare_publication_manifest`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-110 — Schedule bounded publication jobs through a durable outbox](../tickets/CCP2-110.md)

Implement a durable per-destination publication queue with bounded work, explicit prerequisites and honest schedule states. The cloud may dispatch approved image/link promotions after the desktop has completed the required hosted rendition and assets are ready. A scheduled time does not make missing desktop work complete. The pure transition function selects eligible work from persisted job/lease snapshots and returns outbox commands; the actual executor claims, commits and executes them. Preserve successful destinations while an individual destination is delayed or failed.

Primary function: `prod/crates/creator-cloud/src/distribution/ccp2_110.rs::advance_publication_queue`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-111 — Reconcile uncertain publication outcomes and safe retries](../tickets/CCP2-111.md)

Implement reconciliation for publication attempts whose remote outcome is uncertain or whose retry eligibility changed. Timeouts and worker crashes can occur after a provider accepted a post, so failure to receive a response is not proof that no post exists. Use the recorded operation, approved payload and provider-specific supported lookup/status mechanisms to recover known results. If the provider offers no reliable way to resolve uncertainty, keep a visible manual reconciliation state instead of blindly creating another post.

Primary function: `prod/crates/creator-cloud/src/distribution/ccp2_111.rs::reconcile_publication_attempt`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-112 — Implement the LinkedIn organization article-link adapter](../tickets/CCP2-112.md)

Implement the initial LinkedIn organization distribution route as an external article/link post. The approved opening-frame poster, title, description, commentary/CTA and customer-page URL must map to the actual Posts/Images API contract and connected organization role. This is promotional distribution to the customer’s website, not native video upload. The pure adapter prepares validated provider commands and interprets provider observations; the executor must perform the actual image and post exchanges and persist the returned remote identity.

Primary function: `prod/crates/creator-cloud/src/adapters/ccp2_112.rs::plan_linkedin_publication`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-113 — Implement the X static-image and outbound-link adapter](../tickets/CCP2-113.md)

Implement X promotional publication using the reviewed static-image or link format with an explicit customer-page URL. Preserve the approved poster and concise copy while acknowledging that native-image taps and link clicks are different behaviors and provider URL wrapping is outside Nexyra’s control. The adapter must honor current API access/usage entitlements and map actual media/post schemas rather than copying an obsolete endpoint. It produces command plans for the real executor and normalizes only publication operation results.

Primary function: `prod/crates/creator-cloud/src/adapters/ccp2_113.rs::plan_x_publication`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-114 — Implement the Facebook Page outbound-link adapter](../tickets/CCP2-114.md)

Implement Facebook Page promotional link publication with the creator’s approved message and customer URL. Page link posts, photo posts, personal profiles and Groups are distinct routes; this ticket enables the reviewed Page route and does not infer broader access. Provider-native scheduling may be used only when actual capability evidence and accepted responses establish it. The adapter prepares commands for the real Pages transport, stores returned operation identity and preserves preview limitations rather than promising arbitrary thumbnail replacement.

Primary function: `prod/crates/creator-cloud/src/adapters/ccp2_114.rs::plan_facebook_publication`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-115 — Gate TikTok photo publication on supported outbound behavior](../tickets/CCP2-115.md)

Implement the supported TikTok photo-post workflow while keeping outbound acquisition capability explicit. A successful photo publication does not establish that an arbitrary caption URL is clickable or that a prospect can reach the customer page in one step. This adapter uses only the approved static poster, current creator/account settings and the documented photo route. It must leave one-click acquisition unavailable unless actual approved account capability establishes it. Recommended music is disabled for this static promotional workflow; the ticket does not add or generate music.

Primary function: `prod/crates/creator-cloud/src/adapters/ccp2_115.rs::plan_tiktok_photo_publication`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-116 — Implement the approved Reddit publishing route and handoff](../tickets/CCP2-116.md)

Implement Reddit distribution only through the creator’s actually approved programmatic/commercial route, with a structured manual handoff when that route is unavailable. Community-specific link rules and shortener acceptance belong to preflight. The archived research records evolving Reddit access policies, so the implementation must record current approval evidence instead of assuming a legacy public API token remains sufficient. The adapter retains approved creative and destination metadata without collecting native community audience analytics.

Primary function: `prod/crates/creator-cloud/src/adapters/ccp2_116.rs::plan_reddit_publication`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-117 — Implement the official Product Hunt MCP launch workflow](../tickets/CCP2-117.md)

Implement Product Hunt as an official MCP launch adapter, superseding the older blueprint’s manual-only assumption. The provider supports drafting, images, completeness checks, exact previews, submission and later edits/rescheduling through its official OAuth service. Discover and validate the actual tool schemas instead of inventing names or confirmation fields. Bind every consequential action to the exact provider preview and creator confirmation. The primary product link is the real customer destination rather than a Nexyra shortener, so the SDK experiment works without fabricating a redirect observation.

Primary function: `prod/crates/creator-cloud/src/adapters/ccp2_117.rs::advance_product_hunt_launch`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-118 — Register reviewed custom API or MCP adapters](../tickets/CCP2-118.md)

Register a reviewed custom API or MCP adapter behind the same publication interface without pretending arbitrary credentials describe a working provider. The registration declares authentication, reviewed operations, payload schemas, asset handling, outbound-link semantics, status/recovery behavior and policy gates. It must be inert until a trusted administrator has reviewed the exact integration and the connected account passes capability evaluation. This task creates the extensibility contract and actual registration/read/dispatch wiring; it does not execute arbitrary uploaded code or grant remote instructions control over Nexyra.

Primary function: `prod/crates/creator-cloud/src/adapters/ccp2_118.rs::register_custom_adapter`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

## Story-level integration acceptance

- Each child implements its complete tutorial, numbered criteria and actual caller/effect integration; returned plans alone are insufficient.
- Ownership and source/capture relationships remain traceable in the generated catalog; no unknown data is silently filled with fabricated success or identity.
- Durable state and actual Save/Auto-save/snapshot/restore coverage are recorded in the persistence inventory; pending external capabilities remain visibly gated.
- Status and evidence are drawn from leaf records. A Story is not added to the58-task implementation count.
- Existing relevant checks and actual manual/provider evidence are recorded without authoring new tests or claiming human UAT from automatic checks.

## Reporting and readiness

Keep code implementation, account-specific access, measured performance and human acceptance separate. Use the source decisions when older research text conflicts with current instructions. The original 293 baseline remains external and unverified.
