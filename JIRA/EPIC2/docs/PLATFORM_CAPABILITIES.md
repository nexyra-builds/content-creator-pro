# Selected platform capabilities and implementation gates

**Documentation review date:** 2026-12-26. This is a planning matrix, not evidence of Nexyra app approval or a connected customer's entitlement. All runtime adapters are pending implementation. Revalidate actual schemas, access and policy evidence when connecting an account and before an incompatible scheduled mutation.

## Common adapter contract

Keep creator-account authorization separate from the Nexyra desktop credential and public website site ID. Evaluate each operation as Supported, Unsupported, ApprovalRequired or AccountDependent using the actual account, reviewed schema and evidence date. Record exact approval, operation intent, returned remote identity and uncertainty. A lost response may follow a successful write: use documented status/idempotency behavior, or hold for human review when safe automatic recovery cannot be established.

Social adapters collect publication/status/URL metadata only. Full video upload is the separate desktop-to-YouTube hosting path. Customer-page analytics and Search Console use their own authorized data contracts. No destination automatically gains native audience analytics because publication works.

## Provider matrix

| Provider and task | Selected format | Authorization/discovery and access gate | Result and uncertain retry behavior |
|---|---|---|---|
| **YouTube — CCP2-108–109** | Complete frozen rendition uploaded directly from desktop; official embed on customer page. | Creator OAuth and actual upload scope; reviewed upload/media/status contract and paid-flow policy review. Persist resumable session safely and distinguish accepted upload from processing/readiness. | Resume from provider-confirmed progress, query after an interrupted transfer and retain actual video ID. Never restart blindly when completion is uncertain. Promotion waits for the required rendition availability. [Y1, Y2] |
| **LinkedIn — CCP2-112** | Organization article/link post with approved commentary/CTA, title, description, thumbnail and customer URL. | Actual organization role and publishing grant; pinned supported Posts/Images version. Article metadata is explicit, and the thumbnail uses an actual uploaded Image URN. | Store returned post identity and operational status. Reconcile through supported reads before retrying uncertain creation; lack of access stays visible. No personal-profile fallback. [L1] |
| **X — CCP2-113** | Approved static image with concise copy and explicit customer URL, or a separately verified link format. | Actual authenticated account, current API entitlement and reviewed media/create schema. Current create documentation accepts uploaded media IDs; supported formats and limits must come from that profile. | Store actual media/post IDs and expiry. Native-image taps and outbound link actions are distinct. Unknown create outcome enters shared reconciliation; no undocumented idempotency guarantee. [X1] |
| **Facebook Pages — CCP2-114** | Page link post with approved message and customer URL. | Facebook Login/Page access and required Page tasks/permissions for the chosen route; current Pages schema. Personal profiles, Groups and photo posts are separate capabilities. | A returned ID establishes the provider operation result; native scheduling is separate from cloud staging. Resolve uncertainty through supported operational reads. Cancellation of a cloud job does not by itself cancel a remote scheduled post. [F1] |
| **TikTok — CCP2-115** | Static photo publication or supported creator-completed draft, subject to the actual account. | Query actual creator settings and use the supported photo profile. Direct/draft scope and account approval differ. Photo-fetch URLs require the provider's verified-domain/prefix conditions. | Persist actual publish handle and reconcile status. Set `auto_add_music=false`. Photo publication does not establish a clickable per-post customer URL; outbound capability remains separately gated and honestly described. [T1] |
| **Reddit — CCP2-116** | Approved relevant link format for the target community, or structured manual handoff. | Current explicit programmatic/commercial approval and community constraints. The official policy limits external automation to approved uses; the announced public API migration makes an assumed new legacy route unsuitable. | Use only the actually approved operation/read contract. Without a reliable route, produce a manual package and record human-reported versus verified publication distinctly. Do not auto-repost uncertain submission or bypass approval. [R1, R2] |
| **Product Hunt — CCP2-117** | Official MCP launch workflow with approved images, product wording and direct product destination. | Official remote MCP OAuth; discover actual tool schemas. The provider documents draft/images/readiness/preview/submit and later edit/reschedule. Primary product links should be direct. | Show the exact preview and obtain creator confirmation for submission/edit/reschedule. Store actual launch ID/URL/state and reconcile before uncertain retry; no tool names or confirmation-token/idempotency fields are assumed. [P1, P2] |
| **Reviewed custom adapter — CCP2-118** | Only the explicitly reviewed API/MCP format and outbound route. | Requires actual authentication profile, schemas, permitted origins, account evidence, implemented transport and review. A supplied API key alone is insufficient. | Declare actual mutation/read/confirmation/recovery semantics. Missing execution or approval leaves registration disabled. Remote instructions cannot expand permissions or trigger unrelated actions. |

## YouTube player analysis is a separate permission decision

Hosting/embedding support does not authorize every proposed metric. YouTube's Developer Policies include a baseline derived-metric restriction and a separately applied-for additional permission route. Record exact allowed collection, derivation, retention, CRM joins and AI use before enabling conditional player analysis. Independent website outcomes remain separately labeled. Controls and player customization stay within the official interface; neither a shortlink nor parent-page script gives Nexyra access to arbitrary cross-origin player DOM. [Y3]

## Official references checked

The URLs below were opened during this package review. They establish documented interfaces or policy statements, not granted permissions for an actual Nexyra deployment. Product Hunt's concrete live tool schemas and all providers' live account rights remain unverified until an authorized connection is evaluated.

| ID | Official URL |
|---|---|
| Y1 | [YouTube videos.insert](https://developers.google.com/youtube/data/reference/rest/v3/videos/insert) |
| Y2 | [YouTube resumable uploads](https://developers.google.com/youtube/data/guides/using_resumable_upload_protocol) |
| Y3 | [YouTube Developer Policies](https://developers.google.com/youtube/terms/developer-policies) |
| L1 | [LinkedIn Posts API](https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/posts-api?view=li-lms-2026-11) |
| X1 | [X Create or Edit Post](https://docs.x.com/x-api/posts/create-post) |
| F1 | [Meta Pages API posts](https://developers.facebook.com/documentation/pages-api/posts) |
| T1 | [TikTok photo posting](https://developers.tiktok.com/docs/en/content-posting-api-reference-photo-post) |
| R1 | [Reddit Responsible Builder Policy](https://support.reddithelp.com/hc/en-us/articles/42728983564564-Responsible-Builder-Policy) |
| R2 | [Reddit October 8, 2026 changelog and API migration](https://support.reddithelp.com/hc/en-us/articles/54353370049684-Changelog-October-8-2026) |
| P1 | [Product Hunt official MCP documentation](https://www.producthunt.com/mcp/install.md) |
| P2 | [Product Hunt product-page launch guide](https://help.producthunt.com/en/articles/17834537-4-build-your-product-page) |

Preserve the original provider statements in the source archive. The Product Hunt manual-only assumption is explicitly superseded by source decision D-003; the corrected adapter does not alter its direct-URL boundary. No native audience collection, video hosting service, DRM implementation or guarantee of outbound clickability is introduced by this matrix.

