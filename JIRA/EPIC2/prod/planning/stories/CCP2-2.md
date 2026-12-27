# CCP2-2 — Workspace subscription, identity and authorized connections

**Issue type:** Story · **Parent Epic:** CCP2-1

## User story

As a business creator or agency operator, I need this workflow so that a creator or agency can use a paid workspace, separate client boundaries and revocable desktop access while the existing free editor remains available offline.

## Implementation walkthrough

Begin with the workspace/client ownership and role records. Apply subscription events through a reconciled authoritative ledger, deriving entitlements instead of trusting a browser payment return. Device credentials represent Nexyra service access; creator OAuth grants represent a different external account authority. Neither belongs in public embed configuration. Every request must resolve the relevant tenant and actor before it schedules a provider or data action.

A revoked device may no longer call paid endpoints, but its local projects and local export remain usable. Subscription cancellation, provider revocation and deleted workspace data are separate states. A provider reconnect does not grant new permissions silently. Follow a customer operation through the owning endpoint, stored decision and actual enforcement; an authorization helper alone does not finish this story.

## Implementing children in context

The following tutorials are implementation owners. Consult the global dependency order; list order here is thematic, not permission to skip prerequisites.

### [CCP2-101 — Register workspaces, client boundaries and role decisions](../tickets/CCP2-101.md)

Implement the tenant and client boundary used by every paid-cloud operation. The pure entrypoint evaluates one requested workspace or membership change against an authenticated actor and the current persisted revision; it returns a denial or an atomic write/effect plan. A workspace may contain several agency clients, so workspace membership alone must not imply access to every client. This ticket does not implement a new identity provider. Connect the existing authentication boundary and durable executor so an accepted decision actually persists and subsequent requests see it.

Primary function: `prod/crates/creator-cloud/src/workspace/ccp2_101.rs::plan_workspace_change`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-102 — Reconcile monthly subscription and premium entitlements](../tickets/CCP2-102.md)

Implement the monthly workspace-subscription state machine and its premium capability projection. Billing facts come from the selected payment provider’s authenticated records; the desktop cannot enable a plan by sending a paid flag. Pricing, trial/grace periods and cancellation behavior are explicit versioned product configuration because the research established no price points. Reconcile replayed and delayed billing notifications and preserve unrestricted local features. The pure function computes the next ledger/entitlement state; the integration must actually process provider observations and expose the resulting cloud access decision.

Primary function: `prod/crates/creator-cloud/src/workspace/ccp2_102.rs::reconcile_subscription`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-103 — Issue and revoke scoped desktop device credentials](../tickets/CCP2-103.md)

Implement issuance, rotation and revocation of the Nexyra credential used by an installed desktop to access paid cloud capabilities. This is a workspace/device credential, not a social platform credential and not the public website site identifier. Issuance uses an established secure token facility outside the pure function; persistent records retain a verifier or secret-manager reference rather than a reusable plaintext key. A revoked key must stop authorizing future cloud operations while leaving local work intact. Completion includes the actual website issuance and desktop connection flow.

Primary function: `prod/crates/creator-cloud/src/identity/ccp2_103.rs::plan_device_credential_change`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-104 — Manage separate creator OAuth connection lifecycles](../tickets/CCP2-104.md)

Implement independent authorization lifecycles for each creator-owned publishing or business-system account. The Nexyra workspace key cannot substitute for a provider grant. Store provider account identity, actual granted scopes, capabilities and credential references, and make expiry/revocation visible to queued work. OAuth flows use supported provider libraries/protocol implementations at the effect boundary; the pure core validates intent and advances a durable connection state. Product Hunt’s official MCP OAuth connection is supported as a separate transport profile rather than asking the creator for a nonexistent Product Hunt API key.

Primary function: `prod/crates/creator-cloud/src/identity/ccp2_104.rs::plan_creator_connection_change`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

## Story-level integration acceptance

- Each child implements its complete tutorial, numbered criteria and actual caller/effect integration; returned plans alone are insufficient.
- Ownership and source/capture relationships remain traceable in the generated catalog; no unknown data is silently filled with fabricated success or identity.
- Durable state and actual Save/Auto-save/snapshot/restore coverage are recorded in the persistence inventory; pending external capabilities remain visibly gated.
- Status and evidence are drawn from leaf records. A Story is not added to the58-task implementation count.
- Existing relevant checks and actual manual/provider evidence are recorded without authoring new tests or claiming human UAT from automatic checks.

## Reporting and readiness

Keep code implementation, account-specific access, measured performance and human acceptance separate. Use the source decisions when older research text conflicts with current instructions. The original 293 baseline remains external and unverified.
