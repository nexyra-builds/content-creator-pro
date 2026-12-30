//! CC-147 · Build animation authoring in the existing Graphics panel
//! Assignment: planning/tickets/CC-147.md
//! Prerequisites: CC-53, CC-146

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-147 · Build animation authoring in the existing Graphics panel
///
/// A creator must be able to draw custom scenes through source or an optional assistant without leaving the reference layout.
///
/// A user can select a range, type a prompt or edit files manually and see an editable result in the viewer.
///
/// # Implementation checklist
/// - [ ] `CC-147.01` Provide Templates, Create and My graphics.
/// - [ ] `CC-147.02` Expose Describe, Preview, Add to timeline and expandable Code.
/// - [ ] `CC-147.03` Implement file tree, import, scene selection, diagnostics and history.
/// - [ ] `CC-147.04` Keep the last good preview and Stop visible while writing, rendering or checking.
/// - [ ] `CC-147.05` Never import Python during source inspection.
/// - [ ] `CC-147.06` Allow native whole-clip positioning separately from internal edits.
///
/// # Required behavior and failure handling
/// Start with no provider or keys. Import a custom tree, change a file and cancel. Confirm history remains and import caused no execution.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn open_animation_authoring(
    ctx: &TaskContext,
    selection: Selection,
    source: Option<AnimationManifest>,
    prompt: Option<&str>,
    working_text: Option<&str>,
    selected_engine: Option<&SceneEngine>,
) -> Result<AnimationDraft, Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-147"));
    }
    if let Selection::Range(range) = &selection {
        let start = range.start;
        let end = range.end_exclusive;
        if start.ticks < 0 || start.rate != end.rate || start.ticks >= end.ticks {
            return Err(Failure::Invalid("Select a nonempty animation range."));
        }
    }
    // The editor owns a detached working copy. Merely opening it must never
    // import Python, contact a provider or modify the archive.
    let mut classes = Vec::new();
    let mut diagnostic = None;
    if let Some(text) = working_text {
        if text.len() > 8 * 1024 * 1024 || text.contains('\0') {
            return Err(Failure::Invalid("Choose UTF-8 Python source up to 8 MiB."));
        }
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&tree_sitter_python::LANGUAGE.into())
            .map_err(|_| Failure::Unavailable("Python syntax inspector unavailable."))?;
        let cancelled = || ctx.cancelled.load(std::sync::atomic::Ordering::Acquire);
        let mut stop = |_: &tree_sitter::ParseState| cancelled();
        let tree = parser
            .parse_with_options(
                &mut |offset, _| &text.as_bytes()[offset..],
                None,
                Some(tree_sitter::ParseOptions::new().progress_callback(&mut stop)),
            )
            .ok_or(Failure::Cancelled("Inspection stopped."))?;
        let root = tree.root_node();
        if root.has_error() {
            let mut node = root;
            while let Some(child) = (0..node.child_count())
                .filter_map(|i| node.child(i))
                .find(|child| child.has_error())
            {
                node = child;
            }
            diagnostic = Some(format!(
                "Check Python syntax near line {}, column {}.",
                node.start_position().row + 1,
                text[..node.start_byte()]
                    .rsplit('\n')
                    .next()
                    .unwrap_or_default()
                    .chars()
                    .count()
                    + 1
            ));
        } else {
            // CC-147.03/05. Inspect top-level declarations in source order.
            // Decorators, import aliases and local subclasses need no interpreter.
            let engine = selected_engine.or_else(|| source.as_ref().map(|m| &m.runtime.engine));
            let mut aliases = std::collections::BTreeMap::new();
            let mut local = std::collections::BTreeSet::new();
            let mut declared = std::collections::BTreeSet::new();
            for node in root.named_children(&mut root.walk()) {
                if cancelled() {
                    return Err(Failure::Cancelled("Inspection stopped."));
                }
                let node = node.child_by_field_name("definition").unwrap_or(node);
                if matches!(node.kind(), "import_statement" | "import_from_statement") {
                    let from = node
                        .child_by_field_name("module_name")
                        .map(|n| &text[n.byte_range()]);
                    // CC-152.06 / CC-153.05. Inspect unconditional imports only.
                    // A wildcard import has a module but no named children.
                    let mut cursor = node.walk();
                    let modules = from.into_iter().chain(
                        node.children_by_field_name("name", &mut cursor)
                            .filter(|_| from.is_none())
                            .map(|item| {
                                &text[item
                                    .child_by_field_name("name")
                                    .unwrap_or(item)
                                    .byte_range()]
                            }),
                    );
                    for module in modules {
                        match (engine, module.split('.').next()) {
                            (Some(SceneEngine::ManimGl), Some("manim")) => {
                                return Err(Failure::Invalid(
                                    "This script uses Manim Community. Choose Manual → Manim Community and render again.",
                                ));
                            }
                            (Some(SceneEngine::ManimCommunity), Some("manimlib")) => {
                                return Err(Failure::Invalid(
                                    "This script uses ManimGL. Choose ManimGL and render again.",
                                ));
                            }
                            _ => (),
                        }
                    }
                    for item in node.children_by_field_name("name", &mut node.walk()) {
                        let original = &text[item
                            .child_by_field_name("name")
                            .unwrap_or(item)
                            .byte_range()];
                        let alias = item
                            .child_by_field_name("alias")
                            .map(|n| &text[n.byte_range()])
                            .unwrap_or(original);
                        aliases.insert(
                            alias,
                            from.map_or_else(
                                || original.to_owned(),
                                |module| format!("{module}.{original}"),
                            ),
                        );
                    }
                    continue;
                }
                if node.kind() != "class_definition" {
                    continue;
                }
                let Some(name) = node.child_by_field_name("name") else {
                    continue;
                };
                let name = &text[name.byte_range()];
                if !declared.insert(name) {
                    diagnostic = Some(format!(
                        "Duplicate class at line {}. Use distinct names.",
                        node.start_position().row + 1
                    ));
                    classes.clear();
                    break;
                }
                let Some(bases) = node.child_by_field_name("superclasses") else {
                    continue;
                };
                if bases.named_children(&mut bases.walk()).any(|base| {
                    if !matches!(base.kind(), "identifier" | "attribute") {
                        return false;
                    }
                    let raw = &text[base.byte_range()];
                    if local.contains(raw) {
                        return true;
                    }
                    let prefix = raw.split('.').next().unwrap_or(raw);
                    let resolved = aliases
                        .get(prefix)
                        .map(|v| format!("{v}{}", &raw[prefix.len()..]));
                    let path = resolved.as_deref().unwrap_or(raw);
                    let leaf = path.rsplit('.').next().unwrap_or_default();
                    (!path.contains('.')
                        || path.starts_with("manimlib.")
                        || path.starts_with("manim."))
                        && matches!(
                            leaf,
                            "Scene"
                                | "MovingCameraScene"
                                | "ThreeDScene"
                                | "InteractiveScene"
                                | "VectorScene"
                                | "LinearTransformationScene"
                                | "ZoomedScene"
                                | "SpecialThreeDScene"
                                | "GraphScene"
                        )
                }) {
                    local.insert(name);
                    classes.push(name.to_owned());
                }
            }
            if classes.is_empty() && diagnostic.is_none() {
                diagnostic = Some("No top-level Scene subclass found. For a multi-file import, select the Python file that defines the scene.".into());
            }
        }
    }
    Ok(AnimationDraft {
        classes,
        diagnostic,
        selection,
        source,
        prompt: prompt.map(str::to_owned),
    })
}
