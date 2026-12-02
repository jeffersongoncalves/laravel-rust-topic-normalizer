//! Normalize free-form tags/topics into unique, GitHub-style slugs for Laravel for Rust:
//! transliterated, lowercased, hyphenated, length-filtered, de-duplicated and capped.

use std::collections::HashSet;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Limits, read from `TOPIC_NORMALIZER_*` env vars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopicNormalizer {
    /// Keep at most this many topics. `TOPIC_NORMALIZER_MAX`, default 20 (GitHub's limit).
    pub max: usize,
    /// Drop slugs longer than this. `TOPIC_NORMALIZER_MAX_LENGTH`, default 50.
    pub max_length: usize,
    /// Drop slugs shorter than this (0 = off). `TOPIC_NORMALIZER_MIN_LENGTH`, default 0.
    pub min_length: usize,
}

impl Default for TopicNormalizer {
    fn default() -> Self {
        Self {
            max: 20,
            max_length: 50,
            min_length: 0,
        }
    }
}

impl TopicNormalizer {
    /// Slugify each topic and keep the first `max` unique ones within the length limits, in order.
    /// Chain several lists with `a.iter().chain(b)`.
    pub fn normalize<I>(&self, topics: I) -> Vec<String>
    where
        I: IntoIterator,
        I::Item: AsRef<str>,
    {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        if self.max == 0 {
            return out;
        }
        for raw in topics {
            let topic = slug(raw.as_ref());
            if topic.is_empty()
                || topic.len() > self.max_length
                || (self.min_length > 0 && topic.len() < self.min_length)
                || !seen.insert(topic.clone())
            {
                continue;
            }
            out.push(topic);
            if out.len() >= self.max {
                break;
            }
        }
        out
    }
}

/// Laravel's `Str::slug`: ASCII transliteration, `_` → `-`, `@` → `-at-`, other punctuation
/// removed, whitespace/hyphen runs collapsed, edges trimmed.
#[must_use]
pub fn slug(value: &str) -> String {
    let ascii = deunicode::deunicode(value.trim())
        .replace('_', "-")
        .replace('@', "-at-")
        .to_lowercase();
    let mut out = String::with_capacity(ascii.len());
    for c in ascii.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if (c == '-' || c.is_whitespace()) && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_owned()
}

/// Reads `TOPIC_NORMALIZER_*` env vars and registers a shared [`TopicNormalizer`].
pub struct TopicNormalizerServiceProvider;

impl ServiceProvider for TopicNormalizerServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = TopicNormalizer::default();
        config.set(TopicNormalizer {
            max: env.get("TOPIC_NORMALIZER_MAX").unwrap_or(defaults.max),
            max_length: env
                .get("TOPIC_NORMALIZER_MAX_LENGTH")
                .unwrap_or(defaults.max_length),
            min_length: env
                .get("TOPIC_NORMALIZER_MIN_LENGTH")
                .unwrap_or(defaults.min_length),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let normalizer = *app.config().section::<TopicNormalizer>();
        app.instance(normalizer);
    }
}
