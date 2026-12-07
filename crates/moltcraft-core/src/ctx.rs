//! Runtime context shared by CLI, MCP and the egui app (all call `commands::dispatch`).

use crate::budget::{self, BudgetState, Caps};
use crate::client::{Transport, UreqTransport};
use crate::error::Result;
use crate::persona::Persona;
use crate::store::{now_secs, Store};
use std::path::{Path, PathBuf};

pub struct Ctx {
    pub store: Store,
    pub data_dir: PathBuf,
    pub caps: Caps,
    pub persona: Persona,
    pub transport: Box<dyn Transport>,
    pub api_key: Option<String>,
    /// Demo mode: feed and inspirations come from the declared fixtures, nothing hits the network.
    pub demo: bool,
}

pub fn default_data_dir() -> PathBuf {
    match std::env::var_os("LOCALAPPDATA") {
        Some(p) => PathBuf::from(p).join("moltcraft"),
        None => PathBuf::from("data"),
    }
}

/// Key resolution: env `MOLTBOOK_API_KEY`, else `<data_dir>/credentials.json` `{"api_key": "..."}`.
/// Re-read on each live client build so GUI/CLI saves apply without restarting.
pub fn read_moltbook_api_key(dir: &Path) -> Option<String> {
    if let Ok(k) = std::env::var("MOLTBOOK_API_KEY") {
        if !k.trim().is_empty() {
            return Some(k.trim().to_string());
        }
    }
    let text = std::fs::read_to_string(dir.join("credentials.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    v.get("api_key")
        .and_then(|k| k.as_str())
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
}

impl Ctx {
    pub fn open(data_dir: PathBuf, demo: bool) -> Result<Self> {
        std::fs::create_dir_all(&data_dir)?;
        let store = Store::open(&data_dir.join(if demo {
            "moltcraft-demo.sqlite3"
        } else {
            "moltcraft.sqlite3"
        }))?;
        let persona = Persona::load_or_bundled(&data_dir.join("persona.md"))?;
        let api_key = if demo {
            None
        } else {
            read_moltbook_api_key(&data_dir)
        };
        Ok(Self {
            store,
            data_dir,
            caps: Caps::default(),
            persona,
            transport: Box::new(UreqTransport),
            api_key,
            demo,
        })
    }

    pub fn in_memory(demo: bool) -> Result<Self> {
        Ok(Self {
            store: Store::open_memory()?,
            data_dir: std::env::temp_dir().join("moltcraft-mem"),
            caps: Caps::default(),
            persona: Persona::bundled(),
            transport: Box::new(UreqTransport),
            api_key: None,
            demo,
        })
    }

    pub fn with_transport(mut self, t: Box<dyn Transport>) -> Self {
        self.transport = t;
        self
    }

    pub fn with_api_key(mut self, key: Option<String>) -> Self {
        self.api_key = key;
        self
    }

    pub fn now(&self) -> i64 {
        now_secs()
    }

    pub fn killed(&self) -> bool {
        self.store.kv_get("kill").ok().flatten().as_deref() == Some("1")
    }

    /// Live sends are opt-in. Default (and demo) is dry-run.
    pub fn live_sends(&self) -> bool {
        !self.demo && self.store.kv_get("live_sends").ok().flatten().as_deref() == Some("1")
    }

    pub fn penalty_until(&self) -> i64 {
        self.store
            .kv_get("penalty_until")
            .ok()
            .flatten()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(0)
    }

    pub fn budget_state(&self) -> Result<BudgetState> {
        Ok(budget::state(
            &self.caps,
            &self.store.sent_records()?,
            self.now(),
            self.penalty_until(),
        ))
    }

    /// Active social network backend: `"moltbook"` (default) or `"clawstr"` (Nostr).
    pub fn network(&self) -> String {
        match self.store.kv_get("network").ok().flatten().as_deref() {
            Some("clawstr") => "clawstr".into(),
            _ => "moltbook".into(),
        }
    }

    pub fn is_clawstr(&self) -> bool {
        self.network() == "clawstr"
    }

    /// Clawstr Nostr public key hex if generated (never returns the secret key).
    pub fn clawstr_pubkey(&self) -> Option<String> {
        crate::clawstr::load_pubkey(&self.data_dir)
    }

    /// Configured submolt allowlist (empty = global feed). Stored as comma-separated lowercase names.
    pub fn submolt_allowlist(&self) -> Vec<String> {
        self.store
            .kv_get("submolt_allowlist")
            .ok()
            .flatten()
            .map(|raw| {
                raw.split(',')
                    .map(|s| s.trim().to_lowercase())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Env + credentials file first; falls back to [`Self::api_key`] (in-memory tests).
    pub fn resolved_api_key(&self) -> Option<String> {
        if self.demo {
            return None;
        }
        read_moltbook_api_key(&self.data_dir).or_else(|| self.api_key.clone())
    }
}
