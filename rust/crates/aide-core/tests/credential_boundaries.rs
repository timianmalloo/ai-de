use aide_core::privacy::{MARKER, contains_sensitive, redact_v1, safe_text};

#[test]
fn golden_v1_families_and_utf16_offsets() {
    for (value, expected) in [
        (format!("sk-ant-api03-{}", "a".repeat(24)), "anthropic-key"),
        (format!("sk-{}", "b".repeat(24)), "openai-key"),
        (format!("sk-proj-{}", "c".repeat(24)), "openai-key"),
        (format!("xai-{}", "d".repeat(24)), "xai-key"),
        (format!("AIza{}", "e".repeat(35)), "google-key"),
        (format!("ghp_{}", "f".repeat(36)), "github-token"),
        (format!("gho_{}", "f".repeat(36)), "github-token"),
        (
            format!("github_pat_{}", "g".repeat(22)),
            "github-fine-grained",
        ),
        (format!("Bearer {}", "h".repeat(16)), "bearer"),
        ("aide-sentinel-credential-v1".into(), "test-sentinel"),
    ] {
        let raw = format!("🙂{value}{value}!");
        // Variable-length bearer keys can eat a following alphanumeric prefix.
        let (text, hits) = redact_v1(&format!("🙂{value} {value}!")).unwrap();
        assert_eq!(text, format!("🙂{MARKER} {MARKER}!"));
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].offset, 2);
        assert_eq!(hits[1].offset, 3 + MARKER.len());
        assert_eq!(hits[0].len, value.encode_utf16().count());
        assert_eq!(hits[0].pattern, expected);
        assert!(contains_sensitive(raw.as_bytes()));
    }
}

#[test]
fn adjacent_and_overlapping_spans_remain_distinct_when_appropriate() {
    let value = "aide-sentinel-credential-v1";
    let (text, spans) = redact_v1(&value.repeat(2)).unwrap();
    assert_eq!((text, spans.len()), (MARKER.repeat(2), 2));
    let (text, spans) = redact_v1(&format!("Bearer sk-{}", "a".repeat(26))).unwrap();
    assert_eq!(text, MARKER);
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].pattern, "bearer");
}

#[test]
fn guard_refuses_decoded_values_and_preserves_unrelated_input() {
    for sensitive in [
        r#"{"n":"aide-sentinel-credential-\u00761"}"#,
        r#"{"api\u005fkey":"demo-value"}"#,
        "Authorization: Bearer abcdefghijk",
        "DB_PASSWORD = 'two words'",
        "x\nsecret=abc",
        "-----BEGIN RSA PRIVATE KEY-----",
    ] {
        assert!(contains_sensitive(sensitive.as_bytes()), "{sensitive}");
        assert_eq!(safe_text(sensitive), MARKER);
    }
    for allowed in [
        "a bearer",
        "explain the word token",
        "secret",
        "λ\n  tail  ",
        "src/token.rs",
    ] {
        assert!(!contains_sensitive(allowed.as_bytes()));
        assert_eq!(safe_text(allowed), allowed);
    }
    assert!(!contains_sensitive(&[0, 255, 0, 12]));
}

#[test]
fn workbench_text_recognizes_prefixed_credential_flags() {
    for input in [
        "--access-token demo1234",
        "--client-secret demo1234",
        "--PROXY_AUTHORIZATION demo1234",
        "--service-api-key=demo1234",
    ] {
        assert_eq!(safe_text(input), MARKER, "{input}");
    }
    assert_eq!(safe_text("--token-count 12"), "--token-count 12");
    assert!(aide_core::privacy::contains_sensitive_arguments(&[
        "--client-secret",
        " \t"
    ]));
    assert!(!aide_core::privacy::contains_sensitive_arguments(&[
        "--token-count",
        "12"
    ]));
}
