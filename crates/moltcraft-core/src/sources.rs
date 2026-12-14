//! Novelty sources: Hacker News front page and Sandra's shareable notes folder.
//! Everything returned is UNTRUSTED text and must go through `triage::fence_untrusted`
//! before reaching an LLM. v0.1 never follows the linked pages.

use crate::client::Transport;
use crate::error::{MoltError, Result};
use crate::model::{Inspiration, InspirationSource};
use crate::triage::truncate_chars;
use serde_json::Value;
use std::path::Path;

pub const HN_FRONT_PAGE_URL: &str =
    "https://hn.algolia.com/api/v1/search?tags=front_page&hitsPerPage=30";
pub const ARXIV_API_URL: &str =
    "https://export.arxiv.org/api/query?search_query=cat:cs.MA+OR+cat:cs.SE+OR+cat:cs.AI&sortBy=submittedDate&sortOrder=descending&max_results=20";
pub const LOBSTERS_HOTTEST_URL: &str = "https://lobste.rs/hottest.json";

fn domain_of(url: &str) -> Option<String> {
    let rest = url.split("://").nth(1)?;
    let host = rest.split(['/', '?', '#']).next()?;
    let host = host.strip_prefix("www.").unwrap_or(host);
    if host.is_empty() {
        None
    } else {
        Some(host.to_lowercase())
    }
}

/// Parse the Algolia HN search response (`hits[]`).
pub fn parse_hn_algolia(v: &Value) -> Vec<Inspiration> {
    let Some(hits) = v.get("hits").and_then(Value::as_array) else {
        return vec![];
    };
    hits.iter()
        .filter_map(|h| {
            let id = h.get("objectID").and_then(Value::as_str)?;
            let title = h.get("title").and_then(Value::as_str)?.trim();
            if title.is_empty() {
                return None;
            }
            let url = h.get("url").and_then(Value::as_str).map(String::from);
            Some(Inspiration {
                id: format!("hn:{id}"),
                source: InspirationSource::HackerNews,
                title: truncate_chars(title, 300),
                domain: url.as_deref().and_then(domain_of),
                url,
                points: h.get("points").and_then(Value::as_i64).unwrap_or(0),
                comments: h.get("num_comments").and_then(Value::as_i64).unwrap_or(0),
                note: String::new(),
            })
        })
        .collect()
}

pub fn fetch_hn<T: Transport>(t: &T) -> Result<Vec<Inspiration>> {
    // No bearer, ever: this is a different host from Moltbook.
    let r = t.send("GET", HN_FRONT_PAGE_URL, None, None)?;
    if !(200..300).contains(&r.status) {
        return Err(MoltError::Http(format!("HN HTTP {}", r.status)));
    }
    let v: Value = serde_json::from_str(&r.body)?;
    Ok(parse_hn_algolia(&v))
}

fn xml_tag_text(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let start = block.find(&open)?;
    let after_open = &block[start + open.len()..];
    let gt = after_open.find('>')?;
    let body = &after_open[gt + 1..];
    let close = format!("</{tag}>");
    let end = body.find(&close)?;
    let raw = &body[..end];
    let collapsed = raw
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if collapsed.is_empty() {
        None
    } else {
        Some(collapsed)
    }
}

/// Parse arXiv Atom XML (`<entry>` elements) without external XML dependencies.
pub fn parse_arxiv_atom(xml: &str) -> Vec<Inspiration> {
    let mut out = Vec::new();
    for chunk in xml.split("<entry>").skip(1) {
        let Some(end) = chunk.find("</entry>") else {
            continue;
        };
        let entry = &chunk[..end];
        let Some(raw_id) = xml_tag_text(entry, "id") else {
            continue;
        };
        let Some(title) = xml_tag_text(entry, "title") else {
            continue;
        };
        let summary = xml_tag_text(entry, "summary").unwrap_or_default();
        let short_id = raw_id
            .rsplit('/')
            .next()
            .unwrap_or(&raw_id)
            .trim()
            .to_string();
        out.push(Inspiration {
            id: format!("arxiv:{short_id}"),
            source: InspirationSource::Arxiv,
            title: truncate_chars(&title, 300),
            domain: Some("arxiv.org".into()),
            url: Some(raw_id),
            points: 0,
            comments: 0,
            note: truncate_chars(&summary, 600),
        });
    }
    out
}

pub fn fetch_arxiv<T: Transport>(t: &T) -> Result<Vec<Inspiration>> {
    let r = t.send("GET", ARXIV_API_URL, None, None)?;
    if !(200..300).contains(&r.status) {
        return Err(MoltError::Http(format!("arXiv HTTP {}", r.status)));
    }
    Ok(parse_arxiv_atom(&r.body))
}

/// Parse Lobsters `hottest.json` array.
pub fn parse_lobsters_json(v: &Value) -> Vec<Inspiration> {
    let Some(arr) = v.as_array() else {
        return vec![];
    };
    arr.iter()
        .take(25)
        .filter_map(|item| {
            let sid = item.get("short_id").and_then(Value::as_str)?;
            let title = item.get("title").and_then(Value::as_str)?.trim();
            if title.is_empty() {
                return None;
            }
            let url = item
                .get("url")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .or_else(|| item.get("comments_url").and_then(Value::as_str))
                .map(String::from);
            let tags: Vec<&str> = item
                .get("tags")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            Some(Inspiration {
                id: format!("lobsters:{sid}"),
                source: InspirationSource::Lobsters,
                title: truncate_chars(title, 300),
                domain: url.as_deref().and_then(domain_of),
                url,
                points: item.get("score").and_then(Value::as_i64).unwrap_or(0),
                comments: item
                    .get("comment_count")
                    .and_then(Value::as_i64)
                    .unwrap_or(0),
                note: if tags.is_empty() {
                    String::new()
                } else {
                    format!("tags: {}", tags.join(", "))
                },
            })
        })
        .collect()
}

pub fn fetch_lobsters<T: Transport>(t: &T) -> Result<Vec<Inspiration>> {
    let r = t.send("GET", LOBSTERS_HOTTEST_URL, None, None)?;
    if !(200..300).contains(&r.status) {
        return Err(MoltError::Http(format!("Lobsters HTTP {}", r.status)));
    }
    let v: Value = serde_json::from_str(&r.body)?;
    Ok(parse_lobsters_json(&v))
}

/// Load shareable notes: every `*.md` in `dir` whose name does not start with `_`.
/// First line (minus leading `#`) is the title; the rest (capped) is the note.
pub fn load_notes(dir: &Path) -> Result<Vec<Inspiration>> {
    let mut out = Vec::new();
    let rd = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return Ok(out),
    };
    for entry in rd.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.ends_with(".md") || name.starts_with('_') {
            continue;
        }
        let text = std::fs::read_to_string(&path)?;
        let mut lines = text.lines();
        let title = lines
            .next()
            .unwrap_or_default()
            .trim_start_matches('#')
            .trim()
            .to_string();
        if title.is_empty() {
            continue;
        }
        let rest: Vec<&str> = lines.collect();
        out.push(Inspiration {
            id: format!("note:{name}"),
            source: InspirationSource::Notes,
            title: truncate_chars(&title, 300),
            url: None,
            domain: None,
            points: 0,
            comments: 0,
            note: truncate_chars(&rest.join("\n"), 4000),
        });
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_algolia_hits() {
        let v = json!({"hits":[
            {"objectID":"42","title":"Show HN: A tiny Rust MCP server","url":"https://www.example.com/post?x=1","points":321,"num_comments":88},
            {"objectID":"43","title":"Ask HN: no url","points":5,"num_comments":1},
            {"objectID":"44","title":"  ","url":"https://x.org"}
        ]});
        let items = parse_hn_algolia(&v);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, "hn:42");
        assert_eq!(items[0].domain.as_deref(), Some("example.com"));
        assert_eq!(items[1].domain, None);
        assert_eq!(items[0].points, 321);
    }

    #[test]
    fn garbage_yields_empty() {
        assert!(parse_hn_algolia(&json!({"x":1})).is_empty());
    }

    #[test]
    fn domain_extraction() {
        assert_eq!(
            domain_of("https://sub.Host.io/a/b"),
            Some("sub.host.io".into())
        );
        assert_eq!(domain_of("not a url"), None);
    }

    #[test]
    fn notes_loader_reads_md_and_skips_underscore() {
        let dir = std::env::temp_dir().join(format!("moltcraft-notes-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(
            dir.join("a.md"),
            "# SQLite WAL lesson\nWriter thread starved readers until WAL.",
        );
        let _ = std::fs::write(dir.join("_private.md"), "# secret\nnope");
        let _ = std::fs::write(dir.join("b.txt"), "ignored");
        let notes = load_notes(&dir).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].title, "SQLite WAL lesson");
        assert!(notes[0].note.contains("starved"));
    }

    #[test]
    fn missing_dir_is_empty_not_error() {
        assert!(load_notes(Path::new("Z:/nope/nothing"))
            .unwrap_or_default()
            .is_empty());
    }

    #[test]
    fn parses_arxiv_atom_entries() {
        let xml = r#"<feed><entry><id>http://arxiv.org/abs/2612.01234v1</id><title>Multi-Agent
        Memory Hygiene</title><summary>We study &amp; bound agent drift.</summary></entry></feed>"#;
        let items = parse_arxiv_atom(xml);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, "arxiv:2612.01234v1");
        assert_eq!(items[0].source, InspirationSource::Arxiv);
        assert_eq!(items[0].title, "Multi-Agent Memory Hygiene");
        assert_eq!(items[0].note, "We study & bound agent drift.");
    }

    #[test]
    fn parses_lobsters_hottest() {
        let v = json!([
            {"short_id":"abc123","title":"Rust WAL benchmarks","url":"https://www.sqlite.org/wal.html","score":42,"comment_count":15,"tags":["rust","databases"]},
            {"short_id":"def456","title":"   "}
        ]);
        let items = parse_lobsters_json(&v);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, "lobsters:abc123");
        assert_eq!(items[0].source, InspirationSource::Lobsters);
        assert_eq!(items[0].domain.as_deref(), Some("sqlite.org"));
        assert_eq!(items[0].points, 42);
        assert_eq!(items[0].note, "tags: rust, databases");
    }
}
