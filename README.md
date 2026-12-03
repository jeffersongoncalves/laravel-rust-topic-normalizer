![Laravel Rust Topic Normalizer](banners/laravel-rust-topic-normalizer.png)

# Laravel Rust Topic Normalizer

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-topic-normalizer?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-topic-normalizer/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-topic-normalizer/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-topic-normalizer/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-topic-normalizer?style=flat-square)](LICENSE.md)

Normalize free-form tags into unique, GitHub-style topic slugs in [Laravel for Rust](https://laravel.com/rust). Each tag is transliterated, lowercased and hyphenated, then the list is filtered by length, de-duplicated and capped.

Rust port of [jeffersongoncalves/laravel-topic-normalizer](https://github.com/jeffersongoncalves/laravel-topic-normalizer).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-topic-normalizer = { git = "https://github.com/jeffersongoncalves/laravel-rust-topic-normalizer" }
```

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_rust_topic_normalizer::TopicNormalizerServiceProvider);
    })
```

## Configuration

| Env | Default | Meaning |
|---|---|---|
| `TOPIC_NORMALIZER_MAX` | `20` | Keep at most this many topics (GitHub's limit) |
| `TOPIC_NORMALIZER_MAX_LENGTH` | `50` | Drop longer slugs |
| `TOPIC_NORMALIZER_MIN_LENGTH` | `0` | Drop shorter slugs (`0` = off) |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_topic_normalizer::{TopicNormalizer, slug};

fn topics(normalizer: Inject<TopicNormalizer>, github: &[String], keywords: &[&str]) -> Vec<String> {
    normalizer.normalize(github.iter().map(String::as_str).chain(keywords.iter().copied()))
}

assert_eq!(slug("São Paulo"), "sao-paulo");
assert_eq!(slug("me@home"), "me-at-home");

let strict = TopicNormalizer { max: 5, min_length: 3, ..TopicNormalizer::default() };
```

`slug` follows Laravel's `Str::slug`:

- the text is transliterated to ASCII;
- `_` becomes `-` and `@` becomes `-at-`;
- other punctuation is removed (`vue.js` → `vuejs`);
- runs of spaces and hyphens collapse to one `-`, and edge hyphens are trimmed.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
