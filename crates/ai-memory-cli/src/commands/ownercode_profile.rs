//! Fork (`custom/setup-profile`): what `skills_profile = "ownercode"` means for
//! the installers.
//!
//! The skill variants of `custom/skills-profile` cover what ai-memory tells an
//! agent; this covers how `setup`, `install-mcp` and `install-hooks` wire the
//! agents, so re-running them reproduces the hand-tuned configuration instead
//! of the upstream defaults:
//!
//! - only Claude Code, Codex and Cursor are wired; any other agent is refused;
//! - Codex reaches the server through the session-less stdio bridge (no token
//!   in its config) with the write tools in `disabled_tools`;
//! - Claude Code's `permissions.deny` keeps the entries that block the routing
//!   snippet installers;
//! - a fresh install captures in `allowlist` mode.
//!
//! Every write merges: entries and keys the profile does not manage are left
//! as they are, and a re-run with nothing to change writes nothing.

use std::fs;
use std::path::Path;

use ai_memory_core::routing_skills_ownercode::SkillsProfile;
use anyhow::{Context, Result, bail};
use clap::ValueEnum as _;

use crate::cli::{AgentChoice, McpClient};
use crate::commands::apply_shared::{ApplyOutcome, apply_atomic, mutate_json};

/// The agents the profile wires, in the order `setup` lists them.
pub(crate) const PROFILE_AGENTS: [AgentChoice; 3] = [
    AgentChoice::ClaudeCode,
    AgentChoice::Codex,
    AgentChoice::Cursor,
];

/// Codex `disabled_tools` under the profile: every tool that writes or
/// maintains memory. Codex only captures and reads.
pub(crate) const CODEX_DISABLED_TOOLS: [&str; 12] = [
    "memory_install_self_routing",
    "memory_write_page",
    "memory_patch_page",
    "memory_delete_page",
    "memory_restore_page",
    "memory_write_pages_batch",
    "memory_resolve_write_target",
    "memory_consolidate",
    "memory_auto_improve",
    "memory_lint",
    "memory_forget_sweep",
    "memory_feedback",
];

/// Claude Code `permissions.deny` entries the profile keeps: the routing
/// snippet installers, through the MCP tool and through either shell.
pub(crate) const CLAUDE_DENY: [&str; 3] = [
    "mcp__ai-memory__memory_install_self_routing",
    "Bash(*ai-memory* install-instructions*)",
    "PowerShell(*ai-memory* install-instructions*)",
];

/// Whether the profile wires `agent`.
pub(crate) fn agent_allowed(agent: AgentChoice) -> bool {
    PROFILE_AGENTS.contains(&agent)
}

/// Whether the profile wires the MCP client `client`.
pub(crate) fn client_allowed(client: McpClient) -> bool {
    matches!(
        client,
        McpClient::ClaudeCode | McpClient::Codex | McpClient::Cursor
    )
}

fn agent_label(agent: AgentChoice) -> String {
    agent.kind().as_str().to_owned()
}

fn client_label(client: McpClient) -> String {
    client.to_possible_value().map_or_else(
        || format!("{client:?}"),
        |value| value.get_name().to_owned(),
    )
}

fn profile_agent_list() -> String {
    PROFILE_AGENTS
        .iter()
        .map(|agent| agent_label(*agent))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Refuse to wire `agent` when the profile does not include it.
///
/// # Errors
/// `agent` is outside [`PROFILE_AGENTS`].
pub(crate) fn ensure_agent(profile: SkillsProfile, agent: AgentChoice) -> Result<()> {
    if agent_allowed(agent) {
        return Ok(());
    }
    bail!(
        "skills_profile = \"{}\" wires only {}; refusing to wire {}",
        profile.name(),
        profile_agent_list(),
        agent_label(agent)
    )
}

/// Refuse to write an MCP entry for `client` when the profile does not
/// include it.
///
/// # Errors
/// `client` is not Claude Code, Codex or Cursor.
pub(crate) fn ensure_client(profile: SkillsProfile, client: McpClient) -> Result<()> {
    if client_allowed(client) {
        return Ok(());
    }
    bail!(
        "skills_profile = \"{}\" wires only {}; refusing to wire {}",
        profile.name(),
        profile_agent_list(),
        client_label(client)
    )
}

/// The `permissions.deny` entries of [`CLAUDE_DENY`] that `content` (a
/// Claude Code settings file) is missing. Unparseable content counts as
/// missing all of them; the write then reports the parse error.
fn missing_claude_deny(content: &str) -> Vec<&'static str> {
    let present: Vec<String> = serde_json::from_str::<serde_json::Value>(content)
        .ok()
        .and_then(|root| {
            root.get("permissions")?
                .get("deny")?
                .as_array()
                .map(|entries| {
                    entries
                        .iter()
                        .filter_map(|entry| entry.as_str().map(str::to_owned))
                        .collect()
                })
        })
        .unwrap_or_default();
    CLAUDE_DENY
        .into_iter()
        .filter(|entry| !present.iter().any(|have| have == entry))
        .collect()
}

/// Add the missing [`CLAUDE_DENY`] entries to the Claude Code settings file
/// at `path`. Existing entries, their order and every other key are kept;
/// with nothing missing the file is not touched.
///
/// # Errors
/// The file exists but is not a JSON object, or it cannot be written.
pub(crate) fn ensure_claude_deny(path: &Path) -> Result<ApplyOutcome> {
    let existing = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            return Err(error).with_context(|| format!("reading {}", path.display()));
        }
    };
    if !existing.trim().is_empty() && missing_claude_deny(&existing).is_empty() {
        return Ok(ApplyOutcome::NoOp);
    }
    apply_atomic(path, |content| {
        mutate_json(content, |root| {
            let permissions = root
                .entry("permissions")
                .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()))
                .as_object_mut()
                .context("`permissions` is present in settings.json but not an object")?;
            let deny = permissions
                .entry("deny")
                .or_insert_with(|| serde_json::Value::Array(Vec::new()))
                .as_array_mut()
                .context("`permissions.deny` is present in settings.json but not an array")?;
            for entry in CLAUDE_DENY {
                if !deny.iter().any(|have| have.as_str() == Some(entry)) {
                    deny.push(serde_json::Value::String(entry.to_owned()));
                }
            }
            Ok(())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROFILE: SkillsProfile = SkillsProfile::Ownercode;

    #[test]
    fn only_the_three_profile_agents_are_wired() {
        for agent in PROFILE_AGENTS {
            assert!(ensure_agent(PROFILE, agent).is_ok(), "{agent:?}");
        }
        let err = ensure_agent(PROFILE, AgentChoice::GeminiCli).unwrap_err();
        assert!(
            err.to_string().contains("refusing to wire gemini-cli"),
            "{err}"
        );

        for client in [McpClient::ClaudeCode, McpClient::Codex, McpClient::Cursor] {
            assert!(ensure_client(PROFILE, client).is_ok(), "{client:?}");
        }
        let err = ensure_client(PROFILE, McpClient::CopilotCli).unwrap_err();
        assert!(
            err.to_string().contains("refusing to wire copilot-cli"),
            "{err}"
        );
    }

    #[test]
    fn claude_deny_is_added_once_and_keeps_foreign_entries() {
        let tmp = tempfile::TempDir::new().unwrap();
        let path = tmp.path().join("settings.json");
        fs::write(
            &path,
            "{\n  \"permissions\": {\n    \"deny\": [\n      \"Bash(rm -rf*)\"\n    ]\n  },\n  \"theme\": \"dark\"\n}\n",
        )
        .unwrap();

        assert_eq!(ensure_claude_deny(&path).unwrap(), ApplyOutcome::Updated);
        let root: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let deny: Vec<&str> = root["permissions"]["deny"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry.as_str().unwrap())
            .collect();
        assert_eq!(deny[0], "Bash(rm -rf*)");
        assert_eq!(&deny[1..], CLAUDE_DENY);
        assert_eq!(root["theme"], "dark");

        let settled = fs::read_to_string(&path).unwrap();
        assert_eq!(ensure_claude_deny(&path).unwrap(), ApplyOutcome::NoOp);
        assert_eq!(fs::read_to_string(&path).unwrap(), settled);
    }

    #[test]
    fn claude_deny_creates_a_missing_settings_file() {
        let tmp = tempfile::TempDir::new().unwrap();
        let path = tmp.path().join("settings.json");
        assert_eq!(ensure_claude_deny(&path).unwrap(), ApplyOutcome::Created);
        assert!(missing_claude_deny(&fs::read_to_string(&path).unwrap()).is_empty());
    }

    #[test]
    fn claude_deny_refuses_a_settings_file_that_is_not_json() {
        let tmp = tempfile::TempDir::new().unwrap();
        let path = tmp.path().join("settings.json");
        fs::write(&path, "not json").unwrap();
        assert!(ensure_claude_deny(&path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "not json");
    }
}
