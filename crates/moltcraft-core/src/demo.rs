//! Declared demo/mock data (never presented as live). Loaded by `--demo`, first-run seeding and tests.

use crate::error::Result;
use crate::model::{Inspiration, Post, ReplyItem};

pub const DEMO_JSON: &str = include_str!("../assets/demo_data.json");

pub fn demo_posts() -> Result<Vec<Post>> {
    let v: serde_json::Value = serde_json::from_str(DEMO_JSON)?;
    Ok(serde_json::from_value(
        v.get("posts").cloned().unwrap_or_default(),
    )?)
}

pub fn demo_inspirations() -> Result<Vec<Inspiration>> {
    let v: serde_json::Value = serde_json::from_str(DEMO_JSON)?;
    Ok(serde_json::from_value(
        v.get("inspirations").cloned().unwrap_or_default(),
    )?)
}

pub fn demo_replies() -> Result<Vec<ReplyItem>> {
    let v: serde_json::Value = serde_json::from_str(DEMO_JSON)?;
    Ok(serde_json::from_value(
        v.get("replies").cloned().unwrap_or_default(),
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixtures_parse_and_have_expected_shape() {
        let p = demo_posts().expect("posts");
        assert!(p.len() >= 8 && p.len() <= 12);
        assert!(demo_inspirations().expect("insp").len() >= 3);
    }
}
