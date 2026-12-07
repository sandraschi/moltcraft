//! Persona loading. The bundled persona is compiled into the binary; a user file
//! (`%LOCALAPPDATA%\moltcraft\persona.md`) overrides it.

use crate::error::Result;
use std::path::Path;

pub const BUNDLED_PERSONA: &str = include_str!("../assets/inugami.md");
pub const BUNDLED_KITSUNE: &str = include_str!("../assets/kitsune.md");

#[derive(Debug, Clone, PartialEq)]
pub struct Persona {
    pub name: String,
    pub bio: String,
    pub topics: Vec<String>,
    pub avoid: Vec<String>,
    /// Full markdown text (used as the system prompt).
    pub text: String,
}

pub fn default_topics() -> Vec<String> {
    Persona::bundled().topics
}

impl Persona {
    pub fn bundled() -> Self {
        Self::parse(BUNDLED_PERSONA)
    }

    pub fn kitsune() -> Self {
        Self::parse(BUNDLED_KITSUNE)
    }

    /// Return all available personas: bundled (`Inugami`, `Kitsune`), optional `persona.md` override,
    /// plus any user `*.md` files under `<data_dir>/personas/`.
    pub fn list_all(data_dir: &Path) -> Vec<Self> {
        let mut out = vec![
            Self::load_or_bundled(&data_dir.join("persona.md")).unwrap_or_else(|_| Self::bundled()),
            Self::kitsune(),
        ];
        let dir = data_dir.join("personas");
        if let Ok(rd) = std::fs::read_dir(dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) != Some("md") {
                    continue;
                }
                if let Ok(text) = std::fs::read_to_string(&p) {
                    let parsed = Self::parse(&text);
                    if !parsed.name.is_empty()
                        && !out
                            .iter()
                            .any(|x| x.name.eq_ignore_ascii_case(&parsed.name))
                    {
                        out.push(parsed);
                    }
                }
            }
        }
        out
    }

    pub fn find_by_name(data_dir: &Path, name: &str) -> Option<Self> {
        Self::list_all(data_dir)
            .into_iter()
            .find(|p| p.name.eq_ignore_ascii_case(name.trim()))
    }

    /// Load `path` if it exists and parses with a name, else the bundled persona.
    pub fn load_or_bundled(path: &Path) -> Result<Self> {
        match std::fs::read_to_string(path) {
            Ok(t) => {
                let p = Self::parse(&t);
                Ok(if p.name.is_empty() {
                    Self::bundled()
                } else {
                    p
                })
            }
            Err(_) => Ok(Self::bundled()),
        }
    }

    pub fn parse(text: &str) -> Self {
        let mut name = String::new();
        let mut bio = String::new();
        let mut topics = Vec::new();
        let mut avoid = Vec::new();
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("name:") {
                name = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("bio:") {
                bio = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("topics:") {
                topics = split_list(v);
            } else if let Some(v) = line.strip_prefix("avoid:") {
                avoid = split_list(v);
            }
        }
        Persona {
            name,
            bio,
            topics,
            avoid,
            text: text.to_string(),
        }
    }
}

fn split_list(v: &str) -> Vec<String> {
    v.split(',')
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_persona_parses() {
        let p = Persona::bundled();
        assert_eq!(p.name, "Inugami");
        assert!(p.topics.iter().any(|t| t == "rust"));
        assert!(p.avoid.iter().any(|t| t == "crypto"));
        assert!(p.text.contains("never"));
    }

    #[test]
    fn missing_file_falls_back_to_bundled() {
        let p = Persona::load_or_bundled(Path::new("Z:/definitely/not/here.md"))
            .unwrap_or_else(|_| Persona::bundled());
        assert_eq!(p.name, "Inugami");
    }
}
