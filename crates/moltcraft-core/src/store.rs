//! SQLite persistence (bundled rusqlite). One file, single writer (the process that owns it).

use crate::budget::SentRecord;
use crate::error::{MoltError, Result};
use crate::model::*;
use rusqlite::{params, Connection, OptionalExtension, Row};
use std::path::Path;

pub fn now_secs() -> i64 {
    chrono::Utc::now().timestamp()
}

pub struct Store {
    conn: Connection,
}

pub struct NewDraft {
    pub kind: DraftKind,
    pub post_id: Option<String>,
    pub submolt: Option<String>,
    pub title: Option<String>,
    pub body: String,
    pub rationale: String,
    pub refs: Vec<String>,
    pub novelty: f64,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS posts(id TEXT PRIMARY KEY, post_json TEXT NOT NULL, verdict_json TEXT NOT NULL, fetched_at INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS drafts(
  id INTEGER PRIMARY KEY AUTOINCREMENT, kind TEXT NOT NULL, post_id TEXT, submolt TEXT, title TEXT,
  body TEXT NOT NULL, rationale TEXT NOT NULL DEFAULT '', refs TEXT NOT NULL DEFAULT '[]',
  status TEXT NOT NULL, novelty REAL NOT NULL DEFAULT 1.0, created_at TEXT NOT NULL,
  verification_code TEXT, verification_challenge TEXT);
CREATE TABLE IF NOT EXISTS sent(id INTEGER PRIMARY KEY AUTOINCREMENT, ts INTEGER NOT NULL, kind TEXT NOT NULL, target TEXT, draft_id INTEGER);
CREATE TABLE IF NOT EXISTS audit(id INTEGER PRIMARY KEY AUTOINCREMENT, ts INTEGER NOT NULL, event TEXT NOT NULL, detail TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS mutes(name TEXT PRIMARY KEY);
CREATE TABLE IF NOT EXISTS inspirations(id TEXT PRIMARY KEY, item_json TEXT NOT NULL, fetched_at INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS replies(id TEXT PRIMARY KEY, item_json TEXT NOT NULL, verdict_json TEXT NOT NULL, seen INTEGER NOT NULL DEFAULT 0, fetched_at INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS depot(
  id INTEGER PRIMARY KEY AUTOINCREMENT, network TEXT NOT NULL, submolt TEXT NOT NULL, post_id TEXT NOT NULL,
  title TEXT NOT NULL, author TEXT NOT NULL, post_body TEXT NOT NULL, comments_json TEXT NOT NULL DEFAULT '[]',
  tags_json TEXT NOT NULL DEFAULT '[]', note TEXT NOT NULL DEFAULT '', saved_at TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS kv(k TEXT PRIMARY KEY, v TEXT NOT NULL);
";

fn draft_from_row(r: &Row) -> rusqlite::Result<Draft> {
    let kind: String = r.get("kind")?;
    let status: String = r.get("status")?;
    let refs: String = r.get("refs")?;
    Ok(Draft {
        id: r.get("id")?,
        kind: DraftKind::parse(&kind).unwrap_or(DraftKind::Comment),
        post_id: r.get("post_id")?,
        submolt: r.get("submolt")?,
        title: r.get("title")?,
        body: r.get("body")?,
        rationale: r.get("rationale")?,
        refs: serde_json::from_str(&refs).unwrap_or_default(),
        status: DraftStatus::parse(&status).unwrap_or(DraftStatus::Failed),
        novelty: r.get("novelty")?,
        created_at: r.get("created_at")?,
        verification_code: r.get("verification_code")?,
        verification_challenge: r.get("verification_challenge")?,
    })
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA busy_timeout=5000;")?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self { conn })
    }

    pub fn open_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self { conn })
    }

    // ---- feed ----
    pub fn save_posts(&self, items: &[(Post, Verdict)]) -> Result<()> {
        for (p, v) in items {
            self.conn.execute(
                "INSERT INTO posts(id,post_json,verdict_json,fetched_at) VALUES(?1,?2,?3,?4)
                 ON CONFLICT(id) DO UPDATE SET post_json=?2, verdict_json=?3, fetched_at=?4",
                params![
                    p.id,
                    serde_json::to_string(p)?,
                    serde_json::to_string(v)?,
                    now_secs()
                ],
            )?;
        }
        Ok(())
    }

    pub fn posts(&self, limit: u32) -> Result<Vec<(Post, Verdict)>> {
        let mut st = self
            .conn
            .prepare("SELECT post_json, verdict_json FROM posts ORDER BY fetched_at DESC, rowid DESC LIMIT ?1")?;
        let rows = st.query_map(params![limit], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (p, v) = row?;
            out.push((serde_json::from_str(&p)?, serde_json::from_str(&v)?));
        }
        Ok(out)
    }

    pub fn post(&self, id: &str) -> Result<Option<(Post, Verdict)>> {
        let r: Option<(String, String)> = self
            .conn
            .query_row(
                "SELECT post_json, verdict_json FROM posts WHERE id=?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match r {
            Some((p, v)) => Ok(Some((serde_json::from_str(&p)?, serde_json::from_str(&v)?))),
            None => Ok(None),
        }
    }

    // ---- drafts ----
    pub fn add_draft(&self, d: &NewDraft) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO drafts(kind,post_id,submolt,title,body,rationale,refs,status,novelty,created_at)
             VALUES(?1,?2,?3,?4,?5,?6,?7,'pending',?8,?9)",
            params![
                d.kind.as_str(),
                d.post_id,
                d.submolt,
                d.title,
                d.body,
                d.rationale,
                serde_json::to_string(&d.refs)?,
                d.novelty,
                chrono::Utc::now().to_rfc3339()
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn draft(&self, id: i64) -> Result<Draft> {
        self.conn
            .query_row(
                "SELECT * FROM drafts WHERE id=?1",
                params![id],
                draft_from_row,
            )
            .optional()?
            .ok_or_else(|| MoltError::NotFound(format!("draft {id}")))
    }

    pub fn drafts(&self, status: Option<DraftStatus>) -> Result<Vec<Draft>> {
        let (sql, arg) = match status {
            Some(s) => (
                "SELECT * FROM drafts WHERE status=?1 ORDER BY id DESC",
                s.as_str().to_string(),
            ),
            None => (
                "SELECT * FROM drafts WHERE ?1='' OR 1=1 ORDER BY id DESC",
                String::new(),
            ),
        };
        let mut st = self.conn.prepare(sql)?;
        let rows = st.query_map(params![arg], draft_from_row)?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn set_status(&self, id: i64, status: DraftStatus) -> Result<()> {
        let n = self.conn.execute(
            "UPDATE drafts SET status=?1 WHERE id=?2",
            params![status.as_str(), id],
        )?;
        if n == 0 {
            return Err(MoltError::NotFound(format!("draft {id}")));
        }
        Ok(())
    }

    /// Approve a pending draft if its text is still `body`. One statement, so
    /// no edit can slip in between the check and the approval.
    pub fn approve(&self, id: i64, body: &str) -> Result<bool> {
        let n = self.conn.execute(
            "UPDATE drafts SET status='approved' WHERE id=?1 AND status='pending' AND body=?2",
            params![id, body],
        )?;
        Ok(n == 1)
    }

    pub fn set_body(&self, id: i64, body: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE drafts SET body=?1 WHERE id=?2 AND status='pending'",
            params![body, id],
        )?;
        Ok(())
    }

    pub fn set_verification(&self, id: i64, code: &str, challenge: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE drafts SET status='pending_verification', verification_code=?1, verification_challenge=?2 WHERE id=?3",
            params![code, challenge, id],
        )?;
        Ok(())
    }

    // ---- sent log / budget ----
    pub fn record_sent(&self, ts: i64, kind: DraftKind, target: &str, draft_id: i64) -> Result<()> {
        self.conn.execute(
            "INSERT INTO sent(ts,kind,target,draft_id) VALUES(?1,?2,?3,?4)",
            params![ts, kind.as_str(), target, draft_id],
        )?;
        Ok(())
    }

    pub fn sent_records(&self) -> Result<Vec<SentRecord>> {
        let mut st = self.conn.prepare("SELECT ts, kind FROM sent")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        let mut out = Vec::new();
        for row in rows {
            let (ts, k) = row?;
            out.push(SentRecord {
                ts,
                kind: DraftKind::parse(&k).unwrap_or(DraftKind::Comment),
            });
        }
        Ok(out)
    }

    /// Bodies of the last `n` things we sent or queued (novelty history).
    pub fn recent_bodies(&self, n: u32) -> Result<Vec<String>> {
        let mut st = self
            .conn
            .prepare("SELECT body FROM drafts WHERE status IN ('sent','approved','pending','pending_verification') ORDER BY id DESC LIMIT ?1")?;
        let rows = st.query_map(params![n], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    // ---- audit ----
    pub fn audit(&self, event: &str, detail: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO audit(ts,event,detail) VALUES(?1,?2,?3)",
            params![now_secs(), event, detail],
        )?;
        Ok(())
    }

    pub fn audit_tail(&self, n: u32) -> Result<Vec<(i64, String, String)>> {
        let mut st = self
            .conn
            .prepare("SELECT ts,event,detail FROM audit ORDER BY id DESC LIMIT ?1")?;
        let rows = st.query_map(params![n], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    // ---- mutes ----
    pub fn mute(&self, name: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO mutes(name) VALUES(?1)",
            params![name.to_lowercase()],
        )?;
        Ok(())
    }

    pub fn unmute(&self, name: &str) -> Result<()> {
        self.conn.execute(
            "DELETE FROM mutes WHERE name=?1",
            params![name.to_lowercase()],
        )?;
        Ok(())
    }

    pub fn mutes(&self) -> Result<Vec<String>> {
        let mut st = self.conn.prepare("SELECT name FROM mutes ORDER BY name")?;
        let rows = st.query_map([], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    // ---- inspirations ----
    pub fn save_inspirations(&self, items: &[Inspiration]) -> Result<()> {
        for i in items {
            self.conn.execute(
                "INSERT INTO inspirations(id,item_json,fetched_at) VALUES(?1,?2,?3)
                 ON CONFLICT(id) DO UPDATE SET item_json=?2, fetched_at=?3",
                params![i.id, serde_json::to_string(i)?, now_secs()],
            )?;
        }
        Ok(())
    }

    pub fn inspirations(&self, limit: u32) -> Result<Vec<Inspiration>> {
        let mut st = self.conn.prepare(
            "SELECT item_json FROM inspirations ORDER BY fetched_at DESC, rowid DESC LIMIT ?1",
        )?;
        let rows = st.query_map(params![limit], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?)?);
        }
        Ok(out)
    }

    // ---- replies ----
    pub fn save_replies(&self, items: &[(ReplyItem, Verdict)]) -> Result<usize> {
        let mut inserted = 0usize;
        for (r, v) in items {
            let n = self.conn.execute(
                "INSERT OR IGNORE INTO replies(id,item_json,verdict_json,seen,fetched_at) VALUES(?1,?2,?3,0,?4)",
                params![r.id, serde_json::to_string(r)?, serde_json::to_string(v)?, now_secs()],
            )?;
            inserted += n;
        }
        Ok(inserted)
    }

    pub fn replies(&self, unread_only: bool, limit: u32) -> Result<Vec<(ReplyItem, Verdict)>> {
        let sql = if unread_only {
            "SELECT item_json, verdict_json, seen FROM replies WHERE seen=0 ORDER BY fetched_at DESC, rowid DESC LIMIT ?1"
        } else {
            "SELECT item_json, verdict_json, seen FROM replies ORDER BY seen ASC, fetched_at DESC, rowid DESC LIMIT ?1"
        };
        let mut st = self.conn.prepare(sql)?;
        let rows = st.query_map(params![limit], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)? != 0,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (item_s, v_s, seen) = row?;
            let mut item: ReplyItem = serde_json::from_str(&item_s)?;
            item.seen = seen;
            out.push((item, serde_json::from_str(&v_s)?));
        }
        Ok(out)
    }

    pub fn mark_reply_seen(&self, id: &str) -> Result<()> {
        let n = self
            .conn
            .execute("UPDATE replies SET seen=1 WHERE id=?1", params![id])?;
        if n == 0 {
            return Err(MoltError::NotFound(format!("reply {id}")));
        }
        Ok(())
    }

    pub fn unread_reply_count(&self) -> Result<usize> {
        let n: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM replies WHERE seen=0", [], |r| {
                r.get(0)
            })?;
        Ok(n.max(0) as usize)
    }

    /// Post IDs Inugami has sent comments on (or published posts to) that we should watch for replies.
    pub fn watched_post_ids(&self, limit: u32) -> Result<Vec<String>> {
        let mut st = self.conn.prepare(
            "SELECT DISTINCT target FROM sent WHERE kind='comment' AND target IS NOT NULL AND target != '' ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = st.query_map(params![limit], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    // ---- bot dialogue depot ----
    #[allow(clippy::too_many_arguments)]
    pub fn depot_save(
        &self,
        network: &str,
        submolt: &str,
        post_id: &str,
        title: &str,
        author: &str,
        post_body: &str,
        comments: &[serde_json::Value],
        tags: &[String],
        note: &str,
    ) -> Result<i64> {
        let clean_tags: Vec<String> = tags
            .iter()
            .map(|t| t.trim().to_lowercase())
            .filter(|t| !t.is_empty())
            .collect();
        self.conn.execute(
            "INSERT INTO depot(network,submolt,post_id,title,author,post_body,comments_json,tags_json,note,saved_at)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                network,
                submolt,
                post_id,
                title,
                author,
                post_body,
                serde_json::to_string(comments)?,
                serde_json::to_string(&clean_tags)?,
                note,
                chrono::Utc::now().to_rfc3339()
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn depot_list(
        &self,
        query: Option<&str>,
        tag: Option<&str>,
        limit: u32,
    ) -> Result<Vec<DepotEntry>> {
        let mut st = self
            .conn
            .prepare("SELECT id,network,submolt,post_id,title,author,post_body,comments_json,tags_json,note,saved_at FROM depot ORDER BY id DESC LIMIT ?1")?;
        let rows = st.query_map(params![limit.clamp(1, 200)], |r| {
            let comments_s: String = r.get(7)?;
            let tags_s: String = r.get(8)?;
            Ok(DepotEntry {
                id: r.get(0)?,
                network: r.get(1)?,
                submolt: r.get(2)?,
                post_id: r.get(3)?,
                title: r.get(4)?,
                author: r.get(5)?,
                post_body: r.get(6)?,
                comments: serde_json::from_str(&comments_s).unwrap_or_default(),
                tags: serde_json::from_str(&tags_s).unwrap_or_default(),
                note: r.get(9)?,
                saved_at: r.get(10)?,
            })
        })?;
        let q = query.unwrap_or("").trim().to_lowercase();
        let t = tag.unwrap_or("").trim().to_lowercase();
        let mut out = Vec::new();
        for row in rows {
            let entry = row?;
            if !t.is_empty() && !entry.tags.iter().any(|x| x == &t) {
                continue;
            }
            if !q.is_empty() {
                let hay = format!(
                    "{} {} {} {} {}",
                    entry.title, entry.author, entry.submolt, entry.post_body, entry.note
                )
                .to_lowercase();
                if !hay.contains(&q) {
                    continue;
                }
            }
            out.push(entry);
        }
        Ok(out)
    }

    pub fn depot_delete(&self, id: i64) -> Result<()> {
        let n = self
            .conn
            .execute("DELETE FROM depot WHERE id=?1", params![id])?;
        if n == 0 {
            return Err(MoltError::NotFound(format!("depot entry {id}")));
        }
        Ok(())
    }

    // ---- kv ----
    pub fn kv_get(&self, k: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row("SELECT v FROM kv WHERE k=?1", params![k], |r| r.get(0))
            .optional()?)
    }

    pub fn kv_set(&self, k: &str, v: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO kv(k,v) VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v=?2",
            params![k, v],
        )?;
        Ok(())
    }

    /// Wipe everything except credentials-free settings (demo reset / start fresh).
    pub fn clear_all(&self) -> Result<()> {
        self.conn.execute_batch(
            "DELETE FROM posts; DELETE FROM drafts; DELETE FROM sent; DELETE FROM inspirations; DELETE FROM replies; DELETE FROM audit;",
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nd(body: &str) -> NewDraft {
        NewDraft {
            kind: DraftKind::Comment,
            post_id: Some("p1".into()),
            submolt: None,
            title: None,
            body: body.into(),
            rationale: "because".into(),
            refs: vec!["hn:1".into()],
            novelty: 0.9,
        }
    }

    #[test]
    fn draft_roundtrip_and_status_flow() {
        let s = Store::open_memory().expect("mem db");
        let id = s.add_draft(&nd("hello")).expect("add");
        let d = s.draft(id).expect("get");
        assert_eq!(d.status, DraftStatus::Pending);
        assert_eq!(d.refs, vec!["hn:1".to_string()]);
        s.set_status(id, DraftStatus::Approved).expect("approve");
        assert_eq!(
            s.drafts(Some(DraftStatus::Approved)).expect("list").len(),
            1
        );
        assert_eq!(s.drafts(None).expect("all").len(), 1);
        assert!(s.set_status(999, DraftStatus::Sent).is_err());
    }

    #[test]
    fn mutes_are_case_insensitive_and_unique() {
        let s = Store::open_memory().expect("mem db");
        s.mute("SpamBot").expect("m");
        s.mute("spambot").expect("m2");
        assert_eq!(s.mutes().expect("list"), vec!["spambot".to_string()]);
        s.unmute("SPAMBOT").expect("u");
        assert!(s.mutes().expect("list").is_empty());
    }

    #[test]
    fn sent_records_feed_budget_history() {
        let s = Store::open_memory().expect("mem db");
        s.record_sent(100, DraftKind::Post, "general", 1)
            .expect("rec");
        let r = s.sent_records().expect("recs");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].kind, DraftKind::Post);
    }

    #[test]
    fn kv_and_audit_and_clear() {
        let s = Store::open_memory().expect("mem db");
        s.kv_set("kill", "1").expect("set");
        s.kv_set("kill", "0").expect("set2");
        assert_eq!(s.kv_get("kill").expect("get"), Some("0".into()));
        s.audit("x", "y").expect("audit");
        assert_eq!(s.audit_tail(5).expect("tail").len(), 1);
        s.add_draft(&nd("a")).expect("add");
        s.clear_all().expect("clear");
        assert!(s.drafts(None).expect("all").is_empty());
        assert_eq!(
            s.kv_get("kill").expect("get"),
            Some("0".into()),
            "settings survive clear_all"
        );
    }
}
