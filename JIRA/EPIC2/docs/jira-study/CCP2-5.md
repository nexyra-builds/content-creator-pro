# Domain study: Customer destinations, shortlinks and installed website experience

## Outcome and source interpretation

A prospect follows an approved placement link to the customer page, sees the intended video experience and can immediately take the existing business action.

Verify destination ownership, freeze route versions and preserve original placement separately from website embed placement. The resolver returns a redirect; it does not inject scripts. Install the public-site SDK and consent-aware initialization before collecting independent events or assigning an eligible visitor. Own-DOM callbacks report configured exposures and actions, while official iframe playback remains a separate interface.

Trace redirect request, served redirect, actual arrival, configuration, owned element and CTA events separately. Scanners, absent SDK, lost tokens and direct Product Hunt routes produce incomplete attribution rather than fabricated identity. Browser/WASM bindings, bounded delivery and accessible fallbacks are required integration work, not fulfilled by a Rust state function alone.

## Detailed requirement owners

| Owner | Function | Dependencies |
|---|---|---|
| [CCP2-119](../../prod/planning/tickets/CCP2-119.md) | `plan_destination_registration` | CCP2-101 |
| [CCP2-120](../../prod/planning/tickets/CCP2-120.md) | `resolve_campaign_route` | CCP2-106, CCP2-119 |
| [CCP2-122](../../prod/planning/tickets/CCP2-122.md) | `initialize_website_session` | CCP2-119, CCP2-124 |
| [CCP2-123](../../prod/planning/tickets/CCP2-123.md) | `observe_owned_page_action` | CCP2-122, CCP2-124 |

## Durable-state and failure boundaries

### CCP2-119

Planned state: customer_site_destination_v1. Actual persistence is unimplemented in this scaffold.

- URL has unsupported scheme, credentials or disallowed target behavior: Reject with a sanitized field-specific reason and emit no route.
- Domain verification is missing or stale: Keep pending/expired state and block new approved routing until resolved.

### CCP2-120

Planned state: placement_route_observation_v1. Actual persistence is unimplemented in this scaffold.

- Token is unknown, revoked or points to an invalid destination: Return the explicit configured unavailable result; never redirect to a requester-supplied fallback.
- Analytics persistence is unavailable: Serve a safely resolved approved route where policy permits and expose telemetry loss; do not invent recorded events.

### CCP2-122

Planned state: website_bootstrap_state. Actual persistence is unimplemented in this scaffold.

- Configuration timeout or SDK dependency unavailable: Enter Degraded with explicit coverage status; keep normal page/CTA operation.
- Consent changes while a request is in flight: Invalidate the generation and reject stale completion before collection or storage.

### CCP2-123

Planned state: owned_element_observation. Actual persistence is unimplemented in this scaffold.

- Unknown element or content/layout revision: Reject the observation with a bounded diagnostic; never assign it to a convenient current element.
- Hidden document or missing callbacks: Break the exposure interval according to policy and preserve an observation gap.

## Original sources to consult

- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-017: Initialization coverage boundary.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-087: Meaningful interactions remain requested actions.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### A. Publishing and acquisition — P0: Acquisition records and direct-link exception
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — B. Independent website experience — P0: Common initializer and configured rendition records.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — B. Independent website experience — P0: Own-DOM exposure/action definitions and interpretation.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Cloud modules and durable records: Domain verification and destination-version history
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### GA-style website installation: Public site identifier and installed customer integration
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Lifecycle and failure handling: Redirect, arrival and playback are different observations
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### What a short URL can do: Approved customer destinations and opaque routing
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### What a short URL can do: Opaque placement/click tokens and customer-page redirection
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — GA-style website installation: Public site ID, async install, consent integration and accessible fallback.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — One SDK and adapter contract across destinations: Owned-page heatmaps with explicit coverage.

## Completion boundary

The mapped Rust function is only the primary owner. The tutorial handoff identifies actual server, browser, desktop or provider wiring. Every acceptance criterion must be satisfied with actual implementation and relevant existing-check evidence; a source stub, plan or build is not the user outcome. Keep account approvals and human qualification honest.
