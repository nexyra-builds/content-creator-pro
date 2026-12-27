# CCP2-3 — Immutable source creative, transcript mapping and direct video hosting

**Issue type:** Story · **Parent Epic:** CCP2-1

## User story

As a business creator or agency operator, I need this workflow so that a creator approves a frozen local revision, maps its transcript/features to exported renditions, and uploads video directly to the selected YouTube account.

## Implementation walkthrough

Treat source files, export revisions, promotional images and uploaded rendition references as different objects. Preserve source-to-export interval mapping across trims, cuts and rate changes. The direct upload flow records acknowledged progress and resumes from authoritative provider state. Upload acceptance is distinct from provider processing and actual embed availability. The cloud may hold metadata and poster assets, never the full video stream.

Trace a desktop revision from approval through export metadata, resumable transfer, processing reconciliation and the hosted reference used by an experiment. Preserve earlier revisions and explicitly handle replaced, unavailable or rejected hosted assets. The source feature registry supports exact future edits without assuming any derived feature caused a sale.

## Implementing children in context

The following tutorials are implementation owners. Consult the global dependency order; list order here is thematic, not permission to skip prerequisites.

### [CCP2-106 — Register immutable approved creative and campaign revisions](../tickets/CCP2-106.md)

Register immutable campaign, offer and creative revisions from the desktop so publication and experimentation can refer to exact authored content. The campaign names the business goal and destination; the creative revision records the poster, title, description, CTA and full-video rendition separately. Preserve source-to-render lineage rather than treating a video GUID as the entire campaign. The pure bridge prepares cloud registration and local persistence plans, while the existing project Save/Auto-save/history path must retain the authored fields and required static assets.

Primary function: `prod/crates/creator-desktop-bridge/src/creative/ccp2_106.rs::prepare_creative_registration`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-108 — Plan direct resumable desktop uploads to YouTube](../tickets/CCP2-108.md)

Implement the desktop-owned resumable upload workflow for a frozen full-video rendition and its creator-authorized YouTube account. Video bytes travel from the desktop to YouTube; Nexyra cloud receives operation metadata and hosted-asset references only. The pure core decides the next upload action from the local manifest, actual provider progress and cancellation/budget context. The desktop effect port performs supported upload requests and persists resumable state. This task must connect to the existing export path without replacing its atomic output guarantees.

Primary function: `prod/crates/creator-desktop-bridge/src/youtube/ccp2_108.rs::advance_youtube_upload`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-109 — Reconcile hosted rendition processing and availability](../tickets/CCP2-109.md)

Reconcile the difference between an accepted YouTube upload and a usable hosted rendition on the customer’s page. Processing, availability, visibility, scheduling and later removal are separate states. The pure function interprets authorized provider observations against the exact upload/rendition record and decides when promotion prerequisites are satisfied. It must preserve public/unlisted/private intent, explain limitations and prevent a replacement video from inheriting the old rendition’s measurement identity.

Primary function: `prod/crates/creator-desktop-bridge/src/youtube/ccp2_109.rs::reconcile_youtube_rendition`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-121 — Map creator transcripts and measured features to frozen renditions](../tickets/CCP2-121.md)

Build the reproducible bridge between creator-owned source material and an approved exported rendition. The mapped pure function validates transcript timings, edit spans and measured content descriptors, then returns an immutable mapping and planned persistence changes. It does not transcribe platform content, infer viewer behavior or claim that a semantic feature caused an outcome. Completion requires the desktop export-registration caller to supply the actual frozen project revision and to persist the resulting manifest with that rendition.

Primary function: `prod/crates/creator-desktop-bridge/src/creative/ccp2_121.rs::map_source_features`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

## Story-level integration acceptance

- Each child implements its complete tutorial, numbered criteria and actual caller/effect integration; returned plans alone are insufficient.
- Ownership and source/capture relationships remain traceable in the generated catalog; no unknown data is silently filled with fabricated success or identity.
- Durable state and actual Save/Auto-save/snapshot/restore coverage are recorded in the persistence inventory; pending external capabilities remain visibly gated.
- Status and evidence are drawn from leaf records. A Story is not added to the58-task implementation count.
- Existing relevant checks and actual manual/provider evidence are recorded without authoring new tests or claiming human UAT from automatic checks.

## Reporting and readiness

Keep code implementation, account-specific access, measured performance and human acceptance separate. Use the source decisions when older research text conflicts with current instructions. The original 293 baseline remains external and unverified.
