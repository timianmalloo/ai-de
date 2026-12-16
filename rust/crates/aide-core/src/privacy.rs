//! Compatibility with the legacy frame scanner, plus a stricter control at
//! workbench boundaries. Effectful input is refused, never rewritten.
use regex::Regex;
use std::sync::LazyLock;

pub const MARKER: &str = "[REDACTED]";
pub const FRAME_VERSION: &str = "patterns v1";
pub const INPUT_VERSION: &str = "workbench-input-v1";
const LIMIT: usize = 2 * 1024 * 1024;
const MAX_HITS: usize = 32_768;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    /// UTF-16 position of the marker in the protected display.
    pub offset: usize,
    /// UTF-16 length of the corresponding original span.
    pub len: usize,
    pub pattern: &'static str,
}

static LEGACY: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    [
        ("anthropic-key", r"sk-ant-[A-Za-z0-9_-]{24,}"),
        // A dash cannot occur in the mandatory alphanumeric suffix, so an
        // ant- prefix cannot be consumed as an OpenAI key.
        (
            "openai-key",
            r"sk-(?:proj-|svcacct-|admin-)?[A-Za-z0-9]{20,}",
        ),
        ("xai-key", r"xai-[A-Za-z0-9]{20,}"),
        ("google-key", r"AIza[0-9A-Za-z_-]{35}"),
        ("github-token", r"gh[pousr]_[A-Za-z0-9]{36}"),
        ("github-fine-grained", r"github_pat_[A-Za-z0-9_]{22,}"),
        ("bearer", r"Bearer [A-Za-z0-9._~+/=-]{8,}"),
        ("test-sentinel", "aide-sentinel-credential-v1"),
    ]
    .map(|(id, pattern)| {
        (
            id,
            Regex::new(pattern).expect("static credential expression"),
        )
    })
    .into()
});

/// Oversized frames or too many matches are never eligible for display.
pub fn redact_v1(frame: &str) -> Result<(String, Vec<Span>), &'static str> {
    if frame.len() > LIMIT {
        return Err("FRAME_LIMIT");
    }
    let mut hits = Vec::new();
    for (index, (_, re)) in LEGACY.iter().enumerate() {
        for m in re.find_iter(frame) {
            if hits.len() == MAX_HITS {
                return Err("FRAME_MATCH_LIMIT");
            }
            hits.push((m.start(), std::cmp::Reverse(m.end()), index));
        }
    }
    hits.sort_unstable();
    let mut spans: Vec<Span> = Vec::new();
    let mut text = String::new();
    let mut end = 0;
    let mut offset = 0;
    for (start, std::cmp::Reverse(stop), index) in hits {
        if start < end {
            if stop > end {
                spans.last_mut().expect("overlap has a preceding span").len +=
                    frame[end..stop].encode_utf16().count();
                end = stop;
            }
            continue;
        }
        text.push_str(&frame[end..start]);
        offset += frame[end..start].encode_utf16().count();
        spans.push(Span {
            offset,
            len: frame[start..stop].encode_utf16().count(),
            pattern: LEGACY[index].0,
        });
        text.push_str(MARKER);
        offset += MARKER.len();
        end = stop;
    }
    text.push_str(&frame[end..]);
    Ok((text, spans))
}

const SENSITIVE_KEY: &str =
    r"(?:[a-z0-9]+[-_])*(?:token|password|secret|api[-_]?key|authorization)";

static EXTRA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"(?ix)
        (?:^|[^a-z0-9]){SENSITIVE_KEY}["']?\s*[:=]\s*\S
        | \bbearer\s+[a-z0-9._~+/=-]{{8,}}
        | -----BEGIN[\x20A-Z]*PRIVATE\x20KEY-----
        | \[sensitive\]
        | (?:^|\s)--{SENSITIVE_KEY}\s+\S
        "#
    ))
    .expect("static credential policy")
});

/// Check the actual argv before retaining or starting a local command.
pub fn contains_sensitive_arguments(args: &[impl AsRef<str>]) -> bool {
    static FLAG: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!("(?i)^--{SENSITIVE_KEY}$")).expect("static credential flag")
    });
    args.windows(2)
        .any(|pair| FLAG.is_match(pair[0].as_ref()) && !pair[1].as_ref().is_empty())
        || contains_sensitive(
            args.iter()
                .map(AsRef::as_ref)
                .collect::<Vec<_>>()
                .join(" ")
                .as_bytes(),
        )
}

fn protected(text: &str) -> bool {
    EXTRA.is_match(text) || LEGACY.iter().any(|(_, re)| re.is_match(text))
}

/// Inspect original bytes before attachment encoding. Preserve clean binary
/// data and check UTF-16 fixtures, including those supplied without a BOM.
pub fn contains_sensitive(bytes: &[u8]) -> bool {
    if bytes.len() > LIMIT {
        return true;
    }
    let raw = String::from_utf8_lossy(bytes);
    if protected(&raw) {
        return true;
    }
    if bytes.contains(&0) || bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]) {
        for decode in [u16::from_le_bytes, u16::from_be_bytes] {
            let words: Vec<_> = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| decode([b[0], b[1]]))
                .collect();
            if sensitive_text(&String::from_utf16_lossy(&words)) {
                return true;
            }
        }
    }
    encoded_sensitive(&raw)
}

fn sensitive_text(text: &str) -> bool {
    text.len() > LIMIT || protected(text) || encoded_sensitive(text)
}

// Decode JSON strings separately, including duplicate keys. A whole-object
// decoder would silently discard earlier values of a repeated key.
fn encoded_sensitive(text: &str) -> bool {
    if !text.contains('\\') || !text.contains('"') {
        return false;
    }
    static STRINGS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#""(?:[^"\\]|\\.)*""#).expect("static JSON string expression")
    });
    let mut decoded = String::with_capacity(text.len());
    let mut end = 0;
    for token in STRINGS.find_iter(text) {
        decoded.push_str(&text[end..token.start()]);
        if token.as_str().contains('\\') {
            match serde_json::from_str::<String>(token.as_str()) {
                Ok(value) => decoded.push_str(&value),
                Err(_) if token.as_str().contains("\\u") => return true,
                Err(_) => decoded.push_str(token.as_str()),
            }
        } else {
            decoded.push_str(token.as_str());
        }
        end = token.end();
    }
    decoded.push_str(&text[end..]);
    protected(&decoded)
}

pub fn safe_text(text: &str) -> &str {
    if sensitive_text(text) { MARKER } else { text }
}
