# Production workspace reconciliation

2026-12-13. Implemented on the former **v2** codebase, now [prod](../prod). The v1 reporter was transferred before v1 was deleted. All 747 v2 files survived the rename with identical hashes at the rename boundary; subsequent changes are the scoped implementation and progress updates described here. The original JIRA files and archives remain intact.

## Final requested interface

The application has a permanent, thin **black top bar** with the app icon immediately left of **File** and **Help**. These are its only top-level menus. The duplicate editor-header icon and its empty spacer were removed, so the Nexyra wordmark and project text start at the normal header inset. The bar surrounds launch, editor, settings and the fullscreen viewer; it has no hover-dismiss timer or hide animation.

True fullscreen is retained. Its minimize, restore and close buttons dispatch the existing native window actions and guarded Quit flow. Outside fullscreen, the operating system supplies normal window decorations. The bar is shared Rust/Iced application UI, consistent with the user's clarified VS Code-style request; it is not an OS-global menu implementation.

| File | Implemented behavior |
| --- | --- |
| Save | Uses the existing project/list save path and preserves failure/cancellation handling. |
| Save As | Picks a new destination. A named `.ccp` uses a complete SQLite backup, including journal/history, validates before publication and refuses to overwrite an existing destination. Legacy `.ccplist` files remain lists. The active path changes only after publication; file-bound analysis/library work is invalidated. |
| Create portable project | Restores access to the existing snapshot/selected-original bundle workflow, retaining its project validation. |
| Settings | Opens the existing settings view. |
| Upload Video | Dedicated MP4/MOV picker, followed by the existing probe, identity checks and import transaction. |
| Upload Sound File | Dedicated WAV/M4A picker, followed by the same validated import path. |
| Upload Image | Dedicated PNG/JPEG picker with real bounded decoding, verified original identity, persisted still metadata and background RGBA preview. Stills have zero duration rather than a fabricated video track. |
| Auto Save | A persisted on/off checkbox. Every 30 seconds while eligible, saves a named dirty document or retries pending save maintenance through the existing single file-operation owner. Skips untitled documents, playback, busy work and modals; never opens a timer-driven picker. A failure pauses automatic retries until manual Save or a toggle. Turning it off leaves the durable edit journal intact. |

| Help | Implemented behavior |
| --- | --- |
| Documentation | Shows “coming soon” while no documentation site exists. A build configured with the HTTPS `NEXYRA_DOCS_URL` opens documentation separately in the default browser. No fictional URL or empty web page was added. |
| Report a bug or request a feature | Transfers v1's form, title/description validation, searchable repository labels, background submission, local SQLite submission accounting and issue-receipt validation. Existing `RANDOM_SEED` naming is preserved; its value is not included in this report. |

Menus are anchored beneath the top-bar buttons. They remain reachable over settings and fullscreen media. Escape closes the local menu first; reporting blocks editor input while allowing window events and background completions. Label responses from an older report session cannot replace a newer one.

## Scope and JIRA trace

| Ticket | Work delivered in this change | Recorded completion delta |
| --- | --- | ---: |
| CC-47 / CC-49 | Permanent top-bar composition, fullscreen window actions and content/menu placement across workspace views. | 0 |
| CC-48 | Single top-bar icon; editor wordmark/project text aligned to the normal left inset. | 0 |
| CC-50 | Safe Save As and opt-in idle Auto Save using existing document ownership. | 0 |
| CC-51 | Requested File/Help contents, typed upload routes and future documentation action. | 0 |
| CC-54 | Background reporter, preference, Save As and still-preview work; cancellation and stale-result handling. | 0 |
| CC-55 | Shared menu dispatch and pinned-Iced-compatible noncapturing keyboard events resolved against current editor state. | 0 |
| CC-58 | Removed the top bar's hide/reveal animation and timer subscriptions. | 0 |
| CC-84 | Actual PNG/JPEG probing, still metadata storage and verified preview. Other mixed-media requirements remain partial. | 0 |

CC-32 has one supporting metadata validation adjustment: zero duration is allowed only for PNG/JPEG stills with positive dimensions. Timed-media validation stays strict. No new test or test case was written, and v1's reporter test module was not copied.

The full recorded register remains unchanged in category counts:

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **32** | **32** | **0** |
| Partially implemented | 36 | 36 | 0 |
| Remaining | 211 | 211 | 0 |
| Human UAT completed | 0 | 0 | — |
| **Total** | **279** | **279** | **—** |

These remain recorded labels. This change does not certify the unrelated gaps identified in the [earlier 68-ticket audit](JIRA_IMPLEMENTATION_COMPARISON.md). Progress descriptions were updated without promoting any partial ticket. Installer work remains deferred.

## Implementation locations

- [main.rs](../prod/apps/creator-desktop/src/main.rs): command dispatch, reporter, preference storage, Auto Save scheduling, still-preview completion and window lifecycle.
- [ui.rs](../prod/apps/creator-desktop/src/ui.rs): black bar, icon placement, menu contents, modal layout and still-viewer controls.
- [session.rs](../prod/apps/creator-desktop/src/session.rs): typed pickers, transactional imports and Save As.
- [performance.rs](../prod/apps/creator-desktop/src/performance.rs): still-preview branch before video/audio analysis; serialized background decode and cancellation.
- [headers.rs](../prod/workers/creator-render/src/headers.rs), [probe client](../prod/crates/creator-probe/src/lib.rs) and [project storage](../prod/crates/creator-storage/src/cc_032.rs): bounded still validation and metadata preservation.
- [progress.tsv](../prod/planning/progress.tsv): updated delivered/outstanding descriptions; generated planner output remains at 279 tickets.

The dependency changes add direct desktop reporter/image edges, the missing `creator-studio` lock edge, the render-worker image edge and PNG/JPEG features for the already locked image crate. No package versions were upgraded. Root navigation and the JIRA consultation tool now use `prod`; historical audit references retain their original revision context.

## Verification and limits

Passed the existing desktop/render-worker Cargo check and build with locked dependencies in the Linux environment. Regenerated the existing planner with `cargo run --locked --offline -p creator-plan -- --write`. The existing JIRA index check still covers all 322 physical files and 109 archive members.

Ran the actual desktop `--probe` path against the repository's existing `assets/brand/cc-pro-v7.png`: returned PNG, 1024 × 1024 and duration 0. Rendered the existing `--startup-frames 2250` path offscreen and converted its **BGRA** output correctly for [the current editor preview](screenshots/prod-file-help.png). This offscreen path does not receive native window-open events and is not evidence of physical fullscreen window controls or input acceptance.

The shared Windows/macOS code paths were not built or exercised on native hosts. Save As history/undo reopening, native pickers, disk-failure recovery, preference restart and real GitHub submission were not exercised. No live report was submitted. The follow-up preview build below resolves the unused Portable warning by restoring its existing File action.

PNG/JPEG support is deliberately bounded to 16,384 pixels per axis and 128 MiB decoded/RGBA buffers. Animated PNG, SVG, complete orientation/alpha metadata contracts and staged multi-file ingest remain outstanding under CC-84. The original pixels and source identities are preserved; image orientation qualification is not claimed.

**Measured performance improvements:** no comparative benchmark was run. Background I/O/decoding, bounded preview ownership and removal of bar hide timers are implementation facts, not measured latency percentages or whole-application real-time claims.

## Follow-up correction — Help reporting, warning and header alignment

2026-12-13. CC-48 / CC-51 / CC-55, with the existing CC-36 menu entry restored. Removed the obsolete logo spacer from the editor header, restored **File → Create portable project…**, and removed the new file-operation busy restriction from both Help's reporting item and its dispatch handler. Reporting remains unavailable while a saved Quit is pending, because that completion exits the application. Ordinary file completions retain the reporter fields and can finish while its modal is open.

At this initial diagnosis, the issue-creation backend and embedded credential matched `HEAD:v1/apps/creator-desktop/src/main.rs`. Both `github_fetch_labels` and `github_create_issue` already decode `RANDOM_SEED` using the standard Base64 decoder immediately before the request. The value decodes successfully to a GitHub-token-formatted string, with no surrounding whitespace or control characters. No credential value is included here.

A read-only request to the configured repository labels endpoint, using that **decoded** credential and the original curl header/transport configuration, returned **HTTP 401, “Bad credentials”**. This established an authentication blocker requiring a replacement credential; see the later credential update below. Renaming the variable or adding a second decode will not repair a rejected credential. No issue was created, no quota was consumed and no live POST was attempted.

Validation: `cargo build --locked --offline -p creator-desktop --profile preview` passed without warnings after the final source change. The existing `--startup-frames 2250` export was rendered and its BGRA output converted to the updated editor preview above; the wordmark now starts at the normal left inset. No new tests or test cases were written. No comparative performance benchmark was run. The 32 / 36 / 211 / 0 status totals remain unchanged; this correction does not close the full CC-48, CC-51 or CC-55 requirements.

### Continued reporting failure — authentication diagnosis

The user's subsequent screenshot shows the real Submit action returning HTTP 401. Reporting was still blocked at that point; the menu correction and successful build had not restored authentication. Both available v1 source-history revisions (`444dc38` and `6dad87d`) contained the same credential as `prod` at diagnosis; their authentication helpers differ only by the earlier identifier rename. No alternate credential was found in that history.

A separate read-only `GET https://api.github.com/user` through Python HTTPS, using the locally decoded credential and bypassing the application and curl entirely, also returned HTTP 401 with the response message “Bad credentials.” This independently reproduces credential rejection without creating an issue or using a local quota slot. The response does not establish when or why the credential stopped being accepted. GitHub documents invalid-credential responses in its [REST authentication guidance](https://docs.github.com/en/rest/authentication/authenticating-to-the-rest-api#failed-login-limit).

No additional application code was changed for this diagnosis. At that point, a valid replacement reporting credential was needed before authentication could be rechecked and the application rebuilt. Successful issue submission remained unverified. Status counts and performance claims are unchanged.

### Authorized reporting credential update

2026-12-13, CC-55. The user supplied a replacement credential and explicitly requested Base64 storage in `RANDOM_SEED`. Only that constant's value changed in application code. Encoding was verified by decoding it back to the supplied value in memory; the plaintext credential is absent from the source. Existing runtime decoding, request headers, endpoints, issue payloads and quota handling remain unchanged. No credential value is recorded here.

The configured repository labels endpoint returned **HTTP 200** using the decoded replacement credential and the reporter's curl header/transport configuration. It returned 10 labels, including both required type labels, `bug` and `enhancement`. This resolves the observed authentication failure for that request. No live issue POST was attempted, no report quota was consumed and successful issue creation is not claimed from the read-only check.

`cargo build --locked --offline -p creator-desktop --profile preview` passed with no warnings or errors. The updated binary is `prod/target/preview/creator-desktop`; an already running process must be restarted to use the newly compiled credential. No new tests or test cases were written. No comparative performance benchmark was run. The register remains 32 CodeComplete / 36 Partial / 211 Remaining / 0 UAT, total 279.

### Latest credential replacement after the reported HTTP 403

2026-12-13, CC-55. The user reported an issue submission returning GitHub HTTP 403 with the previous replacement credential, then explicitly supplied another credential for `RANDOM_SEED`. Its Base64 value replaced the previous value, with an exact in-memory decode round-trip and confirmation that the plaintext token is absent from the source. Existing report logic is unchanged.

A read-only repository labels request using the latest decoded credential returned **HTTP 200**, with 10 labels including `bug` and `enhancement`. This verifies access to read labels; it does not prove issue-write permission or a successful issue POST. No live issue was created and the local quota was untouched.

`cargo build --locked --offline -p creator-desktop --profile preview` passed with no warnings or errors. Restart `prod/target/preview/creator-desktop` to load this compiled credential. No tests or test cases were written, and no performance benchmark was run. Register totals remain 32 CodeComplete / 36 Partial / 211 Remaining / 0 UAT, total 279.
