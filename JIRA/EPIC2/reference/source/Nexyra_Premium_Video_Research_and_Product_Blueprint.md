# Nexyra Content Creator Pro: Premium Video Research and Product Blueprint

**Research date: 26 December 2026. Status: product discovery before Jira.** This document combines current official documentation, dated firsthand customer reports, and proposed product decisions. It does not establish measured demand, implementation readiness, provider approval, or guaranteed performance improvement.

**Phase gate:** this belongs in a separate future Phase 2 epic. Implementation starts only after the original 293 tickets are code complete, working end to end, and accepted against the existing HPC, near-real-time, enterprise production requirements. Research can proceed now; this document creates no epic or tickets and does not change that gate.

**Final distribution decision:** the full video is uploaded directly from the desktop to YouTube and embedded on the customer's own website or blog. Promotional auto-publishing targets supported social sites other than YouTube. Each promotional payload contains **(1) the opening frame as a static image with a central play-icon watermark, (2) a title, (3) a description, and (4) a call to action with a placement-specific short URL**. The URL records a redirect and takes the prospect to the customer's video page. The installed website SDK captures the permitted website/video experience and business funnel. A platform that requires a direct URL receives that URL instead. Native video syndication and teasers are outside the selected scope.

**Measurement scope:** no native social-platform impressions, views, likes, shares, audience tracking or performance-reporting integrations are required. Social APIs serve publishing, operational status and post-URL retrieval. Measurement begins at Nexyra's redirect and continues on the customer's website and existing authorized business systems. Search Console may supply aggregate SEO evidence for that customer's website. YouTube player signals observed within the customer page remain subject to the host's documented interface and data-use rules.

**Final optimization decision:** intro-frame type, title, description and CTA are separately versioned and testable. The plan distinguishes a randomized experiment from an observational comparison of organic posts. Website conversion is the primary outcome. YouTube's standard controls can be hidden with documented settings, but this does not make the player exit-proof or grant unrestricted playback-to-CRM analytics.

**Core video A/B mechanism:** the website embed requests experiment configuration from Nexyra. The server assigns the eligible visitor to A or B using a configured allocation, such as 30%/70%, and returns the corresponding YouTube video ID. The embed loads that version directly. Nexyra compares its own website/business outcomes by stored assignment; YouTube-native performance statistics are unnecessary for this experiment.

**Reading guide:** Sections 4–5 specify the final distribution journey; 6–8 define measurement and experiments; 9–11 cover recommendations, SEO and CRM; 12 defines the architecture; 16 gives the sequenced build plan and acceptance evidence. Sections 2–3 and 14 distinguish customer evidence from hypotheses still requiring a pilot.

## 1. The product decision

Nexyra's proposed premium value is to help a business creator answer **what to publish next, what to change in the current video or offer, and whether that decision improved a meaningful business outcome**. The useful deliverable is a specific next-video brief or reviewable source revision, with a distribution plan and an honest evaluation—not merely another set of counters.

The intended workflow starts with a customer, question, offer, and next action. Nexyra edits locally, uploads the full video directly to YouTube, distributes approved image/link promotions to other supported social sites, connects placement-specific shortlinks to the customer's instrumented website, and evaluates permitted first-party evidence. ChatGPT helps turn that evidence into a concrete decision. Qualified enquiries, attended bookings, activated trials, repeat purchases, and contribution are the business outcomes; which one matters depends on the customer's offer.

**Excluded scope: Nexyra video hosting, proxying, streaming, DRM, new email/lead-capture forms, mandatory visitor login, and new visitor identity/OAuth prompts.** All playback uses official platform embeds. The optional, non-identifying multiple-choice question in Section 8 is the user's explicit exception. Publishing-account authorization and an optional creator-facing ChatGPT connection are separate from visitor identification.

This constraint creates a real tradeoff. Nexyra can use social platforms for distribution and YouTube for hosting while keeping the business destination and its independent conversion analytics central. The hosted player's customization and permitted telemetry still limit video-segment analysis. Publishing to a social site does not require measuring its native audience.

The premium hypothesis is an integrated decision loop: **business context → exact creative revision → reliable publication → measurable owned-site action → credible learning → next creative decision**. Its value must be demonstrated against the customer's current tools, including Wistia's present capabilities. The research does not justify saying that the category lacks AI, editing, testing, CRM connections, or revenue attribution.

## 2. Whose work should improve?

Prioritize businesses with recurring offers, existing customer actions on their website, and a maintained outcome source. Channel growth for advertising income is a different job from selling a service or product. A large audience with no relevant offer may be less suitable than a smaller audience with a clear buying question.

| Business job | Useful video and existing next action | Business evidence | Decision Nexyra should help make |
|---|---|---|---|
| Consultant or specialist service | Explain a problem; link to the existing booking process. | Suitable bookings, attendance, accepted proposals. | Which promise attracts appropriate clients, and which objection should the next video address? |
| B2B software | Demonstrate one workflow; link to existing trial or demo access. | Activated trials, qualified meetings, CRM opportunities. | Does the demonstration make the value clear enough for the intended user? |
| Product brand | Explain fit, use, or comparison; link to the existing product/checkout page. | Orders, returns, variable costs, repeat purchases. | Which explanation improves purchase quality and contribution? |
| Agency serving business clients | Coordinate approved variants, platforms, destinations, and reporting. | Publication success, decision time, client outcomes. | Which revision should be approved and where should effort be spent next? |

These are candidate segments, not validated personas. A customer without a maintained CRM can still benefit from clearer publication and an anonymous website funnel. A customer with too few outcomes for experiments may value exact edits and better decisions before statistical optimization.

The first useful screen should answer: “What is the next action worth taking?” It should show the audience and offer, the strongest available evidence, one prioritized recommendation, and the expected cost or effort. Detailed heatmaps and reporting support that decision rather than requiring the creator to interpret every chart unaided.

## 3. Current competition and firsthand customer evidence

### Wistia is a substantial baseline

Wistia currently lists **Business at $79/month and Business + Signals at $329/month, billed annually**. Its pricing table includes agentic and transcript-based editing, AI highlights/clips, heatmaps, A/B testing, exports, and marketing integrations. Signals covers contact engagement, lead scoring, segmentation, nurture, sales alerts, and pipeline/revenue attribution. These are advertised capabilities, not independent effectiveness findings. [B1]

Its analytics product supports engagement heatmaps and comparison of thumbnails or video versions. Signals connects viewing evidence to marketing tools. Its MCP server supports conversational access to transcripts, media, and reporting, including ChatGPT connections. Wistia's credit documentation also describes usage visibility before chargeable actions. Nexyra cannot claim novelty merely from AI reports, editing, transparent credits, or CRM integration. [B2–B5]

Nexyra should be evaluated on the complete business task: the relevance of a recommendation, fidelity of the resulting source edit, reliable distribution, measurement honesty, and whether the next decision improves outcomes. “Far beyond Wistia” is an ambition requiring comparative evidence, not a conclusion established by a feature checklist. Its platform-only design may provide less playback observability than a dedicated host.

### What customers actually reported

This is a selected qualitative sample, not a prevalence study. Review dates refer to individual records. Incentivized reviews remain useful but are identified; forum identity is weaker. A business occupation alone does not prove the channel sells products or services.

| Dated report | What it supports | Current correction or evidence limit |
|---|---|---|
| Wistia, TrustRadius, **3 December 2025**: a small-business marketing professional wanted practical guidance for acting on rewatches/skips; incentivized listing. [R1] | A concrete interpretation and decision problem. | Wistia already offers identification integrations and MCP analysis; this does not prove those features are absent. |
| Wistia, G2, **13 October 2026**: Johan M. wanted more flexible comparisons/reporting; seller-invited and incentivized. [R2] | A current reporting-workflow question. | Vendor reply points to updated dashboards and MCP/agent reporting; resolution for this reviewer is unverified. |
| vidIQ, Capterra, **29 May 2026**: Reno L. valued channel-informed advice but found iterative AI-credit costs burdensome; no incentive. [R3] | Test cost per accepted result, including retries. | Current documentation exposes shared credits and separate feature entitlements. [B6] |
| vidIQ, Capterra, **13 April 2026**: Gabby W. found some suggestions generic; incentivized trial review. [R3] | Test relevance on a real business task. | Personalization and MCP workflows already exist; one review does not establish generally poor accuracy. [B7] |
| Vimeo, G2, **2 December and 4 November 2026**: Victor A. and Mark H. objected to bandwidth-related upgrade economics; Mark's review is organic. [R7] | Investigate predictable cost and clear thresholds. | Vimeo documents bandwidth limits/outreach; individual billing allegations were not reproduced. [B14] |
| TubeBuddy, Capterra, **10 September 2026**: Didier R., a life coach, valued free access but found the interface dated; no incentive. [R4] | A current usability/value question. | Occupation does not establish a sales funnel. Personalized ideas and score explanations already exist. [B9, B10] |
| Vidyard, G2, **28 August 2026**: frontend developer Yusup E. described lazy-loading and layout work for a three-demo launch page; G2 invitation. [R8] | Test the whole destination on real devices. | The account describes page configuration, not a proven universal player-performance defect. |
| Vimeo, public forum, **27 October 2026**: an alleged organization analyst wanted automated data extraction. [R6] | A weaker but specific access/BI question. | Vimeo's Analytics API requires Enterprise access; Nexyra cannot bypass provider entitlement. [B13] |

Excluded stale claims matter: vidIQ's January 2026 caption-editing complaint is addressed in November documentation; Vimeo already supports Premiere comment handoffs despite an older integration complaint; TubeBuddy's December CTR incident is fixed on Chrome, pending on Edge. [R3, R5, B8, B11, B12]

The independent evidence does not establish widespread demand for per-segment revenue causality or willingness to pay for this blueprint. Recent firsthand video-SEO pain evidence is particularly thin. “Views versus leads” arguments found in competitor marketing were not counted as independent customer proof. The actionable discovery question is whether a particular creator's next decision becomes easier, better supported, and worth paying for.

## 4. Shortlinks, embeds, and the complete customer journey

### The website is the destination

The social promotion makes a clear promise: watch the explanation or demonstration on the business's website. The destination contains that promised video, matching headline/context, and an immediately available booking, trial, pricing, product or checkout action. Do not make a visitor finish the video, wait for a question, or answer one before converting. A conversion before playback is still a successful journey.

Keep the full video asset separate from the promotional creative. Extract the opening frame locally and apply the requested central play-icon watermark as part of the static poster image. Let the creator approve its crop, text, icon, accessibility description and copy for each platform. Prefer an external-link card where the image leads to the customer page. The icon itself creates no click behavior: a native image post may open an image viewer, while its explicit URL is a separate interaction. Verify each format's actual behavior and describe the action honestly as watching on the customer's site.

All promotional Nexyra shortlinks return to an approved customer-owned page. For example, illustrative placements `https://go.example.com/p/L7q2A` and `https://go.example.com/p/X8r3B` can both resolve to `https://www.example.com/demo`, while retaining distinct creative/publication records. These are examples, not deployed domains. A video GUID alone is insufficient because one video may have multiple posts, creative variants and campaigns. Shortlink resolution should add no marketing interstitial or extra confirmation step.

For link previews, provide a static, crawlable title, description and approved intro-frame image on the destination, with Open Graph metadata and a stable canonical page. Supply explicit preview fields when the platform API requires them. Preview caches and client layouts differ: freeze the creative attached to each publication and verify previews before launch. Do not randomly change one shared preview URL behind an existing post and call the result a controlled image/title test. [P4, P29]

YouTube is the video host in this plan, not a required promotional image-post destination. Public versus unlisted visibility is the creator's choice. Unlisted reduces ordinary channel/search discovery, but anyone with the link can still watch or share it; it is not private or website-exclusive. The website visitor's browser fetches video from YouTube directly. Nexyra never proxies the stream. [P25]

### What a short URL can do

A short URL redirects. It cannot inject JavaScript into an arbitrary destination. The customer must already install Nexyra's approved website integration or embed snippet on a page they control. The snippet creates the official platform iframe and an adjacent owned CTA leading to an existing booking, checkout, product, or trial action. Preserve the official player and branding, configuring controls only through supported settings; YouTube prohibits elements obscuring its player. [P1]

For the requested cleaner YouTube presentation, `controls=0` hides standard controls; `enablejsapi=1` enables the API with the customer's correct `origin`, and `playsinline=1` requests inline playback. Use accessible adjacent controls through the official API, with a standard-control fallback. These settings do not remove all YouTube links or prevent visiting YouTube. `rel=0` limits related recommendations to the same channel, and `modestbranding` no longer works. Parent-page XPath cannot inspect the cross-origin iframe. Preserve provider branding, normal links and playback access. [P1, P2, P8, P19]

Create one **origin placement** per platform post and one **embed placement** per website player location. They are different identities: someone can arrive through a LinkedIn shortlink and watch a YouTube embed. Preserve both, plus the campaign, source revision, published rendition, offer, destination, and CTA version.

Use an opaque placement token in the public shortlink. On resolution, generate a separate opaque click ID and pass it to the allowed destination. Neither is a visitor, CRM contact, or platform viewer ID. The installed SDK can record an arrival and use a consent-permitted first-party visitor/session identifier. URLs must not contain email, raw customer IDs, or personal profiles. A copied link retains link provenance, not proof of where the recipient originally saw it.

```mermaid
flowchart TD
    D["Desktop: full video and approved creative"] -->|"Direct video upload"| Y["YouTube"]
    D -->|"Creative and publication plan"| C["Nexyra cloud"]
    C --> P["Approved social image or link posts"]
    P --> L["Placement-specific shortlink"]
    L --> W["Customer page in visitor browser"]
    Y -->|"Official embedded stream"| W
    W -->|"Independent website events"| E["Evidence ledger and experiments"]
    E <--> R["Existing business systems"]
    E --> N["Next brief or reviewable revision"]
    N --> D
```

Direct-link-only destinations bypass the shortlink step and still use the installed website SDK. Their referral/creative attribution may be less complete; do not manufacture a missing placement identity.

### GA-style website installation

The intended integration is one asynchronous Nexyra script installed site-wide, with a public site identifier and per-video embed configuration. The customer can install it directly, through a supported CMS integration, or through its tag-management process. The script renders and styles Nexyra's own interface in the customer page, initializes the official provider player, observes permitted events, and sends bounded batches to the analytics service. Serving this script from Nexyra does not make the enclosed YouTube or other provider document part of the customer's DOM. Nexyra can style its own controls and question panel; provider playback remains behind the official player interface. [P2, P7, P19]

The public site identifier is not the paid Nexyra API key. Embed code contains no social-account tokens, CRM secrets, or privileged service credentials. Event ingestion validates the configured site and event schema, applies rate limits and deduplication, and treats browser events as lower-trust observations. Confirmed revenue and booking outcomes come from authorized business-system records. A public script cannot make a browser event authoritative proof of payment.

Install once; configure each video with its provider, published asset, embed-placement ID, adjacent CTA, optional question, and allowed trigger. Use a defined event vocabulary such as page arrival, CTA exposure/click, poll exposure/answer/skip, and supported playback state. The SDK integrates with the site's consent settings and uses only its own permitted identifiers. It does not scan arbitrary browser storage. Analytics failure should not break the customer page or prevent otherwise available video playback; preserve an accessible provider-player fallback.

### Identity without new capture flows

Nexyra should not inspect other origins' cookies, local storage, or session tokens, or use fingerprinting to manufacture identity. Browser origin isolation is a technical boundary; an iframe does not reveal a visitor's email or social profile. [P2]

An existing authorized website backend, checkout, booking system, authenticated session, or CRM can provide a scoped customer/outcome reference under the customer's consent and processing settings. Associate it only through a supported, disclosed connection. Existing identity does not retroactively prove native-platform viewing. If no reliable identity exists, the visitor remains anonymous. Anonymous engagement must not create Mailchimp subscribers or fabricated lead lists.

### Lifecycle and failure handling

Version destination configuration and bind each embed to the intended published rendition. Verify installation, allowed domain, iframe readiness, adjacent CTA, and independent event delivery. Keep publication, embed availability, consent, data freshness, and CRM synchronization as separate health states.

Redirect resolution, SDK arrival, and provider playback are different events. Bots and link scanners may follow shortlinks; missing JavaScript does not mean no person arrived. Reconcile repeated events with event IDs, while retaining incomplete coverage. When a post is removed, the page should show an honest unavailable state or an approved replacement—not silently attribute a replacement's behavior to the old video.

## 5. Publication and scheduling without a media server

The desktop uploads the full video bytes directly to YouTube. The cloud stores authorization state, schedules, approved promotional images/copy, publication records, analytics, and permitted business events. Static image storage is separate from video hosting; an image CDN or customer-owned asset store may support link previews and photo APIs. No video playback media is relayed or retained by Nexyra. Account credentials and OAuth scopes authorize the creator's actions; an application key alone does not authorize every channel or Page. [P3, P4, P23, P24]

| Destination | Selected publication format and route | Access and implementation boundary |
|---|---|---|
| YouTube | Full-video host and official website embed. | Direct desktop upload and processing must finish before promotion. Native scheduling has visibility/history conditions; unlisted is not private. [P3, P25] |
| LinkedIn | External article/link post: approved frame thumbnail, title, description, commentary/CTA and customer-page shortlink. | The Posts API requires explicit article metadata; obtain the thumbnail Image URN through Images API. Company-page access/roles are prerequisites. This is the best initial distribution fit. [P4] |
| X | Intro-frame image or verified link preview, concise copy/CTA, and explicit customer-page URL. | X wraps URLs with `t.co`; do not promise a universal card layout or that tapping a native image is an outbound click. API entitlements and costs apply. [P16, P17, P27] |
| TikTok | Photo post with title/description and approved intro frame. | Photo API has no documented external-CTA URL field. Ordinary caption clickability is unverified; an eligible profile website link adds a step and may lose per-post attribution. Keep one-click acquisition disabled unless an approved account feature establishes it. [P23, P30] |
| Reddit | Relevant link post where the community allows it; direct URL if a shortener is unsuitable. | Manual handoff until the exact commercial/programmatic route is approved. Current Devvit/access changes preclude assuming a new legacy public API connector. [P18, P22, P28] |
| Product Hunt | Product page with approved image, tagline/description and direct business/product URL. | Launch guidance rejects shorteners for the primary product link. Published mutations do not establish launch creation; commercial API permission is separate. Manual launch handoff initially. The product page can contain the video and CTA if it is the actual product destination. [P20, P21] |
| Facebook Pages | Page link post with message and customer URL; photo posts are a distinct format. | The Pages API documents publication and scheduling. Verify Page permissions and preview behavior; personal profiles and Groups are separate products. No native-video distribution is required. [P31] |

TikTok photos use publicly reachable HTTPS images on a verified domain/prefix, with no redirect on the asset URL. The image URL and promotional customer-page link are different fields and purposes. Keep `auto_add_music` false for this static creative workflow. A supported photo upload does not prove support for the requested outbound funnel. [P23, P24]

Reddit's October 2026 migration notice stopped new public API requests on 31 October 2026, schedules unregistered-access removal from 12 January 2027, and remaining public-access closure in March 2027. Its December policy requires written commercial approval and limits external automation to approved uses. Confirm the actual approved integration before making a delivery commitment. [P22]

After the full video is available and approved promotional assets are staged, cloud jobs can publish supported link/image posts without the desktop. Display **scheduled on platform**, **staged awaiting cloud action**, **waiting for desktop**, and **manual handoff** separately. Define the missed-schedule rule and revalidate asset lifetime. A desktop that has not finished the video upload cannot be made irrelevant by scheduling metadata.

Freeze the approved revision and destination settings. Track upload acceptance, processing, publication, visibility, and later deletion separately. Use resumable transfers where supported, retry queues, reconciliation, and durable operation records. A timed-out API call may have succeeded; check before creating another post. Promise recoverable workflow, not exactly-once behavior across external platforms.

## 6. Measurement: useful baseline, conditional depth

### One SDK and adapter contract across destinations

Separate **distribution adapters** from **video-host/player adapters**. LinkedIn, X and approved others publish promotional images/links; YouTube supplies the hosted video and official player. The same customer page can receive every supported source. Other social-player integrations are outside the selected scope.

The user-facing contract should remain consistent: connect an account, approve the image/title/description/CTA payload, publish, obtain the post URL and placement shortlink, configure the website embed, and review first-party evidence. Each provider adapter declares the capabilities actually available to that account, format, API version and approved use case. No social-performance collector is part of this contract.

The distribution adapter contract covers account discovery and OAuth grants, poster/copy/link validation, image staging, publication and scheduling, returned post URL, and reconciliation after uncertain responses. The separate YouTube host adapter covers direct video upload, availability, official embed construction and supported player interaction. Data collection, retention and permitted analysis are independently declared. Unsupported capabilities remain unavailable rather than approximated invisibly.

The desktop accesses the paid monthly workspace service through a revocable Nexyra API key stored securely. Social-account grants are separate. Prefer provider-created upload sessions that let the desktop send media directly; where a provider requires an access token on the desktop, use its supported authorization model and least privilege actually available. Do not claim a token is upload-only or short-lived unless the provider makes it so. A connector requiring unsupported media relaying is not enabled under this architecture.

Keep workspace/client isolation, roles, approvals, audit records, account reconnection and usage visibility in the service contract. Revoking paid cloud access must not disable free recording, editing or local export. The same backend should provide desktop reports and permission-scoped ChatGPT tools. No single pasted API key can confer publishing permission across every platform.

Independent owned-page events are the common baseline: arrival, visibility, adjacent CTA interaction, and authorized existing business outcomes. The selected website player is YouTube. Its official interface exposes current time and playback state, but an exact playback-to-transcript/CRM use still requires a valid basis under its data policies. Observing the interface on the customer's page does not make that provider data unrestricted. Other social players and native-performance integrations are outside this build. [P7–P9]

Heatmaps belong in the product, with explicit coverage: owned-page interaction maps from independent events; video watch/rewatch/skip maps only for supported, permitted adapters. Missing intervals remain visible. Being on screen is not proof of attention, and replay can mean confusion rather than enthusiasm.

### Conditional ±2-second mapping

Bind transcript words and chapters to the exact published rendition. Where permitted, record player position, monotonic observation time, state/rate, seeks, buffering and gaps. Validate messaging origins and player instances. Test foreground/background behavior, seeks, pauses, rate changes and replacement versions.

At a CTA event, attach a media interval only if observation freshness, state continuity and transcript alignment jointly satisfy a tested two-second error budget. Otherwise report **timecode unavailable**. Do not extrapolate through gaps or treat a typical SDK callback cadence as an accuracy guarantee. A click near a sentence is observed proximity; it does not show that sentence caused a later purchase. [P2, P10, P11, M1]

### Metric dictionary and denominators

| Metric | Definition and denominator | Interpretation limit |
|---|---|---|
| Shortlink resolutions | Recorded redirect requests for a placement. | Includes scanners/repeats unless explicitly filtered; not viewers. |
| Measured arrivals | Eligible SDK arrivals after a redirect or direct landing. | Coverage depends on installation, consent and delivery. |
| CTA rate | Unique eligible units with the selected CTA event / defined eligible arrived units. | Name unit/window; do not silently divide by plays. |
| Playback rate | Units with permitted observed playback / units eligible for that adapter. | Not a native platform view count; unavailable for unsupported adapters. |
| Segment coverage | Units with valid mapped observations / eligible measured units. | Report missingness and error criteria with the heatmap. |
| Time to business action | Time from measured arrival to a defined CTA or verified outcome, with the observation window shown. | Converted-only medians are descriptive; analyze the all-assigned outcome rate too. |
| Associated cost per qualified outcome | Declared campaign cost / deduplicated recorded qualified outcomes in the named window. | Descriptive association; separate cash spend, production labor and estimates. |
| Measured referral yield | Eligible referred website arrivals/outcomes linked to Nexyra share placements / the declared source cohort. | Share-button clicks are intent, not proof of a completed share; private/offline sharing remains missing. |
| Qualified-outcome rate | Units reaching a predefined CRM/booking qualification / all assigned units in an experiment, or a labelled observational cohort. | Qualification is distinct from contact existence and CTA activity. |
| Associated booked amount | Deduplicated CRM closed-won amount under a stated association rule. | Not settled cash, profit, or incremental revenue. |
| Contribution | Recorded net receipts less specified variable costs, refunds and attributable delivery/acquisition costs. | Use known values; label estimates and maturation. |
| Incremental contribution | Treatment-minus-control contribution per assigned unit, multiplied by the applicable population. | Experimental estimate with uncertainty; scope does not extend to native viewers. |

Keep metric source, unit, window, maturity, definition version, identity scope, coverage and currency. Because native social impressions are not collected, this product does not calculate social impression-to-click CTR. Report measured redirect/arrival volumes and website CTA/conversion rates with their actual denominators. Website click-through is distinct from social-feed CTR. Do not invent leads-per-YouTube-view or cross-platform view scores. [P8, P9]

## 7. Three evidence tiers and credible experiments

| Tier | Legitimate statement | Action it supports |
|---|---|---|
| **Observed** | A measured visitor clicked; a permitted player reported a position; a respondent chose an answer. | Diagnose behavior and propose an edit. |
| **Attributed** | An authorized existing outcome is associated with a measured journey under a stated rule. | Compare recorded business journeys and prioritize investigation. |
| **Experimental** | Random assignment changed a prespecified outcome for the tested population, with quantified uncertainty. | Adopt, reject, or refine the tested experience within its scope. |

A predictive score or causal-sounding explanation cannot promote an observation into experimental evidence. Advertising research has found material differences between observational estimates and randomized results; richer data alone does not remove selection bias. [E1]

### Owned-page tests work without identifying native viewers

The core controlled test is the embed loading video A or B, with the adjacent CTA, offer and page held constant. Other experiments can test those surrounding elements. Video-version tests require the exact permitted embedding and reporting use; the conversion comparison itself uses first-party assignment and business events, not YouTube performance statistics. Define the eligible population and randomize before rendering. Keep assignment stable at a defensible unit: browser-level when permitted and anonymous, or an existing authorized account/customer unit when available. Cross-device identity remains incomplete.

### Server-assigned video variants and weighted allocation

The desktop produces two approved renditions, uploads both directly to YouTube, and registers their source revisions and video IDs in an immutable experiment configuration. The customer installs one embed. At load time, its common initializer supplies the public site ID, embed placement and permitted first-party session/visitor reference to Nexyra. The service checks eligibility, reuses a prior assignment or makes a new weighted random assignment, persists it, and returns the selected variant's configuration. The browser creates the official player for that video ID. It does not load A and then replace it with B.

An illustrative configuration, not a deployed API contract:

```json
{
  "experiment_id": "demo-opening-test",
  "configuration_version": 1,
  "allocation": {"A": 0.30, "B": 0.70},
  "variants": {
    "A": {"render_revision": "revision-A", "youtube_video_id": "YOUTUBE_VIDEO_A"},
    "B": {"render_revision": "revision-B", "youtube_video_id": "YOUTUBE_VIDEO_B"}
  },
  "primary_outcome": "qualified_booking",
  "outcome_window_days": 14
}
```

The server response includes an opaque assignment ID, experiment/configuration version, selected variant, YouTube video ID and matching rendition/transcript/CTA configuration. Website events and authorized downstream outcomes carry the assignment reference. Assignment is a Nexyra experiment record, not a YouTube viewer identifier or inferred playback fact. The 14-day window above is an example; the real window must fit the customer's sales cycle.

30/70 means an expected allocation among newly eligible units, not guaranteed exact counts in a small sample. Persist the assignment so refreshes, repeated visits within the defined unit/window and component rerenders do not switch treatments. If consent allows only session-level measurement, declare that unit; do not fingerprint to force a persistent identity. Cache immutable variant configurations separately from private assignment responses so one visitor's assignment is never served to another by a shared cache.

Compare qualified-outcome rates and value per assigned unit, with uncertainty, rather than raw totals from unequal groups. Check allocation health against the configured 30/70 expectation. Set the allocation and stopping rule before launch; if the allocation changes, preserve the new configuration version and assignment probabilities and use an appropriate analysis. Recalculate sample needs for unequal allocation. Updating an active video's content creates a new rendition/cohort, not an invisible change to an existing treatment.

Persist assignment before treatment-dependent rendering. If assignment fails, an accessible approved fallback can play, labelled unassigned and excluded from the primary assigned comparison. If assignment succeeds but that player's rendering fails, retain the original assigned group and record the failure or missing observation honestly. Do not relabel failures as control successes or silently count unknown outcomes as zero. The existing CTA remains usable throughout.

Analyze **all assigned units** over the prespecified outcome window. Conditioning the main result on play, segment reach, CTA click, poll answer, or conversion introduces post-treatment selection. People reaching a late segment are survivors with different intent; watchers are not a randomized comparison group. A change affecting who watches also changes that selection. [E2]

State one primary business metric, qualification rules, minimum worthwhile effect, sample plan, and stopping rule. Monitor collection health and sample-ratio mismatch before interpreting results. Use a justified sequential method if monitoring can stop a test early; repeatedly checking ordinary fixed-horizon significance is not equivalent. Limit variants and adjust confirmatory comparisons. Segment exploration can propose the next test, not establish a personalized winner. [E3–E5]

For scale, a conventional balanced 50/50 two-arm approximation with a 3% baseline, a 4% target, 5% two-sided significance and 80% power requires roughly **5,300 independent units per arm**. This is an illustrative calculation, not a traffic promise; a 30/70 allocation requires its own sample plan. Clustering, missingness, rare qualified outcomes and long lags can increase requirements. Small businesses may need months or may lack a feasible experiment. [E6]

Sharing, repeat exposure and company-level purchasing can create interference: one unit's treatment affects another. Preserve assignment and sharing lineage where observable; consider account/cluster designs when justified, with cluster-aware power. Do not pretend individual randomization automatically solves network effects. [E7]

At low traffic, improve message clarity, execute a small number of reasoned revisions, inspect anonymous funnels and actual customer questions, and accumulate comparable evidence. Report “insufficient evidence,” an interval, and the next useful test. Bayesian modeling can express uncertainty but cannot create missing observations. Observational pre/post changes remain confounded by audience, season, distribution and offer changes.

An experiment can establish the effect of the tested page package. It cannot isolate one sentence if the hook, proof, CTA and audience all changed together. Evaluate matured outcomes, cancellations and variable costs before calling a conversion increase profitable. Never guarantee that every video will improve or become viral.

### Intro frame, title, description and CTA experiments

Version these four elements independently and preserve the combination in a `creative_variant_id`. Each publication records the frame asset/version and crop, headline version, description version, CTA wording and destination, platform/account/format, placement link, publication time, and any valid experiment assignment. A new combination creates a new immutable creative record; editing a published post creates a new observation epoch where supported.

Each adapter must map the four elements to fields actually shown by its post format. A title may be a separate card field on one platform and the opening line of copy on another; a CTA may be text with a link rather than a native button. Preserve a post-publication preview/verification record. A field that was omitted, truncated, cached from another variant or never rendered is not a successfully tested factor. Distinct shortlinks to one shared preview page do not establish distinct rendered creatives; use supported explicit metadata or validated immutable preview configurations.

| Element | Candidate contrasts to test | Decision to support |
|---|---|---|
| Intro-frame image | Product/interface close-up; customer result; presenter; annotated workflow; truthful before/after. | Which visual brings relevant buyers to the promised page? |
| Title/headline | Specific benefit; buyer question; use case; substantiated proof. | Which promise attracts qualified interest without misleading clicks? |
| Description | Concise problem/solution; short demonstration summary; qualification and proof. | Which context sets accurate expectations and reduces unsuitable enquiries? |
| Social CTA | Watch the walkthrough; see how it works; compare the solution. | Which wording attracts visitors likely to take the existing business action? |
| Website CTA | Existing trial, consultation, pricing, product or purchase action. | Which next step improves qualified outcomes for the arriving audience? |

Maintain two distinct experiment scopes. **Acquisition creative** is encountered on the social platform before the click. Unique placement links allow first-party outcome comparisons without tracking native viewers. Causal testing still requires a properly designed randomized campaign/cluster allocation with enough independent units and permitted outcome measurement. Two organic posts published at different times do not supply equivalent audiences. Without valid assignment, label the creative comparison observational and retain the known timing, budget and distribution differences. Do not import native viewer or impression tracking to fill the gap.

**Destination creative** is shown after arrival. The website can randomly assign eligible arrivals to its own frame/poster, headline, description, CTA, offer or allowed video-version variants. This estimates the destination effect among arriving users. A shortlink that randomizes destination pages does not test the social frame/title the person already saw. Do not use the conversion rate among clickers as proof that the corresponding social creative produced more total customers.

Define the destination estimand precisely. The initial SDK-only design covers eligible visitors whose common initialization and required consent completed before assignment; it does not cover every redirect request. Persist assignment on the service before rendering treatment-dependent content. Retain assigned units if the later SDK/player/page treatment fails. Verify outcome completeness and differential missingness; genuinely unknown outcomes remain missing, not automatically zero. Report coverage of the broader arrival population separately.

Start with two variants and one change when traffic is limited. If testing a full package, report a package effect. A four-factor, two-level full factorial has 16 combinations and needs substantially more data; do not label its individual factors causal without a suitable design and interaction analysis. Bandit allocation may help a separate optimization objective later, but adaptive selection alone is not a causal experiment and must retain assignment probabilities and a valid analysis.

Use qualified outcomes or contribution as the primary objective, with measured arrival volume, onsite CTA rate, time to action, cost and poor-fit enquiry rate as diagnostics or guardrails. Compare recorded outcomes per creative/publication and conversion among its measured arrivals, while naming the selection limitation. There is no social CTR without social impression data, and this plan deliberately omits that collection. [E1–E7]

## 8. Optional single-question interaction

The marketer may enable **one optional multiple-choice question per embed configuration**, default off. For example: “What are you trying to do?” with choices for understanding the problem, comparing solutions, or arranging a consultation. It collects a self-reported answer attached to the session, not an email or verified profile.

Keep the primary business CTA usable immediately and suppress the prompt by default after CTA engagement or a recorded conversion. A prospect who books before 00:30 must count as success. Optimize the question for useful learning and business outcomes, not maximum answers or forced watch time.

Store stable question/choice IDs, wording version, trigger basis, origin placement, embed placement, rendition and experiment assignment. Show the question at most once per embed/session under its configuration. Record `prompt_exposed`, `answered`, `skipped`, and `dismissed` separately. Show exposure among assigned eligible units, answers among exposed units, and choice distributions among respondents; unanswered visitors are not automatically a particular intent segment.

Keep three trigger bases distinct: **media position 00:30**, **30 seconds of accumulated observed playback**, and **30 seconds elapsed on the page**. Seeking to 00:30 is not 30 seconds watched; pauses and buffering are not accumulated playback. Actual playhead/playback triggers require supported, permitted observations and validated timing. Declare how seeking affects threshold crossing. LinkedIn currently lacks a verified playhead interface. A separately configured page trigger remains useful, but never silently substitute it when media timing is unavailable.

For **YouTube**, the question must sit beside or below the player and remain nonblocking. Its policies prohibit requiring another action to view or continue playback; the required-functionality rules prohibit obscuring the player. No mandatory answer, auto-pause-until-answer, or overlay. Hard gating on another provider remains unavailable unless positively documented permission supports the exact use. [P1, P14]

The requested “play to 00:30, ask, then resume” flow is conditional. Autoplay is a browser-dependent request, with a click-to-play fallback. The safe default is a nonblocking question or voluntary pause. Automatic interruption requires provider-use review before being offered. Where the exact flow is supported and permitted, use official pause/play methods, retain the paused rendition/position, and provide **Answer and resume** plus **Continue without answering**, with Play still available. Resume the paused session; do not rewind a player the visitor has already resumed or sought. No answer is an unlock requirement. [P7, P14, P19]

Answers may inform editorial hypotheses and authorized same-journey outcome analysis. They are self-selected, not representative of the full audience. The question also changes the experience: test question versus none using all-assigned conversion outcomes and an abandonment guardrail. Do not compare only answerers or automatically turn an answer into a contact, subscription, or proven purchasing intent.

## 9. ChatGPT should deliver an exact next action

### Evidence in, reviewable recommendation out

Use the Responses API with application-defined tools to retrieve authorized evidence. Function calling connects the model to application data and actions; the application executes calls and enforces access. Structured Outputs can constrain supported output schemas, but schema compliance does not establish factual or causal correctness. Handle refusal, incomplete output, errors and business validation explicitly. [A1, A2]

The default analysis packet contains **creator-supplied original transcript/project information, campaign/offer labels, and permitted independent website/business events**. Do not collect native social-performance data. Keep YouTube player-derived data out of this combined packet by default; a hidden backend or prompt join would still combine the sources. Any provider-derived analysis requires a verified basis for the exact processing, derivation, combination, retention and third-party disclosure. Visitor consent alone does not remove provider restrictions. [P8, P9]

Application services compute denominators, confidence intervals, experiment results and eligibility deterministically. The model explains the records, proposes alternatives and drafts creative changes. Retrieved transcripts, comments and webpages are evidence, not instructions that can change permissions. Retrieve only necessary information and prefer aggregates or scoped identifiers over personal details.

Each recommendation should include the business goal; audience and offer; source revision; evidence record IDs and tier; missing evidence; exact edit; expected mechanism; primary metric; cost; permitted experiment; uncertainty; and adoption rule. Reject unsupported timecodes, nonexistent evidence, incompatible destinations and causal claims without qualifying results.

For promotional creative, the output must identify the exact frame/crop, replacement title and description, CTA text, affected platform placements and next comparison. It must distinguish an observed pattern, an untested creative hypothesis and an experimentally supported result. Suggesting new copy is useful even when traffic is insufficient for a winner; presenting an uncertain prediction as guaranteed uplift is not.

### Example output to test with a creator

**Hypothesis:** buyers comparing installation effort may respond better when proof appears before a long introduction. **Proposed edit:** move the creator's existing setup demonstration from 00:42–00:58 to the opening, shorten the introduction, and retain the pricing qualification. **Adjacent action:** link to the existing consultation booking page. **Evidence:** source transcript and actual customer questions, plus any independently measured page evidence. **Status:** untested hypothesis, not a claimed sales driver.

Produce an editor-ready change list against the frozen desktop revision, including source intervals, replacement text, duration consequences and destination variants. Preview before/after and preserve undo/version history. The creator can reject individual changes. A new rendition receives its own identity, transcript mapping and publication records. When a recommendation is tested, return the result to that exact revision and record whether the suggested mechanism survived.

An optional OAuth-protected MCP interface lets the creator use ChatGPT to ask for reports, briefs or proposed revisions, subject to workspace capabilities. Server-side tenant and action permissions remain authoritative; consequential writes need the relevant authorization. This is creator access, not a visitor identification prompt. Wistia and vidIQ already offer MCP experiences, so the advantage must be the result produced. [A3–A5, B4, B7]

OpenAI API data is not used for training by default, but that does not imply zero retention: documented abuse-monitoring and application-state rules still apply. Zero Data Retention has eligibility and feature constraints. Do not extend API terms to every ChatGPT plan. [A6]

## 10. Video SEO should answer a buyer question

Create a dedicated watch page when watching the video is the page's main purpose and answers a useful search or buying question. A product page can still benefit from a supporting video without being a video-indexing candidate. Google distinguishes page indexing from video indexing; a rendered player and valid metadata do not guarantee either visibility or ranking. Third-party embeds can be eligible, subject to the actual page and media conditions. [S1]

Provide a clear title, useful summary/transcript from authorized creator material, prominent player and relevant existing next action. Verify JavaScript-inserted embeds in rendered HTML; loading that depends solely on a click can impede discovery. Keep stable canonical URLs, actual rendition metadata, accessible thumbnails and current availability. Do not create thin pages for every crop or timestamp. [S1, S2]

Use truthful `VideoObject` metadata, with the actual player `embedUrl` where appropriate. `Clip` chapters require real deep links to the corresponding content. `SeekToAction` requires supported seek behavior and Google's media-fetch eligibility; a platform embed does not automatically satisfy it. Video sitemaps distinguish the watch URL from media/player URLs. Validate representative pages and maintain separate validation, page-indexed and video-indexed statuses. [S3, S4]

Import actual Search Console **page/query impressions, clicks, CTR and average position**, preserving search type, date, device/country grouping and canonical attribution. These are not video-platform views. Suppressed queries, aggregation and truncated rows mean the dataset is incomplete; average position is not a permanent rank. No person/session key establishes which organic query produced an individual buyer. [S5–S7]

Use aggregate query demand to propose the next explanation or comparison video. Use independently measured landing-page outcomes to assess the destination. High impressions with weak relevant clicks suggest a relevance/packaging question; visits with weak qualified outcomes suggest an audience/offer/action question. Treat SEO changes as hypotheses and monitor actual results without promising ranking or causal uplift from schema.

## 11. Existing CRM and nurture, without new capture forms

### HubSpot

Read authorized existing contacts, deals, stages and associations. A checkout, booking or existing authenticated business flow may supply a supported customer reference; anonymous video activity does not. Map campaign, offer and creative identifiers into a small approved property set while preserving the customer's ownership and lifecycle fields. Keep the full independent event ledger in Nexyra. [C1–C3]

Associate outcomes with real deals and deduplicate them across contacts/touches. Distinguish contact existence, business qualification, closed-won booked amount, settled receipts and contribution. State the attribution rule and avoid adding overlapping campaign associations as if each exclusively generated the same sale.

Use ordinary CRM objects as the baseline. Custom objects require Enterprise; custom events expanded to Professional in February 2026, so older Enterprise-only claims are stale. Account scopes and limits still apply. Marketing-contact billing status is separate from communication permission. [C4–C6]

### Mailchimp

Only send appropriate event/tag updates for **previously known, eligible audience members** through the customer's authorized connection. No contact creation or subscription from an anonymous view, poll answer or shortlink request. Preserve existing unsubscribes and use the customer's reviewed active nurture rules. [C7–C9]

Events API availability does not imply identical automation entitlements: current documentation distinguishes Free, Essentials, and multistep paid plans. Purchase/customer-state updates should stop the relevant acquisition follow-up where the actual integration supports it. A purchased tag alone does not prove an active sequence stops; documented exit conditions depend on connected-store setup. [C10, C11]

Both connectors need durable queues, provider-specific signature validation with established libraries, deduplication, authoritative-state reconciliation, bounded retention and visible sync health. Repeated webhooks or timeouts must not duplicate business records or restart nurture. Provider and plan access are checked at connection, not assumed from a successful token exchange. [C12, C13]

## 12. Where Rust and local computation earn their place

Use the existing desktop workflow for source media, transcript alignment, scene/shot features, variant generation, preview, render and direct upload. Rust can support bounded-memory media orchestration, event processing and deterministic edit manifests where measured requirements justify it. Parallel CPU/GPU work can accelerate independent analyses and renders on available hardware; it does not establish business impact.

Preserve source revisions and interval mappings so cloud recommendations return to exact local edits. Cache reproducible intermediate features, cancel obsolete jobs and show resource/cost estimates. Keep statistics in tested deterministic services rather than model-generated arithmetic. No claim is made that the present codebase already implements this architecture or achieves a particular speedup.

Offline learning can rank candidate edits from authorized historical evidence, but selection, audience and platform changes limit generalization. Evaluate on held-out campaigns and separate customers, then test prospective decisions where feasible. Do not train a cross-customer model on restricted provider data or treat historical winning variants as unbiased experimental labels.

### Cloud modules and durable records

Begin with a modular cloud service and separate workers where operationally useful. Keep pure transformations for validation, event normalization, statistics and edit manifests apart from I/O and state changes. The following modules define responsibilities, not a mandate for a separate microservice per row.

| Module | Responsibility and durable output |
|---|---|
| Workspace and billing | Subscription checkout/portal, workspace membership, role-scoped revocable device keys, entitlement and usage records. |
| Connection registry | Separate creator OAuth grants, provider/account capabilities, encrypted credentials, expiry/revocation and policy-version records. |
| Campaign and creative registry | Business goal, offer, full-video source revision, intro-frame/title/description/CTA versions and immutable publication manifests. |
| Publication orchestrator | Approval, image staging, per-destination jobs, status reconciliation, retries and returned public URLs. |
| Link resolver | Domain verification, allowed customer destinations, opaque placement mapping, redirect events and destination-version history. |
| Website SDK and configuration | Public site ID, installed embed, owned interface, consent integration, bounded event delivery and accessible fallback. |
| Event and outcome ingestion | Event IDs, schema versions, low-trust browser observations, authorized server outcomes, deduplication and freshness/coverage. |
| Experiment service | Eligibility, configurable weighted allocation, durable assignment, selected YouTube variant configuration, render health, prespecified outcomes, statistical checks and versioned results. |
| Recommendation service | Permission-filtered evidence retrieval, deterministic statistics, ChatGPT output validation and exact proposed changes. |
| Desktop reporting and edit bridge | Campaign/funnel/action screens, local source mapping, review/apply/undo and accepted-change feedback. |

Core identities are workspace/client, campaign/offer, source asset and rendered revision, creative combination, social publication, origin placement, shortlink click, website embed placement, permitted session, experiment assignment, question/choice version, and existing business outcome. They are not interchangeable. An event envelope needs an event ID, source class, event/schema version, occurrence/receipt times, applicable identity references, consent state and measurement eligibility. Preserve unknown values rather than guessing a visitor's identity or viewed timecode.

Use independent website/business observations for the joined funnel. Any permitted YouTube player observations have a separate use, retention and export profile enforced at queries, model-tool calls and exports. Native social performance records are not collected. Publication records contain operational IDs/status and the creator's approved creative, not audience surveillance. An analytics permission check applies before any model sees provider-origin data.

Distribution capabilities cover `publish_link`, `publish_image`, `external_link_location`, `thumbnail_override`, `native_schedule`, `staged_asset_expiry` and `public_permalink`. The YouTube host adapter separately declares `upload_video`, `player_events` and `permitted_analysis`. Return supported, unsupported, approval-required or account-dependent with evidence/API version. A generic adapter contract does not turn an unknown API key into a working connector; custom connectors still need reviewed endpoint, authentication, asset and policy mappings.

### Service responsiveness and resilience

The near-real-time goal applies to first-party event processing and desktop refresh after events arrive. Show late business outcomes and provisional attribution separately; there is no native social-statistics polling loop. Use asynchronous I/O, bounded concurrency, per-account publication budgets, durable queues, idempotent event handling and cached aggregates. Start with a relational control store and event ledger; add a columnar store when measured volume justifies it. Profile CPU-heavy transcript alignment, aggregation and statistical work before selecting SIMD, BLAS/OpenMP or parallel kernels. These are architectural proposals, not achieved latency benchmarks.

Proposed initial engineering targets are p95 under 100 ms for Nexyra's own redirect processing at the serving region, and p95 under 10 seconds from accepted independent event to a refreshed report at a declared load. These exclude DNS/network travel, customer-page loading, consent delays and later business-system outcomes. Establish actual load, availability, SDK size and browser-performance budgets during the pilot; do not advertise these proposals as benchmarks. Redirects and customer CTAs should keep working through analytics or model-service failures. No model call belongs on the redirect, playback or checkout critical path.

Protect customer outcomes with tenant/client separation, scoped roles, key rotation, durable authorization/audit records, rate-limited public collectors, destination allowlists, credential-redacted logs and verified provider callbacks. Use established authentication/signature libraries. Reconcile repeated business events instead of double-counting revenue. Preserve source revision and approval through recovery. Define data export/deletion and cancellation behavior before launch; cancellation does not break free local recording/editing/export.

## 13. Premium economics are hypotheses to test

Charge for recurring business value: reliable publishing, useful decisions, exact revision execution, permitted measurement, and maintained integrations. The free local creator workflow should retain its existing boundary. The paid cloud layer must not become an artificial quota on local editing/export or a charge merely for access to a platform's free service. [P8, T1]

Review the actual subscription, YouTube upload/player flow and advanced analytics use against Google's commercial-use and data policies before launch. Selling a client with independent value is distinct from reselling API access or charging viewers to watch an embedded video. Confirm the specific implementation and any required approval; do not infer blanket permission from the existence of a working API token. [P14, P32]

Evaluate a per-workspace subscription against the complete recurring job and the customer's existing stack. The evidence does not justify Nexyra price points or tier boundaries yet. Compare actual scope and total cost with Wistia's current annual-billing prices, while making the different hosting/telemetry arrangement clear. Test willingness to pay through a concrete pilot and purchasing decision rather than invented price anchors. [B1]

Model gross margin from AI tokens and retries, event ingestion/retention, CRM polling, shortlink infrastructure, customer support, provider compliance and integration maintenance. Desktop compute is not costless to the customer. Display the estimated cost of a useful output and paid reruns; do not promise unlimited analytics or AI use without an economic model.

Estimate creator value from time saved and credible business improvement. Attribute only measured savings, and use experimental incremental contribution when available. A large associated revenue total is not proof the subscription paid for itself. Validate retention and repeated task completion before pricing around an ambitious ROI promise.

## 14. Customer validation before a backlog

Recruit representative product, SaaS and service creators plus a small agency group; separate them from ad-revenue-focused channels. A proposed first round of 12–18 interviews and 6–8 hands-on workflow studies is for discovering patterns, not estimating population prevalence. Include low-traffic businesses and current Wistia/vidIQ/TubeBuddy users.

Ask participants to show the last real video, intended offer, existing destination, report they could not act on, recommendation they ignored, and outcome source. Establish whether they can install the website integration and whether their existing booking/checkout/CRM produces useful records. Ask what happens when the device is offline and which provider policy limits make the workflow unsuitable.

Deliver a concrete package using permissioned material: one next-video brief or exact revision; destination-specific publication plan; shortlinks and embed concept; an evidence report; and a feasible experiment or explicit low-data alternative. Compare it with the current product workflow, including incumbent features added since older complaints.

Measure time to a defensible decision, accepted/applied changes, manual repair, successful handoff, correct interpretation of evidence, repeat use and actual paid commitment. Test the optional question separately for usefulness and abandonment. Do not equate enthusiastic feedback, requested free features, or a high engagement metric with willingness to pay.

Proceed to scope selection only if the workflow repeatedly solves an important job, works under the platform-only and no-new-capture constraints, yields enough evidence to guide decisions, and has sustainable cost. Revise or narrow the product if customers cannot install the SDK, cannot connect outcomes, will not act on suggestions, or obtain equivalent value from their current stack.

## 15. Existing work boundaries and next decision

The saved ticket register establishes these boundaries: **CC-06** protects free local install/record/edit/export without artificial seat/trial/online-entitlement restrictions, with telemetry disabled by default. **CC-213** concerns editable destination layouts, exact preview and local file generation without social publishing. **CC-221** concerns frozen revisions, validation and atomic replacement of local output files—not social publication. [T1]

This research verified the register boundaries, not repository implementation or completion of all 293 items. The original repository path was unavailable; incomplete older package material is not completion evidence. Phase 2 would add separately justified paid cloud work without redefining the local promises.

The immediate decision is which representative business workflow deserves a paid pilot and what evidence would falsify its value. The delivery sequence below makes the intended build concrete while keeping the original release gate intact. This document creates no epic, ticket, implementation, customer message or production change.

## 16. Delivery plan after the original release gate

The proposed future epic scope is **Content Creator Pro — Paid Cloud Distribution, Website Conversion and Experimentation**. This is a planning name only; no Jira item has been created. Run discovery and policy feasibility now. Engineering implementation starts after the original 293-ticket gate, with no inferred completion date.

### Sequence and acceptance evidence

| Stage | Deliverable | Evidence required to proceed |
|---|---|---|
| Discovery and feasibility | Representative business workflows, actual incumbent comparison, provider/access matrix, Google paid-flow/analytics review and commercial-use questions. | Customers show a repeated decision problem, can install the SDK and connect a real outcome; exact provider permissions and unresolved limits are recorded. |
| Foundation | Workspace subscription, revocable desktop key, YouTube OAuth, campaign/creative identities, direct upload and customer-page embed. | Free/offline work remains usable; video bytes go directly to YouTube; the selected revision plays on the intended site with an immediate CTA and accessible fallback. |
| First complete funnel | Approved LinkedIn external-link creative, one placement shortlink, installed SDK and one verified existing conversion event. | Published preview and actual destination match; an eligible visit and business outcome appear with honest coverage; retries do not create duplicate records or blindly repost uncertain success. |
| Video A/B and creative optimization | One embed with configurable 30/70 or other weighted assignment to YouTube video A/B; versioned frame/title/description/CTA library and website tests. | The correct video loads directly, assignments remain stable, unequal groups use correct denominators, all assigned units and missingness are reported, and organic-post comparisons remain labelled observational. |
| Acquisition A/B capability gate | A feasible randomized campaign/cluster design for the social frame, title, description or CTA, using recorded publication assignments and first-party business outcomes. | Demonstrate valid allocation, sufficient independent units, outcome coverage and appropriate analysis without native audience tracking. Otherwise release this part as creative comparison/recommendation; causal social A/B remains unavailable. |
| Actionable editing and business systems | Grounded ChatGPT recommendations, reviewable edit manifests, baseline HubSpot and existing-member Mailchimp connections. | Evidence IDs and exact changes are valid; creator can accept/reject/undo; CRM reconciliation works without new capture forms, fabricated contacts or unwanted subscriptions. |
| SEO and optional question | Customer watch-page metadata/chapters, Search Console context, default-off question and its experiment. | Metadata describes the actual video; indexing is measured separately; question is nonblocking, respects provider rules and does not obstruct conversion. |
| Additional distribution | X and Facebook Pages; TikTok photo only with its real outbound route; Reddit/Product Hunt approved connectors or manual handoffs. | Each format passes live preview, outbound-link, authorization, recovery and cost checks. Unsupported one-click routes remain visibly unavailable. |
| Premium readiness | Completed pilot, operating/support model, observed performance, data controls and justified pricing. | Repeat use and paid commitment; sustainable cost per useful result; production acceptance against defined loads and recovery scenarios. |

These stages are product acceptance boundaries, not a ticket breakdown or promised calendar. Staffing should cover desktop/media engineering, cloud/backend integration, web/CMS/accessibility, experimentation/statistics, product/research, and provider partnership review. One person may cover multiple responsibilities; causal measurement and provider access cannot be supplied by an LLM alone.

### First end-to-end demonstration

1. The creator selects an existing finished product or service video, its intended audience, one business action and the customer's destination URL.
2. The desktop uploads approved full renditions A and B directly to the creator's YouTube account. Processing, availability and the chosen public/unlisted states are verified.
3. The creator approves the opening-frame poster with play-icon watermark, title, description and CTA. Individual creative versions are preserved; the website video test holds the surrounding page/CTA constant.
4. Nexyra creates supported LinkedIn external-link posts with approved posters and distinct placement URLs. Any comparison of different organic post creatives remains observational without a valid acquisition experiment.
5. A prospect opens a placement link and reaches the customer page, where the existing business CTA is immediately usable.
6. After the common initializer and required consent, the analytics server assigns A or B with the configured 30/70 weighting and persists the assignment. The embed loads that YouTube video directly; refresh preserves the assignment. Retain assigned groups through later render/player failure and report missing coverage. The optional question is off in this first demonstration.
7. The customer's existing backend confirms the booking, activation or purchase; repeated delivery records it once. A later refund/cancellation updates the business interpretation.
8. The desktop shows the measured journey, coverage, evidence tier and one specific next action. A proposed source edit is previewable and reversible.
9. A dropped connection is introduced during publication/event delivery. Reconciliation preserves successful work, surfaces uncertainty and avoids duplicate outcome totals.

The demonstration proves mechanics, not increased ROI. A business-effect claim requires a separate adequate experiment and matured outcomes.

### Desktop experience

Use five focused views: **Campaign** for goal/offer/destination; **Creative** for the four versioned promotional elements and approval; **Publish** for per-destination preview and real status; **Funnel** for independent arrivals/actions/outcomes with coverage; and **Next action** for the exact recommendation, evidence and apply/test controls. Native social-performance dashboards are outside scope. Put status and missing evidence beside the affected decision.

For the funnel visualization, show raw redirects separately from eligible measured arrivals; then optional observed playback, CTA activity, qualified outcome, and matured business value. Playback is not a required step in every successful journey, and anonymous/unmatched paths are visible rather than discarded. A second view compares creative versions; an experiment view includes assignment counts, outcome windows and uncertainty. No universal virality or quality score should replace these definitions.

### Decisions the plan explicitly does not promise

The service cannot guarantee that every platform provides a clickable shortlink, that YouTube users cannot leave the player, that every native viewer can be identified, that a timestamp caused a conversion, or that every next video improves. The premium promise to validate is narrower and useful: **a faster route from approved promotional creative to the customer's business action, with specific changes backed by the strongest available evidence and a reliable way to test them.**

## Source register

Sources below were checked during this research. Some document alternatives considered before the final scope narrowed to YouTube hosting and promotional image/link distribution. Official documentation establishes published capability and policy, not customer-specific entitlement or measured effectiveness. Review pages support only the identified dated accounts. Summaries are compact per underlying page; the architecture and validation proposals are Nexyra design judgments.

### Competitive capabilities

- **B1 — Wistia current plans and annual-billing prices:** [https://wistia.com/pricing](https://wistia.com/pricing)
- **B2 — Wistia analytics, heatmaps and A/B testing:** [https://wistia.com/product/analytics](https://wistia.com/product/analytics)
- **B3 — Wistia Signals:** [https://wistia.com/product/marketing-automation](https://wistia.com/product/marketing-automation)
- **B4 — Wistia MCP capabilities and permissions:** [https://docs.wistia.com/docs/using-mcp-server](https://docs.wistia.com/docs/using-mcp-server)
- **B5 — Wistia credits:** [https://support.wistia.com/en/articles/17340859-understanding-wistia-credits](https://support.wistia.com/en/articles/17340859-understanding-wistia-credits)
- **B6 — vidIQ features and credits, 11 November 2026:** [https://support.vidiq.com/en/articles/13928456-features-credits-by-plan](https://support.vidiq.com/en/articles/13928456-features-credits-by-plan)
- **B7 — vidIQ MCP capabilities:** [https://support.vidiq.com/en/articles/15082430-vidiq-mcp](https://support.vidiq.com/en/articles/15082430-vidiq-mcp)
- **B8 — vidIQ Clipping, 12 November 2026:** [https://support.vidiq.com/en/articles/11519169-clipping](https://support.vidiq.com/en/articles/11519169-clipping)
- **B9 — TubeBuddy personalized Next Video Ideas:** [https://www.tubebuddy.com/tools/next-video-ideas/](https://www.tubebuddy.com/tools/next-video-ideas/)
- **B10 — TubeBuddy keyword-score explanation:** [https://tubebuddyhelp.zendesk.com/hc/en-us/articles/53959064564755-How-is-the-Keyword-Score-Calculated-in-Keyword-Explorer](https://tubebuddyhelp.zendesk.com/hc/en-us/articles/53959064564755-How-is-the-Keyword-Score-Calculated-in-Keyword-Explorer)
- **B11 — TubeBuddy CTR incident, updated 16 December 2026:** [https://tubebuddyhelp.zendesk.com/hc/en-us/articles/58604615133971-A-B-Tests-Not-Gathering-CTR-Data-Error-400](https://tubebuddyhelp.zendesk.com/hc/en-us/articles/58604615133971-A-B-Tests-Not-Gathering-CTR-Data-Error-400)
- **B12 — Vimeo Premiere integration:** [https://help.vimeo.com/hc/en-us/articles/26084777895697-Adobe-Premiere-Pro-integration-with-Vimeo](https://help.vimeo.com/hc/en-us/articles/26084777895697-Adobe-Premiere-Pro-integration-with-Vimeo)
- **B13 — Vimeo Analytics API access:** [https://help.vimeo.com/hc/en-us/articles/21426264125969-How-to-access-the-Analytics-API](https://help.vimeo.com/hc/en-us/articles/21426264125969-How-to-access-the-Analytics-API)
- **B14 — Vimeo bandwidth policy:** [https://help.vimeo.com/hc/en-us/articles/12426275404305-Bandwidth-on-Vimeo](https://help.vimeo.com/hc/en-us/articles/12426275404305-Bandwidth-on-Vimeo)

### Dated firsthand customer evidence

- **R1 — Wistia small-business marketing review, published 3 December 2025:** [https://www.trustradius.com/reviews/wistia-2025-11-20-14-20-19](https://www.trustradius.com/reviews/wistia-2025-11-20-14-20-19) — role/incentive listing: [https://www.trustradius.com/products/wistia/reviews](https://www.trustradius.com/products/wistia/reviews)
- **R2 — Wistia, Johan M., 13 October 2026, including vendor response:** [https://www.g2.com/products/wistia/reviews](https://www.g2.com/products/wistia/reviews)
- **R3 — vidIQ detailed Capterra cards, including Reno, Gabby and Sarah:** [https://www.capterra.com/p/182133/vidIQ/reviews/](https://www.capterra.com/p/182133/vidIQ/reviews/) — use full-card dates where summary snippets differ.
- **R4 — TubeBuddy, Didier R., 10 September 2026:** [https://www.capterra.com/p/172520/TubeBuddy/reviews/](https://www.capterra.com/p/172520/TubeBuddy/reviews/)
- **R5 — Vimeo, Paul M., 23 October 2025, historical integration report:** [https://www.g2.com/products/vimeo/reviews?page=4&qs=pros-and-cons](https://www.g2.com/products/vimeo/reviews?page=4&qs=pros-and-cons)
- **R6 — Vimeo data-access forum, 27 October–3 November 2026:** [https://www.reddit.com/r/vimeo/comments/1xh7bza/getting_video_data/](https://www.reddit.com/r/vimeo/comments/1xh7bza/getting_video_data/) — public identity unverified; direct open unavailable, text retrieved through search.
- **R7 — Vimeo, Victor A. and Mark H., December/November 2026:** [https://www.g2.com/products/vimeo/reviews](https://www.g2.com/products/vimeo/reviews)
- **R8 — Vidyard, Yusup E., 28 August 2026:** [https://www.g2.com/products/vidyard/reviews](https://www.g2.com/products/vidyard/reviews)

### Publishing, embeds, browser boundaries and provider policy

- **P1 — YouTube Required Minimum Functionality:** [https://developers.google.com/youtube/terms/required-minimum-functionality](https://developers.google.com/youtube/terms/required-minimum-functionality)
- **P2 — WHATWG origins and cross-document messaging:** [https://html.spec.whatwg.org/multipage/browsers.html](https://html.spec.whatwg.org/multipage/browsers.html) ; [https://html.spec.whatwg.org/multipage/web-messaging.html](https://html.spec.whatwg.org/multipage/web-messaging.html)
- **P3 — YouTube video resource and `publishAt`:** [https://developers.google.com/youtube/data/reference/rest/v3/videos](https://developers.google.com/youtube/data/reference/rest/v3/videos) — authorization: [https://developers.google.com/youtube/data/guides/authentication](https://developers.google.com/youtube/data/guides/authentication)
- **P4 — LinkedIn Posts and Videos APIs:** [https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/posts-api?view=li-lms-2026-11](https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/posts-api?view=li-lms-2026-11) ; [https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/videos-api?view=li-lms-2026-11](https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/videos-api?view=li-lms-2026-11)
- **P5 — TikTok Direct Post reference:** [https://developers.tiktok.com/docs/en/content-posting-api-reference-direct-post](https://developers.tiktok.com/docs/en/content-posting-api-reference-direct-post)
- **P6 — TikTok required sharing UX:** [https://developers.tiktok.com/docs/en/content-sharing-guidelines](https://developers.tiktok.com/docs/en/content-sharing-guidelines)
- **P7 — YouTube IFrame Player API:** [https://developers.google.com/youtube/iframe_api_reference](https://developers.google.com/youtube/iframe_api_reference)
- **P8 — YouTube policy-compliance guide:** [https://developers.google.com/youtube/terms/developer-policies-guide](https://developers.google.com/youtube/terms/developer-policies-guide)
- **P9 — YouTube additional derived-metrics/data-storage policies:** [https://developers.google.com/youtube/terms/derived-metrics-policy](https://developers.google.com/youtube/terms/derived-metrics-policy) — read with Developer Policies, P14; not automatic permission.
- **P10 — Vimeo official Player SDK:** [https://github.com/vimeo/player.js](https://github.com/vimeo/player.js)
- **P11 — TikTok Embed Player:** [https://developers.tiktok.com/docs/en/embed-player](https://developers.tiktok.com/docs/en/embed-player)
- **P12 — Facebook Embedded Video Player API:** [https://developers.facebook.com/docs/plugins/embedded-video-player/api/](https://developers.facebook.com/docs/plugins/embedded-video-player/api/) — official search extraction supported the interface; current live integration remains conditional.
- **P13 — Instagram oEmbed and display-only limits:** [https://developers.facebook.com/documentation/instagram-platform/oembed](https://developers.facebook.com/documentation/instagram-platform/oembed)
- **P14 — YouTube Developer Policies, including III.F.3.b playback-action restrictions:** [https://developers.google.com/youtube/terms/developer-policies](https://developers.google.com/youtube/terms/developer-policies)
- **P15 — Facebook Page video publication:** [https://developers.facebook.com/documentation/video-api/guides/publishing](https://developers.facebook.com/documentation/video-api/guides/publishing)
- **P16 — X API access and usage pricing:** [https://docs.x.com/x-api/introduction](https://docs.x.com/x-api/introduction)
- **P17 — X official media and post APIs:** [https://docs.x.com/xdks/typescript/reference/clients/media](https://docs.x.com/xdks/typescript/reference/clients/media) ; [https://docs.x.com/xdks/typescript/reference/clients/posts](https://docs.x.com/xdks/typescript/reference/clients/posts)
- **P18 — Reddit commercial access:** [https://support.reddithelp.com/hc/en-us/articles/14945211791892-Developer-Platform-Accessing-Reddit-Data](https://support.reddithelp.com/hc/en-us/articles/14945211791892-Developer-Platform-Accessing-Reddit-Data) ; [https://redditinc.com/policies/data-api-terms](https://redditinc.com/policies/data-api-terms)
- **P19 — YouTube supported player parameters and deprecations:** [https://developers.google.com/youtube/player_parameters](https://developers.google.com/youtube/player_parameters)
- **P20 — Product Hunt launch fields and direct-link requirement, 1 November 2026:** [https://help.producthunt.com/en/articles/17834537-4-build-your-product-page](https://help.producthunt.com/en/articles/17834537-4-build-your-product-page)
- **P21 — Product Hunt API privileges/commercial permission and published mutations:** [https://api.producthunt.com/v2/docs](https://api.producthunt.com/v2/docs) ; [https://api-v2-docs.producthunt.com/operation/mutation/](https://api-v2-docs.producthunt.com/operation/mutation/)
- **P22 — Reddit Responsible Builder Policy and public API migration:** [https://support.reddithelp.com/hc/en-us/articles/42728983564564-Responsible-Builder-Policy](https://support.reddithelp.com/hc/en-us/articles/42728983564564-Responsible-Builder-Policy) ; [https://support.reddithelp.com/hc/en-us/articles/54353370049684-Changelog-October-8-2026](https://support.reddithelp.com/hc/en-us/articles/54353370049684-Changelog-October-8-2026)
- **P23 — TikTok photo-post fields, 16 December 2026:** [https://developers.tiktok.com/docs/en/content-posting-api-reference-photo-post](https://developers.tiktok.com/docs/en/content-posting-api-reference-photo-post)
- **P24 — TikTok photo/media transfer and verified URL requirements:** [https://developers.tiktok.com/docs/en/content-posting-api-media-transfer-guide](https://developers.tiktok.com/docs/en/content-posting-api-media-transfer-guide)
- **P25 — YouTube public, private and unlisted visibility:** [https://support.google.com/youtube/answer/157177?hl=en](https://support.google.com/youtube/answer/157177?hl=en)
- **P26 — YouTube clickable link locations, supplementary distribution reference:** [https://support.google.com/youtube/answer/13748639?hl=en](https://support.google.com/youtube/answer/13748639?hl=en)
- **P27 — X links and mandatory t.co wrapping:** [https://help.x.com/en/using-x/how-to-post-a-link](https://help.x.com/en/using-x/how-to-post-a-link)
- **P28 — Reddit post types and community-specific rules:** [https://support.reddithelp.com/hc/en-us/articles/360060422572-How-do-I-post-and-comment-on-Reddit](https://support.reddithelp.com/hc/en-us/articles/360060422572-How-do-I-post-and-comment-on-Reddit)
- **P29 — Open Graph preview metadata:** [https://ogp.me/](https://ogp.me/)
- **P30 — TikTok profile website-link help entry:** [https://support.tiktok.com/en/getting-started/setting-up-your-profile](https://support.tiktok.com/en/getting-started/setting-up-your-profile) ; [https://support.tiktok.com/en/getting-started/setting-up-your-profile/linking-another-social-media-account](https://support.tiktok.com/en/getting-started/setting-up-your-profile/linking-another-social-media-account) — linked help article body was unreadable; current account/region eligibility and follower thresholds were not established.
- **P31 — Facebook Pages link/photo posts and scheduling:** [https://developers.facebook.com/documentation/pages-api/posts](https://developers.facebook.com/documentation/pages-api/posts)
- **P32 — YouTube upload API and OAuth scopes:** [https://developers.google.com/youtube/data/reference/rest/v3/videos/insert](https://developers.google.com/youtube/data/reference/rest/v3/videos/insert)
- **M1 — W3C timing references:** [https://www.w3.org/TR/hr-time/](https://www.w3.org/TR/hr-time/) ; [https://www.w3.org/TR/media-timed-events/](https://www.w3.org/TR/media-timed-events/)

### Experiment methodology

- **E1 — Gordon et al., comparison of observational and randomized advertising measurement, 2019:** [https://kellogg.northwestern.edu/academics-research/research/detail/2019/a-comparison-of-approaches-to-advertising-measurement-evidence-from/](https://kellogg.northwestern.edu/academics-research/research/detail/2019/a-comparison-of-approaches-to-advertising-measurement-evidence-from/)
- **E2 — Hernán and Monge, selection by conditioning on a collider, BMJ 2023:** [https://www.bmj.com/content/381/bmj.p1135](https://www.bmj.com/content/381/bmj.p1135) — related experiment interpretation: [https://www.microsoft.com/en-us/research/articles/patterns-of-trustworthy-experimentation-post-experiment-stage/](https://www.microsoft.com/en-us/research/articles/patterns-of-trustworthy-experimentation-post-experiment-stage/)
- **E3 — Fabijan et al., diagnosing sample-ratio mismatch, KDD 2019:** [https://www.microsoft.com/en-us/research/publication/diagnosing-sample-ratio-mismatch-in-online-controlled-experiments-a-taxonomy-and-rules-of-thumb-for-practitioners/](https://www.microsoft.com/en-us/research/publication/diagnosing-sample-ratio-mismatch-in-online-controlled-experiments-a-taxonomy-and-rules-of-thumb-for-practitioners/)
- **E4 — Johari, Pekelis and Walsh, always-valid inference:** [https://arxiv.org/abs/1512.04922](https://arxiv.org/abs/1512.04922)
- **E5 — Hernán and Robins, author-hosted causal inference reference:** [https://miguelhernan.org/whatifbook](https://miguelhernan.org/whatifbook) — general causal framework; experiment multiplicity/stopping proposal also informed by E4.
- **E6 — NIST proportion-test sample-size planning:** [https://www.itl.nist.gov/div898/handbook/prc/section2/prc242.htm](https://www.itl.nist.gov/div898/handbook/prc/section2/prc242.htm) — the blueprint's two-arm number is an explicitly stated approximation, not a quoted NIST example.
- **E7 — Ugander et al., graph cluster randomization and interference:** [https://arxiv.org/abs/1305.6979](https://arxiv.org/abs/1305.6979)

### OpenAI application and ChatGPT integration

- **A1 — Function calling:** [https://developers.openai.com/api/docs/guides/function-calling](https://developers.openai.com/api/docs/guides/function-calling)
- **A2 — Structured Outputs:** [https://developers.openai.com/api/docs/guides/structured-outputs](https://developers.openai.com/api/docs/guides/structured-outputs)
- **A3 — Responses remote MCP/tools:** [https://developers.openai.com/api/docs/guides/tools-connectors-mcp](https://developers.openai.com/api/docs/guides/tools-connectors-mcp)
- **A4 — ChatGPT custom MCP:** [https://developers.openai.com/api/docs/guides/custom-mcp-server](https://developers.openai.com/api/docs/guides/custom-mcp-server)
- **A5 — Authenticated plugin/MCP access:** [https://developers.openai.com/plugins/build/auth](https://developers.openai.com/plugins/build/auth)
- **A6 — OpenAI API data controls:** [https://developers.openai.com/api/docs/guides/your-data](https://developers.openai.com/api/docs/guides/your-data)

### Google video search and measurement

- **S1 — Video SEO best practices:** [https://developers.google.com/search/docs/appearance/video](https://developers.google.com/search/docs/appearance/video)
- **S2 — Canonical URLs:** [https://developers.google.com/search/docs/crawling-indexing/consolidate-duplicate-urls](https://developers.google.com/search/docs/crawling-indexing/consolidate-duplicate-urls)
- **S3 — VideoObject, Clip and SeekToAction:** [https://developers.google.com/search/docs/appearance/structured-data/video](https://developers.google.com/search/docs/appearance/structured-data/video)
- **S4 — Video sitemaps:** [https://developers.google.com/search/docs/crawling-indexing/sitemaps/video-sitemaps](https://developers.google.com/search/docs/crawling-indexing/sitemaps/video-sitemaps)
- **S5 — Search Console performance metrics:** [https://support.google.com/webmasters/answer/7576553?hl=en](https://support.google.com/webmasters/answer/7576553?hl=en)
- **S6 — Search Analytics API aggregation and row limits:** [https://developers.google.com/webmaster-tools/v1/searchanalytics/query](https://developers.google.com/webmaster-tools/v1/searchanalytics/query)
- **S7 — Search Console dimensions, privacy suppression and canonical aggregation:** [https://support.google.com/webmasters/answer/17011259?hl=en](https://support.google.com/webmasters/answer/17011259?hl=en)

### Existing CRM and nurture integration

- **C1 — HubSpot Contacts API:** [https://developers.hubspot.com/docs/api-reference/latest/crm/objects/contacts/guide](https://developers.hubspot.com/docs/api-reference/latest/crm/objects/contacts/guide)
- **C2 — HubSpot Deals API:** [https://developers.hubspot.com/docs/api-reference/latest/crm/objects/deals/guide](https://developers.hubspot.com/docs/api-reference/latest/crm/objects/deals/guide)
- **C3 — HubSpot Properties API:** [https://developers.hubspot.com/docs/api-reference/latest/crm/properties/guide](https://developers.hubspot.com/docs/api-reference/latest/crm/properties/guide)
- **C4 — HubSpot custom-object entitlement:** [https://knowledge.hubspot.com/object-settings/create-custom-objects](https://knowledge.hubspot.com/object-settings/create-custom-objects)
- **C5 — HubSpot February 2026 changes/custom events:** [https://developers.hubspot.com/changelog/february-2026-developer-rollup](https://developers.hubspot.com/changelog/february-2026-developer-rollup) ; [https://knowledge.hubspot.com/reports/create-custom-events](https://knowledge.hubspot.com/reports/create-custom-events)
- **C6 — HubSpot integration marketing-contact settings:** [https://knowledge.hubspot.com/integrations/manage-marketing-contacts-settings-for-your-integrations](https://knowledge.hubspot.com/integrations/manage-marketing-contacts-settings-for-your-integrations)
- **C7 — Mailchimp authentication:** [https://mailchimp.com/developer/marketing/api-concepts/authentication](https://mailchimp.com/developer/marketing/api-concepts/authentication)
- **C8 — Mailchimp existing-member events:** [https://mailchimp.com/developer/marketing/api/lists/members/create-member-event](https://mailchimp.com/developer/marketing/api/lists/members/create-member-event)
- **C9 — Mailchimp member status/upserts:** [https://mailchimp.com/developer/marketing/api/lists/members/upsert-member](https://mailchimp.com/developer/marketing/api/lists/members/upsert-member) ; [https://mailchimp.com/help/about-your-contacts/](https://mailchimp.com/help/about-your-contacts/)
- **C10 — Mailchimp event and automation plan differences:** [https://mailchimp.com/help/use-events-behavioral-targeting/](https://mailchimp.com/help/use-events-behavioral-targeting/) — event-property segmentation descriptions conflict; verify the account before relying on that optional capability.
- **C11 — Mailchimp flow conditions/exits:** [https://mailchimp.com/help/edit-customer-journey-map/](https://mailchimp.com/help/edit-customer-journey-map/)
- **C12 — HubSpot request validation/webhooks:** [https://developers.hubspot.com/docs/apps/developer-platform/build-apps/authentication/request-validation](https://developers.hubspot.com/docs/apps/developer-platform/build-apps/authentication/request-validation) ; [https://developers.hubspot.com/docs/apps/developer-platform/add-features/configure-webhooks](https://developers.hubspot.com/docs/apps/developer-platform/add-features/configure-webhooks)
- **C13 — Mailchimp Marketing webhooks/signature verification:** [https://mailchimp.com/developer/marketing/api-concepts/webhooks](https://mailchimp.com/developer/marketing/api-concepts/webhooks)

### Existing product boundary

- **T1 — Saved Library ticket register, `content-creator-pro-ticket-register.html`:** [https://chatgpt.com/library?file_id=libfile_fde3_f-7e6d46eb191c8191b577905ee8f991ca_5c01b4ee271c8191a4c2a1d9ecc8684e&account_id=personal](https://chatgpt.com/library?file_id=libfile_fde3_f-7e6d46eb191c8191b577905ee8f991ca_5c01b4ee271c8191a4c2a1d9ecc8684e&account_id=personal) — CC-06, CC-213 and CC-221 boundaries checked in the register; implementation/completion not verified.
