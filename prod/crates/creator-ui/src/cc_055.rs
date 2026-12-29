//! CC-55 · Centralize commands and editable keyboard shortcuts
//! Assignment: planning/tickets/CC-55.md
//! Prerequisites: CC-53

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-55 · Centralize commands and editable keyboard shortcuts
///
/// Mouse, keyboard, menus and assistive actions must use the same command validation and undo code.
///
/// Users can finish the workflow by keyboard and customize application shortcuts.
///
/// # Implementation checklist
/// - [ ] `CC-55.01` Assign stable command IDs and shared enabled states to menu, chooser, keyboard and accessibility routes.
/// - [ ] `CC-55.02` Implement complete edit and transport key bindings with context-aware text entry.
/// - [ ] `CC-55.03` Rebind, persist, restore defaults and show conflicts.
/// - [ ] `CC-55.04` Check system-reserved keys and display the granted recording shortcut or an alternative.
/// - [ ] `CC-55.05` Route keyboard range entry, numeric positioning and nudges through the same operations as dragging.
///
/// # Required behavior and failure handling
/// Rebind Split and Ctrl+Alt+Z, restart and verify the bindings. Refuse conflicting or OS-denied bindings without losing a working route or intercepting IME input.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn rebind_editor_command(
    ctx: &TaskContext,
    bindings: &[Shortcut],
    replacement: &Shortcut,
) -> Result<Vec<Shortcut>, Failure> {
    use std::{collections::BTreeSet, sync::atomic::Ordering};

    const INVALID: Failure = Failure::Invalid("CC-55");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-55"))
        } else {
            Ok(())
        }
    };
    check()?;

    // CC-55.01 / .03. Preserve the caller's stable command identity and
    // context. This function never modifies the persisted profile, so an
    // invalid binding cannot destroy a previously working shortcut.
    let identity = |item: &Shortcut| -> Result<(String, String), Failure> {
        let command = item.command.trim();
        let scope = item.scope.trim();
        if command.is_empty()
            || scope.is_empty()
            || command.chars().any(char::is_whitespace)
            || scope.chars().any(char::is_whitespace)
        {
            return Err(INVALID);
        }
        let scope = match scope.to_ascii_lowercase().as_str() {
            "app" | "application" | "global" => "global".to_owned(),
            other => other.to_owned(),
        };
        Ok((command.to_ascii_lowercase(), scope))
    };

    // CC-55.02–04. A chord is one nonmodifier key plus optional modifiers,
    // regardless of user-entered order or spelling. Accept either a single
    // "Ctrl+Alt+Z" entry or ["Ctrl", "Alt", "Z"]. Reject multi-key
    // sequences here rather than silently capturing text input or IME events.
    let chord = |item: &Shortcut| -> Result<Vec<String>, Failure> {
        let mut modifiers = BTreeSet::new();
        let mut base: Option<String> = None;
        for part in &item.keys {
            for raw in part.split('+') {
                let lower = raw.trim().to_ascii_lowercase();
                if lower.is_empty() {
                    return Err(INVALID);
                }
                let token = match lower.as_str() {
                    "control" | "ctrl" => "ctrl".to_owned(),
                    "option" | "alt" => "alt".to_owned(),
                    "command" | "cmd" | "meta" => "cmd".to_owned(),
                    "super" | "windows" | "win" => "super".to_owned(),
                    "shift" => "shift".to_owned(),
                    "," | "comma" => "comma".to_owned(),
                    "escape" | "esc" => "escape".to_owned(),
                    "return" | "enter" => "enter".to_owned(),
                    "backspace" => "backspace".to_owned(),
                    "space" | "spacebar" => "space".to_owned(),
                    "left" | "arrowleft" => "left".to_owned(),
                    "right" | "arrowright" => "right".to_owned(),
                    "up" | "arrowup" => "up".to_owned(),
                    "down" | "arrowdown" => "down".to_owned(),
                    _ => lower.clone(),
                };
                if matches!(token.as_str(), "ctrl" | "alt" | "cmd" | "super" | "shift") {
                    if !modifiers.insert(token) {
                        return Err(INVALID);
                    }
                } else if base.replace(token).is_some() {
                    return Err(INVALID);
                }
            }
        }
        let base = base.ok_or(INVALID)?;
        // Desktop settings must round-trip through Iced's Character route.
        // Keep OS-wide chords separate from the focused-window alternative.
        if item.scope.eq_ignore_ascii_case("application") {
            let (primary, foreign) = if cfg!(target_os = "macos") {
                ("cmd", "ctrl")
            } else {
                ("ctrl", "cmd")
            };
            if !modifiers.contains(primary) || modifiers.contains(foreign)
                || modifiers.contains("super")
                || !(base == "comma" || base.chars().count() == 1)
                || base.chars().any(char::is_control)
            {
                return Err(INVALID);
            }
        }
        if base.chars().any(char::is_whitespace) {
            return Err(INVALID);
        }
        // A naked printable key would intercept ordinary typing or an IME
        // composition. Escape is reserved for cancel/close across the editor.
        if modifiers.is_empty()
            && (base.chars().count() == 1
                || matches!(base.as_str(), "comma" | "escape" | "space" | "enter" | "backspace"))
        {
            return Err(INVALID);
        }
        // Fixed platform shortcuts and common desktop/window-manager chords
        // are not available for capture. Native registration must still
        // confirm platform-specific grants for global recording shortcuts.
        let has = |m: &str| modifiers.contains(m);
        if (has("cmd") && (matches!(base.as_str(), "h" | "m")
                || has("alt") && matches!(base.as_str(), "d" | "w" | "escape")))
            || (has("ctrl") && has("alt") && base == "delete")
            || (has("alt") && base == "f4")
            || (has("alt") && base == "tab")
            || (has("cmd") && matches!(base.as_str(), "tab" | "space"))
            || (has("cmd") && has("shift") && matches!(base.as_str(), "3" | "4" | "5" | "6"))
            || (has("ctrl") && has("alt") && matches!(base.as_str(), "left" | "right" | "up" | "down"))
            || (has("super") && matches!(base.as_str(), "l" | "tab"))
            || (has("ctrl") && base == "escape")
            || (has("ctrl")
                && has("alt")
                && base
                    .strip_prefix('f')
                    .and_then(|n| n.parse::<u8>().ok())
                    .is_some_and(|n| (1..=12).contains(&n)))
        {
            return Err(INVALID);
        }
        let mut output: Vec<String> = modifiers.into_iter().collect();
        output.push(base);
        Ok(output)
    };

    let target = identity(replacement)?;
    let requested = chord(replacement)?;
    let mut found = false;
    let mut output = Vec::new();
    output
        .try_reserve_exact(bindings.len().saturating_add(1))
        .map_err(|_| Failure::Unavailable("CC-55"))?;
    let mut identities = BTreeSet::new();
    for existing in bindings {
        check()?;
        let prior = identity(existing)?;
        if !identities.insert(prior.clone()) {
            return Err(INVALID);
        }
        if prior == target {
            found = true;
            // Replace at the original position so menu order and keyboard
            // traversal are not affected by a settings-only change.
            output.push(Shortcut {
                command: replacement.command.clone(),
                scope: replacement.scope.clone(),
                keys: replacement.keys.clone(),
            });
            continue;
        }
        let prior_keys = chord(existing)?;
        // A global shortcut overlaps every editor context. Two shortcuts
        // local to different, explicitly activated contexts may coexist.
        if prior_keys == requested
            && (prior.1 == target.1 || prior.1 == "global" || target.1 == "global")
        {
            return Err(INVALID);
        }
        output.push(Shortcut {
            command: existing.command.clone(),
            scope: existing.scope.clone(),
            keys: existing.keys.clone(),
        });
    }
    if !found {
        output.push(Shortcut {
            command: replacement.command.clone(),
            scope: replacement.scope.clone(),
            keys: replacement.keys.clone(),
        });
    }
    check()?;
    Ok(output)
}
