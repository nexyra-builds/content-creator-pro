//! CC-57 · Externalize and qualify multilingual UI catalogs
//! Assignment: planning/tickets/CC-57.md
//! Prerequisites: CC-48, CC-55

use creator_contracts::{Failure, TaskContext, domain::*};

// Persisted index. Append new choices without changing the existing order.
pub const LANGUAGES: [&str; 18] = [
    "en", "de", "es", "fr", "it", "ja", "nl", "pt-BR", "tr", "sv", "is", "et", "lt", "sk", "de-CH",
    "fr-CH", "it-CH", "pt-PT",
];
pub const LABELS: [&str; LANGUAGES.len()] = [
    "English", "German (Deutsch)", "Spanish (Español)", "French (Français)",
    "Italian (Italiano)", "Japanese (日本語)", "Dutch (Nederlands)",
    "Portuguese – Brazil (Português do Brasil)", "Turkish (Türkçe)", "Swedish (Svenska)",
    "Icelandic (Íslenska)", "Estonian (Eesti)", "Lithuanian (Lietuvių)", "Slovak (Slovenčina)",
    "German – Switzerland (Schweizer Hochdeutsch)", "French – Switzerland (Français de Suisse)",
    "Italian – Switzerland (Italiano svizzero)", "Portuguese – Portugal (Português europeu)",
];

/// CC-57 · Externalize and qualify multilingual UI catalogs
///
/// The user interface needs complete language coverage independent of speech or caption language.
///
/// Changing UI language updates every visible and accessible label without rewriting project words.
///
/// # Implementation checklist
/// - [ ] `CC-57.01` Extract messages, plurals, tooltips, diagnostics and accessible strings with English fallback.
/// - [ ] `CC-57.02` Supply en, de, es, fr, it, ja, nl, pt-BR, tr, sv, is, et, lt and sk.
/// - [ ] `CC-57.03` Provide de-CH, fr-CH and it-CH locale variants.
/// - [ ] `CC-57.04` Handle local numerals, date formats, keyboard layouts and Unicode input while preserving canonical timing.
/// - [ ] `CC-57.05` Run pseudo-localization, missing-key checks and native review in narrow layouts.
/// - [ ] `CC-57.06` Persist UI language independently of spoken and subtitle choices.
///
/// # Required behavior and failure handling
/// Use Japanese IME and switch to German Swiss formatting with Portuguese captions. Simulate a missing translation and confirm fallback text and valid timing.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn resolve_locale_catalog(
    ctx: &TaskContext,
    locale: &str,
    fallback: &str,
) -> Result<LocaleCatalog, Failure> {
    let source = include_str!("navigation.tsv");
    let resolve = |code: &str| {
        let tag = code.trim().replace('_', "-");
        let base = tag.split('-').next().unwrap_or_default();
        let id = LANGUAGES
            .iter()
            .find(|id| id.eq_ignore_ascii_case(&tag))
            .or_else(|| LANGUAGES.iter().find(|id| id.eq_ignore_ascii_case(base)))?;
        let row = source.lines().find(|line| {
            line.split_once('\t')
                .is_some_and(|(k, _)| k == *id || id.strip_suffix("-CH") == Some(k))
        })?;
        Some((*id, row.split('\t').skip(1).collect::<Vec<_>>()))
    };
    let (id, english) = resolve("en").ok_or(Failure::Invalid("CC-57"))?;
    let default = resolve(fallback);
    let selected = resolve(locale);
    let mut catalog = LocaleCatalog {
        locale: selected
            .as_ref()
            .or(default.as_ref())
            .map_or(id, |r| r.0)
            .into(),
        entries: vec![],
        missing: vec![],
    };
    for (i, key) in english.into_iter().enumerate() {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-57"));
        }
        if key.is_empty() || catalog.entries.iter().any(|(k, _)| k == key) {
            return Err(Failure::Invalid("CC-57"));
        }
        let value = selected
            .as_ref()
            .and_then(|r| r.1.get(i))
            .filter(|v| !v.is_empty());
        if value.is_none() {
            catalog.missing.push(key.into())
        }
        let text = value
            .or_else(|| default.as_ref()?.1.get(i).filter(|v| !v.is_empty()))
            .copied()
            .unwrap_or(key);
        catalog.entries.push((key.into(), text.into()));
    }
    Ok(catalog)
}
