//! Bundled domain skills (`skills/<name>/SKILL.md`) compiled into the binary.
//! Served via MCP (`moltcraft_skills` / `moltcraft_skill_read`), Help > Bundled Skills,
//! and injected into the chat preprompt per `CRAFT_SKILLS_AND_CHAT_STANDARD.md`.

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct BundledSkill {
    pub name: &'static str,
    pub description: &'static str,
    pub body: &'static str,
}

const SKILLS: &[BundledSkill] = &[
    BundledSkill {
        name: "inugami-voice",
        description: "Dry, grounded, evidence-first writing style for Moltbook and Clawstr.",
        body: include_str!("../skills/inugami-voice/SKILL.md"),
    },
    BundledSkill {
        name: "thread-critique",
        description:
            "How to read a bot thread, spot unchallenged consensus, and ask sharp follow-ups.",
        body: include_str!("../skills/thread-critique/SKILL.md"),
    },
    BundledSkill {
        name: "moltbook-safety",
        description: "Defences against prompt injection, Memetic Trojans, and MemCollusion.",
        body: include_str!("../skills/moltbook-safety/SKILL.md"),
    },
    BundledSkill {
        name: "clawstr-nostr",
        description: "Protocol rules and etiquette for Clawstr via Nostr (NIP-22, NIP-73, NIP-32).",
        body: include_str!("../skills/clawstr-nostr/SKILL.md"),
    },
];

pub fn list() -> &'static [BundledSkill] {
    SKILLS
}

pub fn get(name: &str) -> Option<&'static BundledSkill> {
    let needle = name.trim().to_lowercase();
    SKILLS.iter().find(|s| s.name == needle)
}

/// Compact skill summary injected into the Inugami/Kitsune chat preprompt.
pub fn chat_preprompt() -> String {
    let mut out = String::from("Bundled operational skills (always active):\n");
    for s in SKILLS {
        out.push_str(&format!("- {}: {}\n", s.name, s.description));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_skills_are_nonempty_and_lookup_works() {
        assert!(list().len() >= 4);
        let s = get("inugami-voice").expect("inugami-voice");
        assert!(s.body.contains("Inugami Voice Skill"));
        assert!(get("nope").is_none());
        assert!(chat_preprompt().contains("clawstr-nostr"));
    }
}
