# Execution order and dependency contracts

The original 293-ticket gate is external and unverified. This order is for the new Phase 2 implementation after that gate is satisfied. Planning/scaffold preparation is already authorized. Local IDs are not remote Jira keys.

## Dependency order

The order below is a topological order of hard implementation prerequisites. Tutorials separately name integration partners; a handshake between components is not automatically a circular build prerequisite. Conditional provider/data gates remain applicable even after prerequisites are implemented.

| Order | Task | Story | Prerequisites |
|---:|---|---|---|
| 1 | [CCP2-101 — Register workspaces, client boundaries and role decisions](../prod/planning/tickets/CCP2-101.md) | CCP2-2 | Declared shared contracts |
| 2 | [CCP2-102 — Reconcile monthly subscription and premium entitlements](../prod/planning/tickets/CCP2-102.md) | CCP2-2 | CCP2-101 |
| 3 | [CCP2-103 — Issue and revoke scoped desktop device credentials](../prod/planning/tickets/CCP2-103.md) | CCP2-2 | CCP2-101, CCP2-102 |
| 4 | [CCP2-104 — Manage separate creator OAuth connection lifecycles](../prod/planning/tickets/CCP2-104.md) | CCP2-2 | CCP2-101 |
| 5 | [CCP2-105 — Validate adapter capabilities, provider schemas and access gates](../prod/planning/tickets/CCP2-105.md) | CCP2-4 | CCP2-104 |
| 6 | [CCP2-106 — Register immutable approved creative and campaign revisions](../prod/planning/tickets/CCP2-106.md) | CCP2-3 | CCP2-101 |
| 7 | [CCP2-108 — Plan direct resumable desktop uploads to YouTube](../prod/planning/tickets/CCP2-108.md) | CCP2-3 | CCP2-103, CCP2-104, CCP2-105, CCP2-106 |
| 8 | [CCP2-109 — Reconcile hosted rendition processing and availability](../prod/planning/tickets/CCP2-109.md) | CCP2-3 | CCP2-108 |
| 9 | [CCP2-118 — Register reviewed custom API or MCP adapters](../prod/planning/tickets/CCP2-118.md) | CCP2-4 | CCP2-104, CCP2-105 |
| 10 | [CCP2-119 — Register verified domains and versioned customer destinations](../prod/planning/tickets/CCP2-119.md) | CCP2-5 | CCP2-101 |
| 11 | [CCP2-107 — Stage static posters and freeze publication approval manifests](../prod/planning/tickets/CCP2-107.md) | CCP2-4 | CCP2-105, CCP2-106, CCP2-119 |
| 12 | [CCP2-110 — Schedule bounded publication jobs through a durable outbox](../prod/planning/tickets/CCP2-110.md) | CCP2-4 | CCP2-107, CCP2-109 |
| 13 | [CCP2-111 — Reconcile uncertain publication outcomes and safe retries](../prod/planning/tickets/CCP2-111.md) | CCP2-4 | CCP2-110 |
| 14 | [CCP2-115 — Gate TikTok photo publication on supported outbound behavior](../prod/planning/tickets/CCP2-115.md) | CCP2-4 | CCP2-105, CCP2-107, CCP2-110, CCP2-111 |
| 15 | [CCP2-116 — Implement the approved Reddit publishing route and handoff](../prod/planning/tickets/CCP2-116.md) | CCP2-4 | CCP2-105, CCP2-107, CCP2-110, CCP2-111, CCP2-119 |
| 16 | [CCP2-117 — Implement the official Product Hunt MCP launch workflow](../prod/planning/tickets/CCP2-117.md) | CCP2-4 | CCP2-104, CCP2-105, CCP2-107, CCP2-110, CCP2-111, CCP2-119 |
| 17 | [CCP2-120 — Resolve placement shortlinks and preserve direct-route attribution](../prod/planning/tickets/CCP2-120.md) | CCP2-5 | CCP2-106, CCP2-119 |
| 18 | [CCP2-112 — Implement the LinkedIn organization article-link adapter](../prod/planning/tickets/CCP2-112.md) | CCP2-4 | CCP2-105, CCP2-107, CCP2-110, CCP2-111, CCP2-120 |
| 19 | [CCP2-113 — Implement the X static-image and outbound-link adapter](../prod/planning/tickets/CCP2-113.md) | CCP2-4 | CCP2-105, CCP2-107, CCP2-110, CCP2-111, CCP2-120 |
| 20 | [CCP2-114 — Implement the Facebook Page outbound-link adapter](../prod/planning/tickets/CCP2-114.md) | CCP2-4 | CCP2-105, CCP2-107, CCP2-110, CCP2-111, CCP2-120 |
| 21 | [CCP2-121 — Map creator transcripts and measured features to frozen renditions](../prod/planning/tickets/CCP2-121.md) | CCP2-3 | CCP2-106 |
| 22 | [CCP2-124 — Normalize canonical event envelopes and source classifications](../prod/planning/tickets/CCP2-124.md) | CCP2-6 | CCP2-101 |
| 23 | [CCP2-122 — Initialize the public website SDK and consent-aware configuration](../prod/planning/tickets/CCP2-122.md) | CCP2-5 | CCP2-119, CCP2-124 |
| 24 | [CCP2-123 — Capture owned-page exposures, CTAs and meaningful interactions](../prod/planning/tickets/CCP2-123.md) | CCP2-5 | CCP2-122, CCP2-124 |
| 25 | [CCP2-125 — Ingest bounded event batches with durable deduplication](../prod/planning/tickets/CCP2-125.md) | CCP2-6 | CCP2-124 |
| 26 | [CCP2-126 — Enforce schema evolution, correction lineage and quarantine](../prod/planning/tickets/CCP2-126.md) | CCP2-6 | CCP2-124 |
| 27 | [CCP2-127 — Freeze experiment eligibility, treatment and analysis specifications](../prod/planning/tickets/CCP2-127.md) | CCP2-7 | CCP2-106, CCP2-109, CCP2-124 |
| 28 | [CCP2-128 — Create transactional sticky weighted experiment assignments](../prod/planning/tickets/CCP2-128.md) | CCP2-7 | CCP2-122, CCP2-127 |
| 29 | [CCP2-129 — Record actual treatment delivery, fallback and crossover](../prod/planning/tickets/CCP2-129.md) | CCP2-7 | CCP2-123, CCP2-128 |
| 30 | [CCP2-135 — Create share links and record incomplete referral lineage](../prod/planning/tickets/CCP2-135.md) | CCP2-8 | CCP2-119, CCP2-120, CCP2-122, CCP2-123 |
| 31 | [CCP2-137 — Run optional adjacent nonblocking questions with explicit clocks](../prod/planning/tickets/CCP2-137.md) | CCP2-8 | CCP2-122, CCP2-123, CCP2-127 |
| 32 | [CCP2-138 — Evaluate customer watch-page discoverability and metadata](../prod/planning/tickets/CCP2-138.md) | CCP2-10 | CCP2-106, CCP2-109, CCP2-119 |
| 33 | [CCP2-139 — Ingest Search Console aggregates with correct scope and intervals](../prod/planning/tickets/CCP2-139.md) | CCP2-10 | CCP2-104, CCP2-119, CCP2-124 |
| 34 | [CCP2-140 — Produce evidence-labeled search demand and topic candidates](../prod/planning/tickets/CCP2-140.md) | CCP2-10 | CCP2-121, CCP2-138, CCP2-139 |
| 35 | [CCP2-141 — Normalize authoritative business outcomes and financial corrections](../prod/planning/tickets/CCP2-141.md) | CCP2-9 | CCP2-101, CCP2-104, CCP2-124, CCP2-126 |
| 36 | [CCP2-142 — Link existing authorized identities to original assignments](../prod/planning/tickets/CCP2-142.md) | CCP2-9 | CCP2-101, CCP2-128, CCP2-141 |
| 37 | [CCP2-130 — Assemble original-assignment cohorts and outcome maturity](../prod/planning/tickets/CCP2-130.md) | CCP2-7 | CCP2-128, CCP2-129, CCP2-141, CCP2-142 |
| 38 | [CCP2-132 — Gate experiment decisions on allocation and observation quality](../prod/planning/tickets/CCP2-132.md) | CCP2-7 | CCP2-127, CCP2-128, CCP2-129, CCP2-130 |
| 39 | [CCP2-131 — Estimate declared treatment effects and uncertainty](../prod/planning/tickets/CCP2-131.md) | CCP2-7 | CCP2-127, CCP2-130, CCP2-132 |
| 40 | [CCP2-136 — Aggregate referred outcomes using declared interference rules](../prod/planning/tickets/CCP2-136.md) | CCP2-8 | CCP2-130, CCP2-135, CCP2-141, CCP2-142 |
| 41 | [CCP2-143 — Classify first-time paying customers without duplicating buyers](../prod/planning/tickets/CCP2-143.md) | CCP2-9 | CCP2-141, CCP2-142 |
| 42 | [CCP2-144 — Track booking, trial, activation and subscription lifecycles](../prod/planning/tickets/CCP2-144.md) | CCP2-9 | CCP2-141, CCP2-142 |
| 43 | [CCP2-145 — Compute receipts, contribution and explicit campaign costs](../prod/planning/tickets/CCP2-145.md) | CCP2-9 | CCP2-141, CCP2-143, CCP2-144 |
| 44 | [CCP2-146 — Synchronize HubSpot objects, associations and approved changes](../prod/planning/tickets/CCP2-146.md) | CCP2-9 | CCP2-104, CCP2-105, CCP2-141, CCP2-142 |
| 45 | [CCP2-147 — Deliver Mailchimp events for existing eligible audience members](../prod/planning/tickets/CCP2-147.md) | CCP2-9 | CCP2-104, CCP2-105, CCP2-141, CCP2-142, CCP2-144 |
| 46 | [CCP2-148 — Build versioned KPI and branched-funnel report projections](../prod/planning/tickets/CCP2-148.md) | CCP2-12 | CCP2-123, CCP2-130, CCP2-131, CCP2-132, CCP2-145 |
| 47 | [CCP2-154 — Integrate revocable desktop service access and offline behavior](../prod/planning/tickets/CCP2-154.md) | CCP2-12 | CCP2-102, CCP2-103, CCP2-104 |
| 48 | [CCP2-153 — Synchronize desktop report caches and evidence views](../prod/planning/tickets/CCP2-153.md) | CCP2-12 | CCP2-148, CCP2-154 |
| 49 | [CCP2-155 — Version project and service state with migration and deletion coverage](../prod/planning/tickets/CCP2-155.md) | CCP2-13 | CCP2-101, CCP2-124, CCP2-126 |
| 50 | [CCP2-157 — Enforce tenant, retention and export permissions across data paths](../prod/planning/tickets/CCP2-157.md) | CCP2-13 | CCP2-101, CCP2-104, CCP2-124 |
| 51 | [CCP2-133 — Enforce exact player-data collection and use permissions](../prod/planning/tickets/CCP2-133.md) | CCP2-6 | CCP2-104, CCP2-105, CCP2-157 |
| 52 | [CCP2-134 — Map permitted player observations to source intervals with uncertainty](../prod/planning/tickets/CCP2-134.md) | CCP2-6 | CCP2-121, CCP2-129, CCP2-133 |
| 53 | [CCP2-149 — Assemble permission-filtered evidence for recommendations](../prod/planning/tickets/CCP2-149.md) | CCP2-11 | CCP2-121, CCP2-148, CCP2-157 |
| 54 | [CCP2-150 — Generate and validate exact actionable AI recommendations](../prod/planning/tickets/CCP2-150.md) | CCP2-11 | CCP2-149 |
| 55 | [CCP2-151 — Preview and apply reversible source-mapped desktop edits](../prod/planning/tickets/CCP2-151.md) | CCP2-11 | CCP2-106, CCP2-121, CCP2-150 |
| 56 | [CCP2-152 — Preserve recommendation, experiment and adoption history](../prod/planning/tickets/CCP2-152.md) | CCP2-11 | CCP2-127, CCP2-150, CCP2-151 |
| 57 | [CCP2-156 — Execute bounded effects with durable recovery and health evidence](../prod/planning/tickets/CCP2-156.md) | CCP2-13 | CCP2-101, CCP2-103, CCP2-104, CCP2-124, CCP2-155, CCP2-157 |
| 58 | [CCP2-158 — Evaluate Phase 2 release gates, deployment and pilot evidence](../prod/planning/tickets/CCP2-158.md) | CCP2-13 | CCP2-148, CCP2-151, CCP2-152, CCP2-153, CCP2-154, CCP2-155, CCP2-156, CCP2-157 |

## Parallel-ready layers

A layer is a dependency opportunity, not a worker-count recommendation. Keep workspace, file ownership, provider budgets and resource limits intact.

- Layer 1: CCP2-101
- Layer 2: CCP2-102, CCP2-104, CCP2-106, CCP2-119, CCP2-124
- Layer 3: CCP2-103, CCP2-105, CCP2-120, CCP2-121, CCP2-122, CCP2-125, CCP2-126, CCP2-139, CCP2-157
- Layer 4: CCP2-107, CCP2-108, CCP2-118, CCP2-123, CCP2-133, CCP2-141, CCP2-154, CCP2-155
- Layer 5: CCP2-109, CCP2-135, CCP2-156
- Layer 6: CCP2-110, CCP2-127, CCP2-138
- Layer 7: CCP2-111, CCP2-128, CCP2-137, CCP2-140
- Layer 8: CCP2-112, CCP2-113, CCP2-114, CCP2-115, CCP2-116, CCP2-117, CCP2-129, CCP2-142
- Layer 9: CCP2-130, CCP2-134, CCP2-143, CCP2-144, CCP2-146
- Layer 10: CCP2-132, CCP2-136, CCP2-145, CCP2-147
- Layer 11: CCP2-131
- Layer 12: CCP2-148
- Layer 13: CCP2-149, CCP2-153
- Layer 14: CCP2-150
- Layer 15: CCP2-151
- Layer 16: CCP2-152
- Layer 17: CCP2-158

## Core vertical slice

Follow the prerequisites for workspace/authorization, frozen creative, direct host upload, one supported promotional route, verified destination, installed SDK, stable assignment, authoritative payment, cohort/quality/result, evidence packet and exact desktop edit. Add optional referrals, questions and SEO through their own capability and source contracts. Do not label that first slice as completion of every destination or all 58 tasks.
