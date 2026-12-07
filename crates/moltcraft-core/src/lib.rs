//! moltcraft L1: Moltbook client, triage, budget, novelty, draft queue, command bus.
//! No UI, CLI or MCP framing in here (ArtCraft L1 rule).
#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

pub mod budget;
pub mod clawstr;
pub mod client;
pub mod commands;
pub mod ctx;
pub mod demo;
pub mod error;
pub mod model;
pub mod novelty;
pub mod persona;
pub mod skills;
pub mod sources;
pub mod store;
pub mod triage;

pub use commands::{dispatch, Command};
pub use ctx::{default_data_dir, read_moltbook_api_key, Ctx};
pub use error::{MoltError, Result};
