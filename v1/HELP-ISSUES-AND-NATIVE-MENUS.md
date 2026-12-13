# CC Pro — GitHub Issues reporter (CC-55)

## Implemented source integration

In **Help → Report a Bug or Feature Request**, choose a report type, enter a short title and description, optionally select additional repository labels, and press **Submit to GitHub**. The implementation uses the fixed repository `nexyra-builds/content-creator-pro`. It cannot be pointed at a different repository from UI or user input.

- **Report a Bug:** GitHub title `BUG: {trimmed user title}`; required label `bug`.
- **Feature Request:** GitHub title `FEATURE REQUEST: {trimmed user title}`; required label `enhancement`.
- The user's text description is posted as the GitHub issue body; no project assets, logs, or recordings are attached automatically.
- **Labels dropdown:** when opening the form, the app requests the repository's current labels through the GitHub REST API (`GET /repos/nexyra-builds/content-creator-pro/labels`). The searchable multiselect shows each returned label's color and description, has checkboxes, and allows additional labels. The selected report type always contributes its one required classification label; conflicting classification cannot be added as a secondary label. The dropdown can retry a failed label fetch. When the remote label list cannot be loaded, only the required default label is submitted. Label lists are paginated up to 2,000 entries; search filters the complete loaded list.
- **Issue creation:** sends the title, body, and selected labels to `POST /repos/nexyra-builds/content-creator-pro/issues`. A 201 response must contain the approved repository's canonical issue URL. If some selected labels are absent from the creation response (GitHub can omit labels when the token's owner lacks sufficient repository access), the app attempts a single `POST /issues/{new_issue_number}/labels` for that same issue. It never creates a second issue to repair labels. If labels cannot be applied, it still reports the new issue URL along with a labeling warning.
- **Authentication:** as explicitly requested, the repository-scoped PAT is Base64-obfuscated in `apps/creator-desktop/src/main.rs` and decoded in memory when making the API request. Base64 obfuscation is **not security**; anybody with the code or binary can recover the token and invoke whatever operations GitHub grants it. The actual token is not repeated in this document. On macOS, Windows, or Linux, `curl` must be installed and available in `PATH`; HTTPS certificate verification remains enabled. The token goes through a private stdin pipe to curl, not the command line or disk.

## Rate limiter: local SQLite, rolling 60 minutes

The app records attempted submission actions with UNIX timestamps in `github-issue-reports.sqlite3`, alongside its existing per-user settings. Each Submit click opens a SQLite `IMMEDIATE` transaction and checks whether there are already two successful, pending, or ambiguous issue creations in the last 3,600 seconds. If so, the submission is denied before any GitHub POST and a blocked action is recorded. A definitive GitHub failure refunds the reserved slot; uncertain transport outcomes retain a slot to avoid duplicate issues. Each successfully created issue uses one slot, including if its label update fails.

**No live timer, polling, or background rate-limit task exists.** The check occurs when users submit. It persists across restarts and concurrently opened app windows/processes, but its scope is **the local OS user**, not all devices sharing a token. A local DB can be edited/deleted and an embedded token extracted, so this is not an abuse-resistant public-service rate limit.

## Build verification

From `Content-Creator-Pro-Rust`:

```bash
cargo build --offline --locked --workspace --profile preview
cargo test --offline --locked -p creator-desktop github_report_tests
RUST_BACKTRACE=1 ./target/preview/creator-desktop
```

For an end-to-end manual test in the application:

1. Open Help → Report a Bug or Feature Request. Confirm the repository labels are loaded, including their colors and descriptions; search and choose a secondary label.
2. Submit a clearly identified test **Bug** issue, confirm that GitHub creates `BUG: ...` and includes its body and selected labels. Record its issue number.
3. Submit a test **Feature Request** and confirm the `FEATURE REQUEST: ...` prefix and `enhancement` label.
4. Attempt a third report within the same rolling hour: it must be blocked locally without a GitHub request. Close and restart the app and verify that it remains blocked. Both test issues will be real public issues; run intentionally.

The compilation error `E0004` is addressed by exhaustive report-message handling, including error/loading/retry branches for the label dropdown. `Cargo.lock` was updated to match the desktop crate's direct dependencies, including the existing `creator-studio` dependency.

**Validation limitation:** This build environment has no installed Rust toolchain, crate cache or outbound connection to GitHub and cannot compile, test the Rust binary, or authenticate against the live API. The source, lockfile, ZIP and offline logical invariants have been inspected; run the commands above on the Ubuntu build machine to verify real execution.

## Other UI work not represented as complete

The original Nexyra branding is restored, and the oversized six-button app toolbar remains removed from the earlier partial build. Full native OS-level menus for File/Edit/Selection/View/Go/Help are **not implemented** in this patch; the existing compact File/Help access remains. No installers were generated.
