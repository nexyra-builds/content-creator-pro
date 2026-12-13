# v1 → v2 Help transfer and window-menu plan

> **Historical plan dated 2026-12-13.** This read-only plan records repository HEAD `9103e24b4659934e14be4efa250c55772cad1f30` before the current implementation and consolidation into `prod/`. The v1/v2 comparison, proposed sequence and source line references below are preserved as historical planning evidence, not the current implementation status. Navigation links now open the active `prod/` files, whose line numbers may differ. Consult the forthcoming [current implementation record](PROD_RECONCILIATION.md) for the delivered changes and verification.

Reviewed 2026-12-13. **v2 is the implementation base. This is a plan; application code and task statuses were not changed.** The accompanying [68-ticket comparison](JIRA_IMPLEMENTATION_COMPARISON.md) examines every recorded CodeComplete and Partial task against its original JIRA requirements and mapped function.

## What actually differs

A full file-content comparison found 748 files in v1 and 747 in v2: 747 shared paths, 743 identical files, four differing files and one v1-only document. There are no v2-only files. All 68 mapped implementation files for the completed/partial tasks are identical, as are both progress registers and entrypoint maps.

| Difference | Reconciliation decision |
| --- | --- |
| `apps/creator-desktop/src/main.rs` | Transfer reporting state, messages, asynchronous handlers and reporting helpers; retain v2's other behavior. Include the narrow keyboard API correction described below. |
| `apps/creator-desktop/src/ui.rs` | Transfer the reporting form, Help action and modal integration. Preserve v2's other menus and workspace content. |
| `apps/creator-desktop/Cargo.toml` | Add only the reporter's direct `base64` and bundled `rusqlite` dependencies. |
| `Cargo.lock` | Reconcile the desktop package's direct dependency edges; avoid a wholesale replacement or unrelated dependency upgrades. |
| v1-only `HELP-ISSUES-AND-NATIVE-MENUS.md` | Use as migration context; its existence does not establish that native OS menus have been implemented. |

The comparison does not establish a broad feature-completeness advantage from either folder's name. The requested direction remains v1 reporting → v2.

## Transfer sequence

1. **Keep v2's existing desktop behavior as the baseline.** The transfer is the Help → “Report a bug or feature request…” workflow and the supporting code it needs. Do not replace either desktop source file with v1's entire file. Preserve the existing File/Edit/Selection/View/Go/Help commands and editor controls while relocating the requested menu surfaces.

2. **Transfer the reporting model and dispatcher.** The source is [v1/main.rs](../prod/apps/creator-desktop/src/main.rs): `Report*` messages near line 71, `GithubLabel` near 195, `report_*` state/defaults near 231/303, update handlers near 768 and reporting helpers near 2055–2473. Preserve the name `RANDOM_SEED`; do not include its value in reports or logs. Integrate the handlers into v2's existing `Editor::update`, with explicit handling for stale responses and modal state.

3. **Transfer the actual form and its overlay connections.** The source is [v1/ui.rs](../prod/apps/creator-desktop/src/ui.rs): the `prompt` reporter branch near 1528, Help action near 1886, modal sizing near 1939 and workspace overlay condition near 2176. v2's `prompt` must borrow the editor for the text editor's lifetime instead of promising `El<'static>`. Preserve Bug/Feature Request choice, title/description validation, searchable paginated labels, loading/retry/error state and the successful issue receipt. Keep the existing local rolling-hour submission reservation and ambiguous-result accounting. Networking and SQLite work must stay off the UI thread. The current backend requires `curl`; do not claim that adding Rust dependencies supplies it.

4. **Integrate keyboard/modal handling narrowly.** v2 [main.rs](../prod/apps/creator-desktop/src/main.rs) near 1716 passes a closure capturing `bindings` and `editing` to `keyboard::on_key_press`. The pinned Iced API accepts a `fn(Key, Modifiers) -> Option<Message>` function pointer. v1's `KeyPressed` message and current-state `shortcut_action` dispatcher near 703/763/1947 provide a narrow existing remedy. Carry that correction with the report integration so shortcuts respect current modal/text-entry state. Preserve local Escape behavior and submission guards. Review window lifecycle dispatch before the broad report-modal guard so the future frame controls and window events are not accidentally suppressed.

5. **Reconcile only required manifest/lock changes.** Add `base64 = "=0.22.1"` and `rusqlite = { version = "=0.44.0", default-features = false, features = ["bundled"] }` to v2's desktop manifest. Their package records already exist in the lockfile. The v2 manifest also already declares `creator-studio`, but the desktop lockfile dependency list omits that edge; reconcile it when updating the desktop dependency list. Do not copy v1's `github_report_tests` module or add any other tests/test cases.

## Put menus in the window frame

Neither folder currently implements OS-native File/Help menus. v2 draws the menu buttons in the editing header at [ui.rs](../prod/apps/creator-desktop/src/ui.rs), near 248–285. Its other top strip at [main.rs](../prod/apps/creator-desktop/src/main.rs), near 1784, is a fullscreen-only overlay containing the title and window controls. Merely putting File/Help into that overlay would leave them absent in normal window mode.

The supplied VS Code example is achievable as a titlebar/menu layout, but platforms expose different facilities. VS Code explicitly distinguishes its custom titlebar from native titlebars. A Windows native menu attaches to a window as a menu bar; macOS uses the application's main menu; Wayland negotiates client/server decorations and does not provide arbitrary menu injection into compositor-owned titlebars. Sources: [VS Code window/menu styles](https://code.visualstudio.com/docs/configure/custom-layout#_window-and-menu-style), [Windows menu bars](https://learn.microsoft.com/en-us/windows/win32/menurc/about-menus#menu-bars-and-menus), [SetMenu](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setmenu), [AppKit mainMenu](https://developer.apple.com/documentation/appkit/nsapplication/mainmenu), [Wayland decoration protocol](https://wayland.app/protocols/xdg-decoration-unstable-v1).

| Platform | Planned placement and boundary |
| --- | --- |
| Windows | For the supplied unified appearance, put the commands in custom window chrome above the editing workspace and route minimize/maximize/close/drag to native window actions. A true Win32 menu is another native layout, with a separate menu row; it is not the same unified titlebar appearance. |
| Linux/Ubuntu | Use window chrome owned by the application for a consistent top-frame menu under X11 and Wayland. Preserve native move/resize/window actions. Do not assume a compositor can host arbitrary Iced menu widgets. |
| macOS | Use the system application menu for File/Help, preserve native window controls and Command-key behavior, and bridge menu activation into the existing typed messages. Iced has no built-in cross-platform native menu bar, so platform integration is explicit work. |

Implementation order for the frame work:

1. Establish menu placement for normal, maximized and fullscreen windows; place the editing workspace below that frame area. Keep the desktop's existing command validation and dirty-project Save/Discard/Cancel flow.
2. Move File/Help triggers and dropdown anchors together. Preserve the other v2 menus and their actions; do not replace the workspace header with v1's older header layout.
3. Keep menus reachable at compact widths and different display scales. Separate draggable empty titlebar space from interactive controls. Preserve native resize/minimize/maximize/close semantics.
4. Adapt the fullscreen reveal/dismiss state so an open menu is not hidden by the current delayed dismissal. Preserve reduced motion and stop redraw scheduling when settled.
5. Route menu clicks, keyboard activation and accessibility actions through the same existing command messages. Do not silently change File → Close (currently a menu dismissal) into application Quit. Re-anchor the reporting modal independently of the moving titlebar.

The relevant existing comments map desktop/window work to CC-08/47/49/51/55/58, and asynchronous modal behavior to CC-54. This bounded transfer does not complete those broader tickets. A platform menu bridge is supporting work for the requested top-frame integration, not a reason to replace the UI toolkit or redesign the application.

## Relevant checks when implementation is assigned

Use the existing JIRA index check, inspect the exact diff and run only directly relevant existing build/check commands for the changed desktop dependencies and supported targets available in the environment. Check the existing window/menu/report flows and existing failure handling without creating new test cases. Never submit a real GitHub report merely to validate this plan. Keep installers deferred.

No runtime build, benchmark, native-device qualification, GitHub submission or human UAT was performed for this planning review. The observed v2 keyboard signature and lockfile problems are static source findings, not compiler output from this review. Performance changes must be measured after implementation; no latency improvement is claimed here.
