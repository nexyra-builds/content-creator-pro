//! CC-57. Translate at presentation time, preserving command values, user input
//! and project identifiers. The editor and secondary viewer share a preference.
use super::{M, w};
use std::{
    borrow::Cow,
    collections::HashMap,
    sync::{
        LazyLock,
        atomic::{AtomicU8, Ordering},
    },
};

pub(crate) static LOCALE: AtomicU8 = AtomicU8::new(0);
static LABELS: LazyLock<HashMap<&str, [&str; 14]>> = LazyLock::new(|| {
    include_str!("../interface.tsv")
        .lines()
        .filter_map(|row| {
            let mut cells = row.split('\t');
            let key = cells.next()?;
            Some((
                key,
                std::array::from_fn(|_| cells.next().filter(|v| !v.is_empty()).unwrap_or(key)),
            ))
        })
        .collect()
});

pub(crate) fn translate<'a>(source: impl Into<Cow<'a, str>>) -> Cow<'a, str> {
    let value = source.into();
    let lang = LOCALE.load(Ordering::Relaxed);
    let index = match lang {
        1..=13 => lang - 1,
        14 => 0, // de-CH
        15 => 2, // fr-CH
        16 => 3, // it-CH
        17 => 13,
        _ => return value,
    } as usize;
    if let Some(row) = LABELS.get(value.as_ref()) {
        let label = row[index];
        return if lang == 14 && label.contains('ß') {
            Cow::Owned(label.replace('ß', "ss"))
        } else {
            Cow::Borrowed(label)
        };
    }
    // Status lines combine labels and counters. Keep numbers, separators,
    // paths and timecodes verbatim. Avoid allocation if there are no matches.
    if value.len() > 1024 || value.contains("://") || value.starts_with('/') || value.contains('\\')
    {
        return value;
    }
    let mut out = String::new();
    let mut offset = 0;
    let mut copied = 0;
    for segment in value.split_inclusive(|c: char| {
        c.is_ascii_digit()
            || matches!(
                c,
                '·' | '→' | '\n' | ':' | '%' | '…' | '“' | '”' | '|' | '(' | ')'
            )
    }) {
        let key = segment
            .trim_end_matches(|c: char| {
                c.is_ascii_digit()
                    || matches!(
                        c,
                        '·' | '→' | '\n' | ':' | '%' | '…' | '“' | '”' | '|' | '(' | ')'
                    )
            })
            .trim();
        if !key.is_empty()
            && let Some(row) = LABELS.get(key)
        {
            let start = offset + segment.len() - segment.trim_start().len();
            out.push_str(&value[copied..start]);
            out.push_str(row[index]);
            copied = start + key.len();
        }
        offset += segment.len();
    }
    if copied == 0 {
        return value;
    }
    out.push_str(&value[copied..]);
    if lang == 14 && out.contains('ß') {
        out = out.replace('ß', "ss");
    }
    Cow::Owned(out)
}

pub(super) fn text<'a>(value: impl w::text::IntoFragment<'a>) -> w::Text<'a> {
    // Symbols and native language names need font fallback in every locale.
    let value = translate(value.into_fragment());
    let fallback = !value.is_ascii();
    let label = w::text(value);
    if fallback {
        label.shaping(iced::advanced::text::Shaping::Advanced)
    } else {
        label
    }
}

pub(super) fn text_input<'a>(placeholder: &str, value: &str) -> w::TextInput<'a, M> {
    w::text_input(&translate(placeholder), value)
}

pub(super) fn checkbox<'a>(label: impl Into<String>, checked: bool) -> w::Checkbox<'a, M> {
    w::checkbox(translate(label.into()).into_owned(), checked)
        .text_shaping(iced::advanced::text::Shaping::Advanced)
}

#[derive(Clone, PartialEq)]
pub(super) struct Choice<T>(T);
impl<T: ToString> std::fmt::Display for Choice<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&translate(self.0.to_string()))
    }
}
pub(super) fn pick_list<'a, T: ToString + Clone + PartialEq + 'a>(
    options: impl IntoIterator<Item = T>,
    selected: Option<T>,
    choose: impl Fn(T) -> M + 'a,
) -> w::PickList<'a, Choice<T>, Vec<Choice<T>>, Choice<T>, M> {
    w::pick_list(
        options.into_iter().map(Choice).collect::<Vec<_>>(),
        selected.map(Choice),
        move |v: Choice<T>| choose(v.0),
    ).text_shaping(iced::advanced::text::Shaping::Advanced)
}
