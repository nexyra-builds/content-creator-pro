# Domain study: Workspace subscription, identity and authorized connections

## Outcome and source interpretation

A creator or agency can use a paid workspace, separate client boundaries and revocable desktop access while the existing free editor remains available offline.

Begin with the workspace/client ownership and role records. Apply subscription events through a reconciled authoritative ledger, deriving entitlements instead of trusting a browser payment return. Device credentials represent Nexyra service access; creator OAuth grants represent a different external account authority. Neither belongs in public embed configuration. Every request must resolve the relevant tenant and actor before it schedules a provider or data action.

A revoked device may no longer call paid endpoints, but its local projects and local export remain usable. Subscription cancellation, provider revocation and deleted workspace data are separate states. A provider reconnect does not grant new permissions silently. Follow a customer operation through the owning endpoint, stored decision and actual enforcement; an authorization helper alone does not finish this story.

## Detailed requirement owners

| Owner | Function | Dependencies |
|---|---|---|
| [CCP2-101](../../prod/planning/tickets/CCP2-101.md) | `plan_workspace_change` | None |
| [CCP2-102](../../prod/planning/tickets/CCP2-102.md) | `reconcile_subscription` | CCP2-101 |
| [CCP2-103](../../prod/planning/tickets/CCP2-103.md) | `plan_device_credential_change` | CCP2-101, CCP2-102 |
| [CCP2-104](../../prod/planning/tickets/CCP2-104.md) | `plan_creator_connection_change` | CCP2-101 |

## Durable-state and failure boundaries

### CCP2-101

Planned state: workspace_membership_v1. Actual persistence is unimplemented in this scaffold.

- Actor selects a client outside the allowed workspace: Deny without leaking that client’s existence or scheduling any writes.
- Expected revision is stale: Return Conflict with a refresh instruction and retain the current authoritative state.

### CCP2-102

Planned state: workspace_subscription_v1. Actual persistence is unimplemented in this scaffold.

- Provider verification or workspace mapping fails: Reject the callback and keep existing entitlement unchanged; retain a redacted reason.
- Out-of-order notification conflicts with current state: Require an authoritative provider read and show pending reconciliation.

### CCP2-103

Planned state: desktop_credential_v1. Actual persistence is unimplemented in this scaffold.

- Requested scopes exceed actor or client access: Deny and emit no generation effect.
- Secret delivery is interrupted: Keep the operation visible and require safe reissue; never reveal stored plaintext.

### CCP2-104

Planned state: creator_connection_v1. Actual persistence is unimplemented in this scaffold.

- Callback state or redirect validation fails: Reject through the trusted callback boundary and leave the connection unconnected.
- Granted scope is narrower than requested: Persist actual grants and display ScopeInsufficient; do not fabricate readiness.

## Original sources to consult

- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ## 1. The decision this measurement system must support: Free desktop workflow remains separate
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### Common event envelope: Tenant and site references must remain distinct
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### Scope retained from the requirements: Corrected Product Hunt official MCP route
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 13. Premium economics are hypotheses to test: Per-workspace subscription, actual costs and paid-flow restrictions
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: Separate scopes authorize channel/Page actions
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Cloud modules and durable records: Billing and entitlement records
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Cloud modules and durable records: Connection registry and credentials
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Cloud modules and durable records: Revocable role-scoped device keys
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Cloud modules and durable records: Workspace, tenant/client and role-scoped responsibilities
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### GA-style website installation: Public site ID must not expose paid API credentials
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Service responsiveness and resilience: Credential redaction, key rotation and tenant isolation

## Completion boundary

The mapped Rust function is only the primary owner. The tutorial handoff identifies actual server, browser, desktop or provider wiring. Every acceptance criterion must be satisfied with actual implementation and relevant existing-check evidence; a source stub, plan or build is not the user outcome. Keep account approvals and human qualification honest.
