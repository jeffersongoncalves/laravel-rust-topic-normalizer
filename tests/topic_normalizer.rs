use laravel_rust_topic_normalizer::{TopicNormalizer, slug};

#[test]
fn slugs_like_laravel() {
    assert_eq!(slug("  Laravel Framework "), "laravel-framework");
    assert_eq!(slug("São Paulo"), "sao-paulo");
    assert_eq!(slug("snake_case"), "snake-case");
    assert_eq!(slug("vue.js"), "vuejs");
    assert_eq!(slug("me@home"), "me-at-home");
    assert_eq!(slug("--a  --  b--"), "a-b");
    assert_eq!(slug("!!!"), "");
}

#[test]
fn dedupes_filters_and_caps() {
    let n = TopicNormalizer::default();
    let a = ["PHP", "php", " Laravel ", "", "x".repeat(51).as_str()].map(String::from);
    let b = ["laravel", "Filament"];
    assert_eq!(
        n.normalize(a.iter().map(String::as_str).chain(b)),
        ["php", "laravel", "filament"]
    );

    let capped = TopicNormalizer {
        max: 2,
        min_length: 3,
        ..n
    };
    assert_eq!(
        capped.normalize(["go", "rust", "zig", "java"]),
        ["rust", "zig"]
    );
    assert!(TopicNormalizer { max: 0, ..n }.normalize(["a"]).is_empty());
}
